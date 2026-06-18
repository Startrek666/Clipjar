use eframe::egui;
use crate::storage::models::FilterCategory;
use crate::i18n::Translations;
use super::theme::Theme;

/// 渲染分类标签页，返回是否切换了分类
pub fn render_category_tabs(
    ui: &mut egui::Ui,
    current: &mut FilterCategory,
    theme: &Theme,
    lang: &Translations,
) -> bool {
    let mut changed = false;
    let categories = [
        (FilterCategory::All,      lang.tab_all),
        (FilterCategory::Text,     lang.tab_text),
        (FilterCategory::Image,    lang.tab_image),
        (FilterCategory::Favorite, lang.tab_favorite),
    ];

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;

        for (cat, label) in &categories {
            let is_active = current == cat;

            // 激活: 琥珀强调色；非激活: 表面色+细边框
            let fill = if is_active {
                theme.accent()
            } else {
                theme.surface2()
            };
            let text_color = if is_active {
                egui::Color32::WHITE
            } else {
                theme.text2()
            };

            let btn = egui::Button::new(
                egui::RichText::new(*label).size(12.5).color(text_color)
            )
            .fill(fill)
            .stroke(egui::Stroke::new(
                1.0,
                if is_active { theme.accent() } else { theme.border() }
            ))
            .rounding(egui::Rounding::same(6.0))
            .min_size(egui::vec2(52.0, 26.0));

            if ui.add(btn).clicked() && !is_active {
                *current = cat.clone();
                changed = true;
            }
        }
    });

    changed
}