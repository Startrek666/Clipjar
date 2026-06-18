//! 国际化模块
//! 
//! 添加新语言步骤：
//! 1. 创建 src/i18n/<lang_code>.rs，填写 `pub static TRANSLATIONS: Translations = Translations { ... };`
//! 2. 在本文件 `mod` 列表中添加该语言模块
//! 3. 在 `get()` 函数中添加对应匹配分支
//! 4. 在 `AVAILABLE_LANGUAGES` 中添加 (code, native_name, english_name)

mod en;
mod zh;

/// 所有可翻译字符串
pub struct Translations {
    // ── 条目操作 ──────────────────────────────────────
    pub copy: &'static str,
    pub edit: &'static str,
    pub favorite: &'static str,
    pub unfavorite: &'static str,
    pub delete: &'static str,
    pub copy_selected: &'static str,
    pub expand: &'static str,
    pub collapse: &'static str,
    pub save: &'static str,
    pub cancel: &'static str,
    /// 图片悬浮提示
    pub click_to_preview: &'static str,
    pub image_load_failed: &'static str,
    pub image_placeholder: &'static str,

    // ── 分类标签 ──────────────────────────────────────
    pub tab_all: &'static str,
    pub tab_text: &'static str,
    pub tab_image: &'static str,
    pub tab_favorite: &'static str,

    // ── 搜索栏 ────────────────────────────────────────
    pub search_hint: &'static str,

    // ── 主列表 ────────────────────────────────────────
    pub no_records: &'static str,
    pub load_more: &'static str,
    /// 格式模板，使用 {count} 和 {size} 占位符
    pub item_count_fmt: &'static str,

    // ── 复制提示 Toast ────────────────────────────────
    pub toast_copied: &'static str,
    pub toast_copied_selection: &'static str,
    pub toast_image_copied: &'static str,

    // ── 图片预览弹窗 ──────────────────────────────────
    pub image_preview_title: &'static str,
    pub image_unavailable: &'static str,
    pub copy_image: &'static str,

    // ── 设置面板 ──────────────────────────────────────
    pub settings_title: &'static str,
    pub section_storage: &'static str,
    pub browse: &'static str,
    pub label_max_days: &'static str,
    pub unit_days: &'static str,
    pub label_max_items: &'static str,
    pub unit_items: &'static str,
    pub label_max_images: &'static str,
    pub unit_images: &'static str,
    pub label_image_size: &'static str,
    pub unit_kb: &'static str,
    pub label_autostart: &'static str,
    pub label_auto_paste: &'static str,
    pub label_shortcut: &'static str,
    pub label_theme: &'static str,
    pub theme_dark: &'static str,
    pub theme_light: &'static str,
    pub toggle_on: &'static str,
    pub toggle_off: &'static str,
    pub label_language: &'static str,
    pub save_settings: &'static str,
    pub reset_defaults: &'static str,
    pub folder_dialog_title: &'static str,

    // 设置验证错误信息
    pub err_days: &'static str,
    pub err_items: &'static str,
    pub err_image_size: &'static str,
    pub err_images: &'static str,
    pub err_autostart_prefix: &'static str,
    pub settings_saved: &'static str,
    /// 修改存储路径后保存时显示，提示需重启生效
    pub settings_saved_restart: &'static str,
    pub err_save_prefix: &'static str,

    // ── 首次启动语言选择弹窗 ──────────────────────────
    pub welcome_title: &'static str,
    pub welcome_msg: &'static str,
    pub confirm: &'static str,

    // ── 系统托盘 ──────────────────────────────────────
    pub tray_show: &'static str,
    pub tray_quit: &'static str,
    pub tray_tooltip: &'static str,

    // ── 时间显示 ──────────────────────────────────────
    pub time_just_now: &'static str,
    /// {n} 分钟前，模板用 {n} 占位
    pub time_minutes_ago: &'static str,
    /// {n} 小时前
    pub time_hours_ago: &'static str,
    /// {n} 天前
    pub time_days_ago: &'static str,
}

impl Translations {
    /// 格式化条目计数，替换 {count} 和 {size} 占位符
    pub fn format_item_count(&self, count: u64, size: &str) -> String {
        self.item_count_fmt
            .replace("{count}", &count.to_string())
            .replace("{size}", size)
    }

    /// 格式化相对时间（替换 {n} 占位符）
    pub fn format_time(&self, dt: &chrono::DateTime<chrono::Local>) -> String {
        let now = chrono::Local::now();
        let diff = now.signed_duration_since(*dt);
        if diff.num_seconds() < 60 {
            self.time_just_now.to_string()
        } else if diff.num_minutes() < 60 {
            self.time_minutes_ago.replace("{n}", &diff.num_minutes().to_string())
        } else if diff.num_hours() < 24 {
            self.time_hours_ago.replace("{n}", &diff.num_hours().to_string())
        } else if diff.num_days() < 7 {
            self.time_days_ago.replace("{n}", &diff.num_days().to_string())
        } else {
            dt.format("%m-%d %H:%M").to_string()
        }
    }
}

/// 根据语言代码返回对应翻译（未知代码回退到英语）
pub fn get(lang: &str) -> &'static Translations {
    match lang {
        "zh" => &zh::TRANSLATIONS,
        _ => &en::TRANSLATIONS,
    }
}

/// 所有可用语言列表：(语言代码, 本地名称, 英文名称)
pub const AVAILABLE_LANGUAGES: &[(&str, &str, &str)] = &[
    ("en", "English", "English"),
    ("zh", "中文", "Chinese"),
];
