use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorCommands {
    pub disable_paging: String,
    pub show_version: String,
    pub show_running: String,
    pub show_vlan: String,
    pub show_interfaces: String,
    pub enter_config: String,
    pub exit_config: String,
    pub save_config: String,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoResponseRule {
    pub prompt_regex: String,
    pub reply: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceActivationAction {
    pub id: String,
    pub stage: String,
    pub command: String,
    #[serde(default)]
    pub optional: bool,
    #[serde(default = "default_true")]
    pub require_confirm: bool,
    #[serde(default)]
    pub when_prompt_regex: Option<String>,
    #[serde(default)]
    pub auto_responses: Vec<AutoResponseRule>,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewActivationRule {
    pub id: String,
    pub scope: String,
    #[serde(default)]
    pub match_commands: Vec<String>,
    #[serde(default)]
    pub required_actions: Vec<String>,
    pub trigger: String,
    #[serde(default = "default_true")]
    pub auto_prompt: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalPattern {
    pub pattern: String,
    pub severity: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UnappliedSignals {
    #[serde(default)]
    pub prompt_patterns: Vec<SignalPattern>,
    #[serde(default)]
    pub output_patterns: Vec<SignalPattern>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostApplyVerifyConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub fetch_running_cmd: String,
    #[serde(default)]
    pub disable_paging_cmd: Option<String>,
    #[serde(default)]
    pub ignore_line_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationPolicy {
    #[serde(default)]
    pub two_phase_commit: bool,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub device_actions: Vec<DeviceActivationAction>,
    #[serde(default)]
    pub view_rules: Vec<ViewActivationRule>,
    #[serde(default)]
    pub unapplied_signals: UnappliedSignals,
    pub post_apply_verify: PostApplyVerifyConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PagingConfig {
    #[serde(default)]
    pub disable_cmd: String,
    #[serde(default)]
    pub more_patterns: Vec<String>,
    #[serde(default = "default_continue_key")]
    pub continue_key: String,
}

impl Default for PagingConfig {
    fn default() -> Self {
        Self {
            disable_cmd: String::new(),
            more_patterns: Vec::new(),
            continue_key: default_continue_key(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HealthcheckCommands {
    #[serde(default)]
    pub ports: Vec<String>,
    #[serde(default)]
    pub poe: Vec<String>,
    #[serde(default)]
    pub mac_arp: Vec<String>,
    #[serde(default)]
    pub stp: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VendorPack {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub os_family: String,
    pub cli_family: String,
    pub default_baud: u32,
    #[serde(default)]
    pub netmiko_type: String,
    pub commands: VendorCommands,
    #[serde(default)]
    pub paging: PagingConfig,
    #[serde(default)]
    pub healthcheck: HealthcheckCommands,
    #[serde(default)]
    pub discover_probes: Vec<String>,
    pub activation_policy: ActivationPolicy,
    #[serde(default)]
    pub notes: Vec<String>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VendorLoadResult {
    pub vendors: Vec<VendorPack>,
    pub errors: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_continue_key() -> String {
    " ".to_string()
}

/// 从 `vendors_dir/*.json` 加载并校验全部品牌方言包（含通用 `activation_policy`）。
pub fn load_vendors(vendors_dir: &Path) -> VendorLoadResult {
    let mut vendors = Vec::new();
    let mut errors = Vec::new();
    let mut seen_ids = HashSet::new();

    if !vendors_dir.is_dir() {
        return VendorLoadResult { vendors, errors };
    }

    let entries = match fs::read_dir(vendors_dir) {
        Ok(rd) => rd,
        Err(e) => {
            errors.push(format!("无法读取 vendors 目录 {}: {}", vendors_dir.display(), e));
            return VendorLoadResult { vendors, errors };
        }
    };

    let mut paths = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("json")).unwrap_or(false) {
            paths.push(p);
        }
    }
    paths.sort();

    for path in paths {
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("<unknown>")
            .to_string();

        let raw = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                errors.push(format!("{file_name}: 读取失败 ({e})"));
                continue;
            }
        };

        let pack: VendorPack = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                errors.push(format!("{file_name}: JSON 解析或字段校验失败 ({e})"));
                continue;
            }
        };

        if let Err(msg) = validate_vendor(&pack) {
            errors.push(format!("{file_name}: {msg}"));
            continue;
        }

        if !seen_ids.insert(pack.id.clone()) {
            errors.push(format!("{file_name}: 存在重复的品牌 id '{}'", pack.id));
            continue;
        }

        vendors.push(pack);
    }

    VendorLoadResult { vendors, errors }
}

pub fn validate_vendor(pack: &VendorPack) -> Result<(), String> {
    if pack.id.trim().is_empty() {
        return Err("id 不能为空".into());
    }
    if pack.name.trim().is_empty() {
        return Err("name 不能为空".into());
    }
    if pack.default_baud == 0 {
        return Err("default_baud 必须大于 0".into());
    }
    if pack.commands.show_running.trim().is_empty() {
        return Err("commands.show_running 不能为空".into());
    }
    if pack.activation_policy.post_apply_verify.fetch_running_cmd.trim().is_empty() {
        return Err("activation_policy.post_apply_verify.fetch_running_cmd 不能为空".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn repo_vendors_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("workspace root")
            .join("vendors")
    }

    #[test]
    fn load_bundled_vendors_and_activation_policies() {
        let dir = repo_vendors_dir();
        let res = load_vendors(&dir);
        assert!(res.errors.is_empty(), "unexpected errors: {:?}", res.errors);
        assert!(res.vendors.len() >= 8, "expected at least 8 bundled vendor packs, got {}", res.vendors.len());

        let huawei = res
            .vendors
            .iter()
            .find(|v| v.id == "huawei_vrp")
            .expect("huawei_vrp should exist");
        assert!(huawei.activation_policy.two_phase_commit);
        assert!(!huawei.activation_policy.device_actions.is_empty());
        assert!(!huawei.activation_policy.view_rules.is_empty());
        assert!(!huawei.activation_policy.unapplied_signals.prompt_patterns.is_empty());
        assert!(!huawei.activation_policy.unapplied_signals.output_patterns.is_empty());
        assert!(huawei.activation_policy.post_apply_verify.enabled);
        assert_eq!(huawei.paging.disable_cmd, "screen-length 0 temporary");
        assert_eq!(huawei.paging.continue_key, " ");

        let cisco = res
            .vendors
            .iter()
            .find(|v| v.id == "cisco_ios")
            .expect("cisco_ios should exist");
        assert!(!cisco.activation_policy.two_phase_commit);
        assert_eq!(cisco.commands.save_config, "write memory");
    }

    #[test]
    fn all_eight_vendors_probe_and_healthcheck_commands_are_readonly() {
        let dir = repo_vendors_dir();
        let res = load_vendors(&dir);
        assert!(res.errors.is_empty(), "unexpected errors: {:?}", res.errors);
        let ids: Vec<&str> = res.vendors.iter().map(|v| v.id.as_str()).collect();
        for expected in [
            "huawei_vrp",
            "h3c_comware",
            "cisco_ios",
            "ruijie_os",
            "tplink_jetstream",
            "zte_ros",
            "maipu_os",
            "generic_cli",
        ] {
            assert!(ids.contains(&expected), "missing vendor pack: {expected}");
        }

        for v in &res.vendors {
            assert!(!v.paging.disable_cmd.trim().is_empty(), "{} paging.disable_cmd empty", v.id);
            assert!(!v.paging.more_patterns.is_empty(), "{} paging.more_patterns empty", v.id);
            assert!(!v.paging.continue_key.is_empty(), "{} paging.continue_key empty", v.id);
            assert!(!v.discover_probes.is_empty(), "{} discover_probes empty", v.id);
            assert!(!v.healthcheck.ports.is_empty(), "{} healthcheck.ports empty", v.id);
            assert!(!v.healthcheck.poe.is_empty(), "{} healthcheck.poe empty", v.id);
            assert!(!v.healthcheck.mac_arp.is_empty(), "{} healthcheck.mac_arp empty", v.id);
            assert!(!v.healthcheck.stp.is_empty(), "{} healthcheck.stp empty", v.id);
            assert!(!v.activation_policy.view_rules.is_empty(), "{} view_rules empty", v.id);
            assert!(!v.activation_policy.device_actions.is_empty(), "{} device_actions empty", v.id);
            assert!(
                !v.activation_policy.unapplied_signals.output_patterns.is_empty(),
                "{} output_patterns empty",
                v.id
            );

            let all_cmds = v
                .discover_probes
                .iter()
                .chain(v.healthcheck.ports.iter())
                .chain(v.healthcheck.poe.iter())
                .chain(v.healthcheck.mac_arp.iter())
                .chain(v.healthcheck.stp.iter());
            for cmd in all_cmds {
                crate::discover::assert_readonly_cmd(cmd)
                    .unwrap_or_else(|e| panic!("vendor {} 非只读命令 '{}': {}", v.id, cmd, e));
            }
        }
    }

    #[test]
    fn reject_invalid_activation_policy_missing_verify_cmd() {
        let bad = r#"{
            "schema_version": 1,
            "id": "bad_vendor",
            "name": "Bad",
            "os_family": "bad",
            "cli_family": "cisco",
            "default_baud": 9600,
            "commands": {
                "disable_paging": "terminal length 0",
                "show_version": "show version",
                "show_running": "show running-config",
                "show_vlan": "show vlan",
                "show_interfaces": "show ip int brief",
                "enter_config": "conf t",
                "exit_config": "end",
                "save_config": "write"
            },
            "activation_policy": {
                "two_phase_commit": false,
                "post_apply_verify": {
                    "enabled": true,
                    "fetch_running_cmd": ""
                }
            }
        }"#;
        let parsed: VendorPack = serde_json::from_str(bad).expect("json shape parses");
        assert!(validate_vendor(&parsed).is_err());
    }
}
