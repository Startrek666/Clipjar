use eframe::egui::Color32;

// ── 深色主题 ──────────────────────────────────────────────────
pub struct Dark;
impl Dark {
    // 背景: 暖炭黑，无蓝紫偏色
    pub const BG:       Color32 = Color32::from_rgb(18, 17, 16);   // 主背景
    pub const SURFACE:  Color32 = Color32::from_rgb(28, 27, 25);   // 卡片/面板
    pub const SURFACE2: Color32 = Color32::from_rgb(36, 34, 32);   // 悬停/输入框
    pub const BORDER:   Color32 = Color32::from_rgb(52, 50, 47);   // 边框
    pub const BORDER2:  Color32 = Color32::from_rgb(68, 65, 61);   // 强调边框

    // 文字
    pub const TEXT:     Color32 = Color32::from_rgb(235, 230, 222); // 主文字
    pub const TEXT2:    Color32 = Color32::from_rgb(160, 153, 143); // 次要文字
    pub const TEXT3:    Color32 = Color32::from_rgb(100, 95, 88);   // 弱化文字

    // 强调色: 琥珀-暖橙
    pub const ACCENT:   Color32 = Color32::from_rgb(210, 140, 60);  // 主强调

    // 功能色
    pub const FAVORITE: Color32 = Color32::from_rgb(220, 130, 50);
    pub const DANGER:   Color32 = Color32::from_rgb(200, 70, 60);
    pub const SUCCESS:  Color32 = Color32::from_rgb(80, 170, 110);

    // 标签
    pub const TAG_TXT:  Color32 = Color32::from_rgb(130, 180, 140); // 文本标签: 薄荷
    pub const TAG_IMG:  Color32 = Color32::from_rgb(180, 140, 100); // 图片标签: 暖棕
}

// ── 浅色主题 ──────────────────────────────────────────────────
pub struct Light;
impl Light {
    // 背景: 温暖纸白
    pub const BG:       Color32 = Color32::from_rgb(252, 250, 247); // 主背景
    pub const SURFACE:  Color32 = Color32::from_rgb(255, 255, 255); // 卡片
    pub const SURFACE2: Color32 = Color32::from_rgb(245, 243, 239); // 输入框/悬停
    pub const BORDER:   Color32 = Color32::from_rgb(220, 216, 208); // 边框
    pub const BORDER2:  Color32 = Color32::from_rgb(190, 185, 175); // 强调边框

    // 文字
    pub const TEXT:     Color32 = Color32::from_rgb(35, 32, 28);   // 主文字
    pub const TEXT2:    Color32 = Color32::from_rgb(110, 103, 92);  // 次要文字
    pub const TEXT3:    Color32 = Color32::from_rgb(165, 158, 145); // 弱化文字

    // 强调色: 琥珀-暖橙
    pub const ACCENT:   Color32 = Color32::from_rgb(180, 110, 30);  // 主强调

    // 功能色
    pub const FAVORITE: Color32 = Color32::from_rgb(190, 110, 20);
    pub const DANGER:   Color32 = Color32::from_rgb(180, 55, 45);
    pub const SUCCESS:  Color32 = Color32::from_rgb(55, 145, 85);

    // 标签
    pub const TAG_TXT:  Color32 = Color32::from_rgb(60, 140, 90);
    pub const TAG_IMG:  Color32 = Color32::from_rgb(150, 100, 50);
}

// ── Theme 运行时选择器 ─────────────────────────────────────────
#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
}

impl Theme {
    pub fn new(dark: bool) -> Self { Self { dark } }

