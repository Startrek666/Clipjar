use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 应用设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// 最多保存天数
    pub max_retention_days: u32,
    /// 数据存储路径
    pub storage_path: PathBuf,
    /// 开机自启
    pub auto_start: bool,
    /// 最大保存条数
    pub max_items: usize,
    /// 图片最大保存数量
    pub max_images: usize,
    /// 图片压缩上限 KB
    pub max_image_size_kb: u32,
    /// 文本预览长度
    pub text_preview_length: usize,
    /// 主题模式
    pub theme: ThemeMode,
    /// 窗口宽度
    pub window_width: f32,
    /// 窗口高度
    pub window_height: f32,
    /// 全局快捷键（唤出窗口）
    pub shortcut: String,
    /// 双击条目后自动粘贴到上一个活动窗口
    pub auto_paste: bool,
    /// 界面语言代码（如 "en", "zh"）
    #[serde(default = "AppSettings::default_language")]
    pub language: String,
    /// 是否首次启动（用于显示语言选择弹窗）；升级用户缺失此字段时默认 false
    #[serde(default)]
    pub first_launch: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl Default for AppSettings {
    fn default() -> Self {
        let storage_path = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Clipjar");

        Self {
            max_retention_days: 30,
            storage_path,
            auto_start: true,
            max_items: 5000,
            max_images: 50,
            max_image_size_kb: 1024,
            text_preview_length: 200,
            theme: ThemeMode::Light,
            window_width: 480.0,
            window_height: 680.0,
            shortcut: "Alt+V".to_string(),
            auto_paste: true,
            language: Self::default_language(),
            first_launch: true,
        }
    }
}

impl AppSettings {
    fn default_language() -> String {
        "en".to_string()
    }
}

impl AppSettings {
    /// 配置文件路径
    fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Clipjar")
            .join("settings.json")
    }

    /// 从文件加载配置
    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match std::fs::read_to_string(&path) {
                Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
                Err(_) => Self::default(),
            }
        } else {
            Self::default()
        }
    }

    /// 保存配置到文件
    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&path, json).map_err(|e| e.to_string())?;
        Ok(())
    }

    /// 图片存储目录
    pub fn images_dir(&self) -> PathBuf {
        self.storage_path.join("images")
    }
}
