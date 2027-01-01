use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::discover::assert_readonly_cmd;
use crate::transport::SwitchTransport;
use crate::vendors::VendorPack;

pub const DEFAULT_CATEGORIES: [&str; 4] = ["ports", "poe", "mac_arp", "stp"];

fn default_vendor_id() -> String {
    "huawei_vrp".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthcheckRequest {
    #[serde(default = "default_vendor_id")]
    pub vendor_id: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub keyword: Option<String>,
    /// 界面语言（"zh-CN" 或 "en"）；"en" 时返回英文分类标题与异常说明。
    #[serde(default, alias = "uiLang")]
    pub lang: Option<String>,
}

impl Default for HealthcheckRequest {
    fn default() -> Self {
        Self {
            vendor_id: default_vendor_id(),
            categories: Vec::new(),
            keyword: None,
            lang: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SummaryCounts {
    pub critical: usize,
    pub warn: usize,
    pub ok: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthcheckFinding {
    pub severity: String,
    pub rule: String,
    pub category: String,
    pub command: String,
    pub line_number: usize,
    pub line: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthcheckSection {
    pub category: String,
    pub title: String,
    pub status: String,
    pub commands_run: Vec<String>,
    pub findings: Vec<HealthcheckFinding>,
    pub raw_output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeywordHit {
    pub category: String,
    pub command: String,
    pub line_number: usize,
    pub line: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthcheckReport {
    pub ok: bool,
    pub vendor_id: String,
    pub overall_status: String,
    pub summary_counts: SummaryCounts,
    pub sections: Vec<HealthcheckSection>,
    pub keyword_hits: Vec<KeywordHit>,
}

struct RulePattern {
    severity: &'static str,
    rule: &'static str,
    message: &'static str,
    regex: Regex,
}

fn rp(
    severity: &'static str,
    rule: &'static str,
    message: &'static str,
    pattern: &str,
) -> RulePattern {
    RulePattern {
        severity,
        rule,
        message,
        regex: Regex::new(pattern).expect("valid healthcheck rule regex"),
    }
}

fn critical_rules() -> &'static Vec<RulePattern> {
    static RULES: LazyLock<Vec<RulePattern>> = LazyLock::new(|| {
        vec![
            rp(
                "critical",
                "err_disable",
                "端口处于 err-disable / error-down 状态",
                r"(?i)err[-_ ]?disable[d]?|error[-_ ]?down",
            ),
            rp(
                "critical",
                "crc_fcs_errors",
                "检测到非零 CRC / FCS 错包",
                r"(?i)\b(?:crc|fcs)\b(?:\s+errors?)?\s*[:=]?\s*[1-9]\d*|\b[1-9]\d*\s*(?:crc|fcs)\b",
            ),
            rp(
                "critical",
                "poe_abnormal",
                "PoE 过载 / 过流 / 供电被拒绝",
                r"(?i)poe\s*overload|\boverload\b|over[-_ ]?current|power[-_ ]?den(?:y|ied)",
            ),
            rp(
                "critical",
                "loopback",
                "检测到环路（loopback detected / loopback error）",
                r"(?i)loopback[-_ ]?(?:detect(?:ed|ion)?|error)",
            ),
        ]
    });
    &RULES
}

fn warn_rules() -> &'static Vec<RulePattern> {
    static RULES: LazyLock<Vec<RulePattern>> = LazyLock::new(|| {
        vec![
            rp(
                "warn",
                "rx_power_low",
                "光模块收光功率偏低告警（rx power low）",
                r"(?i)rx[-_ ]?power[-_ ]?low|low\s+rx\s+power",
            ),
            rp(
                "warn",
                "stp_blocking",
                "STP 端口处于阻塞/丢弃状态（DISCARDING / BLOCKING / BLK）",
                r"(?i)\bdiscarding\b|\bblocking\b|\bblk\b",
            ),
            rp(
                "warn",
                "fan_or_temperature",
                "风扇或温度告警",
                r"(?i)\bfan\b[^\r\n]{0,20}(?:fault|fail|abnormal|error)|(?:fan|temperature|temp)[^\r\n]{0,12}(?:high|alarm|warning|abnormal|fault|over)",
            ),
            rp(
                "warn",
                "port_down",
                "端口处于 down / administratively down 状态",
                r"(?i)\bdown\b",
            ),
        ]
    });
    &RULES
}

fn is_separator_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return true;
    }
    trimmed
        .chars()
        .all(|c| c == '-' || c == '=' || c == '+' || c == '|' || c == ' ' || c == '_')
}

pub fn classify_line(line: &str) -> Option<(&'static str, &'static str, &'static str)> {
    if is_separator_line(line) {
        return None;
    }
    for rule in critical_rules() {
        if rule.regex.is_match(line) {
            return Some((rule.severity, rule.rule, rule.message));
        }
    }
    for rule in warn_rules() {
        if rule.regex.is_match(line) {
            return Some((rule.severity, rule.rule, rule.message));
        }
    }
    None
}

fn mac_token_regex() -> &'static Regex {
    static RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}\b|\b(?:[0-9a-f]{4}[-.]){2}[0-9a-f]{4}\b|\b[0-9a-f]{12}\b")
            .expect("valid mac regex")
    });
    &RE
}

