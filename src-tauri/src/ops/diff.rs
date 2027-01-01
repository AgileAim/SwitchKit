use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};

use super::sanitize_tag_ascii;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupFileInfo {
    pub name: String,
    pub size_bytes: u64,
    pub modified_unix: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct DiffStats {
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLine {
    pub tag: String,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffReport {
    pub stats: DiffStats,
    pub lines: Vec<DiffLine>,
    pub unified: String,
}

/// 严格限制在 `backups/` 单层目录内解析名称（禁止 `/`、`\`、`..`、`:`，后缀必须为 `.cfg` 或 `.txt`）。
pub fn resolve_safe_backup_path(backups_dir: &Path, name: &str) -> Result<PathBuf, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err("备份文件名不能为空".into());
    }
    if trimmed.contains('/') || trimmed.contains('\\') {
        return Err("备份文件名禁止包含路径分隔符".into());
    }
    if trimmed.contains("..") {
        return Err("备份文件名禁止包含路径穿越字符 ..".into());
    }
    if trimmed.contains(':') {
        return Err("备份文件名禁止包含盘符或冒号".into());
    }
    if trimmed.starts_with('.') {
        return Err("备份文件名不能以点号开头".into());
    }
    if trimmed
        .chars()
        .any(|c| c.is_control() || matches!(c, '*' | '?' | '"' | '<' | '>' | '|'))
    {
        return Err("备份文件名包含非法字符".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.ends_with(".cfg") && !lower.ends_with(".txt") {
        return Err("备份文件后缀仅允许 .cfg 或 .txt".into());
    }
    let path = Path::new(trimmed);
    let stem_ok = path
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    if !stem_ok {
        return Err("备份文件名主体不能为空".into());
    }
    Ok(backups_dir.join(trimmed))
}

pub fn read_backup_file(backups_dir: &Path, name: &str) -> Result<String, String> {
    let path = resolve_safe_backup_path(backups_dir, name)?;
    fs::read_to_string(&path).map_err(|e| format!("读取备份文件 {} 失败: {e}", name.trim()))
}

/// 将改前/改后运行配置快照落盘至 `backups/`，返回落盘后的文件名。
pub fn save_apply_snapshots(
    backups_dir: &Path,
    tag: &str,
    before_cfg: Option<&str>,
    after_cfg: Option<&str>,
) -> Option<(Option<String>, Option<String>)> {
    if before_cfg.is_none() && after_cfg.is_none() {
        return None;
    }
    if fs::create_dir_all(backups_dir).is_err() {
        return None;
    }
    let safe_tag = sanitize_tag_ascii(tag);
    let sec = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut before_name: Option<String> = None;
    let mut after_name: Option<String> = None;

    if let Some(cfg) = before_cfg {
        let name = format!("{safe_tag}_{sec}_before.cfg");
        if fs::write(backups_dir.join(&name), cfg.as_bytes()).is_ok() {
            before_name = Some(name);
        }
    }
    if let Some(cfg) = after_cfg {
        let name = format!("{safe_tag}_{sec}_after.cfg");
        if fs::write(backups_dir.join(&name), cfg.as_bytes()).is_ok() {
            after_name = Some(name);
        }
    }

    if before_name.is_none() && after_name.is_none() {
        None
    } else {
        Some((before_name, after_name))
    }
}

/// 列出 `backups/` 单层目录下的 .cfg / .txt 快照，按修改时间倒序。
pub fn list_backups(backups_dir: &Path) -> Vec<BackupFileInfo> {
    let mut out: Vec<BackupFileInfo> = Vec::new();
    let Ok(entries) = fs::read_dir(backups_dir) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if !lower.ends_with(".cfg") && !lower.ends_with(".txt") {
            continue;
        }
        let meta = entry.metadata().ok();
        let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
        let modified_unix = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        out.push(BackupFileInfo {
            name: name.to_string(),
            size_bytes,
            modified_unix,
        });
    }
    out.sort_by(|a, b| {
        b.modified_unix
            .cmp(&a.modified_unix)
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

/// 基于 `similar::TextDiff::from_lines` 计算行级差异、统计与 unified diff 文本。
pub fn compute_diff(before_text: &str, after_text: &str) -> DiffReport {
    let diff = TextDiff::from_lines(before_text, after_text);
    let mut stats = DiffStats::default();
    let mut lines: Vec<DiffLine> = Vec::new();

    for change in diff.iter_all_changes() {
        let (tag, old_line, new_line) = match change.tag() {
            ChangeTag::Equal => {
                stats.unchanged += 1;
                (
                    "equal",
                    change.old_index().map(|i| i + 1),
                    change.new_index().map(|i| i + 1),
                )
            }
            ChangeTag::Insert => {
                stats.added += 1;
                ("insert", None, change.new_index().map(|i| i + 1))
            }
            ChangeTag::Delete => {
                stats.removed += 1;
                ("delete", change.old_index().map(|i| i + 1), None)
            }
        };
        let content = change
            .value()
            .trim_end_matches(['\r', '\n'])
            .to_string();
        lines.push(DiffLine {
            tag: tag.to_string(),
            old_line,
            new_line,
            content,
        });
    }

    let mut unified_diff = diff.unified_diff();
    unified_diff.context_radius(3).header("before", "after");
    let unified = unified_diff.to_string();

    DiffReport {
        stats,
        lines,
        unified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("switchkit_diff_test_{tag}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn compute_diff_reports_line_level_stats_and_unified_text() {
        let before = "sysname SW1\nvlan 10\nvlan 20\ninterface GE0/0/1\n shutdown\n";
        let after = "sysname SW1\nvlan 10\nvlan 20\nvlan 30\ninterface GE0/0/1\n undo shutdown\n";
        let report = compute_diff(before, after);
        assert_eq!(report.stats.added, 2);
        assert_eq!(report.stats.removed, 1);
        assert_eq!(report.stats.unchanged, 4);
        assert_eq!(
            report.lines.len(),
            report.stats.added + report.stats.removed + report.stats.unchanged
        );

        let deleted: Vec<&DiffLine> = report
            .lines
            .iter()
            .filter(|l| l.tag == "delete")
            .collect();
        assert_eq!(deleted.len(), 1);
        assert!(deleted.iter().all(|l| l.old_line.is_some() && l.new_line.is_none()));
        assert!(deleted.iter().any(|l| l.content == " shutdown"));
        let inserted: Vec<&DiffLine> = report
            .lines
            .iter()
            .filter(|l| l.tag == "insert")
            .collect();
        assert!(inserted.iter().all(|l| l.new_line.is_some() && l.old_line.is_none()));
        assert!(inserted.iter().any(|l| l.content == "vlan 30"));
        let equal: Vec<&DiffLine> = report
            .lines
            .iter()
            .filter(|l| l.tag == "equal")
            .collect();
        assert!(equal.iter().all(|l| l.old_line.is_some() && l.new_line.is_some()));
        assert!(equal.iter().any(|l| l.content == "sysname SW1"));

        assert!(report.unified.contains("--- before"));
        assert!(report.unified.contains("+++ after"));
        assert!(report.unified.contains("+vlan 30"));
        assert!(report.unified.contains("- shutdown"));
        assert!(report.unified.contains("+ undo shutdown"));
    }

    #[test]
    fn resolve_safe_backup_path_blocks_traversal_subdirs_and_bad_ext() {
        let dir = PathBuf::from("backups");
        assert!(resolve_safe_backup_path(&dir, "sw1_before.cfg").is_ok());
        assert!(resolve_safe_backup_path(&dir, "notes.txt").is_ok());
        assert_eq!(
            resolve_safe_backup_path(&dir, "sw1_before.cfg").unwrap(),
            dir.join("sw1_before.cfg")
        );

        for bad in [
            "../evil.cfg",
            "..\\evil.cfg",
            "sub/file.cfg",
            "sub\\file.cfg",
            "a..b.cfg",
            "C:evil.cfg",
            "evil.md",
            "evil.json",
            "evil.cfg.exe",
            "",
            "   ",
            ".cfg",
            ".hidden.cfg",
            "evil.cfg/../../x.cfg",
        ] {
            assert!(
                resolve_safe_backup_path(&dir, bad).is_err(),
                "should reject: {:?}",
                bad
            );
        }
    }

    #[test]
    fn save_snapshots_and_list_backups_in_temp_dir() {
        let dir = temp_dir("snapshots");
        let backups = dir.join("backups");
        let saved = save_apply_snapshots(
            &backups,
            "huawei_vrp",
            Some("before-config"),
            Some("after-config"),
        )
        .expect("snapshots saved");
        let before = saved.0.expect("before file");
        let after = saved.1.expect("after file");
        assert!(before.starts_with("huawei_vrp_"));
        assert!(before.ends_with("_before.cfg"));
        assert!(after.ends_with("_after.cfg"));
        assert!(!before.contains('/') && !before.contains('\\'));

        assert_eq!(read_backup_file(&backups, &before).unwrap(), "before-config");
        assert_eq!(read_backup_file(&backups, &after).unwrap(), "after-config");

        let list = list_backups(&backups);
        assert_eq!(list.len(), 2);
        assert!(list.iter().any(|b| b.name == before && b.size_bytes == 13));

        assert!(save_apply_snapshots(&backups, "x", None, None).is_none());

        let weird = save_apply_snapshots(&backups, "../../evil tag", Some("cfg"), None)
            .expect("sanitized tag saved");
        let weird_name = weird.0.expect("file");
        assert!(!weird_name.contains(".."));
        assert!(!weird_name.contains('/'));
        assert!(!weird_name.contains(' '));
        assert!(resolve_safe_backup_path(&backups, &weird_name).is_ok());

        let _ = fs::remove_dir_all(&dir);
    }
}
