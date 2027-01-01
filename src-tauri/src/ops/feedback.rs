use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use std::time::SystemTime;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{build_zip_bytes, format_timestamps, url_encode_component};
use crate::discover;
use crate::paths;

pub use super::ExportZipResult;

fn de_opt_text<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = Option::<Value>::deserialize(deserializer)?;
    Ok(v.and_then(|val| match val {
        Value::Null => None,
        Value::String(s) => Some(s),
        other => Some(other.to_string()),
    }))
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FeedbackRequest {
    #[serde(default, alias = "vendorHint", deserialize_with = "de_opt_text")]
    pub vendor_hint: Option<String>,
    #[serde(default, alias = "modelHint", deserialize_with = "de_opt_text")]
    pub model_hint: Option<String>,
    #[serde(default, alias = "issueNote", deserialize_with = "de_opt_text")]
    pub issue_note: Option<String>,
    #[serde(default, alias = "discoverLog", deserialize_with = "de_opt_text")]
    pub discover_log: Option<String>,
    #[serde(default, alias = "healthcheckLog", deserialize_with = "de_opt_text")]
    pub healthcheck_log: Option<String>,
    #[serde(default, alias = "unappliedLog", deserialize_with = "de_opt_text")]
    pub unapplied_log: Option<String>,
}

fn token_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"sk-[A-Za-z0-9_-]{12,}|(?i:Bearer)\s+\S+").expect("valid token regex")
    })
}

fn extra_secret_line_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(^|[^A-Za-z0-9_])(password|passwd|pwd|secret|community|pre-shared-key|api[_-]?key|api[_-]?secret|key-string|encryption-key|access[_-]?token|refresh[_-]?token|auth[_-]?token|token|authorization|x-api-key)([^A-Za-z0-9_]|$)",
        )
        .expect("valid secret line regex")
    })
}