fn normalize_hex(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn keyword_is_mac_like(keyword: &str) -> Option<String> {
    let trimmed = keyword.trim();
    if trimmed.len() < 4 {
        return None;
    }
    let only_mac_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_hexdigit() || c == ':' || c == '-' || c == '.');
    if !only_mac_chars {
        return None;
    }
    let norm = normalize_hex(trimmed);
    if norm.len() >= 4 {
        Some(norm)
    } else {
        None
    }
}

/// 关键字匹配：保留原字串大小写不敏感包含匹配，同时对十六进制 MAC 剥离 `:` / `-` / `.` 归一化比对。
pub fn keyword_matches(keyword: &str, line: &str) -> bool {
    let kw_trimmed = keyword.trim();
    if kw_trimmed.is_empty() {
        return false;
    }
    let kw_lower = kw_trimmed.to_lowercase();
    if line.to_lowercase().contains(&kw_lower) {
        return true;
    }
    if let Some(kw_norm) = keyword_is_mac_like(kw_trimmed) {
        for m in mac_token_regex().find_iter(line) {
            let token_norm = normalize_hex(m.as_str());
            if token_norm.contains(&kw_norm) {
                return true;
            }
        }
    }
    false
}

fn title_for(category: &str) -> &'static str {
    match category {
        "ports" => "端口状态体检",
        "poe" => "PoE 供电体检",
        "mac_arp" => "MAC/ARP 表体检",
        "stp" => "STP 生成树体检",
        _ => "其他体检",
    }
}

fn resolve_categories(input: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    if input.is_empty() {
        return Ok(DEFAULT_CATEGORIES.iter().map(|c| (*c).to_string()).collect());
    }
    for raw in input {
        let c = raw.trim().to_ascii_lowercase();
        if c.is_empty() {
            continue;
        }
        if c == "all" || c == "全部" {
            for d in DEFAULT_CATEGORIES {
                if !out.iter().any(|x| x == d) {
                    out.push(d.to_string());
                }
            }
            continue;
        }
        let canonical = match c.as_str() {
            "ports" | "port" | "interfaces" | "接口" => "ports",
            "poe" => "poe",
            "mac_arp" | "mac-arp" | "macarp" | "mac" | "arp" => "mac_arp",
            "stp" => "stp",
            _ => return Err(format!("不支持的体检分类: {}", raw.trim())),
        };
        if !out.iter().any(|x| x == canonical) {
            out.push(canonical.to_string());
        }
    }
    if out.is_empty() {
        return Ok(DEFAULT_CATEGORIES.iter().map(|c| (*c).to_string()).collect());
    }
    Ok(out)
}

