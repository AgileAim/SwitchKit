use std::path::{Path, PathBuf};

/// 判断目录是否像 SwitchKit 便携数据根目录（至少存在 plans 或 vendors 子目录）。
fn looks_like_data_dir(dir: &Path) -> bool {
    dir.join("plans").is_dir() || dir.join("vendors").is_dir()
}

/// 按优先级解析便携数据根目录：
/// 1. CLI 参数 `--data-dir`
/// 2. 环境变量 `SWITCHKIT_DATA_DIR`
/// 3. 可执行文件同级目录或其祖先（兼容 `target/debug` 开发构建）
/// 4. 当前工作目录或其祖先
/// 5. 兜底为可执行文件同级目录（不写 C 盘 AppData / 注册表）
pub fn resolve_data_dir(cli_override: Option<PathBuf>) -> PathBuf {
    if let Some(dir) = cli_override {
        return dir;
    }

    if let Ok(env_dir) = std::env::var("SWITCHKIT_DATA_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            for ancestor in exe_dir.ancestors().take(4) {
                if looks_like_data_dir(ancestor) {
                    return ancestor.to_path_buf();
                }
            }
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors().take(4) {
            if looks_like_data_dir(ancestor) {
                return ancestor.to_path_buf();
            }
        }
        return cwd;
    }

    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn plans_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("plans")
}

pub fn vendors_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("vendors")
}

pub fn backups_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("backups")
}

pub fn output_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("output")
}

pub fn config_toml_path(data_dir: &Path) -> PathBuf {
    data_dir.join("config.toml")
}
