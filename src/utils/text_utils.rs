/// 生成文本预览 (截断到指定长度)
pub fn make_preview(text: &str, max_len: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() <= max_len {
        trimmed.to_string()
    } else {
        let preview: String = trimmed.chars().take(max_len).collect();
        format!("{preview}...")
    }
}

/// 判断文本是否需要展开
pub fn needs_expand(text: &str, max_len: usize) -> bool {
    text.trim().chars().count() > max_len
}

/// 格式化文件大小
pub fn format_size(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}
