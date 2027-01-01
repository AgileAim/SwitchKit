use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::transport::{detect_prompt, SwitchTransport};
use crate::vendors::VendorPack;

const BLACKLIST_WORDS: &[&str] = &[
    "sys",
    "system-view",
    "conf",
    "configure",
    "config",
    "reboot",
    "reload",
    "reset",
    "delete",
    "del",
    "rmdir",
    "remove",
    "undo",
    "no",
    "erase",
    "format",
    "write",
    "save",
    "commit",
    "copy",
    "rename",
    "move",
    "mkdir",
    "shutdown",
    "shut",
    "upgrade",
    "boot",
    "startup",
    "password",
    "secret",
    "aaa",
    "local-user",
    "username",
    "clear",
    "debug",
    "debugging",
    "activate",
    "apply",
    "enable",
    "quit",
    "exit",
    "return",
    "end",
];

fn tokenize_command(lower: &str) -> Vec<String> {
    lower
        .split(|c: char| c.is_whitespace() || c == '|' || c == ',' || c == '<' || c == '>')
        .map(|tok| {
            tok.trim_matches(|c: char| {
                !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' || c == '?')
            })
            .to_string()
        })
        .filter(|tok| !tok.is_empty())
        .collect()
}

/// 只读命令硬护栏：白名单 + 黑名单双闸，拒绝写操作、配置视图、破坏性命令及命令拼接/换行注入。
pub fn assert_readonly_cmd(cmd: &str) -> Result<(), String> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return Err("命令为空，拒绝执行".to_string());
    }
    for bad in ["\n", "\r", ";", "&&", "||", "`"] {
        if trimmed.contains(bad) {
            return Err(format!(
                "检测到命令拼接或换行注入字符 '{}'，已硬拦截",
                bad.escape_default()
            ));
        }
    }

    let lower = trimmed.to_ascii_lowercase();
    let tokens = tokenize_command(&lower);
    if tokens.is_empty() {
        return Err(format!("命令 '{}' 无法解析出有效词元，已拦截", trimmed));
    }

    for token in &tokens {
        for banned in BLACKLIST_WORDS {
            if token == banned || token.starts_with(banned) {
                return Err(format!(
                    "命中写操作/危险词元 '{}'（词元 '{}'，命令 '{}'），已由只读护栏硬拦截",
                    banned, token, trimmed
                ));
            }
        }
    }

    let normalized = tokens.join(" ");
    let exact_allowed = [
        "?",
        "help",
        "display ?",
        "show ?",
        "screen-length 0 temporary",
        "screen-length disable",
        "terminal length 0",
    ];
    if exact_allowed.iter().any(|allowed| *allowed == normalized) {
        return Ok(());
    }
    if (normalized.starts_with("display ") || normalized.starts_with("show ")) && tokens.len() >= 2 {
        return Ok(());
    }

    Err(format!(
        "命令 '{}' 不在只读白名单内（仅允许 ? / help / display / show / 临时关分页命令）",
        trimmed
    ))
}

