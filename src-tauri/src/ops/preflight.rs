use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightRequest {
    #[serde(default, alias = "vendorId")]
    pub vendor_id: String,
    #[serde(default)]
    pub commands: Vec<String>,
    #[serde(default, alias = "managementVlan")]
    pub management_vlan: Option<u16>,
    #[serde(default, alias = "managementIp")]
    pub management_ip: Option<String>,
    /// 界面语言（"zh-CN" 或 "en"）；"en" 时返回英文标题 / 详情 / 建议。
    #[serde(default, alias = "uiLang")]
    pub lang: Option<String>,
}

impl Default for PreflightRequest {
    fn default() -> Self {
        Self {
            vendor_id: "huawei_vrp".to_string(),
            commands: Vec::new(),
            management_vlan: None,
            management_ip: None,
            lang: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightFinding {
    pub rule_id: String,
    pub severity: String,
    pub line_index: usize,
    pub command: String,
    pub title: String,
    pub detail: String,
    pub suggestion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreflightReport {
    pub ok: bool,
    pub passed: bool,
    pub risk_level: String,
    pub critical_count: usize,
    pub warn_count: usize,
    pub findings: Vec<PreflightFinding>,
}

fn normalize_cmd(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_word<'a>(cmd: &'a str, prefix: &str) -> Option<&'a str> {
    if cmd == prefix {
        return Some("");
    }
    if let Some(rest) = cmd.strip_prefix(prefix) {
        if let Some(stripped) = rest.strip_prefix(' ') {
            return Some(stripped.trim_start());
        }
    }
    None
}

fn is_mgmt_interface(name: &str, mgmt_vlan: u16) -> bool {
    let compact: String = name
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if compact.is_empty() {
        return false;
    }
    if compact.starts_with("meth") || compact.starts_with("management") {
        return true;
    }
    let m = mgmt_vlan.to_string();
    compact == format!("vlanif{m}") || compact == format!("vlan{m}") || compact == format!("vl{m}")
}

fn is_other_view_enter(lower: &str) -> bool {
    if let Some(rest) = strip_word(lower, "vlan") {
        if !rest.is_empty() && !rest.starts_with("batch") {
            return true;
        }
    }
    for prefix in [
        "acl",
        "ip access-list",
        "router",
        "ospf",
        "bgp",
        "aaa",
        "line",
        "user-interface",
        "port-group",
        "stp region-configuration",
        "isis",
        "rip",
        "eigrp",
        "policy-map",
        "route-map",
        "class-map",
    ] {
        if let Some(rest) = strip_word(lower, prefix) {
            if prefix == "aaa" {
                if rest.is_empty() {
                    return true;
                }
            } else if !rest.is_empty() {
                return true;
            }
        }
    }
    false
}

fn vlan_list_contains_mgmt(list: &str, mgmt: u16) -> bool {
    let lower = list.to_ascii_lowercase().replace(',', " ");
    let tokens: Vec<&str> = lower.split_whitespace().collect();
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i];
        if t == "all" {
            return true;
        }
        if t == "to" {
            i += 1;
            continue;
        }
        if let Some((a, b)) = t.split_once('-') {
            if let (Ok(a), Ok(b)) = (a.parse::<u16>(), b.parse::<u16>()) {
                let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                if lo <= mgmt && mgmt <= hi {
                    return true;
                }
            }
        } else if let Ok(v) = t.parse::<u16>() {
            if v == mgmt {
                return true;
            }
            if i + 2 < tokens.len() && tokens[i + 1] == "to" {
                if let Ok(v2) = tokens[i + 2].parse::<u16>() {
                    let (lo, hi) = if v <= v2 { (v, v2) } else { (v2, v) };
                    if lo <= mgmt && mgmt <= hi {
                        return true;
                    }
                    i += 2;
                }
            }
        }
        i += 1;
    }
    false
}

fn is_default_dest(rest: &str) -> bool {
    if let Some(tail) = rest.strip_prefix("0.0.0.0/0") {
        return tail.is_empty() || tail.starts_with(' ') || tail.starts_with('/');
    }
    if let Some(tail) = rest.strip_prefix("0.0.0.0 0") {
        return tail.is_empty() || tail.starts_with(' ') || tail.starts_with('.');
    }
    false
}

fn make_finding(
    rule_id: &str,
    severity: &str,
    line_index: usize,
    command: &str,
    title: &str,
    detail: String,
    suggestion: &str,
) -> PreflightFinding {
    PreflightFinding {
        rule_id: rule_id.to_string(),
        severity: severity.to_string(),
        line_index,
        command: command.to_string(),
        title: title.to_string(),
        detail,
        suggestion: suggestion.to_string(),
    }
}

/// 下发前静态状态机预审：扫描会导致管理失联、断网、配置清空的高危命令。
pub fn run_preflight(req: &PreflightRequest) -> PreflightReport {
    let mgmt_vlan = req.management_vlan.unwrap_or(99);
    let mgmt_desc = match req.management_ip.as_deref().map(str::trim) {
        Some(ip) if !ip.is_empty() => format!("管理 VLAN {mgmt_vlan}（管理 IP {ip}）"),
        _ => format!("管理 VLAN {mgmt_vlan}"),
    };
    let vendor_ctx = {
        let v = req.vendor_id.trim();
        if v.is_empty() {
            "generic".to_string()
        } else {
            v.to_ascii_lowercase()
        }
    };
    let en = req
        .lang
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase().starts_with("en"))
        .unwrap_or(false);