fn fallback_command(vendor: &VendorPack, category: &str) -> String {
    let extra = |key: &str| -> Option<String> {
        vendor
            .commands
            .extra
            .get(key)
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };
    match category {
        "ports" => vendor.commands.show_interfaces.trim().to_string(),
        "poe" => extra("show_poe")
            .or_else(|| extra("show_power"))
            .unwrap_or_else(|| vendor.commands.show_interfaces.trim().to_string()),
        "mac_arp" => extra("show_mac")
            .or_else(|| extra("show_arp"))
            .unwrap_or_else(|| vendor.commands.show_vlan.trim().to_string()),
        "stp" => extra("show_stp").unwrap_or_else(|| vendor.commands.show_running.trim().to_string()),
        _ => String::new(),
    }
}

pub fn commands_for_category(vendor: &VendorPack, category: &str) -> Vec<String> {
    let hc = &vendor.healthcheck;
    let raw = match category {
        "ports" => hc.ports.clone(),
        "poe" => hc.poe.clone(),
        "mac_arp" => hc.mac_arp.clone(),
        "stp" => hc.stp.clone(),
        _ => Vec::new(),
    };
    let mut cmds: Vec<String> = raw
        .into_iter()
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    if cmds.is_empty() {
        let fallback = fallback_command(vendor, category);
        if !fallback.is_empty() {
            cmds.push(fallback);
        }
    }
    cmds
}