    pub fn bg(&self)       -> Color32 { if self.dark { Dark::BG       } else { Light::BG       } }
    pub fn surface(&self)  -> Color32 { if self.dark { Dark::SURFACE  } else { Light::SURFACE  } }
    pub fn surface2(&self) -> Color32 { if self.dark { Dark::SURFACE2 } else { Light::SURFACE2 } }
    pub fn border(&self)   -> Color32 { if self.dark { Dark::BORDER   } else { Light::BORDER   } }
    pub fn border2(&self)  -> Color32 { if self.dark { Dark::BORDER2  } else { Light::BORDER2  } }
    pub fn text(&self)     -> Color32 { if self.dark { Dark::TEXT     } else { Light::TEXT     } }
    pub fn text2(&self)    -> Color32 { if self.dark { Dark::TEXT2    } else { Light::TEXT2    } }
    pub fn text3(&self)    -> Color32 { if self.dark { Dark::TEXT3    } else { Light::TEXT3    } }
    pub fn accent(&self)   -> Color32 { if self.dark { Dark::ACCENT   } else { Light::ACCENT   } }
    pub fn favorite(&self) -> Color32 { if self.dark { Dark::FAVORITE } else { Light::FAVORITE } }
    pub fn danger(&self)   -> Color32 { if self.dark { Dark::DANGER   } else { Light::DANGER   } }
    pub fn success(&self)  -> Color32 { if self.dark { Dark::SUCCESS  } else { Light::SUCCESS  } }
    pub fn tag_txt(&self)  -> Color32 { if self.dark { Dark::TAG_TXT  } else { Light::TAG_TXT  } }
    pub fn tag_img(&self)  -> Color32 { if self.dark { Dark::TAG_IMG  } else { Light::TAG_IMG  } }
}

// ── 全局 egui 样式应用 ─────────────────────────────────────────
pub fn apply_theme(ctx: &eframe::egui::Context, dark: bool) {
    let t = Theme::new(dark);
    let mut style = (*ctx.style()).clone();

    let mut visuals = if dark {
        eframe::egui::Visuals::dark()
    } else {
        eframe::egui::Visuals::light()
    };

    // 背景
    visuals.window_fill          = t.bg();
    visuals.panel_fill           = t.bg();
    visuals.extreme_bg_color     = t.surface2();
    visuals.faint_bg_color       = t.surface();
    visuals.window_stroke        = eframe::egui::Stroke::new(1.0, t.border());

    // 控件默认态
    visuals.widgets.noninteractive.bg_fill       = t.surface();
    visuals.widgets.noninteractive.weak_bg_fill  = t.surface();
    visuals.widgets.noninteractive.bg_stroke     = eframe::egui::Stroke::new(1.0, t.border());
    visuals.widgets.noninteractive.fg_stroke     = eframe::egui::Stroke::new(1.0, t.text());
    visuals.widgets.noninteractive.rounding      = eframe::egui::Rounding::same(6.0);

    // 控件非活跃态
    visuals.widgets.inactive.bg_fill             = t.surface();
    visuals.widgets.inactive.weak_bg_fill        = t.surface();
    visuals.widgets.inactive.bg_stroke           = eframe::egui::Stroke::new(1.0, t.border());
    visuals.widgets.inactive.fg_stroke           = eframe::egui::Stroke::new(1.0, t.text2());
    visuals.widgets.inactive.rounding            = eframe::egui::Rounding::same(6.0);

    // 控件悬停态
    visuals.widgets.hovered.bg_fill              = t.surface2();
    visuals.widgets.hovered.weak_bg_fill         = t.surface2();
    visuals.widgets.hovered.bg_stroke            = eframe::egui::Stroke::new(1.0, t.border2());
    visuals.widgets.hovered.fg_stroke            = eframe::egui::Stroke::new(1.0, t.text());
    visuals.widgets.hovered.rounding             = eframe::egui::Rounding::same(6.0);

    // 控件激活态
    visuals.widgets.active.bg_fill               = t.surface2();
    visuals.widgets.active.weak_bg_fill          = t.surface2();
    visuals.widgets.active.bg_stroke             = eframe::egui::Stroke::new(1.5, t.accent());
    visuals.widgets.active.fg_stroke             = eframe::egui::Stroke::new(1.0, t.text());
    visuals.widgets.active.rounding              = eframe::egui::Rounding::same(6.0);

    // 选中/高亮
    visuals.selection.bg_fill                    = t.accent().linear_multiply(0.3);
    visuals.selection.stroke                     = eframe::egui::Stroke::new(1.0, t.accent());

    // 分隔线
    visuals.widgets.noninteractive.bg_stroke = eframe::egui::Stroke::new(1.0, t.border());

    // 超链接色 (借用 accent)
    visuals.hyperlink_color = t.accent();

    // 文字颜色覆盖
    visuals.override_text_color = None;

    style.visuals = visuals;
    style.spacing.item_spacing        = eframe::egui::vec2(6.0, 5.0);
    style.spacing.window_margin       = eframe::egui::Margin::same(0.0);
    style.spacing.button_padding      = eframe::egui::vec2(8.0, 4.0);
    style.spacing.scroll.bar_width    = 5.0;
    style.spacing.scroll.bar_inner_margin = 2.0;

    ctx.set_style(style);
}
