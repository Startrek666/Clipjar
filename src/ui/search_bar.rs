use eframe::egui;
use crate::i18n::Translations;
use super::theme::Theme;

/// 渲染搜索栏，返回搜索词是否有变化
/// request_focus 为 true 时（如按下 Ctrl+F）自动把键盘焦点移到输入框
pub fn render_search_bar(
    ui: &mut egui::Ui,
    search_query: &mut String,
    theme: &Theme,
    lang: &Translations,
    request_focus: bool,
) -> bool {
    let mut changed = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;

        // 搜索图标（放大镜，由 egui 内置 NotoEmoji 字体回退渲染）
        ui.label(
            egui::RichText::new("\u{1F50D}")
                .color(theme.text3())
                .size(13.0),
        );

        // 搜索输入框
        let edit = egui::TextEdit::singleline(search_query)
            .hint_text(
                egui::RichText::new(lang.search_hint)
                    .color(theme.text3())
            )
            .frame(false)
            .text_color(theme.text())
            .font(egui::TextStyle::Body);

        let response = ui.add_sized(
            [ui.available_width() - 4.0, 28.0],
            edit,
        );

        if request_focus {
            response.request_focus();
        }

        if response.changed() {
            changed = true;
        }
    });

    changed
}