    let mut findings: Vec<PreflightFinding> = Vec::new();
    let mut current_interface: Option<String> = None;

    for (idx, raw) in req.commands.iter().enumerate() {
        let norm = normalize_cmd(raw);
        if norm.is_empty() {
            continue;
        }
        let lower = norm.to_ascii_lowercase();
        let original = raw.trim().to_string();

        if let Some(name) = strip_word(&lower, "interface") {
            current_interface = Some(name.to_string());
        } else if matches!(lower.as_str(), "quit" | "exit" | "end" | "return") {
            current_interface = None;
        } else if is_other_view_enter(&lower) {
            current_interface = None;
        }

        let mut push = |rule_id: &str,
                        severity: &str,
                        title: &str,
                        detail: String,
                        suggestion: &str| {
            findings.push(make_finding(
                rule_id,
                severity,
                idx,
                &original,
                title,
                format!("[{vendor_ctx}] {detail}"),
                suggestion,
            ));
        };

        // 规则 1：Trunk 放行列表覆盖 / 误删管理 VLAN
        if let Some(rest) = strip_word(&lower, "switchport trunk allowed vlan") {
            if rest.is_empty() || rest == "add" || rest.starts_with("add ") || rest == "all" {
                // 安全：add 追加或保持 all
            } else if rest == "none" {
                push(
                    "trunk_allowed_vlan_none",
                    "critical",
                    "Trunk 放行列表被设为 none，将清空所有放行 VLAN",
                    format!("命令将 Trunk 放行列表清空，{mgmt_desc} 立即中断，整条链路断网。"),
                    "不要使用 none；如需调整请使用 add / remove 精确变更，并确认保留上联与管理 VLAN。",
                );
            } else if let Some(rem) = rest.strip_prefix("remove") {
                if rem.is_empty() || rem.starts_with(' ') {
                    let list = rem.trim();
                    if list == "all" || vlan_list_contains_mgmt(list, mgmt_vlan) {
                        push(
                            "trunk_remove_mgmt_vlan",
                            "critical",
                            "Trunk 放行列表移除了管理/上联关键 VLAN",
                            format!("remove 列表 [{list}] 包含管理 VLAN {mgmt_vlan} 或 all，{mgmt_desc} 将失联。"),
                            "移除管理 VLAN 前先确认已存在带外/直连通道；改为仅移除无关业务 VLAN，或使用 add 追加。",
                        );
                    } else if !list.is_empty() {
                        push(
                            "trunk_remove_other_vlans",
                            "warn",
                            "Trunk 放行列表移除了业务 VLAN",
                            format!("remove 列表 [{list}] 不含管理 VLAN {mgmt_vlan}，但可能影响下游业务。"),
                            "请确认被移除 VLAN 无在线业务或已提前通知，必要时保留滚动回退方案。",
                        );
                    }
                }
            } else if let Some(exc) = rest.strip_prefix("except") {
                if exc.is_empty() || exc.starts_with(' ') {
                    let list = exc.trim();
                    if vlan_list_contains_mgmt(list, mgmt_vlan) {
                        push(
                            "trunk_remove_mgmt_vlan",
                            "critical",
                            "Trunk allowed except 列表排除了管理 VLAN",
                            format!("except 列表 [{list}] 排除了管理 VLAN {mgmt_vlan}，{mgmt_desc} 将失联。"),
                            "将管理 VLAN 从 except 列表移除，或改用 add 方式增量放行。",
                        );
                    }
                }
            } else {
                push(
                    "trunk_overwrite_allowed_vlan",
                    "critical",
                    "Cisco Trunk 放行列表漏写 add，将覆盖原有放行 VLAN",
                    format!(
                        "`switchport trunk allowed vlan {rest}` 会把放行列表直接覆盖为 [{rest}]，原有上联/管理 VLAN 将被抹掉，{mgmt_desc} 可能立即失联。"
                    ),
                    "改为 `switchport trunk allowed vlan add <vlan列表>` 增量放行，并提前确认管理 VLAN 在列。",
                );
            }
        }

        for prefix in [
            "undo port trunk allow-pass vlan",
            "undo port trunk permit vlan",
        ] {
            if let Some(rest) = strip_word(&lower, prefix) {
                if rest.is_empty() || rest == "all" {
                    push(
                        "trunk_undo_allow_pass_all",
                        "critical",
                        "撤销 Trunk 全部放行 VLAN",
                        format!("{prefix} 参数为空或 all 将清空 Trunk 放行列表，{mgmt_desc} 立即中断。"),
                        "禁止整体撤销 Trunk 放行列表；如需移除请精确指定无关 VLAN 并避开管理 VLAN。",
                    );
                } else if vlan_list_contains_mgmt(rest, mgmt_vlan) {
                    push(
                        "trunk_undo_allow_pass_mgmt",
                        "critical",
                        "Trunk 撤销放行列表包含管理 VLAN 或 all",
                        format!("`{prefix} {rest}` 将移除管理 VLAN {mgmt_vlan} 或全部 VLAN，{mgmt_desc} 将失联。"),
                        "改用精确 VLAN 列表并确保不包含管理 VLAN；或先开启带外管理通道。",
                    );
                } else {
                    push(
                        "trunk_undo_allow_pass_other",
                        "warn",
                        "Trunk 撤销放行了业务 VLAN",
                        format!("`{prefix} {rest}` 不含管理 VLAN {mgmt_vlan}，但可能影响业务转发。"),
                        "请确认相关 VLAN 无在线业务，建议在维护窗口执行并准备回退脚本。",
                    );
                }
            }
        }

        // 规则 2：误删 / 关闭管理 VLAN 与管理接口
        if let Some(mut rest) = strip_word(&lower, "undo vlan").or_else(|| strip_word(&lower, "no vlan"))
        {
            if let Some(after_batch) = strip_word(rest, "batch") {
                rest = after_batch;
            }
            if vlan_list_contains_mgmt(rest, mgmt_vlan) {
                push(
                    "mgmt_vlan_removed",
                    "critical",
                    "删除管理 VLAN",
                    format!("命令 `{original}` 将删除管理 VLAN {mgmt_vlan}（{mgmt_desc}），整机管理面立即失联。"),
                    "禁止删除管理 VLAN；如必须迁移管理 VLAN，请先配置新管理 VLAN/IP 并验证可达后再清理旧 VLAN。",
                );
            }
        }

        if let Some(name) = strip_word(&lower, "undo interface")
            .or_else(|| strip_word(&lower, "no interface"))
        {
            if is_mgmt_interface(name, mgmt_vlan) {
                push(
                    "mgmt_interface_removed",
                    "critical",
                    "删除管理接口",
                    format!("命令 `{original}` 将删除管理接口 {name}，{mgmt_desc} 将不可达。"),
                    "禁止删除管理接口；如确需重建请先准备 Console/带外通道并安排回退步骤。",
                );
            }
        }

        let in_mgmt_view = current_interface
            .as_deref()
            .map(|n| is_mgmt_interface(n, mgmt_vlan))
            .unwrap_or(false);
        if in_mgmt_view {
            if lower == "shutdown" || lower.starts_with("shutdown ") {
                push(
                    "mgmt_interface_shutdown",
                    "critical",
                    "在管理接口视图内执行 shutdown",
                    format!(
                        "当前处于管理接口 {} 视图，执行 `{original}` 将关闭接口，{mgmt_desc} 立即失联。",
                        current_interface.as_deref().unwrap_or("")
                    ),
                    "管理接口禁止 shutdown；如已误执行请立即通过 Console 或带外方式执行 undo shutdown / no shutdown。",
                );
            }
            if strip_word(&lower, "undo ip address").is_some()
                || strip_word(&lower, "no ip address").is_some()
            {
                push(
                    "mgmt_interface_ip_removed",
                    "critical",
                    "在管理接口视图内删除管理 IP",
                    format!(
                        "当前处于管理接口 {} 视图，执行 `{original}` 将清除管理 IP，{mgmt_desc} 立即失联。",
                        current_interface.as_deref().unwrap_or("")
                    ),
                    "禁止清除管理接口 IP；如需变更地址请先确认新地址可达并在维护窗口操作。",
                );
            }
        }

        // 规则 3：误删默认路由
        let default_route_hit = strip_word(&lower, "undo ip route-static")
            .map(is_default_dest)
            .unwrap_or(false)
            || strip_word(&lower, "no ip route")
                .map(is_default_dest)
                .unwrap_or(false);
        if default_route_hit {
            push(
                "default_route_removed",
                "critical",
                "删除默认路由",
                format!("命令 `{original}` 将删除默认路由 0.0.0.0/0，可能立即切断跨网段管理与远程会话。"),
                "禁止在现场远程会话中删除默认路由；如确需调整请先配置并验证新的默认路由。",
            );
        }

        // 规则 4：整机重置 / 重启 / 全量清 ACL
        if strip_word(&lower, "reset saved-configuration").is_some() {
            push(
                "reset_saved_config",
                "critical",
                "清空已保存配置",
                format!("命令 `{original}` 将清空启动配置，设备重启后恢复出厂。"),
                "严禁现场执行；如需重置请先备份配置并确认设备可在现场重新开局。",
            );
        } else if strip_word(&lower, "erase startup-config").is_some() {
            push(
                "erase_startup_config",
                "critical",
                "擦除启动配置",
                format!("命令 `{original}` 将擦除 startup-config，设备重启后配置全部丢失。"),
                "严禁现场执行；请先导出改前配置快照并确认已获客户书面授权。",
            );
        } else if strip_word(&lower, "write erase").is_some() {
            push(
                "write_erase",
                "critical",
                "擦除 NVRAM 配置",
                format!("命令 `{original}` 将清空设备 NVRAM 配置。"),
                "严禁现场执行；如需恢复出厂请安排停机窗口与带外通道。",
            );
        } else if strip_word(&lower, "format").is_some() {
            push(
                "format_storage",
                "critical",
                "格式化存储介质",
                format!("命令 `{original}` 将格式化设备存储，系统与配置可能全部损坏。"),
                "严禁执行格式化类命令。",
            );
        } else if strip_word(&lower, "reboot").is_some() {
            push(
                "reboot_device",
                "critical",
                "整机重启",
                format!("命令 `{original}` 将重启交换机，现场调试期间会造成全网中断。"),
                "移除 reboot 命令；如确需重启请另行申请停机窗口并确认配置已保存。",
            );
        } else if strip_word(&lower, "reload").is_some() {
            push(
                "reload_device",
                "critical",
                "整机重载",
                format!("命令 `{original}` 将重载设备，现场调试期间会造成全网中断。"),
                "移除 reload 命令；如确需重载请另行申请停机窗口并确认配置已保存。",
            );
        } else if lower == "undo acl all" {
            push(
                "acl_clear_all",
                "warn",
                "清空全部 ACL 策略",
                format!("命令 `{original}` 将删除设备上全部 ACL，可能造成安全策略失效。"),
                "请确认已备份 ACL 配置，避免现场批量清空。",
            );
        } else if strip_word(&lower, "no access-list").is_some() {
            push(
                "acl_clear_all",
                "warn",
                "删除 ACL 条目",
                format!("命令 `{original}` 将删除指定/全部 ACL 条目，可能影响访问控制。"),
                "请确认仅删除目标 ACL 并已记录原规则。",
            );
        }
    }