/// 反馈包专用脱敏：先经统一 `sanitize_output`，再抹除 `sk-...` / `Bearer ...` 令牌与常见密钥字段行。
pub fn sanitize_for_feedback(input: &str) -> String {
    let masked = discover::sanitize_output(input);
    let tokens = token_regex()
        .replace_all(&masked, "<REDACTED_TOKEN>")
        .to_string();
    tokens
        .lines()
        .map(|line| {
            if extra_secret_line_regex().is_match(line) {
                "<REDACTED_SECRET>"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn non_empty(v: &Option<String>) -> Option<&str> {
    v.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

fn read_output_text(output_dir: &Path, names: &[&str]) -> Option<String> {
    for name in names {
        if let Ok(text) = fs::read_to_string(output_dir.join(name)) {
            if !text.trim().is_empty() {
                return Some(text);
            }
        }
    }
    None
}

fn load_json_file(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Value>(&text).ok()
}

/// 导出可直接提交给开发者的脱敏反馈包（discover / healthcheck / unapplied 日志 + 元信息）。
pub fn export_feedback_zip(
    data_dir: &Path,
    req: &FeedbackRequest,
) -> Result<ExportZipResult, String> {
    let output = paths::output_dir(data_dir);

    let discover_raw = non_empty(&req.discover_log)
        .map(str::to_string)
        .or_else(|| read_output_text(&output, &["latest_discover.json"]))
        .unwrap_or_else(|| "（未提供设备摸底日志，output/latest_discover.json 也不存在）\n".to_string());

    let healthcheck_raw = non_empty(&req.healthcheck_log)
        .map(str::to_string)
        .or_else(|| read_output_text(&output, &["latest_healthcheck.json"]))
        .unwrap_or_else(|| "（未提供只读体检日志，output/latest_healthcheck.json 也不存在）\n".to_string());

    let unapplied_raw = non_empty(&req.unapplied_log)
        .map(str::to_string)
        .or_else(|| read_output_text(&output, &["latest_unapplied.txt", "latest_verify.json"]))
        .or_else(|| {
            let apply_val = load_json_file(&output.join("latest_apply.json"))?;
            let verify = apply_val.get("verify_report").cloned().unwrap_or(apply_val);
            serde_json::to_string_pretty(&verify).ok()
        })
        .unwrap_or_else(|| {
            "（未提供未生效/核验日志，output/ 下也无最近核验缓存）\n".to_string()
        });

    let discover_sanitized = sanitize_for_feedback(&discover_raw);
    let healthcheck_sanitized = sanitize_for_feedback(&healthcheck_raw);
    let unapplied_sanitized = sanitize_for_feedback(&unapplied_raw);

    let vendor_hint = sanitize_for_feedback(non_empty(&req.vendor_hint).unwrap_or(""));
    let model_hint = sanitize_for_feedback(non_empty(&req.model_hint).unwrap_or(""));
    let issue_note = sanitize_for_feedback(non_empty(&req.issue_note).unwrap_or(""));

    let now = SystemTime::now();
    let (_date, stamp) = format_timestamps(now);
    let file_name = format!("SwitchKit_Feedback_{stamp}.zip");

    let meta = json!({
        "tool": "SwitchKit v2",
        "version": env!("CARGO_PKG_VERSION"),
        "generated_at_utc": stamp,
        "vendor_hint": vendor_hint,
        "model_hint": model_hint,
        "issue_note": issue_note,
        "files": {
            "discover": "01_discover_sanitized.txt",
            "healthcheck": "02_healthcheck_sanitized.txt",
            "unapplied": "03_unapplied_sanitized.txt"
        },
        "sanitize_notice": "本反馈包内全部文本已强制脱敏：密码/密钥字段、IPv4、MAC、序列号以及 sk- / Bearer 令牌均已替换为占位符。"
    });
    let meta_text = serde_json::to_string_pretty(&meta)
        .map_err(|e| format!("序列化反馈元信息失败: {e}"))?;

    let files: Vec<(String, Vec<u8>)> = vec![
        ("00_meta.json".to_string(), meta_text.into_bytes()),
        (
            "01_discover_sanitized.txt".to_string(),
            discover_sanitized.into_bytes(),
        ),
        (
            "02_healthcheck_sanitized.txt".to_string(),
            healthcheck_sanitized.into_bytes(),
        ),
        (
            "03_unapplied_sanitized.txt".to_string(),
            unapplied_sanitized.into_bytes(),
        ),
    ];

    let entries: Vec<String> = files.iter().map(|(name, _)| name.clone()).collect();
    let bytes = build_zip_bytes(&files)?;

    let feedback_dir = output.join("feedback");
    fs::create_dir_all(&feedback_dir)
        .map_err(|e| format!("创建反馈包输出目录失败: {e}"))?;
    let zip_path = feedback_dir.join(&file_name);
    fs::write(&zip_path, &bytes).map_err(|e| format!("写入反馈包 {file_name} 失败: {e}"))?;

    let download_url = format!(
        "/api/download?kind=feedback&file={}",
        url_encode_component(&file_name)
    );

    Ok(ExportZipResult {
        ok: true,
        file_name: file_name.clone(),
        rel_path: format!("output/feedback/{file_name}"),
        size_bytes: bytes.len() as u64,
        entries,
        download_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Read};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};
    use zip::ZipArchive;

    fn temp_data_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("switchkit_feedback_test_{tag}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn collect_zip_texts(path: &Path) -> Vec<(String, String)> {
        let bytes = fs::read(path).expect("read zip");
        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("valid zip");
        let mut out = Vec::new();
        for i in 0..archive.len() {
            let mut file = archive.by_index(i).expect("entry");
            let name = file.name().expect("valid zip entry name").into_owned();
            let mut text = String::new();
            file.read_to_string(&mut text).expect("utf8 entry");
            out.push((name, text));
        }
        out
    }

    #[test]
    fn feedback_zip_sanitizes_all_sensitive_content() {
        let dir = temp_data_dir("sanitize");
        let dummy_sk = format!("sk-{}", "TEST_DUMMY_PLACEHOLDER");
        let dummy_bearer = format!("Bearer {}", "TEST_DUMMY_PLACEHOLDER");

        let discover_log = format!(
            "sysname SW1\npassword Switch@2027\nSN: IND202701018899\nMAC 00e0-fc12-3456\nip 192.168.10.88\nAuthorization: {dummy_bearer}\napi_key = {dummy_sk}\n"
        );
        let healthcheck_log = format!(
            "display arp\n192.168.10.88 00e0-fc12-3456\nkey: {}\nMAC 00:e0:fc:12:34:56\n",
            dummy_sk
        );
        let unapplied_log = format!(
            "prompt [~SW]\nSN=ABC123456789\n{}=? raw\n{}\n",
            dummy_sk, dummy_bearer
        );

        let req = FeedbackRequest {
            vendor_hint: Some("huawei_vrp".to_string()),
            model_hint: Some("S5735 model, ip 192.168.99.10".to_string()),
            issue_note: Some(format!(
                "现场遇到两阶段未提交，密码 password Switch@2027，令牌 {dummy_sk}，联系 192.168.10.88"
            )),
            discover_log: Some(discover_log),
            healthcheck_log: Some(healthcheck_log),
            unapplied_log: Some(unapplied_log),
        };

        let res = export_feedback_zip(&dir, &req).expect("export ok");
        assert!(res.ok);
        assert!(res.file_name.starts_with("SwitchKit_Feedback_"));
        assert!(res.file_name.ends_with(".zip"));
        assert_eq!(res.rel_path, format!("output/feedback/{}", res.file_name));
        assert!(res
            .download_url
            .starts_with("/api/download?kind=feedback&file="));
        assert_eq!(
            res.entries,
            vec![
                "00_meta.json",
                "01_discover_sanitized.txt",
                "02_healthcheck_sanitized.txt",
                "03_unapplied_sanitized.txt"
            ]
        );

        let zip_path = paths::output_dir(&dir).join("feedback").join(&res.file_name);
        let entries = collect_zip_texts(&zip_path);
        let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
        assert!(names.contains(&"00_meta.json"));
        assert!(names.contains(&"01_discover_sanitized.txt"));
        assert!(names.contains(&"02_healthcheck_sanitized.txt"));
        assert!(names.contains(&"03_unapplied_sanitized.txt"));

        let all_text: String = entries
            .iter()
            .map(|(n, t)| format!("{n}\n{t}\n"))
            .collect::<Vec<_>>()
            .join("\n");

        for raw in [
            "Switch@2027",
            "IND202701018899",
            "00e0-fc12-3456",
            "00:e0:fc:12:34:56",
            "192.168.10.88",
            "192.168.99.10",
            "ABC123456789",
            dummy_sk.as_str(),
            dummy_bearer.as_str(),
            "TEST_DUMMY_PLACEHOLDER",
        ] {
            assert!(
                !all_text.contains(raw),
                "sensitive value leaked into feedback zip: {raw}"
            );
        }

        assert!(all_text.contains("<REDACTED_SECRET>"));
        assert!(all_text.contains("<REDACTED_IP>"));
        assert!(all_text.contains("<REDACTED_MAC>"));
        assert!(all_text.contains("<REDACTED_SN>"));
        assert!(all_text.contains("<REDACTED_TOKEN>"));

        let meta_text = &entries
            .iter()
            .find(|(n, _)| n == "00_meta.json")
            .expect("meta present")
            .1;
        let meta: Value = serde_json::from_str(meta_text).expect("meta is valid json");
        assert_eq!(meta["tool"], "SwitchKit v2");
        assert_eq!(meta["vendor_hint"], "huawei_vrp");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn feedback_zip_falls_back_to_cached_output_logs() {
        let dir = temp_data_dir("fallback");
        let out = paths::output_dir(&dir);
        fs::create_dir_all(&out).unwrap();
        let dummy_sk = format!("sk-{}", "TEST_DUMMY_PLACEHOLDER");
        fs::write(
            out.join("latest_discover.json"),
            format!(
                "{{\"detected_vendor_id\":\"huawei_vrp\",\"ip\":\"192.168.10.88\",\"note\":\"{dummy_sk}\"}}"
            ),
        )
        .unwrap();
        fs::write(
            out.join("latest_healthcheck.json"),
            "{\"overall_status\":\"warn\",\"raw\":\"SN: IND202701018899 00e0-fc12-3456\"}".to_string(),
        )
        .unwrap();
        fs::write(
            out.join("latest_apply.json"),
            json!({
                "ok": true,
                "verify_report": {
                    "all_effective": false,
                    "missing_items": [{ "command": "vlan 200", "raw_output": "password Switch@2027" }]
                }
            })
            .to_string(),
        )
        .unwrap();

        let res = export_feedback_zip(&dir, &FeedbackRequest::default()).expect("export ok");
        let zip_path = paths::output_dir(&dir).join("feedback").join(&res.file_name);
        let entries = collect_zip_texts(&zip_path);
        let all_text: String = entries.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join("\n");
        assert!(all_text.contains("huawei_vrp"));
        assert!(all_text.contains("<REDACTED_IP>"));
        assert!(all_text.contains("<REDACTED_TOKEN>"));
        assert!(all_text.contains("<REDACTED_SN>"));
        assert!(all_text.contains("<REDACTED_MAC>"));
        assert!(!all_text.contains("192.168.10.88"));
        assert!(!all_text.contains(dummy_sk.as_str()));
        assert!(!all_text.contains("IND202701018899"));
        assert!(!all_text.contains("00e0-fc12-3456"));
        assert!(!all_text.contains("Switch@2027"));
        assert!(!all_text.contains("TEST_DUMMY_PLACEHOLDER"));

        let _ = fs::remove_dir_all(&dir);
    }
}