/// 抹除文本中的敏感信息：密码/密钥/团体字行、IPv4、序列号、MAC 地址。
pub fn sanitize_output(input: &str) -> String {
    let secret_re = Regex::new(
        r"(?i)(^|\s)(password|secret|community|pre-shared-key|api-key|key-string|encryption-key)(\s|$|:)",
    )
    .expect("valid secret regex");
    let line_secret_replaced: Vec<String> = input
        .lines()
        .map(|line| {
            if secret_re.is_match(line) {
                "<REDACTED_SECRET>".to_string()
            } else {
                line.to_string()
            }
        })
        .collect();
    let mut out = line_secret_replaced.join("\n");

    let mac_re = Regex::new(
        r"(?i)\b(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}\b|\b(?:[0-9a-f]{4}[-.]){2}[0-9a-f]{4}\b",
    )
    .expect("valid mac regex");
    out = mac_re.replace_all(&out, "<REDACTED_MAC>").to_string();

    let ip_re = Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").expect("valid ip regex");
    out = ip_re.replace_all(&out, "<REDACTED_IP>").to_string();

    let sn_re = Regex::new(
        r"(?i)\b(SN|ESN|Serial\s+Number|Serial\s+No\.?)\s*([:=])\s*([A-Za-z0-9._\-]+)",
    )
    .expect("valid sn regex");
    out = sn_re
        .replace_all(&out, |caps: &regex::Captures<'_>| {
            format!("{}{} <REDACTED_SN>", &caps[1], &caps[2])
        })
        .to_string();

    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoverStep {
    pub command: String,
    pub recognized: bool,
    pub output: String,
    pub prompt_after: Option<String>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoverReport {
    pub detected_vendor_id: Option<String>,
    pub cli_family: Option<String>,
    pub prompt: Option<String>,
    pub hostname: Option<String>,
    pub model_hint: Option<String>,
    pub version_summary: Option<String>,
    pub interfaces_preview: Vec<String>,
    pub vlans_preview: Vec<String>,
    pub steps: Vec<DiscoverStep>,
    /// 最近采集到的设备运行配置文本（用于一键导出 .cfg / .txt）。
    #[serde(default)]
    pub config_text: Option<String>,
    /// 采集运行配置所使用的只读命令。
    #[serde(default)]
    pub config_command: Option<String>,
}

fn is_unrecognized_output(output: &str) -> bool {
    let lower = output.to_ascii_lowercase();
    [
        "unrecognized command",
        "unrecognized",
        "% invalid input",
        "invalid input",
        "invalid command",
        "unknown command",
        "incomplete command",
        "ambiguous command",
        "wrong parameter",
        "too many parameters",
        "command not found",
    ]
    .iter()
    .any(|key| lower.contains(key))
}

fn hostname_from_prompt(prompt: &str) -> Option<String> {
    let p = prompt.trim();
    if p.is_empty() {
        return None;
    }
    let inner = if (p.starts_with('<') && p.ends_with('>')) || (p.starts_with('[') && p.ends_with(']')) {
        p[1..p.len() - 1].trim_start_matches(['~', '*']).trim()
    } else {
        let trimmed = p.trim_end_matches(['>', '#']);
        match trimmed.find('(') {
            Some(idx) => &trimmed[..idx],
            None => trimmed,
        }
    };
    if inner.is_empty() {
        None
    } else {
        Some(inner.to_string())
    }
}

fn hostname_from_config(text: &str) -> Option<String> {
    let re = Regex::new(r"(?im)^\s*(?:sysname|hostname)\s+(\S+)").ok()?;
    re.captures(text).map(|c| c[1].to_string())
}

fn extract_model_hint(text: &str) -> Option<String> {
    let explicit = Regex::new(
        r"(?i)\b(?:model|product\s+name|device\s+model|hardware\s+model)\s*[:=]?\s*([A-Za-z0-9][A-Za-z0-9\-/_]{1,40})",
    )
    .ok()?;
    if let Some(caps) = explicit.captures(text) {
        return Some(caps[1].to_string());
    }
    if let Ok(re) = Regex::new(r"VRP \(R\) software, Version [\d.]+ \(([A-Za-z0-9\-]+)\s+V") {
        if let Some(caps) = re.captures(text) {
            return Some(caps[1].to_string());
        }
    }
    if let Ok(re) = Regex::new(
        r"(?i)\bHUAWEI\s+([A-Za-z0-9\-/_]*\d[A-Za-z0-9\-/_]*)\s+Routing",
    ) {
        if let Some(caps) = re.captures(text) {
            return Some(caps[1].to_string());
        }
    }
    if let Ok(re) = Regex::new(r"(?i)\bcisco\s+([A-Za-z0-9][A-Za-z0-9\-/]{2,40})\s+\(") {
        if let Some(caps) = re.captures(text) {
            return Some(caps[1].to_string());
        }
    }
    if let Ok(re) = Regex::new(r"\b([A-Z]{2,5}-?[A-Z0-9]{2,}(?:-[A-Z0-9]+)+)\b") {
        if let Some(caps) = re.captures(text) {
            return Some(caps[1].to_string());
        }
    }
    None
}

fn extract_interface_preview(output: &str) -> Vec<String> {
    let port_re = Regex::new(
        r"(?i)(gigabitethernet|fastethernet|ethernet|xge|10ge|vlanif|ge\d|gi\d|eth\d|te\d|fa\d|\bGE\d|\bVlan\d)",
    )
    .expect("valid port regex");
    let mut out = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("interface ") || lower.starts_with("port ") {
            continue;
        }
        if lower.contains("phy:") || lower.contains("administratively down:") {
            continue;
        }
        if port_re.is_match(trimmed) {
            out.push(trimmed.to_string());
            if out.len() >= 12 {
                break;
            }
        }
    }
    out
}