/// 只读体检主引擎：每条命令执行前强制通过只读护栏，自动分级并支持 MAC/IP 关键字归一化定位。
pub async fn run_healthcheck(
    transport: &mut dyn SwitchTransport,
    vendors: &[VendorPack],
    req: &HealthcheckRequest,
) -> Result<HealthcheckReport, String> {
    let vendor_id = if req.vendor_id.trim().is_empty() {
        default_vendor_id()
    } else {
        req.vendor_id.trim().to_string()
    };
    let vendor = vendors
        .iter()
        .find(|v| v.id == vendor_id)
        .ok_or_else(|| format!("未找到品牌方言: {vendor_id}"))?;
    let categories = resolve_categories(&req.categories)?;

    let mut plan: Vec<(String, Vec<String>)> = Vec::new();
    for cat in &categories {
        let cmds = commands_for_category(vendor, cat);
        for cmd in &cmds {
            if let Err(reason) = assert_readonly_cmd(cmd) {
                return Err(format!("只读护栏拦截体检命令 '{}': {}", cmd, reason));
            }
        }
        plan.push((cat.clone(), cmds));
    }

    let disable_cmd = {
        let primary = vendor.commands.disable_paging.trim();
        if !primary.is_empty() {
            primary.to_string()
        } else {
            vendor.paging.disable_cmd.trim().to_string()
        }
    };
    if !disable_cmd.is_empty() {
        if let Err(reason) = assert_readonly_cmd(&disable_cmd) {
            return Err(format!(
                "只读护栏拦截关闭分页命令 '{}': {}",
                disable_cmd, reason
            ));
        }
    }

    if !disable_cmd.is_empty() {
        let _ = transport.send_command(&disable_cmd).await;
    }

    let keyword = req
        .keyword
        .as_deref()
        .map(str::trim)
        .filter(|k| !k.is_empty());
    let en = req
        .lang
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase().starts_with("en"))
        .unwrap_or(false);

    let mut sections: Vec<HealthcheckSection> = Vec::new();
    let mut keyword_hits: Vec<KeywordHit> = Vec::new();
    let mut counts = SummaryCounts::default();

    for (category, cmds) in plan {
        let mut findings: Vec<HealthcheckFinding> = Vec::new();
        let mut raw_output = String::new();
        let mut commands_run: Vec<String> = Vec::new();

        for cmd in &cmds {
            if let Err(reason) = assert_readonly_cmd(cmd) {
                return Err(format!("只读护栏拦截体检命令 '{}': {}", cmd, reason));
            }
            let res = transport
                .send_command(cmd)
                .await
                .map_err(|e| format!("体检命令 '{}' 执行失败: {}", cmd, e))?;
            commands_run.push(cmd.clone());
            if !raw_output.is_empty() {
                raw_output.push_str("\r\n");
            }
            raw_output.push_str("$ ");
            raw_output.push_str(cmd);
            raw_output.push_str("\r\n");
            raw_output.push_str(&res.output);

            for (idx, raw_line) in res.output.lines().enumerate() {
                let line = raw_line.trim_end_matches('\r').trim();
                if line.is_empty() {
                    continue;
                }
                if let Some(kw) = keyword {
                    if keyword_matches(kw, line) {
                        keyword_hits.push(KeywordHit {
                            category: category.clone(),
                            command: cmd.clone(),
                            line_number: idx + 1,
                            line: line.to_string(),
                        });
                    }
                }
                if let Some((severity, rule, message)) = classify_line(line) {
                    findings.push(HealthcheckFinding {
                        severity: severity.to_string(),
                        rule: rule.to_string(),
                        category: category.clone(),
                        command: cmd.clone(),
                        line_number: idx + 1,
                        line: line.to_string(),
                        message: message.to_string(),
                    });
                }
            }
        }

        let status = if findings.iter().any(|f| f.severity == "critical") {
            "critical"
        } else if findings.iter().any(|f| f.severity == "warn") {
            "warn"
        } else {
            "ok"
        };
        match status {
            "critical" => counts.critical += 1,
            "warn" => counts.warn += 1,
            _ => counts.ok += 1,
        }
        if en {
            for f in &mut findings {
                f.message = match f.rule.as_str() {
                    "err_disable" => "Port is in err-disable / error-down state".to_string(),
                    "crc_fcs_errors" => "Non-zero CRC / FCS errors detected".to_string(),
                    "poe_abnormal" => "PoE overload / over-current / power denied".to_string(),
                    "loopback" => "Loopback detected (loopback detected / loopback error)".to_string(),
                    "rx_power_low" => "Optical module RX power low alarm".to_string(),
                    "stp_blocking" => "STP port is discarding/blocking (DISCARDING / BLOCKING / BLK)".to_string(),
                    "fan_or_temperature" => "Fan or temperature alarm".to_string(),
                    "port_down" => "Port is down / administratively down".to_string(),
                    _ => f.message.clone(),
                };
            }
        }
        sections.push(HealthcheckSection {
            category: category.clone(),
            title: if en {
                match category.as_str() {
                    "ports" => "Port Status Check",
                    "poe" => "PoE Power Check",
                    "mac_arp" => "MAC/ARP Table Check",
                    "stp" => "STP Spanning Tree Check",
                    _ => "Other Check",
                }
                .to_string()
            } else {
                title_for(&category).to_string()
            },
            status: status.to_string(),
            commands_run,
            findings,
            raw_output,
        });
    }

    let overall_status = if counts.critical > 0 {
        "critical"
    } else if counts.warn > 0 {
        "warn"
    } else {
        "ok"
    };

    Ok(HealthcheckReport {
        ok: true,
        vendor_id,
        overall_status: overall_status.to_string(),
        summary_counts: counts,
        sections,
        keyword_hits,
    })
}

