use eframe::egui;

use crate::config::settings::{AppSettings, ThemeMode};
use crate::i18n::{self, Translations};
use crate::system::autostart;
use super::theme::Theme;

/// 设置面板状态
pub struct SettingsPanel {
    pub visible: bool,
    pub temp_max_days: String,
    pub temp_max_items: String,
    pub temp_max_images: String,
    pub temp_storage_path: String,
    pub temp_auto_start: bool,
    pub temp_theme: ThemeMode,
    pub temp_max_image_kb: String,
    pub temp_shortcut: String,
    pub temp_auto_paste: bool,
    pub temp_language: String,
    pub status_msg: Option<(String, bool)>,
}

impl SettingsPanel {
    pub fn new() -> Self {
        Self {
            visible: false,
            temp_max_days: String::new(),
            temp_max_items: String::new(),
            temp_max_images: String::new(),
            temp_storage_path: String::new(),
            temp_auto_start: true,
            temp_theme: ThemeMode::Dark,
            temp_max_image_kb: String::new(),
            temp_shortcut: String::new(),
            temp_auto_paste: true,
            temp_language: "en".to_string(),
            status_msg: None,
        }
    }

    pub fn load_from(&mut self, settings: &AppSettings) {
        self.temp_max_days = settings.max_retention_days.to_string();
        self.temp_max_items = settings.max_items.to_string();
        self.temp_max_images = settings.max_images.to_string();
        self.temp_storage_path = settings.storage_path.to_string_lossy().to_string();
        self.temp_auto_start = settings.auto_start;
        self.temp_theme = settings.theme.clone();
        self.temp_max_image_kb = settings.max_image_size_kb.to_string();
        self.temp_shortcut = settings.shortcut.clone();
        self.temp_auto_paste = settings.auto_paste;
        self.temp_language = settings.language.clone();
        self.status_msg = None;
    }

