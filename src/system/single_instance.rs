use windows::Win32::Foundation::CloseHandle;
use windows::core::w;

/// 单实例锁 — 防止重复启动
pub struct SingleInstance {
    _handle: windows::Win32::Foundation::HANDLE,
}

impl SingleInstance {
    /// 尝试获取单实例锁，如果已有实例运行则返回 None
    pub fn acquire() -> Option<Self> {
        unsafe {
            // 先尝试打开已存在的 mutex
            let existing = windows::Win32::System::Threading::OpenMutexW(
                windows::Win32::System::Threading::MUTEX_ALL_ACCESS,
                false,
                w!("Global\\Clipjar_SingleInstance"),
            );

            if let Ok(handle) = existing {
                // 已有实例运行
                let _ = CloseHandle(handle);
                return None;
            }

            // 创建新的 mutex
            match windows::Win32::System::Threading::CreateMutexW(
                None,
                true,
                w!("Global\\Clipjar_SingleInstance"),
            ) {
                Ok(handle) => Some(Self { _handle: handle }),
                Err(_) => None,
            }
        }
    }
}