fn extract_vlan_preview(output: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(first) = parts.next() else { continue };
        if parts.next().is_none() {
            continue;
        }
        if first.chars().all(|c| c.is_ascii_digit()) && first.len() <= 4 {
            out.push(trimmed.to_string());
            if out.len() >= 12 {
                break;
            }
        }
    }
    out
}

fn detect_vendor<'a>(vendors: &'a [VendorPack], recognized_text: &str) -> Option<&'a VendorPack> {
    let lower = recognized_text.to_ascii_lowercase();
    let signatures: &[(&str, &[&str])] = &[
        ("huawei_vrp", &["huawei versatile routing", "huawei", "vrp (r) software"]),
        ("h3c_comware", &["h3c", "comware"]),
        ("ruijie_os", &["ruijie", "rgos"]),
        ("tplink_jetstream", &["tp-link", "jetstream"]),
        ("zte_ros", &["zxr10", "zte-ros", "zte tech"]),
        ("maipu_os", &["maipu"]),
        ("cisco_ios", &["cisco ios", "cisco systems", "cisco "]),
    ];
    for (id, keys) in signatures {
        if let Some(vendor) = vendors.iter().find(|v| v.id == *id) {
            if keys.iter().any(|k| lower.contains(k)) {
                return Some(vendor);
            }
        }
    }
    vendors.iter().find(|v| v.id == "generic_cli")
}

fn extract_version_summary(version_output: &str) -> Option<String> {
    let lines: Vec<&str> = version_output
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !is_unrecognized_output(l))
        .take(4)
        .collect();
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

