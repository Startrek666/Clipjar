use image::{DynamicImage, RgbaImage, imageops::FilterType};
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// 内置应用图标（罐子 logo，已裁为方形），用于窗口与托盘图标
const APP_ICON_PNG: &[u8] = include_bytes!("../../images/icon.png");

/// 解码内置应用图标并缩放为 size×size 的 RGBA 像素，
/// 返回 (rgba, width, height)。供窗口图标和系统托盘图标共用。
pub fn app_icon_rgba(size: u32) -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory(APP_ICON_PNG).ok()?;
    let resized = img.resize_exact(size, size, FilterType::Lanczos3).to_rgba8();
    let (w, h) = (resized.width(), resized.height());
    Some((resized.into_raw(), w, h))
}

/// 从 RGBA 原始数据创建缩略图字节 (PNG)
/// 兼容含行填充 (stride) 的图片数据
pub fn create_thumbnail(width: u32, height: u32, rgba_data: &[u8], thumb_size: u32) -> Option<Vec<u8>> {
    let img = rgba_to_image(width, height, rgba_data)?;
    let dynamic = DynamicImage::ImageRgba8(img);
    let thumb = dynamic.resize(thumb_size, thumb_size, FilterType::Triangle);

    let mut buf = Vec::new();
    let mut cursor = Cursor::new(&mut buf);
    thumb.write_to(&mut cursor, image::ImageFormat::Png).ok()?;
    Some(buf)
}

/// 将 RGBA 数据保存为压缩 PNG 文件，返回保存路径
/// 兼容含行填充 (stride) 的图片数据
pub fn save_image(
    width: u32,
    height: u32,
    rgba_data: &[u8],
    images_dir: &Path,
    id: &str,
    max_size_kb: u32,
) -> Option<PathBuf> {
    let now = chrono::Local::now();
    let sub_dir = images_dir
        .join(now.format("%Y").to_string())
        .join(now.format("%m").to_string());
    std::fs::create_dir_all(&sub_dir).ok()?;

    let img = rgba_to_image(width, height, rgba_data)?;
    let dynamic = DynamicImage::ImageRgba8(img);

    // 如果图片太大则缩放
    let max_bytes = max_size_kb as u64 * 1024;
    let estimated_size = (width as u64) * (height as u64) * 4;
    let final_img = if estimated_size > max_bytes * 4 {
        let scale = (max_bytes as f64 * 4.0 / estimated_size as f64).sqrt();
        let new_w = (width as f64 * scale) as u32;
        let new_h = (height as f64 * scale) as u32;
        dynamic.resize(new_w.max(1), new_h.max(1), FilterType::Triangle)
    } else {
        dynamic
    };

    let file_path = sub_dir.join(format!("{id}.png"));
    final_img.save(&file_path).ok()?;
    Some(file_path)
}

/// 将原始 RGBA 数据（可能含行填充 stride）转为 RgbaImage
fn rgba_to_image(width: u32, height: u32, rgba_data: &[u8]) -> Option<RgbaImage> {
    let expected = (width * height * 4) as usize;
    if rgba_data.len() == expected {
        // 标准无填充
        RgbaImage::from_raw(width, height, rgba_data.to_vec())
    } else if rgba_data.len() > expected && height > 0 {
        // 含行填充：按 stride 逐行提取
        let stride = rgba_data.len() / height as usize;
        let row_bytes = (width * 4) as usize;
        let mut packed = Vec::with_capacity(expected);
        for row in 0..height as usize {
            let row_start = row * stride;
            let row_end = row_start + row_bytes;
            if row_end <= rgba_data.len() {
                packed.extend_from_slice(&rgba_data[row_start..row_end]);
            } else {
                return None;
            }
        }
        RgbaImage::from_raw(width, height, packed)
    } else {
        None
    }
}
