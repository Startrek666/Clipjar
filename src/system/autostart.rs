use winreg::enums::*;
use winreg::RegKey;
use tracing::info;

const APP_NAME: &str = "Clipjar";

/// 设置开机自启动
pub fn set_auto_start(enable: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu.open_subkey_with_flags(
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        KEY_WRITE,
    ).map_err(|e| format!("打开注册表失败: {e}"))?;

    if enable {
        // debug 模式下不允许注册自启动，防止把带控制台窗口的 debug 版本写入注册表
        #[cfg(debug_assertions)]
        {
            info!("Debug 模式下跳过注册自启动");
            return Err("请使用 Release 版本设置开机自启动".to_string());
        }

        #[cfg(not(debug_assertions))]
        {
            let exe_path = std::env::current_exe()
                .map_err(|e| format!("获取程序路径失败: {e}"))?;
            // 用引号包裹，避免路径含空格时被注册表 Run 项错误解析（含路径劫持风险）
            let quoted = format!("\"{}\"", exe_path.to_string_lossy());
            key.set_value(APP_NAME, &quoted)
                .map_err(|e| format!("写入注册表失败: {e}"))?;
            info!("已启用开机自启动: {quoted}");
        }
    } else {
        let _ = key.delete_value(APP_NAME);
        info!("已禁用开机自启动");
    }
    Ok(())
}

/// 检查是否已设置开机自启动
pub fn is_auto_start_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey_with_flags(
        r"Software\Microsoft\Windows\CurrentVersion\Run",
        KEY_READ,
    ) {
        key.get_value::<String, _>(APP_NAME).is_ok()
    } else {
        false
    }
}