    if en {
        let mgmt_desc_en = match req.management_ip.as_deref().map(str::trim) {
            Some(ip) if !ip.is_empty() => {
                format!("management VLAN {mgmt_vlan} (management IP {ip})")
            }
            _ => format!("management VLAN {mgmt_vlan}"),
        };
        findings = findings
            .into_iter()
            .map(|f| localize_finding_en(f, mgmt_vlan, &mgmt_desc_en, &vendor_ctx))
            .collect();
    }

    let critical_count = findings
        .iter()
        .filter(|f| f.severity == "critical")
        .count();
    let warn_count = findings.iter().filter(|f| f.severity == "warn").count();
    let risk_level = if critical_count > 0 {
        "critical"
    } else if warn_count > 0 {
        "warn"
    } else {
        "safe"
    }
    .to_string();

    PreflightReport {
        ok: true,
        passed: critical_count == 0,
        risk_level,
        critical_count,
        warn_count,
        findings,
    }
}

fn localize_finding_en(
    mut f: PreflightFinding,
    mgmt_vlan: u16,
    mgmt_desc: &str,
    vendor: &str,
) -> PreflightFinding {
    let cmd = f.command.trim().to_string();
    let lower = cmd.to_ascii_lowercase();
    let after = |prefix: &str| -> String {
        lower
            .strip_prefix(prefix)
            .map(str::trim)
            .unwrap_or("")
            .to_string()
    };
    let detail_text = f.detail.clone();
    let view_iface = detail_text
        .split("管理接口 ")
        .nth(1)
        .and_then(|s| s.split(" 视图").next())
        .unwrap_or("")
        .trim()
        .to_string();
    let (title, detail, suggestion): (String, String, String) = match f.rule_id.as_str() {
        "trunk_allowed_vlan_none" => (
            "Trunk allowed VLAN list set to none clears all VLANs".into(),
            format!("This command clears the Trunk allowed VLAN list, immediately interrupting {mgmt_desc} and the whole link."),
            "Do not use none; use add / remove for precise changes and keep the uplink and management VLANs allowed.".into(),
        ),
        "trunk_remove_mgmt_vlan" => {
            if lower.starts_with("switchport trunk allowed vlan except") {
                let list = after("switchport trunk allowed vlan except");
                (
                    "Trunk allowed except list excludes the management VLAN".into(),
                    format!("except list [{list}] excludes management VLAN {mgmt_vlan}; {mgmt_desc} will become unreachable."),
                    "Remove the management VLAN from the except list, or use add to allow VLANs incrementally.".into(),
                )
            } else {
                let list = after("switchport trunk allowed vlan remove");
                (
                    "Trunk allowed VLAN list removes a management/uplink VLAN".into(),
                    format!("remove list [{list}] contains management VLAN {mgmt_vlan} or all; {mgmt_desc} will become unreachable."),
                    "Before removing the management VLAN, confirm an out-of-band/direct path exists; remove only unrelated service VLANs or use add.".into(),
                )
            }
        }
        "trunk_remove_other_vlans" => {
            let list = after("switchport trunk allowed vlan remove");
            (
                "Trunk allowed VLAN list removes service VLANs".into(),
                format!("remove list [{list}] does not include management VLAN {mgmt_vlan}, but may affect downstream services."),
                "Confirm the removed VLANs carry no live services or have been announced; keep a rollback plan.".into(),
            )
        }
        "trunk_overwrite_allowed_vlan" => {
            let rest = after("switchport trunk allowed vlan");
            (
                "Cisco Trunk allowed VLAN list is missing add and will overwrite existing VLANs".into(),
                format!("'switchport trunk allowed vlan {rest}' overwrites the allowed list with [{rest}]; existing uplink/management VLANs will be removed and {mgmt_desc} may immediately become unreachable."),
                "Use 'switchport trunk allowed vlan add <vlan list>' to allow VLANs incrementally, and confirm the management VLAN is included.".into(),
            )
        }
        "trunk_undo_allow_pass_all" => {
            let prefix = if lower.starts_with("undo port trunk allow-pass vlan") {
                "undo port trunk allow-pass vlan"
            } else {
                "undo port trunk permit vlan"
            };
            (
                "Revokes all Trunk allowed VLANs".into(),
                format!("{prefix} with an empty parameter or all clears the Trunk allowed VLAN list; {mgmt_desc} is immediately interrupted."),
                "Do not revoke the whole Trunk allowed VLAN list; remove only specific unrelated VLANs and avoid the management VLAN.".into(),
            )
        }
        "trunk_undo_allow_pass_mgmt" => {
            let prefix = if lower.starts_with("undo port trunk allow-pass vlan") {
                "undo port trunk allow-pass vlan"
            } else {
                "undo port trunk permit vlan"
            };
            let rest = after(&format!("{prefix} "));
            (
                "Trunk revoke list includes the management VLAN or all".into(),
                format!("'{prefix} {rest}' removes management VLAN {mgmt_vlan} or all VLANs; {mgmt_desc} will become unreachable."),
                "Use an explicit VLAN list that excludes the management VLAN, or establish out-of-band management first.".into(),
            )
        }
        "trunk_undo_allow_pass_other" => {
            let prefix = if lower.starts_with("undo port trunk allow-pass vlan") {
                "undo port trunk allow-pass vlan"
            } else {
                "undo port trunk permit vlan"
            };
            let rest = after(&format!("{prefix} "));
            (
                "Trunk revoke list removes service VLANs".into(),
                format!("'{prefix} {rest}' does not include management VLAN {mgmt_vlan}, but may affect service forwarding."),
                "Confirm the affected VLANs carry no live services; run in a maintenance window with a rollback script.".into(),
            )
        }
        "mgmt_vlan_removed" => (
            "Deletes the management VLAN".into(),
            format!("Command '{cmd}' deletes management VLAN {mgmt_vlan} ({mgmt_desc}); the whole management plane becomes unreachable immediately."),
            "Do not delete the management VLAN. To migrate it, configure and verify the new management VLAN/IP before removing the old one.".into(),
        ),
        "mgmt_interface_removed" => {
            let name = if let Some(rest) = lower.strip_prefix("undo interface") {
                rest.trim().to_string()
            } else if let Some(rest) = lower.strip_prefix("no interface") {
                rest.trim().to_string()
            } else {
                String::new()
            };
            (
                "Deletes the management interface".into(),
                format!("Command '{cmd}' deletes management interface {name}; {mgmt_desc} will become unreachable."),
                "Do not delete the management interface. If a rebuild is required, prepare Console/out-of-band access and a rollback plan first.".into(),
            )
        }
        "mgmt_interface_shutdown" => (
            "Executes shutdown inside the management interface view".into(),
            format!("Currently in management interface {view_iface} view; executing '{cmd}' shuts it down and {mgmt_desc} becomes unreachable immediately."),
            "Never shut down the management interface; if done by mistake, immediately run undo shutdown / no shutdown via Console or out-of-band access.".into(),
        ),
        "mgmt_interface_ip_removed" => (
            "Removes the management IP inside the management interface view".into(),
            format!("Currently in management interface {view_iface} view; executing '{cmd}' clears the management IP and {mgmt_desc} becomes unreachable immediately."),
            "Do not clear the management interface IP; verify the new address is reachable and operate in a maintenance window if changing it.".into(),
        ),
        "default_route_removed" => (
            "Deletes the default route".into(),
            format!("Command '{cmd}' deletes default route 0.0.0.0/0, which may immediately cut off cross-subnet management and remote sessions."),
            "Do not delete the default route in a live remote session; configure and verify a new default route first if adjustment is required.".into(),
        ),
        "reset_saved_config" => (
            "Clears the saved configuration".into(),
            format!("Command '{cmd}' clears the startup config; the device returns to factory defaults after reboot."),
            "Never run this on site; back up the config and confirm the device can be reprovisioned on site if a reset is required.".into(),
        ),
        "erase_startup_config" => (
            "Erases the startup configuration".into(),
            format!("Command '{cmd}' erases startup-config; all configuration is lost after reboot."),
            "Never run this on site; export a before snapshot and obtain written customer authorization first.".into(),
        ),
        "write_erase" => (
            "Erases the NVRAM configuration".into(),
            format!("Command '{cmd}' clears the device NVRAM configuration."),
            "Never run this on site; arrange a downtime window and out-of-band access if a factory reset is required.".into(),
        ),
        "format_storage" => (
            "Formats the storage medium".into(),
            format!("Command '{cmd}' formats device storage; the system and configuration may be completely destroyed."),
            "Never run format-type commands.".into(),
        ),
        "reboot_device" => (
            "Reboots the device".into(),
            format!("Command '{cmd}' reboots the switch and will cause a network outage during field debugging."),
            "Remove the reboot command; request a downtime window and confirm the configuration is saved if a reboot is truly required.".into(),
        ),
        "reload_device" => (
            "Reloads the device".into(),
            format!("Command '{cmd}' reloads the device and will cause a network outage during field debugging."),
            "Remove the reload command; request a downtime window and confirm the configuration is saved if a reload is truly required.".into(),
        ),
        "acl_clear_all" => {
            if lower == "undo acl all" {
                (
                    "Clears all ACL policies".into(),
                    format!("Command '{cmd}' deletes all ACLs on the device and may break security policies."),
                    "Confirm the ACL configuration has been backed up before clearing ACLs on site.".into(),
                )
            } else {
                (
                    "Deletes ACL entries".into(),
                    format!("Command '{cmd}' deletes the specified/all ACL entries and may affect access control."),
                    "Confirm only the target ACL is deleted and the original rules have been recorded.".into(),
                )
            }
        }
        _ => (f.title.clone(), detail_text.clone(), f.suggestion.clone()),
    };
    f.title = title;
    f.detail = format!("[{vendor}] {detail}");
    f.suggestion = suggestion;
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req_with(cmds: &[&str]) -> PreflightRequest {
        PreflightRequest {
            vendor_id: "cisco_ios".to_string(),
            commands: cmds.iter().map(|s| (*s).to_string()).collect(),
            management_vlan: Some(99),
            management_ip: Some("192.168.99.10".to_string()),
            lang: None,
        }
    }

    #[test]
    fn blocks_cisco_trunk_missing_add_and_none_remove() {
        let r = req_with(&[
            "enable",
            "configure terminal",
            "interface GigabitEthernet1/0/48",
            "switchport mode trunk",
            "switchport trunk allowed vlan 10,20,30",
        ]);
        let rep = run_preflight(&r);
        assert!(rep.ok);
        assert!(!rep.passed);
        assert_eq!(rep.risk_level, "critical");
        assert_eq!(rep.critical_count, 1);
        assert_eq!(rep.findings[0].rule_id, "trunk_overwrite_allowed_vlan");
        assert_eq!(rep.findings[0].line_index, 4);
        assert_eq!(rep.findings[0].command, "switchport trunk allowed vlan 10,20,30");

        let rep2 = run_preflight(&req_with(&[
            "interface Gi1/0/48",
            "switchport trunk allowed vlan 10,99",
        ]));
        assert!(!rep2.passed);
        assert_eq!(rep2.findings[0].rule_id, "trunk_overwrite_allowed_vlan");

        let rep3 = run_preflight(&req_with(&[
            "interface Gi1/0/48",
            "switchport trunk allowed vlan none",
        ]));
        assert!(!rep3.passed);
        assert_eq!(rep3.findings[0].rule_id, "trunk_allowed_vlan_none");

        let rep4 = run_preflight(&req_with(&[
            "interface Gi1/0/48",
            "switchport trunk allowed vlan remove 99",
        ]));
        assert!(!rep4.passed);
        assert_eq!(rep4.findings[0].rule_id, "trunk_remove_mgmt_vlan");

        let rep5 = run_preflight(&req_with(&[
            "interface Gi1/0/48",
            "switchport trunk allowed vlan except 10,20,99",
        ]));
        assert!(!rep5.passed);
        assert_eq!(rep5.findings[0].rule_id, "trunk_remove_mgmt_vlan");

        let rep6 = run_preflight(&req_with(&[
            "port trunk allow-pass vlan 10 20 99",
            "undo port trunk allow-pass vlan all",
        ]));
        assert!(!rep6.passed);
        assert_eq!(rep6.findings.len(), 1);
        assert_eq!(rep6.findings[0].rule_id, "trunk_undo_allow_pass_all");

        let rep7 = run_preflight(&req_with(&[
            "interface Gi0/0/24",
            "undo port trunk allow-pass vlan 99",
        ]));
        assert!(!rep7.passed);
        assert_eq!(rep7.findings[0].rule_id, "trunk_undo_allow_pass_mgmt");
    }

    #[test]
    fn blocks_mgmt_vlan_and_mgmt_interface_removal_or_shutdown() {
        let rep = run_preflight(&req_with(&["undo vlan 99"]));
        assert!(!rep.passed);
        assert_eq!(rep.findings[0].rule_id, "mgmt_vlan_removed");

        let rep = run_preflight(&req_with(&["no vlan 10,99"]));
        assert!(!rep.passed);
        assert_eq!(rep.findings[0].rule_id, "mgmt_vlan_removed");

        let rep = run_preflight(&req_with(&["undo vlan batch 99"]));
        assert!(!rep.passed);
        assert_eq!(rep.findings[0].rule_id, "mgmt_vlan_removed");

        let rep = run_preflight(&req_with(&["undo interface Vlanif99"]));
        assert!(!rep.passed);
        assert_eq!(rep.findings[0].rule_id, "mgmt_interface_removed");

        let rep = run_preflight(&req_with(&["no interface Vlan99"]));
        assert!(!rep.passed);
        assert_eq!(rep.findings[0].rule_id, "mgmt_interface_removed");

        let rep = run_preflight(&req_with(&[
            "interface Vlanif99",
            "ip address 192.168.99.10 255.255.255.0",
            "shutdown",
        ]));
        assert!(!rep.passed);
        let ids: Vec<&str> = rep.findings.iter().map(|f| f.rule_id.as_str()).collect();
        assert!(ids.contains(&"mgmt_interface_shutdown"));
        assert_eq!(rep.findings[0].line_index, 2);

        let rep = run_preflight(&req_with(&[
            "interface Vlan 99",
            "no ip address",
            "shutdown",
        ]));
        assert!(!rep.passed);
        assert_eq!(rep.critical_count, 2);
        let ids: Vec<&str> = rep.findings.iter().map(|f| f.rule_id.as_str()).collect();
        assert!(ids.contains(&"mgmt_interface_ip_removed"));
        assert!(ids.contains(&"mgmt_interface_shutdown"));

        let rep = run_preflight(&req_with(&["interface MEth0/0/1", "shutdown"]));
        assert!(!rep.passed);
        assert_eq!(rep.findings[0].rule_id, "mgmt_interface_shutdown");

        let rep = run_preflight(&req_with(&["interface Management1", "no ip address"]));
        assert!(!rep.passed);
        assert_eq!(rep.findings[0].rule_id, "mgmt_interface_ip_removed");

        let rep = run_preflight(&req_with(&["interface Vlanif99", "undo shutdown"]));
        assert!(rep.passed);
        assert_eq!(rep.risk_level, "safe");

        let rep = run_preflight(&req_with(&["interface Vlan99", "no shutdown"]));
        assert!(rep.passed);
    }

    #[test]
    fn blocks_default_route_removal_and_device_reset_commands() {
        let rep = run_preflight(&req_with(&[
            "undo ip route-static 0.0.0.0 0.0.0.0 192.168.99.1",
            "no ip route 0.0.0.0 0.0.0.0 192.168.99.1",
            "no ip route 0.0.0.0 0 10.0.0.1",
            "reset saved-configuration",
            "erase startup-config",
            "write erase",
            "format flash:",
            "reboot",
            "reload in 5",
        ]));
        assert!(!rep.passed);
        assert_eq!(rep.critical_count, 9);
        assert_eq!(rep.warn_count, 0);
        assert_eq!(rep.risk_level, "critical");
        let ids: Vec<&str> = rep.findings.iter().map(|f| f.rule_id.as_str()).collect();
        assert_eq!(ids[0], "default_route_removed");
        assert_eq!(ids[1], "default_route_removed");
        assert_eq!(ids[2], "default_route_removed");
        assert_eq!(ids[3], "reset_saved_config");
        assert_eq!(ids[4], "erase_startup_config");
        assert_eq!(ids[5], "write_erase");
        assert_eq!(ids[6], "format_storage");
        assert_eq!(ids[7], "reboot_device");
        assert_eq!(ids[8], "reload_device");

        let rep = run_preflight(&req_with(&["undo acl all", "no access-list 101"]));
        assert!(rep.passed);
        assert_eq!(rep.risk_level, "warn");
        assert_eq!(rep.warn_count, 2);
        assert_eq!(rep.critical_count, 0);
        assert!(rep.findings.iter().all(|f| f.severity == "warn"));
    }

    #[test]
    fn allows_safe_trunk_add_and_normal_business_port_commands() {
        let safe_rep = run_preflight(&req_with(&[
            "configure terminal",
            "interface GigabitEthernet1/0/10",
            "description office-pc",
            "switchport mode access",
            "switchport access vlan 20",
            "shutdown",
            "interface GigabitEthernet1/0/48",
            "switchport mode trunk",
            "switchport trunk allowed vlan add 10,20,99",
            "interface Vlan99",
            "ip address 192.168.99.10 255.255.255.0",
            "no shutdown",
            "ip route 0.0.0.0 0.0.0.0 192.168.99.1",
            "port trunk allow-pass vlan 10 20 99",
            "hostname SW1",
        ]));
        assert!(safe_rep.passed, "findings: {:?}", safe_rep.findings);
        assert_eq!(safe_rep.risk_level, "safe");
        assert_eq!(safe_rep.critical_count, 0);
        assert_eq!(safe_rep.warn_count, 0);
        assert!(safe_rep.findings.is_empty());
    }

    #[test]
    fn business_port_shutdown_and_other_view_commands_are_not_flagged() {
        let rep = run_preflight(&req_with(&[
            "interface GigabitEthernet0/0/1",
            "shutdown",
            "interface Vlanif99",
            "quit",
            "interface GigabitEthernet0/0/2",
            "shutdown",
            "vlan 99",
            "shutdown",
        ]));
        let mgmt_ids: Vec<&str> = rep
            .findings
            .iter()
            .filter(|f| f.rule_id == "mgmt_interface_shutdown")
            .map(|f| f.rule_id.as_str())
            .collect();
        assert!(mgmt_ids.is_empty(), "findings: {:?}", rep.findings);
        assert!(rep.passed);
        assert_eq!(rep.risk_level, "safe");
    }

    #[test]
    fn english_preflight_returns_english_title_detail_and_suggestion() {
        let req = PreflightRequest {
            vendor_id: "cisco_ios".to_string(),
            commands: vec![
                "interface GigabitEthernet1/0/48".to_string(),
                "switchport trunk allowed vlan 10,20,30".to_string(),
            ],
            management_vlan: Some(99),
            management_ip: Some("192.168.99.10".to_string()),
            lang: Some("en".to_string()),
        };
        let rep = run_preflight(&req);
        assert!(!rep.passed);
        assert_eq!(rep.risk_level, "critical");
        assert_eq!(rep.findings.len(), 1);
        let f = &rep.findings[0];
        assert_eq!(f.rule_id, "trunk_overwrite_allowed_vlan");
        assert!(f.title.contains("missing add"), "title: {}", f.title);
        assert!(f.detail.contains("management VLAN 99"), "detail: {}", f.detail);
        assert!(f.detail.contains("management IP 192.168.99.10"), "detail: {}", f.detail);
        assert!(f.suggestion.contains("switchport trunk allowed vlan add"), "suggestion: {}", f.suggestion);
        assert!(!f.title.contains("漏写"), "must be English: {}", f.title);

        let req_zh = PreflightRequest { lang: None, ..req.clone() };
        let rep_zh = run_preflight(&req_zh);
        assert!(rep_zh.findings[0].title.contains("漏写 add"));
    }
}
