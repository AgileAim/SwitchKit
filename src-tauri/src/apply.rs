use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::transport::SwitchTransport;
use crate::vendors::VendorPack;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApplyOptions {
    #[serde(default)]
    pub vendor_id: String,
    #[serde(default)]
    pub commands: Vec<String>,
    #[serde(default)]
    pub auto_activate: bool,
    #[serde(default)]
    pub dry_run: bool,
    /// 界面语言（"zh-CN" 或 "en"）；"en" 时生效核验与激活建议返回英文说明。
    #[serde(default, alias = "uiLang")]
    pub lang: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepSignal {
    pub kind: String,
    pub pattern: String,
    pub severity: String,
    pub hint: String,
    pub matched: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepLog {
    pub index: usize,
    pub command: String,
    pub prompt_before: Option<String>,
    pub prompt_after: Option<String>,
    pub raw_output: String,
    pub output: String,
    pub pages_turned: u32,
    pub duration_ms: u64,
    pub skipped: bool,
    pub synthetic: bool,
    pub signals: Vec<StepSignal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivationSuggestion {
    pub id: String,
    pub scope_or_stage: String,
    pub suggested_commands: Vec<String>,
    pub reason: String,
    pub require_confirm: bool,
    pub auto_executed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissingItemDetail {
    pub command: String,
    pub step_index: Option<usize>,
    pub raw_output: String,
    pub prompt_after: Option<String>,
    pub reason: String,
    pub suggested_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VerifyReport {
    pub all_effective: bool,
    pub effective_items: Vec<String>,
    pub missing_items: Vec<MissingItemDetail>,
    pub warnings: Vec<String>,
    pub prompt_uncommitted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyReport {
    pub ok: bool,
    pub dry_run: bool,
    pub vendor_id: String,
    pub steps: Vec<StepLog>,
    pub before_cfg: Option<String>,
    pub after_cfg: Option<String>,
    pub activation_suggestions: Vec<ActivationSuggestion>,
    pub verify_report: VerifyReport,
    pub warnings: Vec<String>,
}

fn normalize_ws(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn eq_ignore(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

fn regex_match(pattern: &str, text: &str) -> bool {
    let pat = pattern.trim();
    if pat.is_empty() {
        return false;
    }
    match Regex::new(pat) {
        Ok(re) => re.is_match(text),
        Err(_) => false,
    }
}

fn first_match_text(pattern: &str, text: &str) -> Option<String> {
    let pat = pattern.trim();
    if pat.is_empty() {
        return None;
    }
    Regex::new(pat)
        .ok()
        .and_then(|re| re.find(text).map(|m| m.as_str().to_string()))
}

fn push_unique(list: &mut Vec<String>, item: String) {
    let trimmed = item.trim().to_string();
    if trimmed.is_empty() {
        return;
    }
    if !list.iter().any(|existing| existing.eq_ignore_ascii_case(&trimmed)) {
        list.push(trimmed);
    }
}

fn push_signal(
    signals: &mut Vec<StepSignal>,
    kind: &str,
    pattern: &str,
    severity: &str,
    hint: &str,
    matched: &str,
) {
    let matched_trimmed = matched.trim();
    if matched_trimmed.is_empty() {
        return;
    }
    if signals
        .iter()
        .any(|s| s.kind == kind && s.pattern == pattern && s.matched == matched_trimmed)
    {
        return;
    }
    signals.push(StepSignal {
        kind: kind.to_string(),
        pattern: pattern.to_string(),
        severity: severity.to_string(),
        hint: hint.to_string(),
        matched: matched_trimmed.chars().take(160).collect(),
    });
}

const GENERIC_PROMPT_PATTERNS: &[(&str, &str, &str)] = &[
    (
        r"\[\*[^\]]+\]",
        "warn",
        "检测到通用未提交提示符标记 [*...]，配置可能尚未提交生效",
    ),
    (
        r"\[~[^\]]+\]",
        "info",
        "检测到通用两阶段配置视图提示符 [~...]，请留意是否需要提交/确认",
    ),
];

const GENERIC_OUTPUT_PATTERN: &str =
    r"(?i)\b(warning|error|invalid|uncommitted|not applied|take effect|confirm|disabled|shutdown)\b";

/// 第一道保险：对单条命令回显与提示符做实时监测，产出结构化信号。
pub fn analyze_signals(
    vendor: &VendorPack,
    prompt_after: Option<&str>,
    raw_output: &str,
) -> Vec<StepSignal> {
    let mut signals = Vec::new();
    let policy = &vendor.activation_policy;

    if let Some(prompt) = prompt_after {
        for sp in &policy.unapplied_signals.prompt_patterns {
            if regex_match(&sp.pattern, prompt) {
                push_signal(
                    &mut signals,
                    "prompt",
                    &sp.pattern,
                    &sp.severity,
                    &sp.hint,
                    prompt,
                );
            }
        }
        for (pattern, severity, hint) in GENERIC_PROMPT_PATTERNS {
            if let Some(matched) = first_match_text(pattern, prompt) {
                push_signal(&mut signals, "prompt_generic", pattern, severity, hint, &matched);
            }
        }
    }

    for sp in &policy.unapplied_signals.output_patterns {
        if let Some(matched) = first_match_text(&sp.pattern, raw_output) {
            push_signal(
                &mut signals,
                "output",
                &sp.pattern,
                &sp.severity,
                &sp.hint,
                &matched,
            );
        }
    }

    if let Some(matched) = first_match_text(GENERIC_OUTPUT_PATTERN, raw_output) {
        let lower = matched.to_ascii_lowercase();
        let severity = if lower.contains("error") || lower.contains("invalid") {
            "error"
        } else {
            "warn"
        };
        push_signal(
            &mut signals,
            "output_generic",
            GENERIC_OUTPUT_PATTERN,
            severity,
            &format!("回显命中通用告警/未生效关键词 '{}'", matched),
            &matched,
        );
    }

    signals
}

fn prompt_looks_uncommitted(prompt: Option<&str>) -> bool {
    match prompt {
        Some(p) => regex_match(r"\[\*[^\]]+\]", p),
        None => false,
    }
}

fn command_matches_rule(command: &str, rule_match: &str) -> bool {
    let m = rule_match.trim();
    if m.is_empty() {
        return false;
    }
    let cmd_lower = command.trim().to_ascii_lowercase();
    cmd_lower.starts_with(&m.to_ascii_lowercase()) || regex_match(m, command)
}

/// 第二道保险：依据外置 `activation_policy` 生成生效建议（不硬编码任何厂商命令词）。
pub fn build_suggestions(
    vendor: &VendorPack,
    user_commands: &[String],
    steps: &[StepLog],
    current_prompt: Option<&str>,
    executed_commands: &[String],
    en: bool,
) -> Vec<ActivationSuggestion> {
    let policy = &vendor.activation_policy;
    let mut suggestions = Vec::new();

    let observed_prompts: Vec<&str> = steps
        .iter()
        .filter_map(|s| s.prompt_after.as_deref())
        .chain(current_prompt)
        .collect();

    let is_issued = |cmd: &str| -> bool {
        user_commands.iter().any(|c| eq_ignore(c, cmd))
            || executed_commands.iter().any(|c| eq_ignore(c, cmd))
    };

    for action in &policy.device_actions {
        let has_prompt_rule = action
            .when_prompt_regex
            .as_deref()
            .map(|p| !p.trim().is_empty())
            .unwrap_or(false);
        let prompt_hit = if has_prompt_rule {
            observed_prompts
                .iter()
                .any(|pr| regex_match(action.when_prompt_regex.as_deref().unwrap_or(""), pr))
        } else {
            false
        };
        let should_suggest = if has_prompt_rule {
            prompt_hit && !is_issued(&action.command)
        } else {
            !action.optional && !is_issued(&action.command)
        };
        if should_suggest {
            let mut reason = action.description.clone();
            if prompt_hit {
                reason = format!(
                    "{}（当前/历史提示符命中 when_prompt_regex）",
                    if reason.trim().is_empty() {
                        format!("设备级 {} 动作待补发", action.stage)
                    } else {
                        reason
                    }
                );
            }
            suggestions.push(ActivationSuggestion {
                id: action.id.clone(),
                scope_or_stage: action.stage.clone(),
                suggested_commands: vec![action.command.clone()],
                reason,
                require_confirm: action.require_confirm,
                auto_executed: false,
            });
        }
    }

    for rule in &policy.view_rules {
        let matched = user_commands.iter().any(|cmd| {
            rule.match_commands
                .iter()
                .any(|m| command_matches_rule(cmd, m))
        });
        if !matched {
            continue;
        }
        let mut missing_actions = Vec::new();
        for required in &rule.required_actions {
            let req = required.trim();
            if req.is_empty() {
                continue;
            }
            if !is_issued(req) {
                push_unique(&mut missing_actions, req.to_string());
            }
        }
        if missing_actions.is_empty() {
            continue;
        }
        let reason = if rule.note.trim().is_empty() {
            format!("已匹配视图规则 '{}'（{}），仍需补全生效动作", rule.id, rule.scope)
        } else {
            format!("已匹配视图规则 '{}'（{}）：{}", rule.id, rule.scope, rule.note)
        };
        suggestions.push(ActivationSuggestion {
            id: rule.id.clone(),
            scope_or_stage: rule.scope.clone(),
            suggested_commands: missing_actions,
            reason,
            require_confirm: true,
            auto_executed: false,
        });
    }

    if en {
        for s in &mut suggestions {
            s.reason = localize_suggestion_reason_en(s);
        }
    }
    suggestions
}

/// 将生效建议的 reason 本地化为英文（device_actions / view_rules 的描述来自外置 vendors JSON，中文原文映射为英文）。
fn localize_suggestion_reason_en(s: &ActivationSuggestion) -> String {
    let desc_en = |zh: &str| -> String {
        let map: [(&str, &str); 12] = [
            ("将 running-config 写入 startup-config", "Write running-config to startup-config"),
            ("将 running-config 保存到 startup-config", "Save running-config to startup-config"),
            ("尝试保存当前运行配置", "Attempt to save the current running config"),
            ("保存当前运行配置至启动文件（强制无交互确认）", "Save the current running config to the startup file (forced, no interactive prompt)"),
            ("在两阶段提交模式下将候选配置提交至运行配置", "In two-phase commit mode, commit the candidate config to the running config"),
            ("将当前运行配置保存至启动配置文件", "Save the current running config to the startup configuration file"),
            ("将当前运行配置保存到启动配置", "Save the current running config to the startup config"),
            ("将运行配置复制到启动配置以持久化", "Copy the running config to the startup config to persist it"),
            ("三层口或新启接口完成后通常需执行 no shutdown", "Layer-3 or newly enabled interfaces usually require no shutdown"),
            ("接口配置完成后检查是否需要 undo shutdown", "After interface configuration, check whether undo shutdown is needed"),
            ("接口配置完成后确认是否需要 no shutdown / undo shutdown 启用端口", "After interface configuration, confirm whether no shutdown / undo shutdown is needed"),
            ("接口配置完成后确认是否需要 undo shutdown 启用端口", "After interface configuration, confirm whether undo shutdown is needed"),
        ];
        for (zh_key, en_val) in map {
            if zh.trim() == zh_key {
                return en_val.to_string();
            }
        }
        if zh.contains("接口配置完成后确认是否需要 no shutdown 启用端口") {
            return "After interface configuration, confirm whether no shutdown is needed".to_string();
        }
        zh.to_string()
    };

    let prompt_suffix = "（当前/历史提示符命中 when_prompt_regex）";
    let prompt_hint_en = " (current/history prompt matched when_prompt_regex)";
    let cleaned = s.reason.replace(prompt_suffix, "");
    if s.reason.contains("已匹配视图规则") {
        let mut note_en = String::new();
        if let Some(pos) = s.reason.find('：') {
            let note = s.reason[pos + 3..].trim();
            let note_map: [(&str, &str); 6] = [
                ("退出配置视图或下发完毕时，若提示符含未提交标记或存在策略未应用，提示人工确认补发", "On exiting the config view or after apply, prompt for manual confirmation to resend if the prompt shows an uncommitted marker or a policy is unapplied"),
                ("Cisco 部分版本 VLAN 创建/改名在退出 config-vlan 视图后才提交生效", "On some Cisco versions, VLAN create/rename is committed only after exiting the config-vlan view"),
                ("VLAN 配置建议退出视图后核验运行配置", "After VLAN configuration, exit the view and verify the running config"),
                ("部分策略/QoS 视图需应用绑定或退出视图后才生效", "Some policy/QoS views take effect only after applying a binding or exiting the view"),
                ("VLAN 创建/改名建议退出 config-vlan 视图后再核验", "After creating/renaming a VLAN, exit the config-vlan view before verifying"),
                ("Cisco 部分版本 VLAN 创建/改名在退出 config-vlan 视图后才提交生效", "On some Cisco versions, VLAN create/rename is committed only after exiting the config-vlan view"),
            ];
            for (zh_key, en_val) in note_map {
                if note == zh_key {
                    note_en = en_val.to_string();
                    break;
                }
            }
        }
        if !note_en.is_empty() {
            return format!(
                "Matched view rule '{}' ({}): {}",
                s.id, s.scope_or_stage, note_en
            );
        }
        return format!(
            "Matched view rule '{}' ({}); activation actions are still missing: {}",
            s.id,
            s.scope_or_stage,
            s.suggested_commands.join(" / ")
        );
    }
    let base = desc_en(&cleaned);
    if s.reason.contains(prompt_suffix) {
        return format!("{}{}", base, prompt_hint_en);
    }
    base
}

fn is_auto_stage(stage: &str) -> bool {
    stage.eq_ignore_ascii_case("commit") || stage.eq_ignore_ascii_case("activate")
}

fn suggested_actions_for(
    vendor: &VendorPack,
    command: &str,
    step: Option<&StepLog>,
    executed_commands: &[String],
) -> Vec<String> {
    let policy = &vendor.activation_policy;
    let mut actions: Vec<String> = Vec::new();
    let prompt = step.and_then(|s| s.prompt_after.as_deref());

    for action in &policy.device_actions {
        if is_auto_stage(&action.stage) {
            let prompt_ok = match &action.when_prompt_regex {
                Some(p) if !p.trim().is_empty() => match prompt {
                    Some(pr) => regex_match(p, pr),
                    None => true,
                },
                _ => true,
            };
            if prompt_ok {
                push_unique(&mut actions, action.command.clone());
            }
        }
    }

    for rule in &policy.view_rules {
        if rule
            .match_commands
            .iter()
            .any(|m| command_matches_rule(command, m))
        {
            for req in &rule.required_actions {
                push_unique(&mut actions, req.clone());
            }
        }
    }

    for action in &policy.device_actions {
        if action.stage.eq_ignore_ascii_case("save") && !action.optional {
            let already = executed_commands.iter().any(|c| eq_ignore(c, &action.command));
            if !already {
                push_unique(&mut actions, action.command.clone());
            }
        }
    }

    actions
}

fn parse_interface_blocks(cfg: &str) -> Vec<(String, Vec<String>)> {
    let mut blocks: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<(String, Vec<String>)> = None;
    for line in cfg.lines() {
        let stripped = line.trim_end_matches('\r');
        let trimmed = stripped.trim();
        let indented = stripped.starts_with(' ') || stripped.starts_with('\t');
        if !indented {
            if let Some(block) = current.take() {
                blocks.push(block);
            }
            let lower = trimmed.to_ascii_lowercase();
            if lower.starts_with("interface ") {
                current = Some((trimmed[10..].trim().to_string(), Vec::new()));
            }
        } else if let Some((_, lines)) = current.as_mut() {
            let norm = normalize_ws(trimmed);
            if !norm.is_empty() {
                lines.push(norm);
            }
        }
    }
    if let Some(block) = current.take() {
        blocks.push(block);
    }
    blocks
}

fn line_matches_item(line: &str, item_norm: &str) -> bool {
    if item_norm.is_empty() {
        return false;
    }
    line == item_norm || line.starts_with(&format!("{item_norm} "))
}

fn verify_after_apply(
    vendor: &VendorPack,
    user_commands: &[String],
    steps: &[StepLog],
    after_cfg: Option<&str>,
    executed_commands: &[String],
    prompt_uncommitted: bool,
    en: bool,
) -> VerifyReport {
    let policy = &vendor.activation_policy;
    let ignore_res: Vec<Regex> = policy
        .post_apply_verify
        .ignore_line_patterns
        .iter()
        .filter_map(|p| Regex::new(p).ok())
        .collect();

    let mut expected: Vec<(usize, String)> = Vec::new();
    for (idx, cmd) in user_commands.iter().enumerate() {
        let trimmed = cmd.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if matches!(lower.as_str(), "exit" | "quit" | "return" | "end") {
            continue;
        }
        if eq_ignore(trimmed, &vendor.commands.enter_config)
            || eq_ignore(trimmed, &vendor.commands.exit_config)
            || eq_ignore(trimmed, &vendor.commands.save_config)
            || eq_ignore(trimmed, &vendor.commands.disable_paging)
            || eq_ignore(trimmed, &vendor.paging.disable_cmd)
            || policy
                .post_apply_verify
                .disable_paging_cmd
                .as_deref()
                .map(|d| eq_ignore(trimmed, d))
                .unwrap_or(false)
        {
            continue;
        }
        if policy
            .device_actions
            .iter()
            .any(|a| eq_ignore(trimmed, &a.command))
        {
            continue;
        }
        if ignore_res.iter().any(|re| re.is_match(trimmed)) {
            continue;
        }
        expected.push((idx, trimmed.to_string()));
    }

    let mut effective_items: Vec<String> = Vec::new();
    let mut missing_items: Vec<MissingItemDetail> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let after_text = after_cfg.unwrap_or("");
    let after_present = after_cfg.is_some();
    let after_norm_lines: Vec<String> = after_text
        .lines()
        .map(normalize_ws)
        .filter(|l| !l.is_empty())
        .collect();

    for (idx, cmd) in &expected {
        let item_norm = normalize_ws(cmd);
        let found = after_present
            && after_norm_lines
                .iter()
                .any(|line| line_matches_item(line, &item_norm));
        if found {
            if !effective_items.iter().any(|e| eq_ignore(e, cmd)) {
                effective_items.push(cmd.clone());
            }
            continue;
        }
        let step = steps.get(*idx);
        let raw_output = step.map(|s| s.raw_output.clone()).unwrap_or_default();
        let prompt_after = step.and_then(|s| s.prompt_after.clone());
        let reason = if !after_present {
            if en {
                "Could not fetch the after running config (after.cfg); activation cannot be confirmed for this item".to_string()
            } else {
                "未能抓取改后运行配置 after.cfg，无法确认该配置项是否生效".to_string()
            }
        } else if {
            let lower = raw_output.to_ascii_lowercase();
            lower.contains("not applied") || lower.contains("warning") || lower.contains("error")
        } {
            if en {
                "Device output contains warning/not-applied hints, and this item was not found in after.cfg".to_string()
            } else {
                "设备回显含告警/未应用提示，且改后运行配置 after.cfg 中未找到该配置项".to_string()
            }
        } else if prompt_uncommitted {
            if en {
                "Final prompt still shows an uncommitted marker; this item was not found in after.cfg (it may not be committed yet)".to_string()
            } else {
                "最终提示符仍含未提交标记，改后运行配置 after.cfg 中未找到该配置项（可能未提交生效）".to_string()
            }
        } else if en {
            "This item was not found in after.cfg (the device may have ignored it or the syntax does not match)".to_string()
        } else {
            "改后运行配置 after.cfg 中未找到该配置项（可能被设备忽略或语法不匹配）".to_string()
        };
        let suggested_actions = suggested_actions_for(vendor, cmd, step, executed_commands);
        missing_items.push(MissingItemDetail {
            command: cmd.clone(),
            step_index: Some(*idx),
            raw_output,
            prompt_after,
            reason,
            suggested_actions,
        });
    }

    // 状态反义核验：已配置接口在 after.cfg 中仍为 shutdown 时告警
    if after_present {
        let blocks = parse_interface_blocks(after_text);
        let mut configured_ifaces: Vec<(usize, String)> = Vec::new();
        for (idx, cmd) in user_commands.iter().enumerate() {
            let trimmed = cmd.trim();
            if trimmed.len() > 10 && trimmed[..10].eq_ignore_ascii_case("interface ") {
                configured_ifaces.push((idx, trimmed[10..].trim().to_string()));
            }
        }
        for (idx, iface_name) in configured_ifaces {
            let Some((_, block_lines)) = blocks
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(&iface_name))
            else {
                continue;
            };
            let has_shutdown = block_lines
                .iter()
                .any(|line| line.eq_ignore_ascii_case("shutdown"));
            if !has_shutdown {
                continue;
            }
            let enable_candidates: Vec<String> = policy
                .view_rules
                .iter()
                .filter(|r| {
                    r.scope.eq_ignore_ascii_case("interface")
                        || r.match_commands
                            .iter()
                            .any(|m| m.to_ascii_lowercase().contains("interface"))
                })
                .flat_map(|r| r.required_actions.iter().cloned())
                .filter(|a| {
                    let lower = a.to_ascii_lowercase();
                    lower.contains("shutdown") || lower.contains("enable")
                })
                .map(|a| a.trim().to_string())
                .filter(|a| !a.is_empty())
                .collect();
            let enable_cmd = enable_candidates
                .first()
                .cloned()
                .unwrap_or_else(|| "no shutdown".to_string());
            let enable_was_issued = executed_commands.iter().any(|c| {
                eq_ignore(c, &enable_cmd)
                    || enable_candidates
                        .iter()
                        .any(|cand| eq_ignore(c, cand))
            });
            if missing_items.iter().any(|m| {
                m.command.eq_ignore_ascii_case(&enable_cmd) && m.reason.contains(&iface_name)
            }) {
                continue;
            }
            let reason = if enable_was_issued {
                if en {
                    format!(
                        "Activation command {enable_cmd} was sent, but interface {iface_name} is still shutdown in after.cfg"
                    )
                } else {
                    format!(
                        "已下发启用命令 {} 但 after.cfg 接口 {} 仍为 shutdown 状态",
                        enable_cmd, iface_name
                    )
                }
            } else if en {
                format!(
                    "Interface {iface_name} is still shutdown in after.cfg; missing activation command {enable_cmd}"
                )
            } else {
                format!(
                    "接口 {} 在 after.cfg 中仍为 shutdown 状态，缺少启用命令 {}",
                    iface_name, enable_cmd
                )
            };
            let step = steps.get(idx);
            missing_items.push(MissingItemDetail {
                command: enable_cmd,
                step_index: Some(idx),
                raw_output: step.map(|s| s.raw_output.clone()).unwrap_or_default(),
                prompt_after: step.and_then(|s| s.prompt_after.clone()),
                reason,
                suggested_actions: if enable_candidates.is_empty() {
                    vec!["no shutdown".to_string()]
                } else {
                    enable_candidates
                },
            });
        }
    }

    if !after_present {
        push_unique(
            &mut warnings,
            if en {
                "Could not fetch the after running config (after.cfg); verification results are for reference only".to_string()
            } else {
                "未能抓取改后运行配置 after.cfg，改后核验结果仅供参考".to_string()
            },
        );
    }
    for step in steps {
        for sig in &step.signals {
            if sig.severity.eq_ignore_ascii_case("warn")
                || sig.severity.eq_ignore_ascii_case("error")
            {
                push_unique(
                    &mut warnings,
                    if en {
                        format!(
                            "Command '{}' matched [{}] signal: {} ({})",
                            step.command, sig.severity, sig.hint, sig.matched
                        )
                    } else {
                        format!(
                            "命令 '{}' 命中[{}]信号：{}（{}）",
                            step.command, sig.severity, sig.hint, sig.matched
                        )
                    },
                );
            }
        }
    }
    for item in &missing_items {
        push_unique(
            &mut warnings,
            if en {
                format!("Not effective: {} ({})", item.command, item.reason)
            } else {
                format!("未生效: {}（{}）", item.command, item.reason)
            },
        );
    }
    if prompt_uncommitted {
        let prompt_hint = steps
            .iter()
            .rev()
            .find_map(|s| s.prompt_after.clone())
            .unwrap_or_default();
        push_unique(
            &mut warnings,
            if en {
                format!(
                    "Final prompt {} still shows an uncommitted marker [*...]; the configuration may not be committed yet",
                    prompt_hint
                )
            } else {
                format!(
                    "最终提示符 {} 仍含未提交标记 [*...]，配置可能未提交生效",
                    prompt_hint
                )
            },
        );
    }

    VerifyReport {
        all_effective: missing_items.is_empty() && !prompt_uncommitted,
        effective_items,
        missing_items,
        warnings,
        prompt_uncommitted,
    }
}

/// 执行器：非 dry_run 时向设备下发命令并落地三道防漏保险；dry_run 时仅只读预审不发送写命令。
pub async fn run_apply(
    vendor: &VendorPack,
    options: &ApplyOptions,
    mut transport: Option<&mut (dyn SwitchTransport + 'static)>,
) -> Result<ApplyReport, String> {
    let en = options
        .lang
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase().starts_with("en"))
        .unwrap_or(false);
    let commands: Vec<String> = options
        .commands
        .iter()
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .collect();
    if commands.is_empty() && !options.dry_run {
        return Err(if en {
            "Command list is empty; nothing to apply".to_string()
        } else {
            "命令列表为空，无可下发内容".to_string()
        });
    }

    let policy = &vendor.activation_policy;
    let disable_cmd = policy
        .post_apply_verify
        .disable_paging_cmd
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| vendor.commands.disable_paging.clone());
    let fetch_cmd = policy.post_apply_verify.fetch_running_cmd.trim().to_string();

    let mut global_warnings: Vec<String> = Vec::new();
    let mut before_cfg: Option<String> = None;

    if let Some(t) = transport.as_deref_mut() {
        if !disable_cmd.trim().is_empty() {
            let _ = t.send_command(&disable_cmd).await;
        }
        if !fetch_cmd.is_empty() {
            match t.send_command(&fetch_cmd).await {
                Ok(res) => before_cfg = Some(res.output),
                Err(e) => {
                    if !options.dry_run {
                        global_warnings.push(format!("抓取改前运行配置 before.cfg 失败: {e}"));
                    }
                }
            }
        }
    }

    if options.dry_run {
        let steps: Vec<StepLog> = commands
            .iter()
            .enumerate()
            .map(|(idx, cmd)| StepLog {
                index: idx,
                command: cmd.clone(),
                prompt_before: None,
                prompt_after: None,
                raw_output: String::new(),
                output: String::new(),
                pages_turned: 0,
                duration_ms: 0,
                skipped: true,
                synthetic: false,
                signals: Vec::new(),
            })
            .collect();
        let current_prompt = transport.as_ref().and_then(|t| t.current_prompt());
        let suggestions = build_suggestions(
            vendor,
            &commands,
            &steps,
            current_prompt.as_deref(),
            &[],
            en,
        );
        let mut verify = VerifyReport::default();
        verify.all_effective = false;
        verify.warnings.push(if en {
            "dry_run preflight mode: no write command was sent to the device and post-apply verification was skipped".to_string()
        } else {
            "dry_run 预审模式：未向设备发送任何写命令，改后核验未执行".to_string()
        });
        for w in &global_warnings {
            push_unique(&mut verify.warnings, w.clone());
        }
        return Ok(ApplyReport {
            ok: true,
            dry_run: true,
            vendor_id: vendor.id.clone(),
            steps,
            before_cfg,
            after_cfg: None,
            activation_suggestions: suggestions,
            warnings: verify.warnings.clone(),
            verify_report: verify,
        });
    }

    let transport = match transport {
        Some(t) => t,
        None => {
            return Err(if en {
                "A serial, SSH or Mock transport is required for non-dry_run mode".to_string()
            } else {
                "非 dry_run 模式必须提供串口、SSH 或 Mock 传输层".to_string()
            });
        }
    };

    let mut steps: Vec<StepLog> = Vec::new();
    for cmd in &commands {
        let res = transport
            .send_command(cmd)
            .await
            .map_err(|e| format!("命令 '{}' 执行失败: {}", cmd, e))?;
        let signals = analyze_signals(vendor, res.prompt_after.as_deref(), &res.raw_output);
        steps.push(StepLog {
            index: steps.len(),
            command: cmd.clone(),
            prompt_before: res.prompt_before,
            prompt_after: res.prompt_after,
            raw_output: res.raw_output,
            output: res.output,
            pages_turned: res.pages_turned,
            duration_ms: res.duration_ms,
            skipped: false,
            synthetic: false,
            signals,
        });
    }

    let mut executed_commands = commands.clone();
    let mut suggestions = build_suggestions(
        vendor,
        &commands,
        &steps,
        transport.current_prompt().as_deref(),
        &executed_commands,
        en,
    );

    if options.auto_activate {
        for action in &vendor.activation_policy.device_actions {
            if !is_auto_stage(&action.stage) {
                continue;
            }
            if executed_commands
                .iter()
                .any(|c| eq_ignore(c, &action.command))
            {
                continue;
            }
            let current_prompt = transport.current_prompt();
            let prompt_ok = match &action.when_prompt_regex {
                Some(p) if !p.trim().is_empty() => current_prompt
                    .as_deref()
                    .map(|pr| regex_match(p, pr))
                    .unwrap_or(false),
                _ => true,
            };
            if !prompt_ok {
                continue;
            }

            let mut res = transport
                .send_command(&action.command)
                .await
                .map_err(|e| format!("自动激活命令 '{}' 执行失败: {}", action.command, e))?;
            for rule in &action.auto_responses {
                let matched = regex_match(&rule.prompt_regex, &res.output)
                    || regex_match(&rule.prompt_regex, &res.raw_output);
                if matched {
                    if let Ok(follow) = transport.send_command(&rule.reply).await {
                        res.output.push_str(&follow.output);
                        res.raw_output.push_str(&follow.raw_output);
                        if follow.prompt_after.is_some() {
                            res.prompt_after = follow.prompt_after;
                        }
                        res.pages_turned += follow.pages_turned;
                        res.duration_ms += follow.duration_ms;
                    }
                }
            }
            let signals = analyze_signals(vendor, res.prompt_after.as_deref(), &res.raw_output);
            let step_index = steps.len();
            steps.push(StepLog {
                index: step_index,
                command: action.command.clone(),
                prompt_before: res.prompt_before,
                prompt_after: res.prompt_after,
                raw_output: res.raw_output,
                output: res.output,
                pages_turned: res.pages_turned,
                duration_ms: res.duration_ms,
                skipped: false,
                synthetic: true,
                signals,
            });
            executed_commands.push(action.command.clone());
            for suggestion in suggestions.iter_mut() {
                if suggestion.id == action.id {
                    suggestion.auto_executed = true;
                }
            }
        }
    }

    // 第三道保险：抓取改后运行配置 after.cfg
    let mut after_cfg: Option<String> = None;
    if !fetch_cmd.is_empty() {
        match transport.send_command(&fetch_cmd).await {
            Ok(res) => after_cfg = Some(res.output),
            Err(e) => {
                global_warnings.push(format!("抓取改后运行配置 after.cfg 失败: {e}"));
            }
        }
    }

    let final_prompt = transport.current_prompt();
    let prompt_uncommitted = prompt_looks_uncommitted(final_prompt.as_deref());
    let mut verify_report = verify_after_apply(
        vendor,
        &commands,
        &steps,
        after_cfg.as_deref(),
        &executed_commands,
        prompt_uncommitted,
        en,
    );
    for w in &global_warnings {
        push_unique(&mut verify_report.warnings, w.clone());
    }

    Ok(ApplyReport {
        ok: true,
        dry_run: false,
        vendor_id: vendor.id.clone(),
        steps,
        before_cfg,
        after_cfg,
        activation_suggestions: suggestions,
        warnings: verify_report.warnings.clone(),
        verify_report,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discover::assert_readonly_cmd;
    use crate::transport::mock::MockTransport;
    use crate::vendors::{self, VendorPack};

    fn load_vendors() -> Vec<VendorPack> {
        let res = vendors::load_vendors(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .expect("root")
                .join("vendors"),
        );
        assert!(res.errors.is_empty(), "vendor load errors: {:?}", res.errors);
        res.vendors
    }

    fn vendor_of(vendors: &[VendorPack], id: &str) -> VendorPack {
        vendors
            .iter()
            .find(|v| v.id == id)
            .unwrap_or_else(|| panic!("vendor {id} missing"))
            .clone()
    }

    #[tokio::test]
    async fn apply_huawei_two_phase_without_commit_detects_unapplied_and_traffic_policy() {
        let vendors = load_vendors();
        let vendor = vendor_of(&vendors, "huawei_vrp");
        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let options = ApplyOptions {
            vendor_id: "huawei_vrp".to_string(),
            commands: vec![
                "system-view".to_string(),
                "vlan 200".to_string(),
                "description OFFICE-UPLINK".to_string(),
                "acl number 3005".to_string(),
                "traffic-policy TP-OFFICE inbound".to_string(),
            ],
            auto_activate: false,
            dry_run: false,
            lang: None,
        };
        let report = run_apply(&vendor, &options, Some(&mut mock))
            .await
            .expect("apply ok");
        assert!(!report.dry_run);
        assert_eq!(report.steps.len(), 5);
        assert!(report.before_cfg.is_some());
        assert!(report.after_cfg.is_some());

        // 第一道：提示符 [*...] 与 Warning 被捕获
        let vlan_step = &report.steps[1];
        assert!(vlan_step.prompt_after.as_deref().unwrap_or("").contains("*HW-CORE-01"));
        assert!(vlan_step.signals.iter().any(|s| s.kind == "prompt" || s.kind == "prompt_generic"));
        assert!(vlan_step.signals.iter().any(|s| s.kind == "output" || s.kind == "output_generic"));
        let tp_step = &report.steps[4];
        assert!(tp_step.signals.iter().any(|s| s.matched.to_ascii_lowercase().contains("warning")));
        assert!(tp_step.signals.iter().any(|s| s.kind == "output"));

        // 第二道：来自 huawei_vrp.json 的 commit / save 建议
        let commit_suggestion = report
            .activation_suggestions
            .iter()
            .find(|s| s.id == "vrp_commit")
            .expect("commit suggestion");
        assert!(commit_suggestion.suggested_commands.iter().any(|c| c == "commit"));
        assert!(!commit_suggestion.auto_executed);
        let save_suggestion = report
            .activation_suggestions
            .iter()
            .find(|s| s.id == "vrp_save")
            .expect("save suggestion");
        assert!(save_suggestion.suggested_commands.iter().any(|c| c == "save"));
        assert!(!report
            .activation_suggestions
            .iter()
            .any(|s| s.auto_executed));

        // 第三道：未提交导致 vlan 200 等缺失，traffic-policy 静默失败被揪出
        let verify = &report.verify_report;
        assert!(!verify.all_effective);
        assert!(verify.prompt_uncommitted);
        assert!(verify.effective_items.is_empty());
        assert!(verify
            .missing_items
            .iter()
            .any(|m| m.command == "vlan 200"));
        let tp_missing = verify
            .missing_items
            .iter()
            .find(|m| m.command.contains("traffic-policy TP-OFFICE inbound"))
            .expect("traffic-policy must be missing");
        assert!(tp_missing
            .raw_output
            .contains("Warning: traffic-policy TP-OFFICE not applied"));
        assert!(tp_missing.prompt_after.as_deref().unwrap_or("").contains("*HW-CORE-01"));
        assert!(!tp_missing.suggested_actions.is_empty());
        assert!(verify
            .warnings
            .iter()
            .any(|w| w.contains("traffic-policy TP-OFFICE")));
        assert!(verify.warnings.iter().any(|w| w.contains("未提交")));
    }

    #[tokio::test]
    async fn apply_huawei_auto_activate_commits_but_still_catches_silent_traffic_policy() {
        let vendors = load_vendors();
        let vendor = vendor_of(&vendors, "huawei_vrp");
        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let options = ApplyOptions {
            vendor_id: "huawei_vrp".to_string(),
            commands: vec![
                "system-view".to_string(),
                "vlan 200".to_string(),
                "traffic-policy TP-OFFICE inbound".to_string(),
            ],
            auto_activate: true,
            dry_run: false,
            lang: None,
        };
        let report = run_apply(&vendor, &options, Some(&mut mock))
            .await
            .expect("apply ok");
        // 自动补发 commit（由 device_actions.command 驱动，而非硬编码）
        assert!(mock.sent_commands().iter().any(|c| c == "commit"));
        assert!(!mock.sent_commands().iter().any(|c| c == "save"));
        assert!(report.steps.iter().any(|s| s.synthetic && s.command == "commit"));

        let commit_suggestion = report
            .activation_suggestions
            .iter()
            .find(|s| s.id == "vrp_commit")
            .expect("commit suggestion exists");
        assert!(commit_suggestion.auto_executed);
        let save_suggestion = report
            .activation_suggestions
            .iter()
            .find(|s| s.id == "vrp_save")
            .expect("save suggestion exists");
        assert!(!save_suggestion.auto_executed);

        let verify = &report.verify_report;
        assert!(!verify.all_effective);
        assert!(verify.effective_items.iter().any(|c| c == "vlan 200"));
        assert!(!verify.effective_items.iter().any(|c| c.contains("traffic-policy")));
        assert!(verify
            .missing_items
            .iter()
            .any(|m| m.command.contains("traffic-policy TP-OFFICE inbound")));
        assert!(!verify.missing_items.iter().any(|m| m.command == "vlan 200"));
        assert!(!verify.prompt_uncommitted);
        assert!(report.after_cfg.as_deref().unwrap_or("").contains("vlan 200"));
        assert!(!report.after_cfg.as_deref().unwrap_or("").contains("TP-OFFICE"));
    }

    #[tokio::test]
    async fn apply_dry_run_sends_only_readonly_and_returns_preview_suggestions() {
        let vendors = load_vendors();
        let vendor = vendor_of(&vendors, "huawei_vrp");
        let mut mock = MockTransport::from_name(Some("huawei_two_phase"));
        let options = ApplyOptions {
            vendor_id: "huawei_vrp".to_string(),
            commands: vec![
                "system-view".to_string(),
                "vlan 200".to_string(),
                "traffic-policy TP-OFFICE inbound".to_string(),
            ],
            auto_activate: false,
            dry_run: true,
            lang: None,
        };
        let report = run_apply(&vendor, &options, Some(&mut mock))
            .await
            .expect("dry run ok");
        assert!(report.dry_run);
        assert!(report.steps.iter().all(|s| s.skipped));
        assert!(report.before_cfg.is_some());
        assert!(report.after_cfg.is_none());
        assert!(!report.activation_suggestions.is_empty());
        assert!(report
            .activation_suggestions
            .iter()
            .any(|s| s.suggested_commands.iter().any(|c| c == "save")));
        assert!(!report.verify_report.all_effective);
        for cmd in mock.sent_commands() {
            assert!(
                assert_readonly_cmd(cmd).is_ok(),
                "dry_run must not send write command: {cmd}"
            );
        }
        assert!(!mock.sent_commands().iter().any(|c| c == "system-view"));
        assert!(!mock.sent_commands().iter().any(|c| c == "vlan 200"));
    }

    #[tokio::test]
    async fn apply_cisco_missing_shutdown_and_service_policy_detected() {
        let vendors = load_vendors();
        let vendor = vendor_of(&vendors, "cisco_ios");
        let mut mock = MockTransport::from_name(Some("cisco_missing_activation"));
        let options = ApplyOptions {
            vendor_id: "cisco_ios".to_string(),
            commands: vec![
                "configure terminal".to_string(),
                "interface GigabitEthernet1/0/10".to_string(),
                "ip address 192.168.50.1 255.255.255.0".to_string(),
                "service-policy input PM-LIMIT".to_string(),
            ],
            auto_activate: false,
            dry_run: false,
            lang: None,
        };
        let report = run_apply(&vendor, &options, Some(&mut mock))
            .await
            .expect("apply ok");
        let ip_step = &report.steps[2];
        assert!(ip_step
            .raw_output
            .contains("Warning: Interface GigabitEthernet1/0/10 is currently administratively shutdown"));
        let verify = &report.verify_report;
        assert!(!verify.all_effective);
        assert!(verify.effective_items.iter().any(|c| c.contains("interface GigabitEthernet1/0/10")));
        assert!(verify.effective_items.iter().any(|c| c.contains("ip address 192.168.50.1")));
        assert!(verify
            .missing_items
            .iter()
            .any(|m| m.command.contains("service-policy input PM-LIMIT")));
        assert!(verify
            .missing_items
            .iter()
            .any(|m| m.command == "no shutdown" && m.reason.contains("shutdown")));
        assert!(report
            .activation_suggestions
            .iter()
            .any(|s| s.id == "ios_save" && s.suggested_commands.iter().any(|c| c == "write memory")));
    }
}
