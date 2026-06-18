use super::Translations;

pub static TRANSLATIONS: Translations = Translations {
    // Item actions
    copy: "Copy",
    edit: "Edit",
    favorite: "Favorite",
    unfavorite: "Unfavorite",
    delete: "Delete",
    copy_selected: "Copy Selection",
    expand: "Expand",
    collapse: "Collapse",
    save: "Save",
    cancel: "Cancel",
    click_to_preview: "Click to preview",
    image_load_failed: "[Image load failed]",
    image_placeholder: "[Image]",

    // Category tabs
    tab_all: "All",
    tab_text: "Text",
    tab_image: "Image",
    tab_favorite: "Favorites",

    // Search
    search_hint: "Search clipboard...",

    // Main list
    no_records: "No records",
    load_more: "Load more",
    item_count_fmt: "{count} items  |  {size}",

    // Toast
    toast_copied: "Copied to clipboard",
    toast_copied_selection: "Selection copied",
    toast_image_copied: "Image copied to clipboard",

    // Image preview
    image_preview_title: "Image Preview",
    image_unavailable: "Image unavailable",
    copy_image: "Copy Image",

    // Settings panel
    settings_title: "Settings",
    section_storage: "Storage Path",
    browse: "Browse",
    label_max_days: "Retention Days",
    unit_days: "days",
    label_max_items: "Max Items",
    unit_items: "items",
    label_max_images: "Max Images",
    unit_images: "images",
    label_image_size: "Image Size Limit",
    unit_kb: "KB",
    label_autostart: "Auto Start",
    label_auto_paste: "Auto Paste",
    label_shortcut: "Hotkey",
    label_theme: "Theme",
    theme_dark: "Dark",
    theme_light: "Light",
    toggle_on: "On",
    toggle_off: "Off",
    label_language: "Language",
    save_settings: "Save Settings",
    reset_defaults: "Reset Defaults",
    folder_dialog_title: "Select Storage Folder",

    // Validation errors
    err_days: "Retention days must be a positive integer",
    err_items: "Max items must be a positive integer",
    err_image_size: "Image size limit must be a positive integer",
    err_images: "Max images must be a positive integer",
    err_autostart_prefix: "Failed to set auto-start: ",
    settings_saved: "Settings saved",
    settings_saved_restart: "Saved. Restart the app for the new storage path to take effect (existing data is kept).",
    err_save_prefix: "Failed to save: ",

    // First launch dialog
    welcome_title: "Welcome to Clipjar",
    welcome_msg: "Please select your preferred language:",
    confirm: "Confirm",

    // System tray
    tray_show: "Show Window",
    tray_quit: "Quit",
    tray_tooltip: "Clipjar - Clipboard Manager",

    // Time display
    time_just_now: "just now",
    time_minutes_ago: "{n} min ago",
    time_hours_ago: "{n} hr ago",
    time_days_ago: "{n} days ago",
};