/// 冷门机只读探测：所有命令发送前强制通过 `assert_readonly_cmd` 硬护栏，输出结构化报告。
pub async fn discover_device(
    transport: &mut dyn SwitchTransport,
    vendors: &[VendorPack],
    extra_readonly_cmds: &[String],
    sanitize: bool,
) -> Result<DiscoverReport, String> {
    for cmd in extra_readonly_cmds {
        if let Err(reason) = assert_readonly_cmd(cmd) {
            return Err(format!("只读护栏拦截额外探测命令 '{}': {}", cmd, reason));
        }
    }

    let mut commands: Vec<String> = vec![
        "?".to_string(),
        "help".to_string(),
        "screen-length 0 temporary".to_string(),
        "screen-length disable".to_string(),
        "terminal length 0".to_string(),
        "display version".to_string(),
        "show version".to_string(),
        "display interface brief".to_string(),
        "show interface status".to_string(),
        "show ip interface brief".to_string(),
        "display vlan".to_string(),
        "show vlan brief".to_string(),
        "display current-configuration".to_string(),
        "show running-config".to_string(),
    ];
    let mut seen: Vec<String> = commands.iter().map(|c| c.to_ascii_lowercase()).collect();
    for cmd in extra_readonly_cmds {
        let trimmed = cmd.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if !seen.contains(&lower) {
            seen.push(lower);
            commands.push(trimmed.to_string());
        }
    }

    for cmd in &commands {
        if let Err(reason) = assert_readonly_cmd(cmd) {
            return Err(format!("只读护栏拦截探测命令 '{}': {}", cmd, reason));
        }
    }

    let mut prompt = transport
        .probe_prompt()
        .await
        .ok()
        .flatten()
        .or_else(|| transport.current_prompt());

    let mut steps: Vec<DiscoverStep> = Vec::new();
    let mut recognized_outputs: Vec<(String, String)> = Vec::new();

    for cmd in &commands {
        if let Err(reason) = assert_readonly_cmd(cmd) {
            return Err(format!("只读护栏拦截探测命令 '{}': {}", cmd, reason));
        }
        let res = transport
            .send_command(cmd)
            .await
            .map_err(|e| format!("探测命令 '{}' 执行失败: {}", cmd, e))?;
        if let Some(p) = &res.prompt_after {
            prompt = Some(p.clone());
        }
        let recognized = !is_unrecognized_output(&res.output);
        let report_output = if sanitize {
            sanitize_output(&res.output)
        } else {
            res.output.clone()
        };
        steps.push(DiscoverStep {
            command: cmd.clone(),
            recognized,
            output: report_output,
            prompt_after: res.prompt_after.clone(),
            duration_ms: res.duration_ms,
        });
        if recognized {
            recognized_outputs.push((cmd.clone(), res.output));
        }
    }

    let recognized_text = recognized_outputs
        .iter()
        .map(|(_, out)| out.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    let vendor = detect_vendor(vendors, &recognized_text);
    let detected_vendor_id = vendor.map(|v| v.id.clone());
    let cli_family = vendor.map(|v| v.cli_family.clone()).or_else(|| {
        let show_ok = recognized_outputs.iter().any(|(c, _)| {
            c.trim_start().to_ascii_lowercase().starts_with("show ")
        }) && !recognized_outputs.is_empty();
        let display_ok = recognized_outputs.iter().any(|(c, _)| {
            c.trim_start().to_ascii_lowercase().starts_with("display ")
        });
        match (show_ok, display_ok) {
            (true, false) => Some("cisco".to_string()),
            (false, true) => Some("huawei".to_string()),
            _ => None,
        }
    });

    let final_prompt = prompt.clone().or_else(|| detect_prompt(&recognized_text));
    let hostname = final_prompt
        .as_deref()
        .and_then(hostname_from_prompt)
        .or_else(|| hostname_from_config(&recognized_text));

    let version_raw = recognized_outputs
        .iter()
        .rev()
        .find(|(cmd, _)| cmd.to_ascii_lowercase().contains("version"))
        .map(|(_, out)| out.clone());
    let model_hint = version_raw
        .as_deref()
        .and_then(extract_model_hint)
        .or_else(|| extract_model_hint(&recognized_text));
    let version_summary = version_raw.as_deref().and_then(extract_version_summary);

    let interfaces_raw = recognized_outputs
        .iter()
        .find(|(cmd, _)| {
            let lower = cmd.to_ascii_lowercase();
            lower.contains("interface") && (lower.contains("brief") || lower.contains("status") || lower.contains("ip interface"))
        })
        .map(|(_, out)| extract_interface_preview(out))
        .unwrap_or_default();

    let vlans_raw = recognized_outputs
        .iter()
        .find(|(cmd, _)| cmd.to_ascii_lowercase().contains("vlan"))
        .map(|(_, out)| extract_vlan_preview(out))
        .unwrap_or_default();

    let config_pair = recognized_outputs
        .iter()
        .rev()
        .find(|(cmd, out)| {
            let c = cmd.trim().to_ascii_lowercase();
            (c == "display current-configuration" || c == "show running-config")
                && !out.trim().is_empty()
        })
        .map(|(cmd, out)| (cmd.trim().to_string(), out.clone()));

    let maybe_sanitize = |s: String| -> String {
        if sanitize {
            sanitize_output(&s)
        } else {
            s
        }
    };
    let maybe_sanitize_opt = |s: Option<String>| -> Option<String> {
        s.map(|v| maybe_sanitize(v))
    };

    Ok(DiscoverReport {
        detected_vendor_id,
        cli_family,
        prompt: final_prompt,
        hostname,
        model_hint: maybe_sanitize_opt(model_hint),
        version_summary: maybe_sanitize_opt(version_summary),
        interfaces_preview: interfaces_raw.into_iter().map(maybe_sanitize).collect(),
        vlans_preview: vlans_raw.into_iter().map(maybe_sanitize).collect(),
        // 导出用的运行配置保留原始文本（展示用 steps 仍按 sanitize 脱敏），
        // 与既有 latest_apply.json 的 before_cfg / after_cfg 行为保持一致。
        config_text: config_pair.as_ref().map(|(_, out)| out.clone()),
        config_command: config_pair.map(|(cmd, _)| cmd),
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::mock::MockTransport;
    use crate::vendors;

    #[test]
    fn readonly_guard_allows_safe_commands() {
        for cmd in [
            "?",
            "help",
            "display ?",
            "show ?",
            "display version",
            "display current-configuration",
            "display interface brief",
            "display vlan",
            "display arp",
            "display stp brief",
            "display lldp neighbor brief",
            "show version",
            "show running-config",
            "show ip interface brief",
            "show interface status",
            "show vlan brief",
            "show mac address-table",
            "show spanning-tree",
            "show power inline",
            "show lldp neighbors",
            "screen-length 0 temporary",
            "screen-length disable",
            "terminal length 0",
            "  display   version  ",
        ] {
            assert!(assert_readonly_cmd(cmd).is_ok(), "should allow: {cmd}");
        }
    }

    #[test]
    fn readonly_guard_blocks_dangerous_commands_and_injection() {
        for cmd in [
            "sys",
            "system-view",
            "conf t",
            "configure terminal",
            "reboot",
            "reset saved-configuration",
            "delete flash:/config.cfg",
            "undo vlan 10",
            "no shutdown",
            "erase startup-config",
            "format flash:",
            "reload",
            "shutdown",
            "write memory",
            "save",
            "commit",
            "display version; reboot",
            "display version\nreboot",
            "display version && reboot",
            "display version || reboot",
            "display version `reboot`",
            "display version | include X; delete",
            "",
            "   ",
            "enable",
            "clear counters",
            "debugging",
            "username admin password cipher x",
            "",
        ] {
            assert!(assert_readonly_cmd(cmd).is_err(), "should block: {:?}", cmd);
        }
        let err = assert_readonly_cmd("system-view").unwrap_err();
        assert!(err.contains("拦截"), "error should explain block: {err}");
    }

    #[test]
    fn sanitize_masks_secrets_ip_sn_mac() {
        let raw = "Model: TP-IND-24G-POE\n\
Management IP: 192.168.88.254\n\
SN: IND202701018899\n\
Serial Number: IND202701018899\n\
MAC Address: 00:1A:2B:3C:4D:5E\n\
mac2 aabb-ccdd-eeff\n\
mac3 0011.2233.4455\n\
username admin password cipher Swk@2027\n\
snmp-server community public RO\n\
set pre-shared-key MyPSK123\n\
api-key: secret-value-abc\n";
        let masked = sanitize_output(raw);
        assert!(!masked.contains("192.168.88.254"));
        assert!(!masked.contains("IND202701018899"));
        assert!(!masked.contains("00:1A:2B:3C:4D:5E"));
        assert!(!masked.contains("aabb-ccdd-eeff"));
        assert!(!masked.contains("0011.2233.4455"));
        assert!(!masked.contains("Swk@2027"));
        assert!(!masked.contains("public RO"));
        assert!(!masked.contains("MyPSK123"));
        assert!(!masked.contains("secret-value-abc"));
        assert!(masked.contains("<REDACTED_SECRET>"));
        assert!(masked.contains("<REDACTED_IP>"));
        assert!(masked.contains("SN: <REDACTED_SN>"));
        assert!(masked.contains("Serial Number: <REDACTED_SN>"));
        assert!(masked.contains("<REDACTED_MAC>"));
    }

    #[tokio::test]
    async fn discover_huawei_mock_handles_paging_and_identifies_device() {
        let res = vendors::load_vendors(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("root")
                .join("vendors"),
        );
        let mut t = MockTransport::from_name(Some("huawei_two_phase"));
        let report = discover_device(&mut t, &res.vendors, &[], false)
            .await
            .expect("discover should succeed");
        assert_eq!(report.detected_vendor_id.as_deref(), Some("huawei_vrp"));
        assert_eq!(report.cli_family.as_deref(), Some("huawei"));
        assert_eq!(report.hostname.as_deref(), Some("HW-CORE-01"));
        assert!(report.model_hint.as_deref().unwrap_or("").contains("S5735"));
        assert!(report.version_summary.as_deref().unwrap_or("").contains("VRP"));
        assert!(!report.interfaces_preview.is_empty());
        assert!(report.interfaces_preview.iter().any(|l| l.contains("GigabitEthernet")));
        assert!(!report.vlans_preview.is_empty());
        assert!(report.vlans_preview.iter().any(|l| l.trim_start().starts_with("10 ")));
        assert!(report.steps.len() >= 12);
        for step in &report.steps {
            assert!(assert_readonly_cmd(&step.command).is_ok());
        }
        assert!(t.sent_commands().iter().all(|c| assert_readonly_cmd(c).is_ok()));
        // 自动翻页测试：分页关闭前直接抓大表也不应残留分页符
        for step in &report.steps {
            assert!(!step.output.contains("---- More ----"));
        }
    }

    #[tokio::test]
    async fn discover_cold_switch_sanitizes_sensitive_fields() {
        let res = vendors::load_vendors(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("root")
                .join("vendors"),
        );
        let mut t = MockTransport::from_name(Some("unknown_cold_switch"));
        let report = discover_device(&mut t, &res.vendors, &["show arp".to_string()], true)
            .await
            .expect("discover should succeed");
        assert_eq!(report.detected_vendor_id.as_deref(), Some("generic_cli"));
        assert_eq!(report.hostname.as_deref(), Some("IND-SW-24G"));
        assert_eq!(report.model_hint.as_deref(), Some("TP-IND-24G-POE"));
        assert!(!report.interfaces_preview.is_empty());
        assert!(report.interfaces_preview.iter().any(|l| l.contains("GE1/0/1")));
        assert!(!report.vlans_preview.is_empty());

        let serialized = serde_json::to_string(&report).expect("serialize");
        assert!(!serialized.contains("IND202701018899"));
        assert!(!serialized.contains("192.168.88.254"));
        assert!(!serialized.contains("Swk@2027"));
        assert!(!serialized.contains("00:1A:2B:3C:4D:5E"));
        assert!(serialized.contains("<REDACTED_SN>"));
        assert!(serialized.contains("<REDACTED_IP>"));
        assert!(serialized.contains("<REDACTED_SECRET>"));
        assert!(serialized.contains("<REDACTED_MAC>"));
    }

    #[tokio::test]
    async fn discover_blocks_write_command_in_extra_cmds_before_touching_transport() {
        let res = vendors::load_vendors(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("root")
                .join("vendors"),
        );
        let mut t = MockTransport::from_name(Some("huawei_two_phase"));
        let err = discover_device(&mut t, &res.vendors, &["reboot".to_string()], false)
            .await
            .expect_err("must be blocked");
        assert!(err.contains("拦截") || err.contains("只读"), "unexpected err: {err}");
        assert!(t.sent_commands().is_empty(), "no command should reach transport when extra cmd invalid");

        let err2 = discover_device(&mut t, &res.vendors, &["display version; reboot".to_string()], false)
            .await
            .expect_err("injection must be blocked");
        assert!(err2.contains("拦截"));
        assert!(t.sent_commands().is_empty());
    }
}
