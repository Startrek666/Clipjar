use eframe::egui;
use eframe::egui::text_edit::TextEditState;
use std::collections::{HashSet, HashMap};
use std::io::Cursor;

use crate::storage::models::{ClipboardItem, ContentType};
use crate::utils::text_utils;
use super::theme::Theme;
use crate::i18n::Translations;

pub enum ItemAction {
    None,
    Copy(String),
    /// 复制选中的部分文本 (来源条目 id, 选中文本)
    CopySelectedText(String, String),
    ToggleFavorite(String),
    Delete(String),
    CopyImage(String),
    PreviewImage(String),
    /// 开始编辑，附带当前内容作为初始值
    StartEdit(String, String),
    /// 保存编辑 (id, new_text)
    SaveEdit(String, String),
    /// 取消编辑
    CancelEdit,
}

/// 将 PNG 字节同步解码并上传 GPU 纹理，失败时返回 1x1 透明占位纹理
fn decode_png_to_texture(ctx: &egui::Context, name: &str, png_bytes: &[u8]) -> egui::TextureHandle {
    if png_bytes.is_empty() {
        return ctx.load_texture(
            name,
            egui::ColorImage::new([1, 1], egui::Color32::TRANSPARENT),
            egui::TextureOptions::LINEAR,
        );
    }
    match image::load_from_memory(png_bytes) {
        Ok(img) => {
            let img = img.into_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
        }
        Err(_) => {
            ctx.load_texture(
                name,
                egui::ColorImage::new([1, 1], egui::Color32::TRANSPARENT),
                egui::TextureOptions::LINEAR,
            )
        }
    }
}


