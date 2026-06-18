use std::collections::{HashSet, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crossbeam_channel::Receiver;
use eframe::egui;
use tracing::{info, warn};

use crate::config::settings::{AppSettings, ThemeMode};
use crate::i18n;
use crate::storage::database::Database;
use crate::storage::models::*;
use crate::ui::{
    category_tabs, item_card, search_bar, settings_panel::SettingsPanel, theme,
};
use crate::utils::text_utils;

/// 复制成功提示
struct CopyToast {
    message: String,
    expire_at: Instant,
}

/// 应用主状态
pub struct ClipjarApp {
    // 数据
    db: Arc<Database>,
    settings: AppSettings,
    items: Vec<ClipboardItem>,
    total_count: u64,

    // UI 状态
    filter: FilterCategory,
    search_query: String,
    expanded_items: HashSet<String>,
    current_page: u32,
    page_size: u32,
    has_more: bool,
    settings_panel: SettingsPanel,

    // 通信
    /// 后台处理线程有新条目写入 DB 时发送 () 通知
    new_item_rx: Receiver<()>,
    system_rx: Receiver<SystemEvent>,

    // 标记
    /// 自身复制标记，与后台线程共享（设为 true 跳过下一个剪切板事件）
    self_copy_flag: Arc<AtomicBool>,
    copy_toast: Option<CopyToast>,

    // 清理定时器
    last_cleanup: Instant,

    // 窗口可见性
    window_visible: bool,

    // 数据库大小
    db_size: u64,
    last_size_check: Instant,

    // 图片缩略图纹理缓存（直接上传 GPU，绕过 egui_extras DefaultImageLoader）
    image_texture_cache: HashMap<String, egui::TextureHandle>,

    // 编辑状态
    editing_id: Option<String>,
    edit_buffer: String,

    // 自动粘贴：记录唤出窗口前的前台窗口句柄
    prev_foreground_hwnd: isize,

    // 图片预览
    preview_image_id: Option<String>,
    // 预览图片的原始字节（从磁盘读取后缓存，避免每帧重读）
    preview_image_bytes: Option<(String, Vec<u8>)>, // (id, png/jpeg bytes)

    // 关闭确认弹窗
    show_close_dialog: bool,

    // 首次启动语言选择弹窗
    show_lang_dialog: bool,
    /// 语言弹窗中当前选中的语言代码
    lang_dialog_selection: String,

    // 托盘图标（必须持有，不然图标会在 setup 闭包结束后被 drop）
    _tray: Option<tray_icon::TrayIcon>,

    // 全局快捷键更新器（发送新快捷键并唤醒 hotkey 线程）
    hotkey_updater: Option<crate::system::hotkey::HotkeyUpdater>,
}

impl ClipjarApp {
    pub fn new(
        db: Arc<Database>,
        settings: AppSettings,
        new_item_rx: Receiver<()>,
        system_rx: Receiver<SystemEvent>,
        tray: Option<tray_icon::TrayIcon>,
        hotkey_updater: Option<crate::system::hotkey::HotkeyUpdater>,
        self_copy_flag: Arc<AtomicBool>,
    ) -> Self {
        // 加载初始数据
        let page_size = 50u32;
        let items = db
            .get_items(&FilterCategory::All, "", 0, page_size)
            .unwrap_or_default();
        let total_count = db.get_item_count(&FilterCategory::All, "");
        let has_more = items.len() as u32 >= page_size;
        let db_size = db.get_db_size();

        let show_lang_dialog = settings.first_launch;
        let lang_dialog_selection = settings.language.clone();
        Self {
            db,
            settings,
            items,
            total_count,
            filter: FilterCategory::All,
            search_query: String::new(),
            expanded_items: HashSet::new(),
            current_page: 0,
            page_size,
            has_more,
            settings_panel: SettingsPanel::new(),
            new_item_rx,
            system_rx,
            self_copy_flag,
            copy_toast: None,
            last_cleanup: Instant::now(),
            window_visible: true,
            db_size,
            last_size_check: Instant::now(),
            image_texture_cache: HashMap::new(),
            editing_id: None,
            edit_buffer: String::new(),
            prev_foreground_hwnd: 0,
            preview_image_id: None,
            preview_image_bytes: None,
            show_close_dialog: false,
            show_lang_dialog,
            lang_dialog_selection,
            _tray: tray,
            hotkey_updater,
        }
    }

    /// 检查后台线程是否有新条目写入 DB，有则一次性刷新列表
    fn poll_new_items(&mut self) {
        let mut has_new = false;
        // 消耗所有待处理的通知
        while self.new_item_rx.try_recv().is_ok() {
            has_new = true;
        }
        if has_new {
            self.refresh_data();
        }
    }

    /// 处理系统事件 (托盘菜单)
    fn poll_system_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.system_rx.try_recv() {
            match event {
                SystemEvent::ShowWindow { prev_hwnd } => {
                    info!("收到 ShowWindow 事件, prev_hwnd={}", prev_hwnd);
                    self.prev_foreground_hwnd = prev_hwnd;
                    self.window_visible = true;
                    self.show_close_dialog = false;
                    // 刷新数据，展示窗口隐藏期间后台写入的条目
                    self.refresh_data();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    force_show_window();
                }
            }
        }
    }

    /// 刷新数据
    fn refresh_data(&mut self) {
        self.current_page = 0;
        self.items = self
            .db
            .get_items(&self.filter, &self.search_query, 0, self.page_size)
            .unwrap_or_default();
        self.total_count = self.db.get_item_count(&self.filter, &self.search_query);
        self.has_more = self.items.len() as u32 >= self.page_size;
    }

    /// 加载更多
    fn load_more(&mut self) {
        self.current_page += 1;
        let more = self
            .db
            .get_items(
                &self.filter,
                &self.search_query,
                self.current_page,
                self.page_size,
            )
            .unwrap_or_default();
        self.has_more = more.len() as u32 >= self.page_size;
        self.items.extend(more);
    }

    /// 复制文本到剪切板
    fn copy_text_by_id(&mut self, id: &str) {
        if let Some(item) = self.items.iter().find(|i| i.id == id) {
            if let Some(ref text) = item.text_content {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    self.self_copy_flag.store(true, Ordering::Relaxed);
                    let _ = cb.set_text(text.clone());
                    let msg_copied = i18n::get(&self.settings.language).toast_copied.to_string();
                    self.copy_toast = Some(CopyToast {
                        message: msg_copied,
                        expire_at: Instant::now() + Duration::from_secs(2),
                    });
                    // 将该条目置顶（更新时间戳）
                    let _ = self.db.touch_item(id);
                    self.refresh_data();
                }
            }
        }
    }

    /// 复制选中的部分文本到剪贴板（同时将来源条目置顶，与整条复制行为一致）
    fn copy_selected_text(&mut self, id: &str, text: &str) {
        if text.is_empty() {
            return;
        }

        if let Ok(mut cb) = arboard::Clipboard::new() {
            self.self_copy_flag.store(true, Ordering::Relaxed);
            let _ = cb.set_text(text.to_owned());
            let msg_sel = i18n::get(&self.settings.language).toast_copied_selection.to_string();
            self.copy_toast = Some(CopyToast {
                message: msg_sel,
                expire_at: Instant::now() + Duration::from_secs(2),
            });
            // 将该条目置顶（更新时间戳）
            let _ = self.db.touch_item(id);
            self.refresh_data();
        }
    }

    /// 复制图片到剪切板
    fn copy_image_by_id(&mut self, id: &str) {
        if let Some(item) = self.items.iter().find(|i| i.id == id) {
            if let Some(ref path) = item.image_path {
                if let Ok(img) = image::open(path) {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        self.self_copy_flag.store(true, Ordering::Relaxed);
                        let img_data = arboard::ImageData {
                            width: w as usize,
                            height: h as usize,
                            bytes: rgba.into_raw().into(),
                        };
                        let _ = cb.set_image(img_data);
                        let msg_img = i18n::get(&self.settings.language).toast_image_copied.to_string();
                        self.copy_toast = Some(CopyToast {
                            message: msg_img,
                            expire_at: Instant::now() + Duration::from_secs(2),
                        });
                        // 将该条目置顶（更新时间戳）
                        let _ = self.db.touch_item(id);
                        self.refresh_data();
                    }
                }
            }
        }
    }

    /// 自动粘贴：隐藏窗口，恢复焦点到之前的窗口并发送 Ctrl+V
    fn trigger_auto_paste(&mut self, ctx: &egui::Context) {
        if !self.settings.auto_paste || self.prev_foreground_hwnd == 0 {
            return;
        }
        // 隐藏当前窗口
        self.window_visible = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        // 在后台线程恢复焦点并发送按键
        crate::system::autopaste::restore_and_paste(self.prev_foreground_hwnd);
        self.prev_foreground_hwnd = 0;
    }

    /// 定期清理
    fn maybe_cleanup(&mut self) {
        if self.last_cleanup.elapsed() > Duration::from_secs(3600) {
            self.last_cleanup = Instant::now();
            let max_days = self.settings.max_retention_days;
            let max_items = self.settings.max_items;
            let max_images = self.settings.max_images;

            let db = self.db.clone();
            std::thread::spawn(move || {
                match db.cleanup_expired(max_days, max_items, max_images) {
                    Ok(paths) => {
                        for path in paths {
                            let _ = std::fs::remove_file(&path);
                        }
                        info!("清理完成");
                    }
                    Err(e) => warn!("清理失败: {e}"),
                }
            });
        }

        // 定期刷新数据库大小
        if self.last_size_check.elapsed() > Duration::from_secs(60) {
            self.last_size_check = Instant::now();
            self.db_size = self.db.get_db_size();
        }
    }
}

