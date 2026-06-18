//! 全局快捷键模块 — 基于 Win32 RegisterHotKey
//! 在独立线程上注册热键并阻塞在 GetMessageW 上等待 WM_HOTKEY，零空闲轮询。
//! 更新快捷键时由主线程通过 PostThreadMessageW 投递 WM_APP 唤醒该线程。

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crossbeam_channel::{Sender, Receiver};
use tracing::{info, warn};
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::storage::models::SystemEvent;

const HOTKEY_ID: i32 = 1;

/// 用于从主线程更新快捷键：发送新字符串并唤醒热键线程的消息循环
pub struct HotkeyUpdater {
    tx: Sender<String>,
    thread_id: Arc<AtomicU32>,
}

impl HotkeyUpdater {
    /// 发送新的快捷键字符串，并唤醒阻塞中的热键线程使其立即重新注册
    pub fn update(&self, shortcut: String) {
        let _ = self.tx.send(shortcut);
        let tid = self.thread_id.load(Ordering::Acquire);
        if tid != 0 {
            unsafe {
                let _ = PostThreadMessageW(tid, WM_APP, WPARAM(0), LPARAM(0));
            }
        }
    }
}

/// 解析类似 "Alt+V"、"Control+Shift+V" 的快捷键字符串
/// 返回 (modifiers, vk_code)
fn parse_shortcut(shortcut: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let parts: Vec<&str> = shortcut.split('+').map(|s| s.trim()).collect();
    if parts.is_empty() {
        return None;
    }

    let mut modifiers = HOT_KEY_MODIFIERS(0);
    let mut key_str = "";

    for part in &parts {
        match part.to_lowercase().as_str() {
            "alt" => modifiers |= MOD_ALT,
            "ctrl" | "control" => modifiers |= MOD_CONTROL,
            "shift" => modifiers |= MOD_SHIFT,
            "win" | "super" => modifiers |= MOD_WIN,
            _ => key_str = part,
        }
    }

    // 不允许重复注册，添加 MOD_NOREPEAT
    modifiers |= MOD_NOREPEAT;

    let vk = match key_str.to_uppercase().as_str() {
        "A" => 0x41u32, "B" => 0x42, "C" => 0x43, "D" => 0x44, "E" => 0x45,
        "F" => 0x46, "G" => 0x47, "H" => 0x48, "I" => 0x49, "J" => 0x4A,
        "K" => 0x4B, "L" => 0x4C, "M" => 0x4D, "N" => 0x4E, "O" => 0x4F,
        "P" => 0x50, "Q" => 0x51, "R" => 0x52, "S" => 0x53, "T" => 0x54,
        "U" => 0x55, "V" => 0x56, "W" => 0x57, "X" => 0x58, "Y" => 0x59,
        "Z" => 0x5A,
        "0" => 0x30, "1" => 0x31, "2" => 0x32, "3" => 0x33, "4" => 0x34,
        "5" => 0x35, "6" => 0x36, "7" => 0x37, "8" => 0x38, "9" => 0x39,
        "F1"  => VK_F1.0  as u32, "F2"  => VK_F2.0  as u32,
        "F3"  => VK_F3.0  as u32, "F4"  => VK_F4.0  as u32,
        "F5"  => VK_F5.0  as u32, "F6"  => VK_F6.0  as u32,
        "F7"  => VK_F7.0  as u32, "F8"  => VK_F8.0  as u32,
        "F9"  => VK_F9.0  as u32, "F10" => VK_F10.0 as u32,
        "F11" => VK_F11.0 as u32, "F12" => VK_F12.0 as u32,
        "SPACE" | " " => VK_SPACE.0 as u32,
        "TAB"   => VK_TAB.0 as u32,
        "ESCAPE" | "ESC" => VK_ESCAPE.0 as u32,
        "`" | "OEM3" => VK_OEM_3.0 as u32,
        _ => {
            warn!("未识别的按键: {key_str}");
            return None;
        }
    };

    Some((modifiers, vk))
}

/// 注册快捷键，返回是否成功
unsafe fn register(shortcut: &str) -> bool {
    if let Some((mods, vk)) = parse_shortcut(shortcut) {
        if RegisterHotKey(HWND::default(), HOTKEY_ID, mods, vk).is_ok() {
            info!("Win32 全局快捷键已注册: {shortcut}");
            true
        } else {
            warn!("Win32 注册快捷键失败: {shortcut}");
            false
        }
    } else {
        warn!("无效的快捷键格式: {shortcut}");
        false
    }
}

/// 启动快捷键监听线程
/// 返回 HotkeyUpdater 用于更新快捷键
pub fn start_hotkey_listener(
    shortcut: &str,
    sys_sender: Sender<SystemEvent>,
    egui_ctx: eframe::egui::Context,
) -> Option<HotkeyUpdater> {
    let (update_tx, update_rx): (Sender<String>, Receiver<String>) =
        crossbeam_channel::bounded(4);
    let initial_shortcut = shortcut.to_string();
    let thread_id = Arc::new(AtomicU32::new(0));
    let thread_id_bg = thread_id.clone();

    std::thread::Builder::new()
        .name("hotkey-listener".into())
        .spawn(move || {
            unsafe {
                // 记录线程 ID，供主线程通过 PostThreadMessageW 唤醒
                thread_id_bg.store(GetCurrentThreadId(), Ordering::Release);

                let mut registered = register(&initial_shortcut);

                // 阻塞在消息队列上：WM_HOTKEY（热键触发）或 WM_APP（更新请求）都会唤醒
                let mut msg = MSG::default();
                loop {
                    let ret = GetMessageW(&mut msg, HWND::default(), 0, 0);
                    // 0 = WM_QUIT，-1 = 错误，均退出循环
                    if ret.0 <= 0 {
                        break;
                    }

                    // 处理待更新的快捷键（被 WM_APP 唤醒时）
                    while let Ok(new_shortcut) = update_rx.try_recv() {
                        if registered {
                            let _ = UnregisterHotKey(HWND::default(), HOTKEY_ID);
                        }
                        registered = register(&new_shortcut);
                    }

                    if msg.message == WM_HOTKEY {
                        info!("Win32 全局快捷键触发!");
                        // 显示窗口前记录当前前台窗口，用于自动粘贴恢复焦点
                        let prev_hwnd = GetForegroundWindow().0 as isize;
                        crate::system::tray::force_show_window_external();
                        let _ = sys_sender.send(SystemEvent::ShowWindow { prev_hwnd });
                        egui_ctx.request_repaint();
                    }
                }
            }
        })
        .ok()?;

    Some(HotkeyUpdater { tx: update_tx, thread_id })
}
