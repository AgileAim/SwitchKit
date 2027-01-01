pub mod diff;
pub mod feedback;
pub mod handover;
pub mod healthcheck;
pub mod preflight;

use std::io::{Cursor, Write};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportZipResult {
    pub ok: bool,
    pub file_name: String,
    pub rel_path: String,
    pub size_bytes: u64,
    pub entries: Vec<String>,
    pub download_url: String,
}

pub fn unix_secs_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (y + if m <= 2 { 1 } else { 0 }, m as u32, d as u32)
}

/// 返回 (YYYYMMDD, YYYYMMDD_HHMMSS) 格式的 UTC 时间戳字符串。
pub fn format_timestamps(t: SystemTime) -> (String, String) {
    let secs = t
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64;
    let sod = (secs % 86_400) as u32;
    let (year, month, day) = civil_from_days(days);
    let hour = sod / 3600;
    let minute = (sod % 3600) / 60;
    let second = sod % 60;
    (
        format!("{year:04}{month:02}{day:02}"),
        format!("{year:04}{month:02}{day:02}_{hour:02}{minute:02}{second:02}"),
    )
}

/// 将任意标签规范化为仅含 ASCII 字母数字、`-`、`_` 的安全片段（用于备份文件名）。
pub fn sanitize_tag_ascii(tag: &str) -> String {
    let filtered: String = tag
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = filtered.trim_matches('_');
    let mut out: String = trimmed.chars().take(32).collect();
    if out.is_empty() {
        out = "snapshot".to_string();
    }
    out
}

/// 将项目名等规范化为可安全用于文件名/ZIP 名的片段（保留中文等多语言字母数字）。
pub fn sanitize_file_component(input: &str, fallback: &str, max_chars: usize) -> String {
    let mut out = String::new();
    let mut last_underscore = false;
    for c in input.trim().chars() {
        if c.is_alphanumeric() || c == '-' || c == '_' {
            out.push(c);
            last_underscore = false;
        } else if !last_underscore {
            out.push('_');
            last_underscore = true;
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    let mut result: String = trimmed.chars().take(max_chars).collect();
    if result.is_empty() {
        result = fallback.to_string();
    }
    let lower = result.to_ascii_lowercase();
    let reserved = ["con", "prn", "aux", "nul", "com1", "com2", "lpt1", "lpt2"];
    if reserved.iter().any(|r| lower == *r) {
        result = format!("_{result}");
    }
    result
}

/// 对查询参数做最小化 UTF-8 百分号编码。
pub fn url_encode_component(input: &str) -> String {
    let mut out = String::new();
    for byte in input.as_bytes() {
        let b = *byte;
        let is_unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if is_unreserved {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// 将若干 (条目名, 内容) 打包为 ZIP 字节流（deflate 压缩，UTF-8 文件名）。
pub(crate) fn build_zip_bytes(files: &[(String, Vec<u8>)]) -> Result<Vec<u8>, String> {
    use zip::write::SimpleFileOptions;

    let cursor = Cursor::new(Vec::<u8>::new());
    let mut zip = zip::ZipWriter::new(cursor);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    for (name, data) in files {
        zip.start_file(name.as_str(), options)
            .map_err(|e| format!("写入 ZIP 条目 {name} 失败: {e}"))?;
        zip.write_all(data)
            .map_err(|e| format!("写入 ZIP 条目 {name} 内容失败: {e}"))?;
    }
    let cursor = zip.finish().map_err(|e| format!("生成 ZIP 失败: {e}"))?;
    Ok(cursor.into_inner())
}
