//! 自动粘贴模块：恢复前台窗口焦点并发送 Ctrl+V

use std::mem::size_of;
use tracing::warn;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;
use std::ffi::c_void;

/// 将焦点恢复到指定窗口并发送 Ctrl+V
/// 在独立线程中调用，避免阻塞 UI 线程
pub fn restore_and_paste(prev_hwnd: isize) {
    if prev_hwnd == 0 {
        return;
    }
    std::thread::spawn(move || {
        // 等待 Clipjar 窗口完成隐藏
        std::thread::sleep(std::time::Duration::from_millis(120));

        unsafe {
            let hwnd = HWND(prev_hwnd as *mut c_void);
            // 恢复前台窗口焦点
            if !SetForegroundWindow(hwnd).as_bool() {
                warn!("[AutoPaste] SetForegroundWindow 失败，hwnd={}", prev_hwnd);
                return;
            }
            // 再等待焦点切换完成
            std::thread::sleep(std::time::Duration::from_millis(60));

            // 发送 Ctrl+V（按下 Ctrl → 按下 V → 抬起 V → 抬起 Ctrl）
            let inputs: [INPUT; 4] = [
                INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_CONTROL,
                            wScan: 0,
                            dwFlags: KEYBD_EVENT_FLAGS(0),
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
                INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_V,
                            wScan: 0,
                            dwFlags: KEYBD_EVENT_FLAGS(0),
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
                INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_V,
                            wScan: 0,
                            dwFlags: KEYEVENTF_KEYUP,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
                INPUT {
                    r#type: INPUT_KEYBOARD,
                    Anonymous: INPUT_0 {
                        ki: KEYBDINPUT {
                            wVk: VK_CONTROL,
                            wScan: 0,
                            dwFlags: KEYEVENTF_KEYUP,
                            time: 0,
                            dwExtraInfo: 0,
                        },
                    },
                },
            ];
            let sent = SendInput(&inputs, size_of::<INPUT>() as i32);
            if sent != 4 {
                warn!("[AutoPaste] SendInput 只发送了 {} / 4 个事件", sent);
            }
        }
    });
}