/// 将最新体检报告写入 `<data_dir>/output/latest_healthcheck.json`，写入失败静默忽略。
pub fn persist_latest_healthcheck(data_dir: &Path, report: &HealthcheckReport) {
    let dir = crate::paths::output_dir(data_dir);
    let _ = fs::create_dir_all(&dir);
    if let Ok(text) = serde_json::to_string_pretty(report) {
        let _ = fs::write(dir.join("latest_healthcheck.json"), text.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths;
    use crate::transport::mock::MockTransport;
    use crate::vendors;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn load_vendors() -> Vec<VendorPack> {
        let res = vendors::load_vendors(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("root")
                .join("vendors"),
        );
        assert!(res.errors.is_empty(), "vendor load errors: {:?}", res.errors);
        res.vendors
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("switchkit_hc_test_{tag}_{nanos}"));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[tokio::test]
    async fn huawei_mock_healthcheck_grades_critical_and_warn_and_uses_readonly_guard() {
        let vendors = load_vendors();
        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let req = HealthcheckRequest {
            vendor_id: "huawei_vrp".to_string(),
            categories: vec![],
            keyword: None,
            lang: None,
        };
        let report = run_healthcheck(&mut mock, &vendors, &req).await.expect("healthcheck ok");
        assert!(report.ok);
        assert_eq!(report.vendor_id, "huawei_vrp");
        assert_eq!(report.overall_status, "critical");
        assert_eq!(report.sections.len(), 4);
        assert_eq!(
            report.summary_counts.critical + report.summary_counts.warn + report.summary_counts.ok,
            4
        );
        assert!(report.summary_counts.critical >= 1);
        assert!(report.summary_counts.warn >= 1);

        for section in &report.sections {
            assert!(!section.commands_run.is_empty(), "{} has no commands", section.category);
            for cmd in &section.commands_run {
                assert_readonly_cmd(cmd).unwrap_or_else(|e| panic!("non-readonly cmd {cmd}: {e}"));
            }
            assert!(!section.raw_output.is_empty());
        }
        for cmd in mock.sent_commands() {
            assert_readonly_cmd(cmd).unwrap_or_else(|e| panic!("sent non-readonly cmd {cmd}: {e}"));
        }

        let poe = report.sections.iter().find(|s| s.category == "poe").expect("poe section");
        assert_eq!(poe.status, "critical");
        assert!(poe
            .findings
            .iter()
            .any(|f| f.severity == "critical" && f.line.to_lowercase().contains("overload")));

        let ports = report.sections.iter().find(|s| s.category == "ports").expect("ports section");
        assert_eq!(ports.status, "critical");
        assert!(ports
            .findings
            .iter()
            .any(|f| f.severity == "critical" && f.line.to_lowercase().contains("error-down")));
        assert!(ports
            .findings
            .iter()
            .any(|f| f.severity == "warn" && f.rule == "port_down"));

        let stp = report.sections.iter().find(|s| s.category == "stp").expect("stp section");
        assert_eq!(stp.status, "warn");
        assert!(stp
            .findings
            .iter()
            .any(|f| f.severity == "warn" && f.line.contains("DISCARDING")));
    }

    #[tokio::test]
    async fn keyword_matches_cross_format_mac_and_ip() {
        let vendors = load_vendors();

        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let req = HealthcheckRequest {
            vendor_id: "huawei_vrp".to_string(),
            categories: vec!["mac_arp".to_string()],
            keyword: Some("00:E0:FC:12:34:56".to_string()),
            lang: None,
        };
        let report = run_healthcheck(&mut mock, &vendors, &req).await.expect("ok");
        assert_eq!(report.sections.len(), 1);
        assert!(!report.keyword_hits.is_empty(), "expected MAC keyword hits");
        assert!(report
            .keyword_hits
            .iter()
            .any(|h| h.line.contains("00e0-fc12-3456")));
        assert!(report.keyword_hits.iter().all(|h| h.category == "mac_arp"));

        let mut mock = MockTransport::from_name(Some("cisco_missing_activation"));
        let req = HealthcheckRequest {
            vendor_id: "cisco_ios".to_string(),
            categories: vec!["mac_arp".to_string()],
            keyword: Some("00e0-fc12-3456".to_string()),
            lang: None,
        };
        let report = run_healthcheck(&mut mock, &vendors, &req).await.expect("ok");
        assert!(report
            .keyword_hits
            .iter()
            .any(|h| h.line.contains("00e0.fc12.3456")), "should match dotted cisco mac");

        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let req = HealthcheckRequest {
            vendor_id: "huawei_vrp".to_string(),
            categories: vec!["mac_arp".to_string()],
            keyword: Some("192.168.10.88".to_string()),
            lang: None,
        };
        let report = run_healthcheck(&mut mock, &vendors, &req).await.expect("ok");
        assert!(report
            .keyword_hits
            .iter()
            .any(|h| h.line.contains("192.168.10.88")));

        assert!(keyword_matches("00:E0:FC:12:34:56", "mac 00e0.fc12.3456 vlan 10"));
        assert!(keyword_matches("192.168.10.88", "Internet 192.168.10.88 12 00e0.fc12.3456"));
        assert!(!keyword_matches("192.168.10.99", "Internet 192.168.10.88 12 00e0.fc12.3456"));
    }

    #[tokio::test]
    async fn guardrail_blocks_non_readonly_healthcheck_command_before_transport() {
        let vendors = load_vendors();
        let mut custom = vendors
            .iter()
            .find(|v| v.id == "huawei_vrp")
            .expect("huawei")
            .clone();
        custom.healthcheck.ports = vec!["display version".to_string(), "reboot".to_string()];
        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let req = HealthcheckRequest {
            vendor_id: "huawei_vrp".to_string(),
            categories: vec!["ports".to_string()],
            keyword: None,
            lang: None,
        };
        let err = run_healthcheck(&mut mock, &[custom], &req)
            .await
            .expect_err("must reject write command");
        assert!(err.contains("只读") || err.contains("拦截"), "unexpected: {err}");
        assert!(mock.sent_commands().is_empty(), "no command should reach transport");
    }

    #[tokio::test]
    async fn cisco_mock_healthcheck_detects_err_disabled_and_stp_blocking() {
        let vendors = load_vendors();
        let mut mock = MockTransport::from_name(Some("cisco_missing_activation"));
        let req = HealthcheckRequest {
            vendor_id: "cisco_ios".to_string(),
            categories: vec![],
            keyword: None,
            lang: None,
        };
        let report = run_healthcheck(&mut mock, &vendors, &req).await.expect("ok");
        assert_eq!(report.overall_status, "critical");
        let ports = report.sections.iter().find(|s| s.category == "ports").unwrap();
        assert!(ports
            .findings
            .iter()
            .any(|f| f.severity == "critical" && f.line.contains("err-disabled")));
        let stp = report.sections.iter().find(|s| s.category == "stp").unwrap();
        assert_eq!(stp.status, "warn");
        assert!(stp.findings.iter().any(|f| f.line.contains("BLK")));
        let poe = report.sections.iter().find(|s| s.category == "poe").unwrap();
        assert_eq!(poe.status, "critical");
        assert!(poe
            .findings
            .iter()
            .any(|f| f.severity == "critical" && f.line.contains("power-deny")));
    }

    #[tokio::test]
    async fn fallback_commands_when_healthcheck_group_empty_and_persist_latest() {
        let vendors = load_vendors();
        let mut custom = vendors
            .iter()
            .find(|v| v.id == "huawei_vrp")
            .expect("huawei")
            .clone();
        custom.healthcheck.poe = vec![];
        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let req = HealthcheckRequest {
            vendor_id: "huawei_vrp".to_string(),
            categories: vec!["poe".to_string()],
            keyword: None,
            lang: None,
        };
        // English locale returns localized section titles and finding messages.
        let en_req = HealthcheckRequest {
            vendor_id: "huawei_vrp".to_string(),
            categories: vec!["ports".to_string()],
            keyword: None,
            lang: Some("en".to_string()),
        };
        let en_mock = MockTransport::from_name(Some("huawei_two_phase"));
        let en_report = run_healthcheck(&mut { en_mock }, &vendors, &en_req).await.expect("en ok");
        assert_eq!(en_report.sections[0].title, "Port Status Check");
        assert!(en_report.sections[0]
            .findings
            .iter()
            .all(|f| !f.message.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))));
        assert!(en_report.sections[0]
            .findings
            .iter()
            .any(|f| f.message.contains("err-disable")));
        let report = run_healthcheck(&mut mock, &[custom], &req).await.expect("ok");
        assert_eq!(report.sections[0].commands_run, vec!["display interface brief".to_string()]);

        let dir = temp_dir("persist");
        persist_latest_healthcheck(&dir, &report);
        let saved = paths::output_dir(&dir).join("latest_healthcheck.json");
        let text = fs::read_to_string(&saved).expect("latest_healthcheck.json exists");
        let parsed: HealthcheckReport = serde_json::from_str(&text).expect("valid report json");
        assert_eq!(parsed.vendor_id, "huawei_vrp");
        let _ = fs::remove_dir_all(&dir);
    }
}
