use super::Translations;

pub static TRANSLATIONS: Translations = Translations {
    // 条目操作
    copy: "复制",
    edit: "编辑",
    favorite: "收藏",
    unfavorite: "取消收藏",
    delete: "删除",
    copy_selected: "复制所选",
    expand: "展开",
    collapse: "收起",
    save: "保存",
    cancel: "取消",
    click_to_preview: "点击预览大图",
    image_load_failed: "[图片加载失败]",
    image_placeholder: "[图片]",

    // 分类标签
    tab_all: "全部",
    tab_text: "文本",
    tab_image: "图片",
    tab_favorite: "收藏",

    // 搜索
    search_hint: "搜索剪切板内容...",

    // 主列表
    no_records: "暂无记录",
    load_more: "加载更多",
    item_count_fmt: "共 {count} 条  |  {size}",

    // Toast
    toast_copied: "已复制到剪切板",
    toast_copied_selection: "已复制所选内容",
    toast_image_copied: "图片已复制到剪切板",

    // 图片预览
    image_preview_title: "图片预览",
    image_unavailable: "图片不可用",
    copy_image: "复制图片",

    // 设置面板
    settings_title: "设置",
    section_storage: "存储路径",
    browse: "浏览",
    label_max_days: "保存天数",
    unit_days: "天",
    label_max_items: "最大条数",
    unit_items: "条",
    label_max_images: "图片最大数",
    unit_images: "张",
    label_image_size: "图片上限",
    unit_kb: "KB",
    label_autostart: "开机自启",
    label_auto_paste: "自动粘贴",
    label_shortcut: "唤出快捷键",
    label_theme: "主题模式",
    theme_dark: "深色",
    theme_light: "浅色",
    toggle_on: "开启",
    toggle_off: "关闭",
    label_language: "界面语言",
    save_settings: "保存设置",
    reset_defaults: "恢复默认",
    folder_dialog_title: "选择存储文件夹",

    // 验证错误
    err_days: "保存天数须为正整数",
    err_items: "最大条数须为正整数",
    err_image_size: "图片上限须为正整数",
    err_images: "图片数量须为正整数",
    err_autostart_prefix: "设置自启失败: ",
    settings_saved: "设置已保存",
    settings_saved_restart: "已保存。新存储路径将在重启后生效（原有数据保留）。",
    err_save_prefix: "保存失败: ",

    // 首次启动弹窗
    welcome_title: "欢迎使用 Clipjar",
    welcome_msg: "请选择界面语言：",
    confirm: "确认",

    // 系统托盘
    tray_show: "显示窗口",
    tray_quit: "退出",
    tray_tooltip: "Clipjar - 剪贴板管理",

    // 时间显示
    time_just_now: "刚刚",
    time_minutes_ago: "{n}分钟前",
    time_hours_ago: "{n}小时前",
    time_days_ago: "{n}天前",
};