impl eframe::App for ClipjarApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let is_dark = self.settings.theme == ThemeMode::Dark;
        theme::apply_theme(ctx, is_dark);
        let t = theme::Theme::new(is_dark);
        let lang = i18n::get(&self.settings.language);

        // ── 首次启动语言选择弹窗 ────────────────────────────
        if self.show_lang_dialog {
            // 文案跟随下拉框中当前选中的语言实时切换（新增语言自动适配）
            let dlg = i18n::get(&self.lang_dialog_selection);
            egui::Window::new(dlg.welcome_title)
                .id(egui::Id::new("first_launch_lang_window"))
                .resizable(false)
                .collapsible(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .fixed_size([320.0, 0.0])
                .frame(egui::Frame::window(&ctx.style())
                    .fill(t.bg())
                    .stroke(egui::Stroke::new(1.0, t.border()))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(20.0)))
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(dlg.welcome_msg)
                            .size(13.0)
                            .color(t.text2()),
                    );
                    ui.add_space(16.0);

                    // 下拉菜单居中显示
                    ui.vertical_centered(|ui| {
                        let current_native = crate::i18n::AVAILABLE_LANGUAGES
                            .iter()
                            .find(|(code, _, _)| code == &self.lang_dialog_selection.as_str())
                            .map(|(_, native, _)| *native)
                            .unwrap_or("English");
                        egui::ComboBox::from_id_salt("first_launch_lang")
                            .selected_text(
                                egui::RichText::new(current_native).size(13.5).color(t.text())
                            )
                            .width(260.0)
                            .show_ui(ui, |ui| {
                                for (code, native, english) in crate::i18n::AVAILABLE_LANGUAGES {
                                    let label = if code == &"en" {
                                        native.to_string()
                                    } else {
                                        format!("{native} ({english})")
                                    };
                                    ui.selectable_value(
                                        &mut self.lang_dialog_selection,
                                        code.to_string(),
                                        egui::RichText::new(label).size(13.5),
                                    );
                                }
                            });
                    });

                    ui.add_space(16.0);
                    ui.vertical_centered(|ui| {
                        let confirm_btn = egui::Button::new(
                            egui::RichText::new(dlg.confirm)
                                .size(13.5)
                                .color(egui::Color32::WHITE)
                                .strong()
                        )
                        .fill(t.accent())
                        .rounding(egui::Rounding::same(7.0))
                        .min_size(egui::vec2(260.0, 36.0));
                        if ui.add(confirm_btn).clicked() {
                            self.settings.language = self.lang_dialog_selection.clone();
                            self.settings.first_launch = false;
                            let _ = self.settings.save();
                            self.show_lang_dialog = false;
                        }
                    });
                });
        }

        // 处理后台事件
        self.poll_new_items();
        self.poll_system_events(ctx);
        self.maybe_cleanup();

        // ── 关闭请求：直接最小化到托盘 ─────────────────────
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.window_visible = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        // ── Ctrl+F：自动聚焦搜索框 ─────────────────────────
        // consume_key 会同时消费该按键，避免 "f" 被输入到任何控件
        let focus_search = ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::F))
            && !self.settings_panel.visible
            && self.preview_image_id.is_none()
            && !self.show_lang_dialog;

        // ── 主面板 ────────────────────────────────────────────
        egui::CentralPanel::default()
            .frame(egui::Frame::none()
                .fill(t.bg())
                .inner_margin(egui::Margin::same(14.0)))
            .show(ctx, |ui| {
                ui.set_width(ui.available_width());

                // ── 标题栏 ────────────────────────────────────
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Clipjar")
                            .size(17.0)
                            .color(t.text())
                            .strong(),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // 设置按钮 (齿轮)
                        let gear_color = if self.settings_panel.visible {
                            t.accent()
                        } else {
                            t.text3()
                        };
                        let settings_btn = ui.add(
                            egui::Button::new(
                                egui::RichText::new("\u{2699}").size(17.0).color(gear_color)
                            )
                            .frame(false),
                        );
                        if settings_btn.clicked() {
                            self.settings_panel.visible = !self.settings_panel.visible;
                            if self.settings_panel.visible {
                                self.settings_panel.load_from(&self.settings);
                            }
                        }
                    });
                });

                ui.add_space(10.0);

                // ── 搜索框 ────────────────────────────────────
                let search_frame = egui::Frame::none()
                    .fill(t.surface2())
                    .rounding(egui::Rounding::same(8.0))
                    .stroke(egui::Stroke::new(1.0, t.border()))
                    .inner_margin(egui::Margin { left: 10.0, right: 10.0, top: 5.0, bottom: 5.0 });

                let search_changed = search_frame.show(ui, |ui| {
                    search_bar::render_search_bar(ui, &mut self.search_query, &t, lang, focus_search)
                }).inner;

                if search_changed {
                    self.refresh_data();
                }

                ui.add_space(8.0);

                // ── 分类标签 ──────────────────────────────────
                if category_tabs::render_category_tabs(ui, &mut self.filter, &t, lang) {
                    self.refresh_data();
                }

                ui.add_space(8.0);

                // ── 记录列表 ──────────────────────────────────
                let list_height = ui.available_height() - 28.0;
                let scroll_area = egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .max_height(list_height)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded);

                scroll_area.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if self.items.is_empty() {
                        ui.add_space(60.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                egui::RichText::new(lang.no_records)
                                    .size(13.0)
                                    .color(t.text3()),
                            );
                        });
                    } else {
                        let mut actions = Vec::new();
                        let preview_len = self.settings.text_preview_length;

                        let modal_open = self.settings_panel.visible
                            || self.preview_image_id.is_some()
                            || self.show_lang_dialog;

                        for item in &self.items {
                            let action = item_card::render_item_card(
                                ui, item, &mut self.expanded_items, preview_len, &t,
                                &mut self.image_texture_cache,
                                self.editing_id.as_deref(),
                                &mut self.edit_buffer,
                                lang,
                                modal_open,
                            );
                            match action {
                                item_card::ItemAction::None => {}
                                a => actions.push(a),
                            }
                            ui.add_space(5.0);
                        }

                        // 加载更多
                        if self.has_more {
                            ui.add_space(6.0);
                            ui.vertical_centered(|ui| {
                                if ui.add(
                                    egui::Button::new(
                                        egui::RichText::new(lang.load_more)
                                            .color(t.accent())
                                            .size(12.5),
                                    )
                                    .frame(false),
                                ).clicked() {
                                    self.load_more();
                                }
                            });
                        }

                        // 处理交互
                        for action in actions {
                            match action {
                                item_card::ItemAction::Copy(id) => {
                                    self.copy_text_by_id(&id);
                                    self.trigger_auto_paste(ctx);
                                }
                                item_card::ItemAction::CopySelectedText(id, text) => {
                                    self.copy_selected_text(&id, &text);
                                    self.trigger_auto_paste(ctx);
                                }
                                item_card::ItemAction::CopyImage(id) => {
                                    self.copy_image_by_id(&id);
                                    self.trigger_auto_paste(ctx);
                                }
                                item_card::ItemAction::PreviewImage(id) => {
                                    self.preview_image_id = Some(id);
                                }
                                item_card::ItemAction::ToggleFavorite(id) => {
                                    if let Ok(new_state) = self.db.toggle_favorite(&id) {
                                        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                                            item.is_favorite = new_state;
                                        }
                                    }
                                }
                                item_card::ItemAction::Delete(id) => {
                                    if let Ok(image_path) = self.db.delete_item(&id) {
                                        if let Some(p) = image_path { let _ = std::fs::remove_file(&p); }
                                        self.items.retain(|i| i.id != id);
                                        self.total_count = self.total_count.saturating_sub(1);
                                        // 如果正在编辑这条，取消编辑
                                        if self.editing_id.as_deref() == Some(&id) {
                                            self.editing_id = None;
                                        }
                                    }
                                }
                                item_card::ItemAction::StartEdit(id, init_text) => {
                                    self.editing_id = Some(id);
                                    self.edit_buffer = init_text;
                                }
                                item_card::ItemAction::SaveEdit(id, new_text) => {
                                    let preview = text_utils::make_preview(&new_text, self.settings.text_preview_length);
                                    if let Err(e) = self.db.update_item_text(&id, &new_text, &preview) {
                                        warn!("保存编辑失败: {e}");
                                    } else {
                                        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
                                            item.text_content = Some(new_text.clone());
                                            item.text_preview = Some(preview);
                                            item.content_size = new_text.len() as u64;
                                        }
                                    }
                                    self.editing_id = None;
                                    self.edit_buffer = String::new();
                                }
                                item_card::ItemAction::CancelEdit => {
                                    self.editing_id = None;
                                    self.edit_buffer = String::new();
                                }
                                item_card::ItemAction::None => {}
                            }
                        }
                    }
                });

                // ── 底栏 ──────────────────────────────────────
                ui.add(egui::Separator::default().shrink(0.0).spacing(8.0));
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(
                            lang.format_item_count(
                                self.total_count,
                                &text_utils::format_size(self.db_size),
                            )
                        )
                        .size(11.0)
                        .color(t.text3()),
                    );
                });
            });

        // ── 设置面板 ──────────────────────────────────────────
        if self.settings_panel.visible {
            if self.settings_panel.render(ctx, &mut self.settings, lang) {
                // 如果设置保存成功，通知 hotkey 线程更新快捷键
                if let Some(updater) = &self.hotkey_updater {
                    updater.update(self.settings.shortcut.clone());
                }
                self.refresh_data();
            }
        }


        // ── 图片预览弹窗 ──────────────────────────────────────
        if let Some(ref preview_id) = self.preview_image_id.clone() {
            // 如果缓存的不是当前 id，从磁盘重新加载
            let need_load = self.preview_image_bytes
                .as_ref()
                .map(|(id, _)| id != preview_id)
                .unwrap_or(true);

            if need_load {
                // 先尝试原始图片文件
                let path_opt = self.items.iter()
                    .find(|i| &i.id == preview_id)
                    .and_then(|i| i.image_path.clone());

                if let Some(ref path) = path_opt {
                    match std::fs::read(path) {
                        Ok(bytes) => {
                            self.preview_image_bytes = Some((preview_id.clone(), bytes));
                        }
                        Err(_) => {
                            // 原始文件读取失败，回退到缩略图
                            let thumb = self.items.iter()
                                .find(|i| &i.id == preview_id)
                                .and_then(|i| i.image_thumb.clone());
                            self.preview_image_bytes = thumb.map(|b| (preview_id.clone(), b));
                        }
                    }
                } else {
                    // 无原始路径，用缩略图
                    let thumb = self.items.iter()
                        .find(|i| &i.id == preview_id)
                        .and_then(|i| i.image_thumb.clone());
                    self.preview_image_bytes = thumb.map(|b| (preview_id.clone(), b));
                }
            }

            let mut open = true;

            egui::Window::new(lang.image_preview_title)
                .open(&mut open)
                .resizable(true)
                .collapsible(false)
                .min_size([240.0, 200.0])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .frame(egui::Frame::window(&ctx.style())
                    .fill(t.bg())
                    .stroke(egui::Stroke::new(1.0, t.border()))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(12.0)))
                .show(ctx, |ui| {
                    if let Some((ref cached_id, ref bytes)) = self.preview_image_bytes.clone() {
                        if cached_id == preview_id {
                            // bytes:// URI + 唯一键保证缓存命中
                            let uri = format!("bytes://img_preview_{}", preview_id);
                            let max_w = ctx.screen_rect().width() * 0.75;
                            let max_h = ctx.screen_rect().height() * 0.70;
                            ui.add(
                                egui::Image::from_bytes(uri, bytes.clone())
                                    .max_size(egui::vec2(max_w, max_h))
                                    .rounding(egui::Rounding::same(4.0)),
                            );
                        }
                    } else {
                        ui.label(egui::RichText::new(lang.image_unavailable).color(t.text3()));
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(
                            egui::Button::new(
                                egui::RichText::new(lang.copy_image).size(13.0).color(egui::Color32::WHITE)
                            )
                            .fill(t.accent())
                            .rounding(egui::Rounding::same(6.0))
                            .min_size(egui::vec2(90.0, 30.0))
                        ).clicked() {
                            self.copy_image_by_id(preview_id);
                        }
                    });
                });

            if !open {
                self.preview_image_id = None;
                self.preview_image_bytes = None;
            }
        }

        // ── 复制成功提示 ──────────────────────────────────────
        if let Some(ref toast) = self.copy_toast {
            if Instant::now() < toast.expire_at {
                egui::Area::new(egui::Id::new("copy_toast"))
                    .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -36.0])
                    .show(ctx, |ui| {
                        egui::Frame::none()
                            .fill(t.success())
                            .rounding(egui::Rounding::same(8.0))
                            .inner_margin(egui::Margin::symmetric(16.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(&toast.message)
                                        .color(egui::Color32::WHITE)
                                        .size(12.5),
                                );
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(100));
            } else {
                self.copy_toast = None;
            }
        }

        // 刷新频率
        if !self.window_visible {
            ctx.request_repaint_after(Duration::from_secs(2));
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
    }
}

/// Win32 原生方式强制显示和前置窗口
/// eframe Visible(true) 在窗口隐藏后可能不生效，此函数作为后备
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
                info!("Win32 强制显示窗口成功");
            } else {
                warn!("Win32 FindWindowW 返回无效句柄");
            }
        } else {
            warn!("Win32 FindWindowW 未找到 Clipjar 窗口");
        }
    }
}
