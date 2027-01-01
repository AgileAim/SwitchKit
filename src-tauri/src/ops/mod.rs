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

/// 标准 Base64 编码（自带实现，零额外依赖；用于文件上传/下载传输）。
pub fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// 标准 Base64 解码（忽略空白字符，严格校验非法字符与填充）。
pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut clean: Vec<u8> = Vec::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => 64,
            _ => return Err(format!("非法 Base64 字符: {}", b as char)),
        };
        clean.push(val);
    }
    if clean.len() % 4 != 0 {
        return Err("Base64 长度不是 4 的倍数".to_string());
    }
    let mut out = Vec::with_capacity(clean.len() / 4 * 3);
    for (i, chunk) in clean.chunks(4).enumerate() {
        let last = i + 1 == clean.len() / 4;
        let pad = chunk.iter().filter(|&&v| v == 64).count();
        if pad > 0 && !last {
            return Err("Base64 填充 '=' 仅允许出现在末尾".to_string());
        }
        if pad > 2 {
            return Err("Base64 填充过多".to_string());
        }
        let v0 = chunk[0];
        let v1 = chunk[1];
        if v0 == 64 || v1 == 64 {
            return Err("Base64 数据位置非法".to_string());
        }
        let v2 = if chunk[2] == 64 { 0 } else { chunk[2] };
        let v3 = if chunk[3] == 64 { 0 } else { chunk[3] };
        let n = ((v0 as u32) << 18) | ((v1 as u32) << 12) | ((v2 as u32) << 6) | v3 as u32;
        out.push(((n >> 16) & 0xFF) as u8);
        if chunk[2] != 64 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if chunk[3] != 64 {
            out.push((n & 0xFF) as u8);
        }
    }
    Ok(out)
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
