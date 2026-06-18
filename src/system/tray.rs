use crossbeam_channel::Sender;
use eframe::egui;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

use crate::i18n::Translations;
use crate::storage::models::SystemEvent;

pub fn create_tray(
    event_sender: Sender<SystemEvent>,
    egui_ctx: egui::Context,
    lang: &Translations,
) -> Option<TrayIcon> {
    // 使用罐子 logo 作为托盘图标（32×32，兼顾高 DPI）
    let (icon_rgba, icon_w, icon_h) = crate::utils::image_utils::app_icon_rgba(32)?;
    let icon = Icon::from_rgba(icon_rgba, icon_w, icon_h).ok()?;

    let menu = Menu::new();

    let show_item = MenuItem::new(lang.tray_show, true, None);
    let quit_item = MenuItem::new(lang.tray_quit, true, None);

    let show_id = show_item.id().clone();
    let quit_id = quit_item.id().clone();

    menu.append(&show_item).ok()?;
    menu.append(&PredefinedMenuItem::separator()).ok()?;
    menu.append(&quit_item).ok()?;

    let show_id_str = show_id.0.clone();
    let quit_id_str = quit_id.0.clone();

    let sender = event_sender.clone();
    std::thread::Builder::new()
        .name("tray-events".into())
        .spawn(move || {
            use crossbeam_channel::select;
            let menu_receiver = MenuEvent::receiver();
            let tray_receiver = tray_icon::TrayIconEvent::receiver();
            // 同时阻塞等待两个事件源，任一就绪才唤醒，零空闲轮询
            loop {
                select! {
                    recv(tray_receiver) -> event => {
                        use tray_icon::{TrayIconEvent, MouseButton, MouseButtonState};
                        if let Ok(TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up, ..
                        }) = event {
                            force_show_window();
                            let _ = sender.send(SystemEvent::ShowWindow { prev_hwnd: 0 });
                            egui_ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                            egui_ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                            egui_ctx.request_repaint();
                        }
                    }
                    recv(menu_receiver) -> event => {
                        if let Ok(event) = event {
                            let id_str = event.id.0.as_str();
                            if id_str == show_id_str {
                                force_show_window();
                                egui_ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                                egui_ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                                let _ = sender.send(SystemEvent::ShowWindow { prev_hwnd: 0 });
                                egui_ctx.request_repaint();
                            } else if id_str == quit_id_str {
                                std::process::exit(0);
                            }
                        }
                    }
                }
            }
        })
        .ok()?;


    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(lang.tray_tooltip)
        .with_icon(icon)
        .build()
        .ok()?;

    Some(tray)
}


/// Win32 原生方式强制显示和前置窗口
pub fn force_show_window_external() {
    force_show_window();
}

fn force_show_window() {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::*;

    unsafe {
        let title: Vec<u16> = "Clipjar\0".encode_utf16().collect();
        let hwnd = FindWindowW(PCWSTR::null(), PCWSTR(title.as_ptr()));
        if let Ok(hwnd) = hwnd {
            if !hwnd.is_invalid() {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
                tracing::info!("Win32 强制显示窗口成功 (tray)");
            } else {
                tracing::warn!("Win32 FindWindowW 返回无效句柄 (tray)");
            }
        } else {
            tracing::warn!("Win32 FindWindowW 未找到 Clipjar 窗口 (tray)");
        }
    }
}
