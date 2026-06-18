#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod clipboard;
mod config;
mod i18n;
mod storage;
mod system;
mod ui;
mod utils;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tracing::{info, error};

fn main() {
    // 初始化日志（同时写入文件，release build 无控制台只能靠文件）
    let log_path = dirs::data_local_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("Clipjar")
        .join("clipjar.log");
    let _ = std::fs::create_dir_all(log_path.parent().unwrap());
    let filter = tracing_subscriber::EnvFilter::from_default_env()
        .add_directive("clipjar=debug".parse().unwrap());
    match std::fs::OpenOptions::new().create(true).truncate(true).write(true).open(&log_path) {
        Ok(file) => {
            tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_writer(std::sync::Mutex::new(file))
                .with_target(false)
                .with_ansi(false)
                .init();
        }
        Err(_) => {
            tracing_subscriber::fmt()
                .with_env_filter(filter)
                .with_target(false)
                .init();
        }
    }

    info!("Clipjar 启动中...");

    // 单实例检查
    let _instance_lock = match system::single_instance::SingleInstance::acquire() {
        Some(lock) => lock,
        None => {
            // 已有实例在运行
            info!("检测到已有实例运行，退出");
            return;
        }
    };

    // 加载配置
    let mut settings = config::settings::AppSettings::load();
    info!("配置已加载: {:?}", settings.storage_path);

    // 校准开机自启状态：以注册表为系统真实来源，避免设置界面与实际不一致。
    // - 配置要求开启但注册表缺失（首次启动 / 程序被移动）→ 重新写入，兑现配置并修正路径
    // - 配置关闭但注册表仍存在（外部工具开启过）→ 以注册表为准，回写配置
    {
        let actual = system::autostart::is_auto_start_enabled();
        if settings.auto_start && !actual {
            let _ = system::autostart::set_auto_start(true);
        } else if !settings.auto_start && actual {
            settings.auto_start = true;
            let _ = settings.save();
        }
    }

    // 初始化数据库
    let db = match storage::database::Database::open(&settings.storage_path) {
        Ok(db) => Arc::new(db),
        Err(e) => {
            error!("数据库初始化失败: {e}");
            return;
        }
    };
    info!("数据库已就绪");

    // 创建通信通道
    // 剪切板 channel 改为无界，防止窗口隐藏期间事件被丢弃
    let (clip_tx, clip_rx) = crossbeam_channel::unbounded::<storage::models::ClipboardEvent>();
    let (sys_tx, sys_rx) = crossbeam_channel::bounded::<storage::models::SystemEvent>(20);
    // 后台线程 → UI 线程的新条目通知（bounded(1) = 二进制标志）
    let (new_item_tx, new_item_rx) = crossbeam_channel::bounded::<()>(1);
    // 自身复制标志，UI线程与后台线程共享
    let self_copy_flag = Arc::new(AtomicBool::new(false));

    // 启动剪切板监听
    let _monitor_handle = clipboard::monitor::start_monitor(clip_tx);
    info!("剪切板监听已启动");

    // 启动后台剪切板处理线程：常驻运行，直接写 DB，不依赖 UI 调度
    {
        let db_bg = db.clone();
        let settings_bg = settings.clone();
        let self_copy_flag_bg = self_copy_flag.clone();
        let new_item_tx_bg = new_item_tx.clone();
        std::thread::Builder::new()
            .name("clipboard-processor".into())
            .spawn(move || {
                let mut last_hash = String::new();
                while let Ok(event) = clip_rx.recv() {
                    // 自身复制标志为 true 时跳过（swap 自动重置为 false）
                    if self_copy_flag_bg.swap(false, Ordering::Relaxed) {
                        continue;
                    }
                    let item = clipboard::handler::process_event(event, &settings_bg);
                    // 快速去重
                    if item.content_hash == last_hash {
                        continue;
                    }
                    // 内容已存在：刷新其时间戳使之置顶，并通知 UI 重新加载
                    if db_bg.touch_item_by_hash(&item.content_hash) {
                        last_hash = item.content_hash.clone();
                        let _ = new_item_tx_bg.try_send(());
                        continue;
                    }
                    last_hash = item.content_hash.clone();
                    if db_bg.insert_item(&item).is_ok() {
                        // 通知 UI 线程有新数据（try_send 失败无需处理，说明上一条通知还没被消耗）
                        let _ = new_item_tx_bg.try_send(());
                    }
                }
            })
            .expect("无法启动剪切板处理线程");
    }
    info!("后台剪切板处理线程已启动");
    // 托盘在 eframe setup 回调中创建（需要 egui::Context）

    // 启动 GUI
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Clipjar")
        .with_inner_size([settings.window_width, settings.window_height])
        .with_min_inner_size([360.0, 480.0])
        .with_decorations(true)
        .with_transparent(false);
    // 设置窗口/任务栏图标（罐子 logo）
    if let Some((rgba, w, h)) = utils::image_utils::app_icon_rgba(256) {
        viewport = viewport.with_icon(std::sync::Arc::new(
            eframe::egui::IconData { rgba, width: w, height: h },
        ));
    }
    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let db_clone = db.clone();
    let settings_clone = settings.clone();
    let sys_tx_hotkey = sys_tx.clone();
    let self_copy_flag_ui = self_copy_flag.clone();

    let result = eframe::run_native(
        "Clipjar",
        native_options,
        Box::new(move |cc| {
            // 加载中文字体
            setup_fonts(&cc.egui_ctx);
            // 安装图片加载器
            egui_extras::install_image_loaders(&cc.egui_ctx);

            // 创建系统托盘（在此处创建以便拿到 egui::Context）
            let tray = system::tray::create_tray(
                sys_tx,
                cc.egui_ctx.clone(),
                i18n::get(&settings_clone.language),
            );
            info!("系统托盘已创建");

            // 启动全局快捷键监听
            let hotkey_tx = system::hotkey::start_hotkey_listener(
                &settings_clone.shortcut,
                sys_tx_hotkey,
                cc.egui_ctx.clone(),
            );

            Ok(Box::new(app::ClipjarApp::new(
                db_clone,
                settings_clone,
                new_item_rx,
                sys_rx,
                tray,
                hotkey_tx,
                self_copy_flag_ui,
            )))
        }),
    );


    if let Err(e) = result {
        error!("应用运行出错: {e}");
    }

    info!("Clipjar 已退出");
}

/// 配置字体 — 加载系统中文字体
fn setup_fonts(ctx: &eframe::egui::Context) {
    let mut fonts = eframe::egui::FontDefinitions::default();

    // 尝试从 Windows 系统加载微软雅黑字体
    let font_paths = [
        "C:\\Windows\\Fonts\\msyh.ttc",
        "C:\\Windows\\Fonts\\msyhbd.ttc",
        "C:\\Windows\\Fonts\\simsun.ttc",
    ];

    let mut loaded = false;
    for path in &font_paths {
        if let Ok(font_data) = std::fs::read(path) {
            fonts.font_data.insert(
                "chinese_font".to_owned(),
                eframe::egui::FontData::from_owned(font_data),
            );

            // 将中文字体添加到所有字体族的最前面
            if let Some(family) = fonts.families.get_mut(&eframe::egui::FontFamily::Proportional) {
                family.insert(0, "chinese_font".to_owned());
            }
            if let Some(family) = fonts.families.get_mut(&eframe::egui::FontFamily::Monospace) {
                family.push("chinese_font".to_owned());
            }

            loaded = true;
            info!("已加载中文字体: {path}");
            break;
        }
    }

    if !loaded {
        tracing::warn!("未找到系统中文字体");
    }

    ctx.set_fonts(fonts);
}