pub fn render_item_card(
    ui: &mut egui::Ui,
    item: &ClipboardItem,
    expanded_items: &mut HashSet<String>,
    preview_len: usize,
    theme: &Theme,
    texture_cache: &mut HashMap<String, egui::TextureHandle>,
    editing_id: Option<&str>,
    edit_buffer: &mut String,
    lang: &Translations,
    modal_open: bool,
) -> ItemAction {
    let mut action = ItemAction::None;
    let is_expanded = expanded_items.contains(&item.id);
    let te_id = egui::Id::new("item_text").with(&item.id);

    // 读取当前帧的选中文本（在渲染前读取，供标题栏使用）
    // 鼠标按下时不显示按钮，避免干扰拖拽选择
    let mouse_down = ui.input(|i| i.pointer.primary_down());
    let selected_text: Option<String> = if mouse_down {
        None
    } else {
        let full_text_for_sel = item.text_content.as_deref().unwrap_or("");
        let display_for_sel = if is_expanded {
            full_text_for_sel.to_string()
        } else {
            item.text_preview.as_deref().unwrap_or(full_text_for_sel).to_string()
        };
        TextEditState::load(ui.ctx(), te_id)
            .and_then(|state| state.cursor.char_range())
            .and_then(|ccrange| {
                let start = ccrange.primary.index.min(ccrange.secondary.index);
                let end   = ccrange.primary.index.max(ccrange.secondary.index);
                if start >= end { return None; }
                let start_byte = display_for_sel.char_indices().nth(start).map(|(b, _)| b)?;
                let end_byte = if end >= display_for_sel.chars().count() {
                    display_for_sel.len()
                } else {
                    display_for_sel.char_indices().nth(end).map(|(b, _)| b)
                        .unwrap_or(display_for_sel.len())
                };
                display_for_sel.get(start_byte..end_byte)
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
            })
    };

    let card_frame = egui::Frame::none()
        .fill(theme.surface())
        .rounding(egui::Rounding::same(8.0))
        .stroke(egui::Stroke::new(1.0, theme.border()))
        .inner_margin(egui::Margin::same(12.0));

    let response = card_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());

        // ── 标题行 ──────────────────────────────────
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;

            let (tag_text, tag_color) = match item.content_type {
                ContentType::Text => ("TXT", theme.tag_txt()),
                ContentType::Image => ("IMG", theme.tag_img()),
                ContentType::RichText => ("RTF", theme.tag_txt()),
                ContentType::FileList => ("FILE", theme.tag_img()),
            };

            let tag_frame = egui::Frame::none()
                .fill(tag_color.linear_multiply(if theme.dark { 0.18 } else { 0.12 }))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(egui::Margin {
                    left: 6.0, right: 6.0, top: 2.0, bottom: 2.0,
                });

            tag_frame.show(ui, |ui| {
                ui.label(
                    egui::RichText::new(tag_text)
                        .size(9.5).color(tag_color).strong(),
                );
            });

            ui.label(
                egui::RichText::new(text_utils::format_size(item.content_size))
                    .size(11.0).color(theme.text3()),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                // 三点菜单
                ui.menu_button(
                    egui::RichText::new("...").size(13.0).color(theme.text3()),
                    |ui| {
                        if ui.button(lang.copy).clicked() {
                            action = match item.content_type {
                                ContentType::Image => ItemAction::CopyImage(item.id.clone()),
                                _ => ItemAction::Copy(item.id.clone()),
                            };
                            ui.close_menu();
                        }
                        // 编辑（仅文本类型，且不在编辑状态）
                        if !matches!(item.content_type, ContentType::Image)
                            && editing_id != Some(item.id.as_str())
                        {
                            if ui.button(lang.edit).clicked() {
                                let init = item.text_content.clone().unwrap_or_default();
                                action = ItemAction::StartEdit(item.id.clone(), init);
                                ui.close_menu();
                            }
                        }
                        if ui.button(if item.is_favorite { lang.unfavorite } else { lang.favorite }).clicked() {
                            action = ItemAction::ToggleFavorite(item.id.clone());
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(lang.delete).clicked() {
                            action = ItemAction::Delete(item.id.clone());
                            ui.close_menu();
                        }
                    },
                );

                // 收藏星
                let star_color = if item.is_favorite { theme.favorite() } else { theme.text3() };
                let star_char = if item.is_favorite { "\u{2605}" } else { "\u{2606}" };
                let star_btn = ui.add(
                    egui::Button::new(egui::RichText::new(star_char).size(14.0).color(star_color))
                        .frame(false).min_size(egui::vec2(22.0, 22.0)),
                );
                if star_btn.clicked() {
                    action = ItemAction::ToggleFavorite(item.id.clone());
                }

                // 有选中文本时：在标题栏右侧显示"复制所选"按钮（inline，绝不用 Area）
                if let Some(ref sel) = selected_text {
                    if matches!(action, ItemAction::None) {
                        let copy_sel_btn = ui.add(
                            egui::Button::new(
                                egui::RichText::new(lang.copy_selected)
                                    .size(11.0)
                                    .color(egui::Color32::WHITE)
                                    .strong(),
                            )
                            .fill(theme.accent())
                            .rounding(egui::Rounding::same(5.0))
                            .min_size(egui::vec2(58.0, 22.0)),
                        );
                        if copy_sel_btn.clicked() {
                            action = ItemAction::CopySelectedText(item.id.clone(), sel.clone());
                            // 复制后清除选区
                            if let Some(mut state) = TextEditState::load(ui.ctx(), te_id) {
                                state.cursor.set_char_range(None);
                                state.store(ui.ctx(), te_id);
                            }
                        }
                        // 占位时间戳不显示，避免挤压
                        return;
                    }
                }

                // 无选中时显示时间戳
                ui.label(
                    egui::RichText::new(lang.format_time(&item.created_at))
                        .size(11.0).color(theme.text3()),
                );
            });
        });

        ui.add_space(6.0);

        // ── 内容区域 ──────────────────────────────────
        match item.content_type {
            ContentType::Image => {
                if let Some(ref thumb_data) = item.image_thumb {
                    // 有缩略图：解码 PNG 并直接上传 GPU 纹理，绕过 DefaultImageLoader
                    let tex = texture_cache.entry(item.id.clone()).or_insert_with(|| {
                        decode_png_to_texture(ui.ctx(), &format!("thumb_{}", &item.id), thumb_data)
                    });
                    let image_resp = ui.add(
                        egui::Image::new(egui::load::SizedTexture::from_handle(tex))
                            .max_size(egui::vec2(240.0, 150.0))
                            .rounding(egui::Rounding::same(4.0))
                            .sense(egui::Sense::click()),
                    );
                    if image_resp.hovered() {
                        egui::show_tooltip_at_pointer(ui.ctx(), ui.layer_id(), egui::Id::new("img_tip").with(&item.id), |ui| {
                            ui.label(egui::RichText::new(lang.click_to_preview).size(11.0));
                        });
                    }
                    if image_resp.clicked() {
                        action = ItemAction::PreviewImage(item.id.clone());
                    }
                } else if let Some(ref img_path) = item.image_path {
                    // 无缩略图但有磁盘文件：生成缩略图后直接上传 GPU 纹理
                    let img_path_c = img_path.clone();
                    let id_c = item.id.clone();
                    let ctx = ui.ctx().clone();
                    let disk_tex = texture_cache.entry(item.id.clone()).or_insert_with(|| {
                        let png = std::fs::read(&img_path_c).ok()
                            .and_then(|fb| image::load_from_memory(&fb).ok())
                            .and_then(|img| {
                                let t = img.resize(240, 150, image::imageops::FilterType::Triangle);
                                let mut buf = Vec::new();
                                t.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png).ok()?;
                                Some(buf)
                            })
                            .unwrap_or_default();
                        decode_png_to_texture(&ctx, &format!("disk_{}", &id_c), &png)
                    });
                    // 纹理宽度 > 1 表示有效，否则为失败占位（1x1 透明）
                    if disk_tex.size()[0] > 1 {
                        let image_resp = ui.add(
                            egui::Image::new(egui::load::SizedTexture::from_handle(disk_tex))
                                .max_size(egui::vec2(240.0, 150.0))
                                .rounding(egui::Rounding::same(4.0))
                                .sense(egui::Sense::click()),
                        );
                        if image_resp.hovered() {
                            egui::show_tooltip_at_pointer(ui.ctx(), ui.layer_id(), egui::Id::new("img_tip").with(&item.id), |ui| {
                                ui.label(egui::RichText::new(lang.click_to_preview).size(11.0));
                            });
                        }
                        if image_resp.clicked() {
                            action = ItemAction::PreviewImage(item.id.clone());
                        }
                    } else {
                        ui.label(egui::RichText::new(lang.image_load_failed).size(12.0).color(theme.text3()));
                    }
                } else {
                    ui.label(egui::RichText::new(lang.image_placeholder).size(13.0).color(theme.text2()));
                }
            }
            _ => {
                let is_editing = editing_id == Some(item.id.as_str());

                if is_editing {
                    // ── 编辑模式 ──────────────────────────────
                    let edit_frame = egui::Frame::none()
                        .fill(theme.surface2())
                        .rounding(egui::Rounding::same(6.0))
                        .stroke(egui::Stroke::new(1.5, theme.accent()))
                        .inner_margin(egui::Margin::same(8.0));
                    edit_frame.show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(edit_buffer)
                                .desired_width(f32::INFINITY)
                                .desired_rows(6)
                                .frame(false)
                                .text_color(theme.text()),
                        );
                    });
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let save_btn = egui::Button::new(
                            egui::RichText::new(lang.save).size(12.0).color(egui::Color32::WHITE).strong()
                        )
                        .fill(theme.accent())
                        .rounding(egui::Rounding::same(5.0))
                        .min_size(egui::vec2(54.0, 26.0));
                        if ui.add(save_btn).clicked() {
                            action = ItemAction::SaveEdit(item.id.clone(), edit_buffer.clone());
                        }
                        let cancel_btn = egui::Button::new(
                            egui::RichText::new(lang.cancel).size(12.0).color(theme.text2())
                        )
                        .fill(theme.surface())
                        .stroke(egui::Stroke::new(1.0, theme.border()))
                        .rounding(egui::Rounding::same(5.0))
                        .min_size(egui::vec2(54.0, 26.0));
                        if ui.add(cancel_btn).clicked() {
                            action = ItemAction::CancelEdit;
                        }
                    });
                } else {
                    // ── 预览模式 ──────────────────────────────
                    let full_text = item.text_content.as_deref().unwrap_or("");
                    let display_text = if is_expanded {
                        full_text.to_string()
                    } else {
                        item.text_preview.as_deref().unwrap_or(full_text).to_string()
                    };

                    let text_output = egui::TextEdit::multiline(&mut display_text.clone())
                        .id(te_id)
                        .desired_width(f32::INFINITY)
                        .frame(false)
                        .interactive(true)
                        .cursor_at_end(false)
                        .text_color(theme.text())
                        .show(ui);

                    // 双击 → 复制全部 + 清除选区
                    if text_output.response.double_clicked() && matches!(action, ItemAction::None) {
                        action = ItemAction::Copy(item.id.clone());
                        if let Some(mut state) = TextEditState::load(ui.ctx(), te_id) {
                            state.cursor.set_char_range(None);
                            state.store(ui.ctx(), te_id);
                        }
                    }

                    // 展开/收起按钮
                    if text_utils::needs_expand(full_text, preview_len) {
                        ui.add_space(4.0);
                        let btn_text = if is_expanded { lang.collapse } else { lang.expand };
                        let btn = ui.add(
                            egui::Button::new(
                                egui::RichText::new(btn_text).size(11.0).color(theme.accent()),
                            )
                            .frame(false)
                            .min_size(egui::vec2(36.0, 20.0)),
                        );
                        if btn.clicked() {
                            if is_expanded {
                                expanded_items.remove(&item.id);
                            } else {
                                expanded_items.insert(item.id.clone());
                            }
                        }
                    }
                }
            }
        }
    });

    // 非文本区域的双击 → 复制
    // 使用 ui.input() 读取原始指针事件；当有弹窗（modal_open）时跳过，
    // 避免在设置/预览窗口上双击触发下方卡片的复制。
    let card_rect = response.response.rect;
    if !modal_open {
        let is_double_clicked = ui.input(|i| {
            i.pointer.button_double_clicked(egui::PointerButton::Primary)
                && i.pointer.interact_pos().map(|p| card_rect.contains(p)).unwrap_or(false)
        });
        if is_double_clicked && matches!(action, ItemAction::None) {
            action = match item.content_type {
                ContentType::Image => ItemAction::CopyImage(item.id.clone()),
                _ => ItemAction::Copy(item.id.clone()),
            };
        }
    }

    action
}
