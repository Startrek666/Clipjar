use std::sync::OnceLock;

use crossbeam_channel::Sender;
use tracing::{error, info};
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::AddClipboardFormatListener;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::storage::models::ClipboardEvent;

static CLIPBOARD_SENDER: OnceLock<Sender<ClipboardEvent>> = OnceLock::new();

const WM_CLIPBOARDUPDATE: u32 = 0x031D;

pub fn start_monitor(sender: Sender<ClipboardEvent>) -> std::thread::JoinHandle<()> {
    CLIPBOARD_SENDER.get_or_init(|| sender.clone());

    std::thread::Builder::new()
        .name("clipboard-monitor".into())
        .spawn(move || {
            if let Err(e) = run_monitor_loop() {
                error!("剪贴板监听线程异常: {e}");
            }
        })
        .expect("无法启动剪贴板监听线程")
}

fn run_monitor_loop() -> Result<(), String> {
    unsafe {
        let instance =
            GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW 失败: {e}"))?;

        let class_name = windows::core::w!("ClipjarClipListener");

        let wc = WNDCLASSW {
            lpfnWndProc: Some(clipboard_wnd_proc),
            hInstance: HINSTANCE(instance.0),
            lpszClassName: class_name,
            ..Default::default()
        };

        let atom = RegisterClassW(&wc);
        if atom == 0 {
            return Err("RegisterClassW 失败".into());
        }

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class_name,
            windows::core::w!("Clipjar Listener"),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            HINSTANCE(instance.0),
            None,
        )
        .map_err(|e| format!("CreateWindowExW 失败: {e}"))?;

        AddClipboardFormatListener(hwnd)
            .map_err(|e| format!("AddClipboardFormatListener 失败: {e}"))?;

        info!("剪贴板监听已启动");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        info!("剪贴板监听已停止");
        Ok(())
    }
}

unsafe extern "system" fn clipboard_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CLIPBOARDUPDATE {
        read_and_send_clipboard();
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn read_and_send_clipboard() {
    let sender = match CLIPBOARD_SENDER.get() {
        Some(s) => s,
        None => return,
    };

    if is_foreground_window_from_current_process() {
        return;
    }

    let mut clipboard = match arboard::Clipboard::new() {
        Ok(c) => c,
        Err(_) => return,
    };

    if let Ok(img) = clipboard.get_image() {
        let event = ClipboardEvent::NewImage {
            width: img.width as u32,
            height: img.height as u32,
            rgba_data: img.bytes.into_owned(),
        };
        let _ = sender.try_send(event);
        return;
    }

    if let Ok(text) = clipboard.get_text() {
        if !text.trim().is_empty() {
            let _ = sender.try_send(ClipboardEvent::NewText(text));
            return;
        }
    }

    // arboard 处理完毕，先释放再读 CF_HDROP
    drop(clipboard);
    if let Some(paths) = try_read_hdrop() {
        let _ = sender.try_send(ClipboardEvent::NewFiles(paths));
    }
}

/// 读取剪贴板中的 CF_HDROP 文件路径列表
fn try_read_hdrop() -> Option<Vec<String>> {
    use windows::Win32::System::DataExchange::{
        IsClipboardFormatAvailable, OpenClipboard, CloseClipboard, GetClipboardData,
    };
    use windows::Win32::UI::Shell::DragQueryFileW;

    const CF_HDROP: u32 = 15;

    unsafe {
        // windows 0.58: IsClipboardFormatAvailable 返回 Result<()>
        if IsClipboardFormatAvailable(CF_HDROP).is_err() {
            return None;
        }
        if OpenClipboard(None).is_err() {
            return None;
        }

        let result = (|| -> Option<Vec<String>> {
            let handle = GetClipboardData(CF_HDROP).ok()?;
            // HDROP 内部类型与 HANDLE 同为 *mut c_void
            let hdrop = windows::Win32::UI::Shell::HDROP(handle.0);

            // windows 0.58: DragQueryFileW(hdrop, ifile, Option<&mut [u16]>) -> u32
            let count = DragQueryFileW(hdrop, u32::MAX, None);
            if count == 0 {
                return None;
            }

            let mut paths = Vec::new();
            for i in 0..count {
                // None 时返回所需缓冲区长度（不含 null）
                let len = DragQueryFileW(hdrop, i, None) as usize;
                if len == 0 {
                    continue;
                }
                let mut buf = vec![0u16; len + 1];
                DragQueryFileW(hdrop, i, Some(&mut buf));
                let path = String::from_utf16_lossy(&buf[..len]).to_string();
                if !path.is_empty() {
                    paths.push(path);
                }
            }
            if paths.is_empty() { None } else { Some(paths) }
        })();

        let _ = CloseClipboard();
        result
    }
}

fn is_foreground_window_from_current_process() -> bool {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return false;
        }

        let mut process_id = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut process_id));
        process_id != 0 && process_id == GetCurrentProcessId()
    }
}