    /// 渲染设置面板，返回是否保存了设置
    pub fn render(&mut self, ctx: &egui::Context, settings: &mut AppSettings, lang: &Translations) -> bool {
        let mut saved = false;
        let mut open = self.visible;

        let is_dark = settings.theme == ThemeMode::Dark;
        let t = Theme::new(is_dark);

        // 文字颜色
        let label_color = t.text();
        let hint_color   = t.text3();
        let accent       = t.accent();
        let bg           = t.surface();
        let surface2     = t.surface2();
        let border       = t.border();

        egui::Window::new(lang.settings_title)
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([400.0, 0.0])
            .frame(egui::Frame::window(&ctx.style())
                .fill(bg)
                .stroke(egui::Stroke::new(1.0, border))
                .rounding(egui::Rounding::same(10.0))
                .inner_margin(egui::Margin::same(20.0)))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 14.0;
                ui.set_width(360.0);

                // ── 存储路径 ──────────────────────────────────
                self.render_section_label(ui, lang.section_storage, label_color);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;

                    let path_edit = egui::TextEdit::singleline(&mut self.temp_storage_path)
                        .text_color(label_color)
                        .frame(true)
                        .min_size(egui::vec2(280.0, 30.0))
                        .clip_text(true);

                    let path_frame = egui::Frame::none()
                        .fill(surface2)
                        .rounding(egui::Rounding::same(6.0))
                        .stroke(egui::Stroke::new(1.0, border))
                        .inner_margin(egui::Margin { left: 10.0, right: 10.0, top: 5.0, bottom: 5.0 });

                    path_frame.show(ui, |ui| {
                        ui.add_sized([268.0, 22.0], path_edit);
                    });

                    // 浏览按钮
                    let browse_btn = egui::Button::new(
                        egui::RichText::new(lang.browse).size(13.0).color(label_color)
                    )
                    .fill(surface2)
                    .stroke(egui::Stroke::new(1.0, border))
                    .rounding(egui::Rounding::same(6.0))
                    .min_size(egui::vec2(56.0, 32.0));

                    if ui.add(browse_btn).clicked() {
                        if let Some(path) = pick_folder_dialog(&self.temp_storage_path, lang.folder_dialog_title) {
                            self.temp_storage_path = path;
                        }
                    }
                });

                ui.add_space(2.0);

                // ── 数值设置行 ────────────────────────────────
                let mut days_clone  = self.temp_max_days.clone();
                let mut items_clone  = self.temp_max_items.clone();
                let mut images_clone = self.temp_max_images.clone();
                let mut imgkb_clone  = self.temp_max_image_kb.clone();

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_max_days).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(lang.unit_days).size(13.0).color(hint_color));
                        render_num_input(ui, &mut days_clone, 80.0, surface2, border, label_color);
                    });
                });
                self.temp_max_days = days_clone;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_max_items).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(lang.unit_items).size(13.0).color(hint_color));
                        render_num_input(ui, &mut items_clone, 80.0, surface2, border, label_color);
                    });
                });
                self.temp_max_items = items_clone;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_max_images).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(lang.unit_images).size(13.0).color(hint_color));
                        render_num_input(ui, &mut images_clone, 80.0, surface2, border, label_color);
                    });
                });
                self.temp_max_images = images_clone;

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_image_size).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(lang.unit_kb).size(13.0).color(hint_color));
                        render_num_input(ui, &mut imgkb_clone, 80.0, surface2, border, label_color);
                    });
                });
                self.temp_max_image_kb = imgkb_clone;

                ui.add(egui::Separator::default().spacing(4.0));

                // ── 开关项 ───────────────────────────────────
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_autostart).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        render_toggle(ui, &mut self.temp_auto_start, accent, surface2, border,
                            lang.toggle_on, lang.toggle_off);
                    });
                });

                // 自动粘贴
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_auto_paste).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        render_toggle(ui, &mut self.temp_auto_paste, accent, surface2, border,
                            lang.toggle_on, lang.toggle_off);
                    });
                });

                // 全局快捷键
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_shortcut).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.temp_shortcut)
                                .desired_width(100.0)
                                .text_color(label_color)
                                .frame(true)
                                .margin(egui::Margin::symmetric(6.0, 6.0))
                        );
                    });
                });

                // ── 主题选择 ──────────────────────────────────
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_theme).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        let light_active = self.temp_theme == ThemeMode::Light;
                        let light_btn = egui::Button::new(
                            egui::RichText::new(lang.theme_light).size(12.5)
                                .color(if light_active { egui::Color32::WHITE } else { label_color })
                        )
                        .fill(if light_active { accent } else { surface2 })
                        .stroke(egui::Stroke::new(1.0, if light_active { accent } else { border }))
                        .rounding(egui::Rounding::same(5.0))
                        .min_size(egui::vec2(56.0, 26.0));
                        if ui.add(light_btn).clicked() {
                            self.temp_theme = ThemeMode::Light;
                        }

                        let dark_active = self.temp_theme == ThemeMode::Dark;
                        let dark_btn = egui::Button::new(
                            egui::RichText::new(lang.theme_dark).size(12.5)
                                .color(if dark_active { egui::Color32::WHITE } else { label_color })
                        )
                        .fill(if dark_active { accent } else { surface2 })
                        .stroke(egui::Stroke::new(1.0, if dark_active { accent } else { border }))
                        .rounding(egui::Rounding::same(5.0))
                        .min_size(egui::vec2(56.0, 26.0));
                        if ui.add(dark_btn).clicked() {
                            self.temp_theme = ThemeMode::Dark;
                        }
                    });
                });

                // ── 语言选择 ──────────────────────────────────
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    ui.label(egui::RichText::new(lang.label_language).size(13.0).color(label_color));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let current_native = crate::i18n::AVAILABLE_LANGUAGES
                            .iter()
                            .find(|(code, _, _)| code == &self.temp_language.as_str())
                            .map(|(_, native, _)| *native)
                            .unwrap_or(&self.temp_language);
                        egui::ComboBox::from_id_salt("lang_select")
                            .selected_text(egui::RichText::new(current_native).size(12.5).color(label_color))
                            .width(120.0)
                            .show_ui(ui, |ui| {
                                for (code, native, english) in crate::i18n::AVAILABLE_LANGUAGES {
                                    let label = if code == &"en" {
                                        native.to_string()
                                    } else {
                                        format!("{native} ({english})")
                                    };
                                    ui.selectable_value(
                                        &mut self.temp_language,
                                        code.to_string(),
                                        egui::RichText::new(label).size(12.5),
                                    );
                                }
                            });
                    });
                });

                ui.add(egui::Separator::default().spacing(4.0));

                // ── 状态消息 ──────────────────────────────────
                if let Some((msg, success)) = &self.status_msg {
                    let msg_color = if *success { t.success() } else { t.danger() };
                    ui.label(egui::RichText::new(msg).color(msg_color).size(12.5));
                }

                // ── 按钮行 ────────────────────────────────────
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;

                    // 保存
                    let save_btn = egui::Button::new(
                        egui::RichText::new(lang.save_settings).size(13.5).color(egui::Color32::WHITE).strong()
                    )
                    .fill(accent)
                    .rounding(egui::Rounding::same(7.0))
                    .min_size(egui::vec2(110.0, 34.0));
                    if ui.add(save_btn).clicked() {
                        saved = self.apply_settings(settings);
                    }

                    // 重置
                    let reset_btn = egui::Button::new(
                        egui::RichText::new(lang.reset_defaults).size(13.0).color(label_color)
                    )
                    .fill(surface2)
                    .stroke(egui::Stroke::new(1.0, border))
                    .rounding(egui::Rounding::same(7.0))
                    .min_size(egui::vec2(90.0, 34.0));
                    if ui.add(reset_btn).clicked() {
                        let defaults = AppSettings::default();
                        self.load_from(&defaults);
                        self.status_msg = None;
                    }
                });
            });

        self.visible = open;
        saved
    }

    fn render_section_label(&self, ui: &mut egui::Ui, text: &str, color: egui::Color32) {
        ui.label(egui::RichText::new(text).size(13.0).color(color));
    }

    fn apply_settings(&mut self, settings: &mut AppSettings) -> bool {
        // 使用即将保存的语言来显示反馈消息
        let lang = i18n::get(&self.temp_language);
        let max_days = match self.temp_max_days.parse::<u32>() {
            Ok(v) if v > 0 => v,
            _ => { self.status_msg = Some((lang.err_days.into(), false)); return false; }
        };
        let max_items = match self.temp_max_items.parse::<usize>() {
            Ok(v) if v > 0 => v,
            _ => { self.status_msg = Some((lang.err_items.into(), false)); return false; }
        };
        let max_image_kb = match self.temp_max_image_kb.parse::<u32>() {
            Ok(v) if v > 0 => v,
            _ => { self.status_msg = Some((lang.err_image_size.into(), false)); return false; }
        };
        let max_images = match self.temp_max_images.parse::<usize>() {
            Ok(v) if v > 0 => v,
            _ => { self.status_msg = Some((lang.err_images.into(), false)); return false; }
        };

        // 存储路径是否变化：变化时仅提示重启生效，不重开数据库，保留原有数据
        let storage_changed = settings.storage_path.to_string_lossy() != self.temp_storage_path;

        settings.max_retention_days = max_days;
        settings.max_items = max_items;
        settings.max_images = max_images;
        settings.max_image_size_kb = max_image_kb;
        settings.storage_path = self.temp_storage_path.clone().into();
        settings.auto_start = self.temp_auto_start;
        settings.theme = self.temp_theme.clone();
        settings.shortcut = self.temp_shortcut.clone();
        settings.auto_paste = self.temp_auto_paste;
        settings.language = self.temp_language.clone();

        if let Err(e) = autostart::set_auto_start(settings.auto_start) {
            self.status_msg = Some((format!("{}{e}", lang.err_autostart_prefix), false));
            return false;
        }

        match settings.save() {
            Ok(_) => {
                let msg = if storage_changed { lang.settings_saved_restart } else { lang.settings_saved };
                self.status_msg = Some((msg.into(), true));
                true
            }
            Err(e) => { self.status_msg = Some((format!("{}{e}", lang.err_save_prefix), false)); false }
        }
    }
}

