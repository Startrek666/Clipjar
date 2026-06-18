use sha2::{Sha256, Digest};
use chrono::Local;
use uuid::Uuid;

use crate::storage::models::{ClipboardEvent, ClipboardItem, ContentType};
use crate::config::settings::AppSettings;
use crate::utils::{text_utils, image_utils};

/// 支持直接加载的图片文件扩展名
const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "webp", "tiff", "ico"];

/// 处理剪切板事件，生成 ClipboardItem
pub fn process_event(event: ClipboardEvent, settings: &AppSettings) -> ClipboardItem {
    match event {
        ClipboardEvent::NewText(text) => process_text(text, settings),
        ClipboardEvent::NewImage { width, height, rgba_data } => {
            process_image(width, height, rgba_data, settings)
        }
        ClipboardEvent::NewFiles(paths) => process_files(paths, settings),
    }
}

fn process_files(paths: Vec<String>, settings: &AppSettings) -> ClipboardItem {
    // 单张图片文件：从磁盘加载并当作图片条目处理
    if paths.len() == 1 {
        let path = &paths[0];
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_lowercase())
            .unwrap_or_default();
        if IMAGE_EXTS.contains(&ext.as_str()) {
            if let Ok(img) = image::open(path) {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                return process_image(w, h, rgba.into_raw(), settings);
            }
        }
    }
    // 多文件或非图片：将路径列表存为文本
    process_text(paths.join("\n"), settings)
}

fn process_text(text: String, settings: &AppSettings) -> ClipboardItem {
    let id = Uuid::new_v4().to_string();
    let hash = compute_hash(text.as_bytes());
    let preview = text_utils::make_preview(&text, settings.text_preview_length);
    let size = text.len() as u64;

    ClipboardItem {
        id,
        content_type: ContentType::Text,
        text_content: Some(text),
        text_preview: Some(preview),
        image_path: None,
        image_thumb: None,
        content_hash: hash,
        content_size: size,
        is_favorite: false,
        created_at: Local::now(),
        source_app: None,
    }
}

fn process_image(width: u32, height: u32, rgba_data: Vec<u8>, settings: &AppSettings) -> ClipboardItem {
    let id = Uuid::new_v4().to_string();
    let hash = compute_image_hash(width, height, &rgba_data);

    // 生成缩略图
    let thumb = image_utils::create_thumbnail(width, height, &rgba_data, 120);

    // 保存原图
    let image_path = image_utils::save_image(
        width, height, &rgba_data,
        &settings.images_dir(),
        &id,
        settings.max_image_size_kb,
    );

    let size = rgba_data.len() as u64;
    let dim_label = format!("{width}x{height}");

    ClipboardItem {
        id,
        content_type: ContentType::Image,
        text_content: Some(dim_label.clone()),
        text_preview: Some(dim_label),
        image_path: image_path.map(|p| p.to_string_lossy().to_string()),
        image_thumb: thumb,
        content_hash: hash,
        content_size: size,
        is_favorite: false,
        created_at: Local::now(),
        source_app: None,
    }
}

fn compute_hash(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    // 仅取前 64KB 计算哈希，避免大数据过慢
    let end = data.len().min(65536);
    hasher.update(&data[..end]);
    format!("{:x}", hasher.finalize())
}

/// 图片哈希：混入尺寸与总长度，并对首尾各采样 32KB。
/// 避免「仅取前 64KB」导致顶部像素相同的不同图片（如同分辨率截图）被误判为重复。
fn compute_image_hash(width: u32, height: u32, data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(width.to_le_bytes());
    hasher.update(height.to_le_bytes());
    hasher.update((data.len() as u64).to_le_bytes());

    const SAMPLE: usize = 32 * 1024;
    let head_end = data.len().min(SAMPLE);
    hasher.update(&data[..head_end]);
    // 尾部采样（与头部不重叠时才追加）
    if data.len() > SAMPLE * 2 {
        hasher.update(&data[data.len() - SAMPLE..]);
    }
    format!("{:x}", hasher.finalize())
}
