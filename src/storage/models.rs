use serde::{Deserialize, Serialize};
use chrono::{DateTime, Local};

/// 剪切板记录内容类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ContentType {
    Text,
    Image,
    RichText,
    FileList,
}

impl ContentType {
    pub fn as_str(&self) -> &str {
        match self {
            ContentType::Text => "text",
            ContentType::Image => "image",
            ContentType::RichText => "rich_text",
            ContentType::FileList => "file_list",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "image" => ContentType::Image,
            "rich_text" => ContentType::RichText,
            "file_list" => ContentType::FileList,
            _ => ContentType::Text,
        }
    }
}

/// 剪切板记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardItem {
    pub id: String,
    pub content_type: ContentType,
    pub text_content: Option<String>,
    pub text_preview: Option<String>,
    pub image_path: Option<String>,
    pub image_thumb: Option<Vec<u8>>,
    pub content_hash: String,
    pub content_size: u64,
    pub is_favorite: bool,
    pub created_at: DateTime<Local>,
    pub source_app: Option<String>,
}

/// 筛选类型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterCategory {
    All,
    Text,
    Image,
    Favorite,
}

/// 剪切板事件 (从监听线程发送到 UI 线程)
#[derive(Debug, Clone)]
pub enum ClipboardEvent {
    NewText(String),
    NewImage {
        width: u32,
        height: u32,
        rgba_data: Vec<u8>,
    },
    /// 资源管理器复制文件时产生的 CF_HDROP 事件（文件路径列表）
    NewFiles(Vec<String>),
}

/// 系统事件 (从托盘/快捷键发送到 UI 线程)
#[derive(Debug, Clone)]
pub enum SystemEvent {
    /// 唤出窗口，prev_hwnd 为触发前的前台窗口句柄（用于自动粘贴恢复焦点）
    ShowWindow { prev_hwnd: isize },
}