// ── 数字输入框组件 ─────────────────────────────────────────────
fn render_num_input(
    ui: &mut egui::Ui,
    val: &mut String,
    width: f32,
    fill: egui::Color32,
    border: egui::Color32,
    text_color: egui::Color32,
) {
    let frame = egui::Frame::none()
        .fill(fill)
        .rounding(egui::Rounding::same(6.0))
        .stroke(egui::Stroke::new(1.0, border))
        .inner_margin(egui::Margin { left: 10.0, right: 10.0, top: 4.0, bottom: 4.0 });

    frame.show(ui, |ui| {
        ui.add_sized(
            [width, 22.0],
            egui::TextEdit::singleline(val)
                .frame(false)
                .text_color(text_color)
                .horizontal_align(egui::Align::Center),
        );
    });
}

// ── 开关 Toggle ────────────────────────────────────────────────
fn render_toggle(
    ui: &mut egui::Ui,
    value: &mut bool,
    accent: egui::Color32,
    surface2: egui::Color32,
    border: egui::Color32,
    on_text: &str,
    off_text: &str,
) {
    let on_color  = accent;
    let off_fill  = surface2;
    let text = if *value { on_text } else { off_text };
    let fill = if *value { on_color } else { off_fill };
    let stroke_color = if *value { on_color } else { border };
    let text_color = if *value { egui::Color32::WHITE } else {
        egui::Color32::from_rgb(120, 115, 108)
    };

    let btn = egui::Button::new(
        egui::RichText::new(text).size(12.5).color(text_color)
    )
    .fill(fill)
    .stroke(egui::Stroke::new(1.0, stroke_color))
    .rounding(egui::Rounding::same(5.0))
    .min_size(egui::vec2(56.0, 26.0));

    if ui.add(btn).clicked() {
        *value = !*value;
    }
}

