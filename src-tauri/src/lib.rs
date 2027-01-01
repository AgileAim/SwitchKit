pub mod ai;
pub mod apply;
pub mod device_config;
pub mod discover;
pub mod imports;
pub mod ops;
pub mod paths;
pub mod plans;
pub mod portable;
pub mod server;
pub mod transport;
pub mod vendors;
pub mod xlsx;

/// 在 Windows 上以严格只读方式检测系统是否已安装 WebView2 Runtime。
/// 若缺失或检测失败，返回 None，上层自动退化为纯浏览器模式（零注册表写入）。
pub fn detect_webview2_version() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        use std::path::Path;
        use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
        use winreg::RegKey;

        let subkeys = [
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
            ),
            (
                HKEY_LOCAL_MACHINE,
                r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
            ),
            (
                HKEY_CURRENT_USER,
                r"Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}",
            ),
        ];

        for (hive, sub) in subkeys {
            if let Ok(key) = RegKey::predef(hive).open_subkey(sub) {
                if let Ok(pv) = key.get_value::<String, _>("pv") {
                    let trimmed = pv.trim();
                    if !trimmed.is_empty() && trimmed != "0.0.0.0" {
                        return Some(trimmed.to_string());
                    }
                }
            }
        }

        let fallback_dir = Path::new(r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application");
        if fallback_dir.is_dir() {
            return Some("present-dir".to_string());
        }
        None
    }

    #[cfg(not(target_os = "windows"))]
    {
        Some("non-windows".to_string())
    }
}