// ── Windows 文件夹选择对话框 ────────────────────────────────────
fn pick_folder_dialog(default_path: &str, title: &str) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::*;
    use windows::Win32::UI::Shell::*;
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;

    let _ = default_path; // 备用参数

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let title_nul = format!("{title}\0");
        let title: Vec<u16> = title_nul.encode_utf16().collect();
        let mut display_buf = vec![0u16; 260];

        let mut bi = BROWSEINFOW {
            hwndOwner: Default::default(),
            pidlRoot: std::ptr::null_mut(),
            pszDisplayName: windows::core::PWSTR(display_buf.as_mut_ptr()),
            lpszTitle: PCWSTR(title.as_ptr()),
            ulFlags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_NONEWFOLDERBUTTON,
            lpfn: None,
            lParam: windows::Win32::Foundation::LPARAM(0),
            iImage: 0,
        };

        let pidl = SHBrowseForFolderW(&mut bi);
        if pidl.is_null() {
            CoUninitialize();
            return None;
        }

        let mut path_buf = [0u16; 260];
        let ok = SHGetPathFromIDListW(pidl as *const ITEMIDLIST, &mut path_buf);

        // 释放 PIDL — 使用 CoTaskMemFree
        CoTaskMemFree(Some(pidl as *mut _));
        CoUninitialize();

        if ok.as_bool() {
            let len = path_buf.iter().position(|&c| c == 0).unwrap_or(0);
            Some(String::from_utf16_lossy(&path_buf[..len]))
        } else {
            None
        }
    }
}

