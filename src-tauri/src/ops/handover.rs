use std::fs;
use std::path::Path;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::diff::{compute_diff, DiffStats};
use super::{build_zip_bytes, format_timestamps, sanitize_file_component, url_encode_component};
use crate::plans::{self, PlanDocument};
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

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandoverRequest {
    #[serde(default, alias = "planFile")]
    pub plan_file: Option<String>,
    #[serde(default, alias = "projectName", deserialize_with = "de_opt_text")]
    pub project_name: Option<String>,
    #[serde(default, alias = "reportHeader", deserialize_with = "de_opt_text")]
    pub report_header: Option<String>,
    #[serde(default, alias = "clientName", deserialize_with = "de_opt_text")]
    pub client_name: Option<String>,
    #[serde(default, alias = "contractorName", deserialize_with = "de_opt_text")]
    pub contractor_name: Option<String>,
    #[serde(default, alias = "acceptanceDate", deserialize_with = "de_opt_text")]
    pub acceptance_date: Option<String>,
    #[serde(default = "default_true", alias = "showFooterBrand")]
    pub show_footer_brand: bool,
    #[serde(default, alias = "beforeCfg", deserialize_with = "de_opt_text")]
    pub before_cfg: Option<String>,
    #[serde(default, alias = "afterCfg", deserialize_with = "de_opt_text")]
    pub after_cfg: Option<String>,
    #[serde(default, alias = "verifyReport")]
    pub verify_report: Option<Value>,
    #[serde(default, alias = "healthcheckReport")]
    pub healthcheck_report: Option<Value>,
    #[serde(default, alias = "discoverReport")]
    pub discover_report: Option<Value>,
    #[serde(default)]
    pub operator: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default = "default_true", alias = "includePlanVlans")]
    pub include_plan_vlans: bool,
    #[serde(default = "default_true", alias = "includeDevices")]
    pub include_devices: bool,
    #[serde(default = "default_true", alias = "includeHealthcheck")]
    pub include_healthcheck: bool,
    #[serde(default = "default_true", alias = "includeDiff")]
    pub include_diff: bool,
    #[serde(default = "default_true", alias = "includeRawBackups")]
    pub include_raw_backups: bool,
    /// 界面语言（"zh-CN" 或 "en"），用于生成对应语言的 A4 竣工验收单。
    #[serde(default, alias = "uiLang")]
    pub lang: Option<String>,
}

impl Default for HandoverRequest {
    fn default() -> Self {
        Self {
            plan_file: None,
            project_name: None,
            report_header: None,
            client_name: None,
            contractor_name: None,
            acceptance_date: None,
            show_footer_brand: true,
            before_cfg: None,
            after_cfg: None,
            verify_report: None,
            healthcheck_report: None,
            discover_report: None,
            operator: None,
            notes: None,
            include_plan_vlans: true,
            include_devices: true,
            include_healthcheck: true,
            include_diff: true,
            include_raw_backups: true,
            lang: None,
        }
    }
}

fn normalize_report(v: Option<Value>) -> Option<Value> {
    match v {
        None | Some(Value::Null) => None,
        Some(Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(serde_json::from_str::<Value>(trimmed).unwrap_or(Value::String(s)))
            }
        }
        Some(other) => Some(other),
    }
}

fn load_json_file(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<Value>(&text).ok()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn val_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn pick_field(v: &Value, keys: &[&str]) -> String {
    let Some(obj) = v.as_object() else {
        return String::new();
    };
    for k in keys {
        if let Some(x) = obj.get(*k) {
            let s = val_text(x);
            if !s.trim().is_empty() {
                return s;
            }
        }
    }
    String::new()
}

fn list_from_value(v: Option<&Value>) -> Vec<String> {
    let Some(v) = v else {
        return Vec::new();
    };
    let mut out = Vec::new();
    match v {
        Value::Array(arr) => {
            for item in arr {
                let text = match item {
                    Value::String(s) => s.clone(),
                    Value::Object(_) => {
                        let p = pick_field(
                            item,
                            &["command", "item", "name", "text", "title", "reason", "message"],
                        );
                        if p.is_empty() {
                            item.to_string()
                        } else {
                            p
                        }
                    }
                    other => val_text(other),
                };
                let t = text.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
            }
        }
        Value::String(s) => {
            for line in s.lines() {
                let t = line.trim();
                if !t.is_empty() {
                    out.push(t.to_string());
                }
            }
        }
        Value::Null => {}
        other => {
            let t = val_text(other);
            if !t.trim().is_empty() {
                out.push(t);
            }
        }
    }
    out
}

fn missing_details(v: Option<&Value>, en: bool) -> Vec<String> {
    let Some(v) = v else {
        return Vec::new();
    };
    let Some(arr) = v.as_array() else {
        return list_from_value(Some(v));
    };
    arr.iter()
        .map(|item| {
            if let Some(obj) = item.as_object() {
                let cmd = pick_field(item, &["command", "item", "name"]);
                let reason = pick_field(item, &["reason", "detail", "message"]);
                let actions = list_from_value(obj.get("suggested_actions"));
                let mut s = if cmd.is_empty() { item.to_string() } else { cmd };
                if !reason.is_empty() {
                    s = if en {
                        format!("{s} (reason: {reason})")
                    } else {
                        format!("{s}（原因：{reason}）")
                    };
                }
                if !actions.is_empty() {
                    let joined = actions.join(" / ");
                    s = if en {
                        format!("{s}; suggested: {joined}")
                    } else {
                        format!("{s}；建议：{joined}")
                    };
                }
                s
            } else {
                val_text(item)
            }
        })
        .filter(|s| !s.trim().is_empty())
        .collect()
}

fn status_badge(status: &str, en: bool) -> String {
    match status {
        "critical" => format!(
            "<span class=\"badge critical\">{}</span>",
            if en { "Critical" } else { "严重异常" }
        ),
        "warn" => format!(
            "<span class=\"badge warn\">{}</span>",
            if en { "Warning" } else { "存在提醒" }
        ),
        "ok" => format!(
            "<span class=\"badge ok\">{}</span>",
            if en { "Healthy" } else { "正常" }
        ),
        _ => format!("<span class=\"badge unknown\">{}</span>", esc(status)),
    }
}

struct HtmlContext {
    project: String,
    report_header: String,
    show_footer_brand: bool,
    site: String,
    client_name: String,
    contractor_name: String,
    acceptance_date: String,
    plan_updated: String,
    management_vlan: String,
    operator: String,
    notes: String,
    generated_at: String,
    vlans: Vec<Value>,
    devices: Vec<Value>,
    verify_report: Option<Value>,
    healthcheck_report: Option<Value>,
    discover_report: Option<Value>,
    diff_stats: Option<DiffStats>,
    include_plan_vlans: bool,
    include_devices: bool,
    include_healthcheck: bool,
    include_diff: bool,
    include_raw_backups: bool,
    lang: String,
}

fn render_vlan_rows(vlans: &[Value], en: bool) -> String {
    if vlans.is_empty() {
        return format!(
            "<tr><td colspan=\"4\" class=\"muted\">{}</td></tr>",
            if en {
                "No VLANs defined in the plan"
            } else {
                "规划文档未定义 VLAN"
            }
        );
    }
    let dash = |s: String| {
        if s.trim().is_empty() {
            "-".to_string()
        } else {
            s
        }
    };
    let mut rows = String::new();
    for v in vlans {
        let (id, name, purpose, subnet) = if v.is_object() {
            (
                pick_field(v, &["id", "vlan", "vid", "vlan_id"]),
                pick_field(v, &["name", "vlan_name"]),
                pick_field(v, &["purpose", "description", "desc", "note"]),
                pick_field(v, &["subnet", "gateway", "cidr", "network"]),
            )
        } else {
            (String::new(), val_text(v), String::new(), String::new())
        };
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            esc(&dash(id)),
            esc(&dash(name)),
            esc(&dash(purpose)),
            esc(&dash(subnet))
        ));
    }
    rows
}

fn render_device_rows(devices: &[Value], en: bool) -> String {
    if devices.is_empty() {
        return format!(
            "<tr><td colspan=\"5\" class=\"muted\">{}</td></tr>",
            if en {
                "No switch inventory defined in the plan"
            } else {
                "规划文档未定义交换机台账"
            }
        );
    }
    let dash = |s: String| {
        if s.trim().is_empty() {
            "-".to_string()
        } else {
            s
        }
    };
    let mut rows = String::new();
    for d in devices {
        let (name, vendor, model, mgmt_ip, role) = if d.is_object() {
            (
                pick_field(d, &["hostname", "name", "id"]),
                pick_field(d, &["vendor", "vendor_id", "vendor_name"]),
                pick_field(d, &["model", "device_model"]),
                pick_field(d, &["management_ip", "mgmt_ip", "ip", "ip_address"]),
                pick_field(d, &["role", "location", "position", "note"]),
            )
        } else {
            (val_text(d), String::new(), String::new(), String::new(), String::new())
        };
        rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            esc(&dash(name)),
            esc(&dash(vendor)),
            esc(&dash(model)),
            esc(&dash(mgmt_ip)),
            esc(&dash(role))
        ));
    }
    rows
}

fn render_verify_section(report: Option<&Value>, en: bool) -> String {
    let Some(v) = report else {
        return format!(
            "<p class=\"muted\">{}</p>",
            if en {
                "No configuration verification report is included in this handover package."
            } else {
                "本交付包未附带配置核验报告（未执行下发后核验或未传入）。"
            }
        );
    };
    if v.get("available").and_then(Value::as_bool) == Some(false) {
        return format!(
            "<p class=\"muted\">{}</p>",
            if en {
                "No configuration verification report is included in this handover package."
            } else {
                "本交付包未附带配置核验报告。"
            }
        );
    }
    let all_effective = v
        .get("all_effective")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let prompt_uncommitted = v
        .get("prompt_uncommitted")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let effective = list_from_value(v.get("effective_items"));
    let missing = missing_details(v.get("missing_items"), en);
    let warnings = list_from_value(v.get("warnings"));

    let badge = if all_effective {
        format!(
            "<span class=\"badge ok\">{}</span>",
            if en { "All effective" } else { "全部生效" }
        )
    } else {
        format!(
            "<span class=\"badge critical\">{}</span>",
            if en { "Not fully effective" } else { "未完全生效" }
        )
    };
    let mut html = String::new();
    if en {
        html.push_str(&format!(
            "<p>Verification result: {badge} &nbsp; <strong>{}</strong> effective, <strong>{}</strong> missing.</p>",
            effective.len(),
            missing.len()
        ));
    } else {
        html.push_str(&format!(
            "<p>核验结论：{badge}　生效项 <strong>{}</strong> 项，缺失项 <strong>{}</strong> 项。</p>",
            effective.len(),
            missing.len()
        ));
    }
    if prompt_uncommitted {
        if en {
            html.push_str(
                "<p class=\"warn-line\">The prompt indicates the configuration may be in a two-phase uncommitted state. Confirm that commit / save actions were executed.</p>",
            );
        } else {
            html.push_str(
                "<p class=\"warn-line\">提示符显示配置可能处于两阶段未提交状态，请确认已执行 commit / save 等提交动作。</p>",
            );
        }
    }
    if !effective.is_empty() {
        html.push_str(&format!(
            "<div class=\"sub-title\">{}</div><ul>",
            if en { "Effective items" } else { "已生效检查项" }
        ));
        for item in effective.iter().take(30) {
            html.push_str(&format!("<li>{}</li>", esc(item)));
        }
        html.push_str("</ul>");
    }
    if !missing.is_empty() {
        html.push_str(&format!(
            "<div class=\"sub-title critical-text\">{}</div><ul>",
            if en {
                "Not effective / pending items"
            } else {
                "未生效 / 待确认项"
            }
        ));
        for item in missing.iter().take(30) {
            html.push_str(&format!("<li>{}</li>", esc(item)));
        }
        html.push_str("</ul>");
    }
    if !warnings.is_empty() {
        html.push_str(&format!(
            "<div class=\"sub-title\">{}</div><ul>",
            if en { "Verification notes" } else { "核验提示" }
        ));
        for item in warnings.iter().take(20) {
            html.push_str(&format!("<li>{}</li>", esc(item)));
        }
        html.push_str("</ul>");
    }
    html
}

fn render_healthcheck_section(report: Option<&Value>, en: bool) -> String {
    let Some(v) = report else {
        return format!(
            "<p class=\"muted\">{}</p>",
            if en {
                "No read-only health check report is included in this handover package."
            } else {
                "本交付包未附带只读体检报告。"
            }
        );
    };
    if v.get("available").and_then(Value::as_bool) == Some(false) {
        return format!(
            "<p class=\"muted\">{}</p>",
            if en {
                "No read-only health check report is included in this handover package."
            } else {
                "本交付包未附带只读体检报告。"
            }
        );
    }
    let overall = v
        .get("overall_status")
        .and_then(Value::as_str)
        .unwrap_or("ok");
    let counts = v.get("summary_counts");
    let critical_n = counts
        .and_then(|c| c.get("critical"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let warn_n = counts
        .and_then(|c| c.get("warn"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let ok_n = counts
        .and_then(|c| c.get("ok"))
        .and_then(Value::as_u64)
        .unwrap_or(0);

    let mut html = String::new();
    if en {
        html.push_str(&format!(
            "<p>Overall health check result: {} &nbsp; <strong>{}</strong> critical categories, <strong>{}</strong> warning categories, <strong>{}</strong> healthy categories.</p>",
            status_badge(overall, en),
            critical_n,
            warn_n,
            ok_n
        ));
    } else {
        html.push_str(&format!(
            "<p>体检总体结论：{}　严重分类 <strong>{}</strong> 项，提醒分类 <strong>{}</strong> 项，正常分类 <strong>{}</strong> 项。</p>",
            status_badge(overall, en),
            critical_n,
            warn_n,
            ok_n
        ));
    }

    if let Some(sections) = v.get("sections").and_then(Value::as_array) {
        if !sections.is_empty() {
            if en {
                html.push_str("<table class=\"grid\"><thead><tr><th style=\"width:22%\">Category</th><th style=\"width:14%\">Status</th><th style=\"width:16%\">Commands</th><th>Findings</th></tr></thead><tbody>");
            } else {
                html.push_str("<table class=\"grid\"><thead><tr><th style=\"width:22%\">体检类别</th><th style=\"width:14%\">状态</th><th style=\"width:16%\">检查命令数</th><th>异常发现</th></tr></thead><tbody>");
            }
            for sec in sections {
                let title = pick_field(sec, &["title", "category"]);
                let status = sec.get("status").and_then(Value::as_str).unwrap_or("ok");
                let cmds = sec
                    .get("commands_run")
                    .and_then(Value::as_array)
                    .map(|a| a.len())
                    .unwrap_or(0);
                let findings = sec
                    .get("findings")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let finding_summary = if findings.is_empty() {
                    format!(
                        "<span class=\"muted\">{}</span>",
                        if en { "None" } else { "无异常" }
                    )
                } else {
                    let mut lines = Vec::new();
                    for f in findings.iter().take(5) {
                        let msg = pick_field(f, &["message", "line", "rule"]);
                        let sev = f.get("severity").and_then(Value::as_str).unwrap_or("");
                        let sev_label = match sev {
                            "critical" => {
                                if en { "Critical" } else { "严重" }
                            }
                            "warn" => {
                                if en { "Warning" } else { "提醒" }
                            }
                            _ => "",
                        };
                        if msg.is_empty() {
                            continue;
                        }
                        if sev_label.is_empty() {
                            lines.push(esc(&msg));
                        } else {
                            lines.push(format!("[{}] {}", sev_label, esc(&msg)));
                        }
                    }
                    if findings.len() > 5 {
                        if en {
                            lines.push(format!("... {} more findings", findings.len() - 5));
                        } else {
                            lines.push(format!("…… 另有 {} 条异常", findings.len() - 5));
                        }
                    }
                    if lines.is_empty() {
                        format!(
                            "<span class=\"muted\">{}</span>",
                            if en {
                                "Abnormal record present"
                            } else {
                                "存在异常记录"
                            }
                        )
                    } else {
                        lines.join("<br>")
                    }
                };
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc(&title),
                    status_badge(status, en),
                    cmds,
                    finding_summary
                ));
            }
            html.push_str("</tbody></table>");
        }
    }
    html
}

fn render_handover_html(ctx: &HtmlContext) -> String {
    let en = ctx.lang == "en";
    let dash = |s: &str| {
        if s.trim().is_empty() {
            "—".to_string()
        } else {
            s.to_string()
        }
    };
    let title = if ctx.project.trim().is_empty() {
        if en {
            "Untitled Project".to_string()
        } else {
            "未命名项目".to_string()
        }
    } else {
        ctx.project.clone()
    };
    let accept_date_display = if ctx.acceptance_date.trim().is_empty() {
        ctx.generated_at.clone()
    } else {
        ctx.acceptance_date.trim().to_string()
    };
    let notes_html = esc(&ctx.notes).replace('\n', "<br>");
    let verify_html = render_verify_section(ctx.verify_report.as_ref(), en);
    let health_html = render_healthcheck_section(ctx.healthcheck_report.as_ref(), en);
    let diff_html = if let Some(stats) = &ctx.diff_stats {
        if en {
            format!(
                "<p>Before / after running config diff: <strong>{}</strong> lines added, <strong>{}</strong> lines removed, <strong>{}</strong> lines unchanged.</p><p class=\"muted\">See the full line-level diff in 02_配置与Diff/diff.txt inside the handover package{}.</p>",
                stats.added,
                stats.removed,
                stats.unchanged,
                if ctx.include_raw_backups {
                    "; raw snapshots before.cfg and after.cfg are in the same folder"
                } else {
                    ""
                }
            )
        } else {
            format!(
                "<p>改前 / 改后运行配置对比统计：新增 <strong>{}</strong> 行，删除 <strong>{}</strong> 行，未变化 <strong>{}</strong> 行。</p><p class=\"muted\">完整行级差异见交付压缩包内 02_配置与Diff/diff.txt{}。</p>",
                stats.added,
                stats.removed,
                stats.unchanged,
                if ctx.include_raw_backups {
                    "，原始配置快照见同目录 before.cfg 与 after.cfg"
                } else {
                    ""
                }
            )
        }
    } else if en {
        "<p class=\"muted\">No before/after running config was provided; no configuration diff was generated.</p>".to_string()
    } else {
        "<p class=\"muted\">未同时提供改前与改后运行配置，本次未生成配置变更 Diff。</p>".to_string()
    };

    let health_stat_label = match ctx
        .healthcheck_report
        .as_ref()
        .and_then(|v| v.get("overall_status"))
        .and_then(Value::as_str)
    {
        Some("ok") => {
            if en {
                "All healthy"
            } else {
                "全部正常"
            }
        }
        Some("warn") => {
            if en {
                "Warnings"
            } else {
                "存在提醒"
            }
        }
        Some("critical") => {
            if en {
                "Action required"
            } else {
                "待处理异常"
            }
        }
        _ => {
            if en {
                "Not included"
            } else {
                "未附带"
            }
        }
    };
    let mgmt_vlan_display = if en && ctx.management_vlan.trim() == "未指定" {
        "Not specified".to_string()
    } else {
        ctx.management_vlan.clone()
    };

    let mut html = String::new();
    let raw_head = r#"<!DOCTYPE html>
<html lang="__LANG__">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>__TITLE__</title>
<style>
* { box-sizing: border-box; }
body { font-family: "Microsoft YaHei", "PingFang SC", "Segoe UI", Arial, sans-serif; color: #1b2430; margin: 0; background: #edf1f5; font-size: 13px; line-height: 1.6; }
.page { max-width: 920px; margin: 22px auto; background: #ffffff; padding: 34px 40px 28px; border: 1px solid #d7e0ea; border-radius: 6px; box-shadow: 0 8px 28px rgba(15, 23, 42, 0.08); }
.doc-head { border-bottom: 2px solid #1d4e89; padding-bottom: 14px; margin-bottom: 18px; text-align: center; }
.doc-kicker { font-size: 11px; letter-spacing: 3px; color: #64748b; text-transform: uppercase; margin-bottom: 4px; }
.doc-brand { font-size: 13.5px; font-weight: 700; color: #1d4e89; margin-bottom: 4px; letter-spacing: 0.5px; }
h1 { font-size: 24px; text-align: center; margin: 0 0 6px; letter-spacing: 2px; color: #0f294a; }
.sub { text-align: center; color: #4e5d6c; font-size: 12px; }
.kpi-strip { display: grid; grid-template-columns: repeat(4, 1fr); gap: 10px; margin: 14px 0 6px; }
.kpi-box { border: 1px solid #d7e0ea; background: #f8fafc; border-radius: 6px; padding: 9px 12px; }
.kpi-label { font-size: 11px; color: #64748b; }
.kpi-val { font-size: 16px; font-weight: 700; color: #0f294a; margin-top: 2px; }
h2 { font-size: 14.5px; border-left: 4px solid #1d4e89; background: #f4f7fb; padding: 5px 10px; margin: 20px 0 10px; color: #0f294a; border-radius: 0 4px 4px 0; }
table { width: 100%; border-collapse: collapse; margin-bottom: 8px; }
table.meta td, table.meta th, table.grid td, table.grid th, table.sign td, table.sign th { border: 1px solid #cbd5e1; padding: 7px 9px; vertical-align: top; }
table.grid th, table.meta th, table.sign th { background: #f1f5f9; font-weight: 600; text-align: left; color: #1e293b; }
table.meta th { width: 16%; white-space: nowrap; background: #f6f8fb; }
table.meta td { width: 34%; }
.badge { display: inline-block; padding: 1px 8px; border-radius: 10px; font-size: 12px; font-weight: 600; }
.badge.ok { background: #dcfce7; color: #166534; }
.badge.warn { background: #fef3c7; color: #92400e; }
.badge.critical { background: #fee2e2; color: #b91c1c; }
.badge.unknown { background: #e2e8f0; color: #334155; }
.muted { color: #64748b; }
.sub-title { font-weight: 600; margin: 8px 0 2px; color: #334155; }
ul { margin: 4px 0 10px 20px; padding: 0; }
.warn-line { color: #92400e; background: #fffbeb; border: 1px solid #fde68a; padding: 6px 10px; border-radius: 4px; }
.critical-text { color: #b91c1c; }
.sign-note { font-size: 12px; color: #475569; margin: 6px 0 10px; }
table.sign td { height: 74px; }
.sign-meta { font-size: 12px; color: #334155; margin-bottom: 18px; }
.sign-line { font-size: 12px; color: #64748b; }
.stamp-box { display: inline-block; margin-left: 16px; color: #94a3b8; font-size: 11px; }
.footer { margin-top: 22px; padding-top: 10px; border-top: 1px dashed #cbd5e1; font-size: 11px; color: #64748b; text-align: center; }
.footer-brand { margin-top: 4px; font-size: 10px; color: #94a3b8; letter-spacing: 0.4px; }
@page { size: A4; margin: 12mm; }
@media print {
  body { background: #ffffff; font-size: 11.5px; }
  .page { max-width: none; margin: 0; padding: 0; border: none; border-radius: 0; box-shadow: none; }
  h2 { break-after: avoid; }
  table, tr, li, .kpi-strip { break-inside: avoid; }
}
</style>
</head>
<body>
<div class="page">
"#;
    let localized_head = raw_head
        .replace("__LANG__", &ctx.lang)
        .replace(
            "__TITLE__",
            if en {
                "Project Acceptance Report"
            } else {
                "项目竣工验收单"
            },
        );
    html.push_str(&localized_head);
    let header_brand_html = if ctx.report_header.trim().is_empty() {
        String::new()
    } else {
        format!(
            "    <div class=\"doc-brand\">{}</div>\n",
            esc(ctx.report_header.trim())
        )
    };
    if en {
        html.push_str(&format!(
            "  <div class=\"doc-head\">\n    <div class=\"doc-kicker\">NETWORK DELIVERY &amp; ACCEPTANCE REPORT</div>\n{}    <h1>Switch Project Acceptance Report</h1>\n    <div class=\"sub\">Network delivery archive · Project: {} · Acceptance date: {}</div>\n  </div>\n",
            header_brand_html,
            esc(&title),
            esc(&accept_date_display)
        ));
    } else {
        html.push_str(&format!(
            "  <div class=\"doc-head\">\n    <div class=\"doc-kicker\">NETWORK DELIVERY &amp; ACCEPTANCE REPORT</div>\n{}    <h1>交换机项目竣工验收单</h1>\n    <div class=\"sub\">网络工程交付归档 · 项目：{} · 验收日期：{}</div>\n  </div>\n",
            header_brand_html,
            esc(&title),
            esc(&accept_date_display)
        ));
    }

    let kpi_labels = if en {
        ["Planned VLANs", "Switches", "Management VLAN", "Health Check Result"]
    } else {
        ["规划 VLAN 数", "交换机设备数", "管理 VLAN", "只读体检结论"]
    };
    html.push_str("  <div class=\"kpi-strip\">\n");
    html.push_str(&format!(
        "    <div class=\"kpi-box\"><div class=\"kpi-label\">{}</div><div class=\"kpi-val\">{}</div></div>\n",
        kpi_labels[0],
        ctx.vlans.len()
    ));
    html.push_str(&format!(
        "    <div class=\"kpi-box\"><div class=\"kpi-label\">{}</div><div class=\"kpi-val\">{}</div></div>\n",
        kpi_labels[1],
        ctx.devices.len()
    ));
    html.push_str(&format!(
        "    <div class=\"kpi-box\"><div class=\"kpi-label\">{}</div><div class=\"kpi-val\">{}</div></div>\n",
        kpi_labels[2],
        esc(&dash(&mgmt_vlan_display))
    ));
    html.push_str(&format!(
        "    <div class=\"kpi-box\"><div class=\"kpi-label\">{}</div><div class=\"kpi-val\">{}</div></div>\n",
        kpi_labels[3],
        esc(health_stat_label)
    ));
    html.push_str("  </div>\n");

    let mut sec_no = 1usize;
    let sec_title = |n: usize, en_title: &str, zh_title: &str| -> String {
        if en {
            format!("  <h2>{n}. {en_title}</h2>\n")
        } else {
            let cn = match n {
                1 => "一",
                2 => "二",
                3 => "三",
                4 => "四",
                5 => "五",
                6 => "六",
                7 => "七",
                _ => "附",
            };
            format!("  <h2>{cn}、{zh_title}</h2>\n")
        }
    };

    html.push_str(&sec_title(sec_no, "Project Overview", "项目概况"));
    sec_no += 1;
    html.push_str("  <table class=\"meta\">\n");
    if en {
        html.push_str(&format!(
            "    <tr><th>Project</th><td>{}</td><th>Site</th><td>{}</td></tr>\n",
            esc(&title),
            esc(&dash(&ctx.site))
        ));
        html.push_str(&format!(
            "    <tr><th>Client</th><td>{}</td><th>Contractor</th><td>{}</td></tr>\n",
            esc(&dash(&ctx.client_name)),
            esc(&dash(&ctx.contractor_name))
        ));
        html.push_str(&format!(
            "    <tr><th>Field Engineer</th><td>{}</td><th>Acceptance Date</th><td>{}</td></tr>\n",
            esc(&dash(&ctx.operator)),
            esc(&accept_date_display)
        ));
        html.push_str(&format!(
            "    <tr><th>Management VLAN</th><td>{}</td><th>Report Generated</th><td>{}</td></tr>\n",
            esc(&dash(&mgmt_vlan_display)),
            esc(&ctx.generated_at)
        ));
        html.push_str(&format!(
            "    <tr><th>Notes</th><td colspan=\"3\">{}</td></tr>\n  </table>\n",
            if notes_html.trim().is_empty() {
                "—".to_string()
            } else {
                notes_html
            }
        ));
    } else {
        html.push_str(&format!(
            "    <tr><th>项目名称</th><td>{}</td><th>实施站点</th><td>{}</td></tr>\n",
            esc(&title),
            esc(&dash(&ctx.site))
        ));
        html.push_str(&format!(
            "    <tr><th>甲方单位</th><td>{}</td><th>施工单位</th><td>{}</td></tr>\n",
            esc(&dash(&ctx.client_name)),
            esc(&dash(&ctx.contractor_name))
        ));
        html.push_str(&format!(
            "    <tr><th>现场工程师</th><td>{}</td><th>验收日期</th><td>{}</td></tr>\n",
            esc(&dash(&ctx.operator)),
            esc(&accept_date_display)
        ));
        html.push_str(&format!(
            "    <tr><th>管理 VLAN</th><td>{}</td><th>报告生成时间</th><td>{}</td></tr>\n",
            esc(&dash(&mgmt_vlan_display)),
            esc(&ctx.generated_at)
        ));
        html.push_str(&format!(
            "    <tr><th>备注说明</th><td colspan=\"3\">{}</td></tr>\n  </table>\n",
            if notes_html.trim().is_empty() {
                "—".to_string()
            } else {
                notes_html
            }
        ));
    }

    if ctx.include_plan_vlans {
        html.push_str(&sec_title(sec_no, "VLAN Plan", "VLAN 规划表"));
        sec_no += 1;
        if en {
            html.push_str("  <table class=\"grid\">\n    <thead><tr><th style=\"width:12%\">VLAN ID</th><th style=\"width:22%\">Name</th><th style=\"width:33%\">Purpose / Description</th><th>Subnet / Gateway</th></tr></thead>\n    <tbody>\n");
        } else {
            html.push_str("  <table class=\"grid\">\n    <thead><tr><th style=\"width:12%\">VLAN ID</th><th style=\"width:22%\">名称</th><th style=\"width:33%\">用途 / 描述</th><th>网段 / 网关</th></tr></thead>\n    <tbody>\n");
        }
        html.push_str(&render_vlan_rows(&ctx.vlans, en));
        html.push_str("\n    </tbody>\n  </table>\n");
    }

    if ctx.include_devices {
        html.push_str(&sec_title(sec_no, "Switch Inventory", "交换机台账"));
        sec_no += 1;
        if en {
            html.push_str("  <table class=\"grid\">\n    <thead><tr><th style=\"width:18%\">Device</th><th style=\"width:16%\">Vendor</th><th style=\"width:20%\">Model</th><th style=\"width:18%\">Management IP</th><th>Role / Location</th></tr></thead>\n    <tbody>\n");
        } else {
            html.push_str("  <table class=\"grid\">\n    <thead><tr><th style=\"width:18%\">设备名称</th><th style=\"width:16%\">品牌</th><th style=\"width:20%\">型号</th><th style=\"width:18%\">管理地址</th><th>角色 / 位置</th></tr></thead>\n    <tbody>\n");
        }
        html.push_str(&render_device_rows(&ctx.devices, en));
        html.push_str("\n    </tbody>\n  </table>\n");
    }

    html.push_str(&sec_title(
        sec_no,
        "Configuration Activation Verification Summary",
        "配置生效核验摘要",
    ));
    sec_no += 1;
    html.push_str(&verify_html);
    html.push_str("\n");

    if ctx.include_healthcheck {
        html.push_str(&sec_title(sec_no, "Read-Only Health Check Summary", "只读体检摘要"));
        sec_no += 1;
        html.push_str(&health_html);
        html.push_str("\n");
    }

    if ctx.include_diff {
        html.push_str(&sec_title(sec_no, "Configuration Change Diff Summary", "配置变更 Diff 摘要"));
        sec_no += 1;
        html.push_str(&diff_html);
        html.push_str("\n");
    }

    html.push_str(&sec_title(
        sec_no,
        "Acceptance Conclusion & Signatures",
        "验收结论与双方签字盖章",
    ));
    if en {
        html.push_str("  <p class=\"sign-note\">Acceptance conclusion: The network device configuration above has been implemented and verified against the project plan. The device status and inspection results have been confirmed on site by both parties.</p>\n");
        html.push_str("  <table class=\"sign\">\n    <thead><tr><th style=\"width:22%\">Role</th><th style=\"width:52%\">Signature (company stamp)</th><th>Date</th></tr></thead>\n    <tbody>\n");
        html.push_str(&format!(
            "      <tr><td><strong>Client (Customer)</strong></td><td><div class=\"sign-meta\">Organization: {}</div><div class=\"sign-line\">Signature: ___________________<span class=\"stamp-box\">(Company stamp)</span></div></td><td>{}</td></tr>\n",
            esc(&dash(&ctx.client_name)),
            esc(&accept_date_display)
        ));
        html.push_str(&format!(
            "      <tr><td><strong>Contractor</strong></td><td><div class=\"sign-meta\">Organization: {} &nbsp; Engineer: {}</div><div class=\"sign-line\">Signature: ___________________<span class=\"stamp-box\">(Company stamp)</span></div></td><td>{}</td></tr>\n",
            esc(&dash(&ctx.contractor_name)),
            esc(&dash(&ctx.operator)),
            esc(&accept_date_display)
        ));
        html.push_str("      <tr><td><strong>Supervisor / Witness (if any)</strong></td><td><div class=\"sign-meta\">Organization: —</div><div class=\"sign-line\">Signature: ___________________<span class=\"stamp-box\">(Company stamp)</span></div></td><td></td></tr>\n");
        html.push_str("    </tbody>\n  </table>\n");
    } else {
        html.push_str("  <p class=\"sign-note\">验收结论：上述网络设备配置已按项目规划完成实施与核验，设备运行状态及巡检结果已由双方现场确认无误。</p>\n");
        html.push_str("  <table class=\"sign\">\n    <thead><tr><th style=\"width:22%\">验收角色</th><th style=\"width:52%\">单位 / 责任人签字（盖章）</th><th>签署日期</th></tr></thead>\n    <tbody>\n");
        html.push_str(&format!(
            "      <tr><td><strong>甲方（客户单位）</strong></td><td><div class=\"sign-meta\">单位：{}</div><div class=\"sign-line\">签字：___________________<span class=\"stamp-box\">（公章）</span></div></td><td>{}</td></tr>\n",
            esc(&dash(&ctx.client_name)),
            esc(&accept_date_display)
        ));
        html.push_str(&format!(
            "      <tr><td><strong>乙方（施工单位）</strong></td><td><div class=\"sign-meta\">单位：{}　工程师：{}</div><div class=\"sign-line\">签字：___________________<span class=\"stamp-box\">（公章）</span></div></td><td>{}</td></tr>\n",
            esc(&dash(&ctx.contractor_name)),
            esc(&dash(&ctx.operator)),
            esc(&accept_date_display)
        ));
        html.push_str("      <tr><td><strong>监理 / 见证方（如有）</strong></td><td><div class=\"sign-meta\">单位：—</div><div class=\"sign-line\">签字：___________________<span class=\"stamp-box\">（公章）</span></div></td><td></td></tr>\n");
        html.push_str("    </tbody>\n  </table>\n");
    }
    let footer_brand_html = if ctx.show_footer_brand {
        "\n    <div class=\"footer-brand\">Generated by SwitchKit</div>"
    } else {
        ""
    };
    if en {
        html.push_str(&format!(
            "  <div class=\"footer\">This acceptance report was generated offline (plan updated: {}). The plan, config snapshots, diff and health check report are archived in the same handover package.{}\n  </div>\n</div>\n</body>\n</html>\n",
            esc(&dash(&ctx.plan_updated)),
            footer_brand_html
        ));
    } else {
        html.push_str(&format!(
            "  <div class=\"footer\">本验收单离线生成（规划更新日期：{}），配套规划、配置快照、Diff 与体检报告均归档于同一交付压缩包内。{}\n  </div>\n</div>\n</body>\n</html>\n",
            esc(&dash(&ctx.plan_updated)),
            footer_brand_html
        ));
    }

    html
}

fn json_entry_or_placeholder(v: Option<&Value>, note: &str) -> String {
    match v {
        Some(val) => serde_json::to_string_pretty(val).unwrap_or_else(|_| "{}".to_string()),
        None => format!(
            "{{\n  \"available\": false,\n  \"note\": \"{}\"\n}}\n",
            note
        ),
    }
}

fn format_human_ts(stamp: &str) -> String {
    let b = stamp.as_bytes();
    if b.len() == 15 && stamp.chars().all(|c| c.is_ascii()) {
        format!(
            "{}-{}-{} {}:{}:{} UTC",
            &stamp[0..4],
            &stamp[4..6],
            &stamp[6..8],
            &stamp[9..11],
            &stamp[11..13],
            &stamp[13..15]
        )
    } else {
        stamp.to_string()
    }
}

struct PreparedHandover {
    ctx: HtmlContext,
    plan_text: String,
    before_text: String,
    after_text: String,
    diff_text: String,
    stamp: String,
    safe_project: String,
}

fn prepare_handover_context(
    data_dir: &Path,
    req: &HandoverRequest,
) -> Result<PreparedHandover, String> {
    let plan_file = req
        .plan_file
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("plans/plan.example.json");

    let (_api_plan_rel, plan_text, doc): (String, String, PlanDocument) =
        plans::read_plan(&paths::plans_dir(data_dir), plan_file)
            .map_err(|e| format!("读取项目规划失败: {e}"))?;

    let output = paths::output_dir(data_dir);
    let latest_apply = load_json_file(&output.join("latest_apply.json"));

    let before_cfg = req
        .before_cfg
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            latest_apply
                .as_ref()
                .and_then(|v| v.get("before_cfg"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .filter(|s| !s.trim().is_empty())
        })
        .or_else(|| {
            fs::read_to_string(output.join("latest_before.cfg"))
                .ok()
                .filter(|s| !s.trim().is_empty())
        });

    let after_cfg = req
        .after_cfg
        .clone()
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            latest_apply
                .as_ref()
                .and_then(|v| v.get("after_cfg"))
                .and_then(Value::as_str)
                .map(str::to_string)
                .filter(|s| !s.trim().is_empty())
        })
        .or_else(|| {
            fs::read_to_string(output.join("latest_after.cfg"))
                .ok()
                .filter(|s| !s.trim().is_empty())
        });

    let verify_report = normalize_report(req.verify_report.clone())
        .or_else(|| latest_apply.as_ref().and_then(|v| v.get("verify_report")).cloned())
        .or_else(|| load_json_file(&output.join("latest_verify.json")));
    let healthcheck_report = if req.include_healthcheck {
        normalize_report(req.healthcheck_report.clone())
            .or_else(|| load_json_file(&output.join("latest_healthcheck.json")))
    } else {
        None
    };
    let discover_report = normalize_report(req.discover_report.clone())
        .or_else(|| load_json_file(&output.join("latest_discover.json")));

    let diff_report = if req.include_diff {
        match (before_cfg.as_deref(), after_cfg.as_deref()) {
            (Some(b), Some(a)) => Some(compute_diff(b, a)),
            _ => None,
        }
    } else {
        None
    };
    let diff_stats = diff_report.as_ref().map(|d| d.stats.clone());
    let diff_text = if req.include_diff {
        diff_report
            .as_ref()
            .map(|d| d.unified.clone())
            .unwrap_or_else(|| "未同时提供改前与改后配置，无法生成 Diff。\n".to_string())
    } else {
        "# 用户未勾选包含配置变更 Diff\n".to_string()
    };
    let before_text = if req.include_raw_backups {
        before_cfg
            .clone()
            .unwrap_or_else(|| "# 未采集到改前配置\n".to_string())
    } else {
        "# 用户未勾选包含原始配置备份\n".to_string()
    };
    let after_text = if req.include_raw_backups {
        after_cfg
            .clone()
            .unwrap_or_else(|| "# 未采集到改后配置\n".to_string())
    } else {
        "# 用户未勾选包含原始配置备份\n".to_string()
    };

    let now = SystemTime::now();
    let (_date, stamp) = format_timestamps(now);
    let project_override = req
        .project_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let project_display = if let Some(p) = project_override {
        p.to_string()
    } else if doc.project.trim().is_empty() {
        "未命名项目".to_string()
    } else {
        doc.project.trim().to_string()
    };
    let safe_project = sanitize_file_component(&project_display, "project", 32);

    let report_header = req
        .report_header
        .as_deref()
        .map(str::trim)
        .unwrap_or("")
        .to_string();
    let lang = if req
        .lang
        .as_deref()
        .map(|s| s.trim().to_ascii_lowercase().starts_with("en"))
        .unwrap_or(false)
    {
        "en".to_string()
    } else {
        "zh-CN".to_string()
    };
    let ctx = HtmlContext {
        project: project_display,
        report_header,
        show_footer_brand: req.show_footer_brand,
        site: doc.site.clone(),
        client_name: req
            .client_name
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_string(),
        contractor_name: req
            .contractor_name
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_string(),
        acceptance_date: req
            .acceptance_date
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_string(),
        plan_updated: doc.updated.clone(),
        management_vlan: doc
            .management_vlan
            .map(|v| v.to_string())
            .unwrap_or_else(|| "未指定".to_string()),
        operator: req
            .operator
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_string(),
        notes: req
            .notes
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_string(),
        generated_at: format_human_ts(&stamp),
        vlans: doc.vlans.clone(),
        devices: doc.devices.clone(),
        verify_report,
        healthcheck_report,
        discover_report,
        diff_stats,
        include_plan_vlans: req.include_plan_vlans,
        include_devices: req.include_devices,
        include_healthcheck: req.include_healthcheck,
        include_diff: req.include_diff,
        include_raw_backups: req.include_raw_backups,
        lang,
    };

    Ok(PreparedHandover {
        ctx,
        plan_text,
        before_text,
        after_text,
        diff_text,
        stamp,
        safe_project,
    })
}

/// 生成独立无外链 A4 验收单 HTML 供前端在线预览与打印 / 另存 PDF。
pub fn preview_handover_html(
    data_dir: &Path,
    req: &HandoverRequest,
) -> Result<(String, String), String> {
    let prepared = prepare_handover_context(data_dir, req)?;
    let title = prepared.ctx.project.clone();
    let html = render_handover_html(&prepared.ctx);
    Ok((title, html))
}

/// 导出项目竣工交付包（独立 HTML 验收单 + 规划 JSON + 配置 Diff + 体检/摸底/核验报告）。
pub fn export_handover_zip(
    data_dir: &Path,
    req: &HandoverRequest,
) -> Result<ExportZipResult, String> {
    let prepared = prepare_handover_context(data_dir, req)?;
    let output = paths::output_dir(data_dir);
    let safe_header = if prepared.ctx.report_header.trim().is_empty() {
        String::new()
    } else {
        sanitize_file_component(&prepared.ctx.report_header, "", 24)
    };
    let file_name = if !safe_header.is_empty() && safe_header != prepared.safe_project {
        format!(
            "{}_{}_Handover_{}.zip",
            safe_header, prepared.safe_project, prepared.stamp
        )
    } else {
        format!("{}_Handover_{}.zip", prepared.safe_project, prepared.stamp)
    };
    let html = render_handover_html(&prepared.ctx);

    let files: Vec<(String, Vec<u8>)> = vec![
        ("00_项目竣工验收单.html".to_string(), html.into_bytes()),
        (
            "01_项目规划.json".to_string(),
            prepared.plan_text.into_bytes(),
        ),
        (
            "02_配置与Diff/before.cfg".to_string(),
            prepared.before_text.into_bytes(),
        ),
        (
            "02_配置与Diff/after.cfg".to_string(),
            prepared.after_text.into_bytes(),
        ),
        (
            "02_配置与Diff/diff.txt".to_string(),
            prepared.diff_text.into_bytes(),
        ),
        (
            "03_只读体检与摸底报告/healthcheck.json".to_string(),
            json_entry_or_placeholder(
                prepared.ctx.healthcheck_report.as_ref(),
                if prepared.ctx.include_healthcheck {
                    "本次交付包未附带只读体检报告"
                } else {
                    "用户未勾选包含只读体检摘要"
                },
            )
            .into_bytes(),
        ),
        (
            "03_只读体检与摸底报告/discover.json".to_string(),
            json_entry_or_placeholder(
                prepared.ctx.discover_report.as_ref(),
                "本次交付包未附带设备摸底报告",
            )
            .into_bytes(),
        ),
        (
            "03_只读体检与摸底报告/verify_report.json".to_string(),
            json_entry_or_placeholder(
                prepared.ctx.verify_report.as_ref(),
                "本次交付包未附带配置核验报告",
            )
            .into_bytes(),
        ),
    ];

    let entries: Vec<String> = files.iter().map(|(name, _)| name.clone()).collect();
    let bytes = build_zip_bytes(&files)?;

    let handover_dir = output.join("handover");
    fs::create_dir_all(&handover_dir)
        .map_err(|e| format!("创建交付包输出目录失败: {e}"))?;
    let zip_path = handover_dir.join(&file_name);
    fs::write(&zip_path, &bytes).map_err(|e| format!("写入交付包 {file_name} 失败: {e}"))?;

    let download_url = format!(
        "/api/download?kind=handover&file={}",
        url_encode_component(&file_name)
    );

    Ok(ExportZipResult {
        ok: true,
        file_name: file_name.clone(),
        rel_path: format!("output/handover/{file_name}"),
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
        let dir = std::env::temp_dir().join(format!("switchkit_handover_test_{tag}_{nanos}"));
        fs::create_dir_all(dir.join("plans")).expect("create temp dir");
        dir
    }

    fn sample_plan() -> &'static str {
        r#"{
  "project": "滨江园区改造/一期",
  "site": "A栋弱电间",
  "updated": "2027-01-01",
  "management_vlan": 99,
  "vlans": [
    { "id": 10, "name": "OFFICE", "purpose": "办公接入", "subnet": "192.168.10.0/24" },
    { "id": 99, "name": "MGMT", "purpose": "设备管理", "subnet": "192.168.99.0/24" }
  ],
  "devices": [
    { "id": "sw1", "hostname": "HW-CORE-01", "vendor": "huawei_vrp", "model": "S5735-L24T4S", "management_ip": "192.168.99.10", "role": "核心交换" }
  ],
  "links": []
}"#
    }

    fn read_zip_entry(archive: &mut ZipArchive<Cursor<Vec<u8>>>, name: &str) -> String {
        let mut f = archive.by_name(name).expect("entry exists");
        let mut s = String::new();
        f.read_to_string(&mut s).expect("utf8 entry");
        s
    }

    #[test]
    fn exports_handover_zip_with_readable_entries_and_standalone_html() {
        let dir = temp_data_dir("full");
        plans::save_plan(&paths::plans_dir(&dir), "plan.example.json", sample_plan())
            .expect("save plan");

        let req = HandoverRequest {
            plan_file: None,
            before_cfg: Some("sysname OLD\nvlan 10\n".to_string()),
            after_cfg: Some("sysname OLD\nvlan 10\nvlan 20\n".to_string()),
            verify_report: Some(serde_json::json!({
                "all_effective": false,
                "effective_items": ["vlan 10"],
                "missing_items": [{ "command": "vlan 20", "reason": "回显缺失", "suggested_actions": ["commit", "save"] }],
                "warnings": ["提示符未提交"],
                "prompt_uncommitted": true
            })),
            healthcheck_report: Some(serde_json::json!({
                "overall_status": "critical",
                "summary_counts": { "critical": 1, "warn": 1, "ok": 2 },
                "sections": [
                    { "category": "poe", "title": "PoE 供电体检", "status": "critical", "commands_run": ["display poe power-state"], "findings": [{ "severity": "critical", "message": "PoE overload" }] }
                ]
            })),
            discover_report: Some(serde_json::json!({
                "detected_vendor_id": "huawei_vrp",
                "prompt": "<HW-CORE-01>"
            })),
            operator: Some("测试工程师".to_string()),
            notes: Some("现场验收完成".to_string()),
            ..Default::default()
        };

        let res = export_handover_zip(&dir, &req).expect("export ok");
        assert!(res.ok);
        assert!(!res.file_name.starts_with("SwitchKit_"));
        assert!(res.file_name.contains("Handover_"));
        assert!(res.file_name.contains("滨江园区改造"));
        assert!(res.file_name.ends_with(".zip"));
        assert_eq!(
            res.rel_path,
            format!("output/handover/{}", res.file_name)
        );
        assert!(res
            .download_url
            .starts_with("/api/download?kind=handover&file="));
        assert!(res.entries.contains(&"00_项目竣工验收单.html".to_string()));
        assert!(res.entries.iter().any(|e| e == "02_配置与Diff/before.cfg"));
        assert!(res
            .entries
            .iter()
            .any(|e| e == "03_只读体检与摸底报告/healthcheck.json"));

        let zip_path = paths::output_dir(&dir)
            .join("handover")
            .join(&res.file_name);
        let bytes = fs::read(&zip_path).expect("read zip");
        assert_eq!(res.size_bytes, bytes.len() as u64);
        let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("valid zip");
        let names: Vec<String> = archive
            .file_names()
            .map(|n| n.expect("valid zip entry name").into_owned())
            .collect();
        for expected in [
            "00_项目竣工验收单.html",
            "01_项目规划.json",
            "02_配置与Diff/before.cfg",
            "02_配置与Diff/after.cfg",
            "02_配置与Diff/diff.txt",
            "03_只读体检与摸底报告/healthcheck.json",
            "03_只读体检与摸底报告/discover.json",
            "03_只读体检与摸底报告/verify_report.json",
        ] {
            assert!(names.iter().any(|n| n == expected), "missing {expected}");
        }

        let html = read_zip_entry(&mut archive, "00_项目竣工验收单.html");
        assert!(!html.contains("http://"));
        assert!(!html.contains("https://"));
        assert!(html.contains("滨江园区改造"));
        assert!(html.contains("A栋弱电间"));
        assert!(html.contains("OFFICE"));
        assert!(html.contains("HW-CORE-01"));
        assert!(html.contains("192.168.99.10"));
        assert!(html.contains("签字"));
        assert!(html.contains("PoE 供电体检"));
        assert!(html.contains("vlan 20"));
        assert!(html.contains("@page"));

        let diff_txt = read_zip_entry(&mut archive, "02_配置与Diff/diff.txt");
        assert!(diff_txt.contains("+vlan 20"));
        let plan_json: Value =
            serde_json::from_str(&read_zip_entry(&mut archive, "01_项目规划.json"))
                .expect("valid plan json");
        assert_eq!(plan_json["project"], "滨江园区改造/一期");
        let verify_json: Value = serde_json::from_str(&read_zip_entry(
            &mut archive,
            "03_只读体检与摸底报告/verify_report.json",
        ))
        .expect("valid verify json");
        assert_eq!(verify_json["all_effective"], false);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn aggregates_latest_cached_reports_from_output_dir() {
        let dir = temp_data_dir("cache");
        plans::save_plan(&paths::plans_dir(&dir), "plan.example.json", sample_plan())
            .expect("save plan");
        let out = paths::output_dir(&dir);
        fs::create_dir_all(&out).unwrap();
        fs::write(
            out.join("latest_apply.json"),
            serde_json::json!({
                "ok": true,
                "before_cfg": "sysname A\nvlan 10\n",
                "after_cfg": "sysname A\nvlan 10\nvlan 99\n",
                "verify_report": {
                    "all_effective": true,
                    "effective_items": ["vlan 99"],
                    "missing_items": [],
                    "warnings": [],
                    "prompt_uncommitted": false
                }
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            out.join("latest_healthcheck.json"),
            serde_json::json!({
                "overall_status": "ok",
                "summary_counts": { "critical": 0, "warn": 0, "ok": 4 },
                "sections": []
            })
            .to_string(),
        )
        .unwrap();
        fs::write(
            out.join("latest_discover.json"),
            serde_json::json!({ "detected_vendor_id": "cisco_ios" }).to_string(),
        )
        .unwrap();

        let req = HandoverRequest::default();
        let res = export_handover_zip(&dir, &req).expect("export ok");
        let zip_path = paths::output_dir(&dir)
            .join("handover")
            .join(&res.file_name);
        let mut archive =
            ZipArchive::new(Cursor::new(fs::read(zip_path).unwrap())).unwrap();
        let before = read_zip_entry(&mut archive, "02_配置与Diff/before.cfg");
        assert_eq!(before, "sysname A\nvlan 10\n");
        let after = read_zip_entry(&mut archive, "02_配置与Diff/after.cfg");
        assert!(after.contains("vlan 99"));
        let verify: Value = serde_json::from_str(&read_zip_entry(
            &mut archive,
            "03_只读体检与摸底报告/verify_report.json",
        ))
        .unwrap();
        assert_eq!(verify["all_effective"], true);
        let discover: Value = serde_json::from_str(&read_zip_entry(
            &mut archive,
            "03_只读体检与摸底报告/discover.json",
        ))
        .unwrap();
        assert_eq!(discover["detected_vendor_id"], "cisco_ios");
        let html = read_zip_entry(&mut archive, "00_项目竣工验收单.html");
        assert!(html.contains("vlan 99"));

        let err = export_handover_zip(
            &dir,
            &HandoverRequest {
                plan_file: Some("plans/not_exist.json".into()),
                ..Default::default()
            },
        );
        assert!(err.is_err());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn handover_metadata_and_preview_html_render_client_contractor_and_toggles() {
        let dir = temp_data_dir("meta");
        plans::save_plan(&paths::plans_dir(&dir), "plan.example.json", sample_plan())
            .expect("save plan");

        let req = HandoverRequest {
            project_name: Some("星河园区弱电改造终验".to_string()),
            client_name: Some("星河物业管理有限公司".to_string()),
            contractor_name: Some("恒信网络工程公司".to_string()),
            operator: Some("张工".to_string()),
            acceptance_date: Some("2027-01-15".to_string()),
            notes: Some("全部机房已贴标核对\n上联冗余测试通过".to_string()),
            before_cfg: Some("vlan 10\n".to_string()),
            after_cfg: Some("vlan 10\nvlan 99\n".to_string()),
            healthcheck_report: Some(serde_json::json!({
                "overall_status": "ok",
                "summary_counts": { "critical": 0, "warn": 0, "ok": 4 },
                "sections": []
            })),
            include_plan_vlans: true,
            include_devices: false,
            include_healthcheck: false,
            include_diff: true,
            include_raw_backups: false,
            ..Default::default()
        };

        let (title, html) = preview_handover_html(&dir, &req).expect("preview ok");
        assert_eq!(title, "星河园区弱电改造终验");
        assert!(!html.contains("http://"));
        assert!(!html.contains("https://"));
        assert!(html.contains("星河物业管理有限公司"));
        assert!(html.contains("恒信网络工程公司"));
        assert!(html.contains("张工"));
        assert!(html.contains("2027-01-15"));
        assert!(html.contains("全部机房已贴标核对<br>上联冗余测试通过"));
        assert!(html.contains("VLAN 规划表"));
        assert!(!html.contains("交换机台账"));
        assert!(!html.contains("只读体检摘要"));
        assert!(html.contains("配置变更 Diff 摘要"));
        assert!(html.contains("公章"));

        let res = export_handover_zip(&dir, &req).expect("zip ok");
        let zip_path = paths::output_dir(&dir)
            .join("handover")
            .join(&res.file_name);
        let mut archive = ZipArchive::new(Cursor::new(fs::read(zip_path).unwrap())).unwrap();
        let zip_html = read_zip_entry(&mut archive, "00_项目竣工验收单.html");
        assert!(zip_html.contains("星河物业管理有限公司"));
        assert!(zip_html.contains("恒信网络工程公司"));
        let raw_before = read_zip_entry(&mut archive, "02_配置与Diff/before.cfg");
        assert!(raw_before.contains("未勾选包含原始配置备份"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn handover_custom_header_and_watermark_toggle() {
        let dir = temp_data_dir("header_wm");
        plans::save_plan(&paths::plans_dir(&dir), "plan.example.json", sample_plan())
            .expect("save plan");

        // 默认开启页脚标识 + 自定义抬头
        let req_with = HandoverRequest {
            project_name: Some("中心机房割接".to_string()),
            report_header: Some("华东弱电工程部".to_string()),
            show_footer_brand: true,
            ..Default::default()
        };
        let (_, html_with) = preview_handover_html(&dir, &req_with).expect("preview with brand");
        assert!(html_with.contains("华东弱电工程部"));
        assert!(html_with.contains("Generated by SwitchKit"));
        let zip_with = export_handover_zip(&dir, &req_with).expect("zip with header");
        assert!(zip_with.file_name.starts_with("华东弱电工程部_中心机房割接_Handover_"));
        assert!(!zip_with.file_name.starts_with("SwitchKit_"));

        // 关闭页脚标识 + 留空抬头：零水印且通用文件名前缀
        let req_clean = HandoverRequest {
            project_name: Some("中心机房割接".to_string()),
            report_header: None,
            show_footer_brand: false,
            ..Default::default()
        };
        let (_, html_clean) = preview_handover_html(&dir, &req_clean).expect("preview no brand");
        assert!(!html_clean.contains("SwitchKit"));
        assert!(html_clean.contains("交换机项目竣工验收单"));
        let zip_clean = export_handover_zip(&dir, &req_clean).expect("zip clean");
        assert!(zip_clean.file_name.starts_with("中心机房割接_Handover_"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn handover_english_report_and_zip_localize_sections_and_keep_brand_toggle() {
        let dir = temp_data_dir("english");
        plans::save_plan(&paths::plans_dir(&dir), "plan.example.json", sample_plan())
            .expect("save plan");

        let req_en = HandoverRequest {
            project_name: Some("Riverside Campus Phase 1".to_string()),
            client_name: Some("Riverside Property Management".to_string()),
            contractor_name: Some("Hengxin Network Engineering".to_string()),
            operator: Some("Zhang".to_string()),
            acceptance_date: Some("2027-01-15".to_string()),
            report_header: Some("East China Integration Dept".to_string()),
            show_footer_brand: true,
            before_cfg: Some("vlan 10\n".to_string()),
            after_cfg: Some("vlan 10\nvlan 99\n".to_string()),
            healthcheck_report: Some(serde_json::json!({
                "overall_status": "ok",
                "summary_counts": { "critical": 0, "warn": 1, "ok": 3 },
                "sections": []
            })),
            include_plan_vlans: true,
            include_devices: true,
            include_healthcheck: true,
            include_diff: true,
            include_raw_backups: false,
            lang: Some("en".to_string()),
            ..Default::default()
        };

        let (title, html) = preview_handover_html(&dir, &req_en).expect("en preview ok");
        assert_eq!(title, "Riverside Campus Phase 1");
        assert!(html.contains("<html lang=\"en\">"));
        assert!(html.contains("Switch Project Acceptance Report"));
        assert!(html.contains("1. Project Overview"));
        assert!(html.contains("2. VLAN Plan"));
        assert!(html.contains("3. Switch Inventory"));
        assert!(html.contains("Configuration Change Diff Summary"));
        assert!(html.contains("Read-Only Health Check Summary"));
        assert!(html.contains("Acceptance Conclusion & Signatures"));
        assert!(html.contains("Generated by SwitchKit"));
        assert!(html.contains("Riverside Property Management"));
        assert!(!html.contains("交换机项目竣工验收单"));
        assert!(!html.contains("项目概况"));
        assert!(!html.contains("http://"));
        assert!(!html.contains("https://"));

        // 关闭页脚标识 + 英文：零水印
        let req_en_clean = HandoverRequest {
            project_name: Some("Riverside Campus Phase 1".to_string()),
            show_footer_brand: false,
            lang: Some("EN".to_string()),
            ..Default::default()
        };
        let (_, html_clean) = preview_handover_html(&dir, &req_en_clean).expect("en clean ok");
        assert!(!html_clean.contains("SwitchKit"));
        assert!(html_clean.contains("<html lang=\"en\">"));
        assert!(html_clean.contains("Switch Project Acceptance Report"));

        // 中文默认（lang 缺省）保持原样
        let req_zh = HandoverRequest {
            project_name: Some("中心机房割接".to_string()),
            ..Default::default()
        };
        let (_, html_zh) = preview_handover_html(&dir, &req_zh).expect("zh preview ok");
        assert!(html_zh.contains("<html lang=\"zh-CN\">"));
        assert!(html_zh.contains("交换机项目竣工验收单"));

        let zip_en = export_handover_zip(&dir, &req_en).expect("en zip ok");
        assert!(zip_en.file_name.contains("Handover_"));
        let zip_path = paths::output_dir(&dir)
            .join("handover")
            .join(&zip_en.file_name);
        let mut archive = ZipArchive::new(Cursor::new(fs::read(zip_path).unwrap())).unwrap();
        let zip_html = read_zip_entry(&mut archive, "00_项目竣工验收单.html");
        assert!(zip_html.contains("<html lang=\"en\">"));
        assert!(zip_html.contains("Switch Project Acceptance Report"));
        assert!(zip_html.contains("Riverside Property Management"));

        let _ = fs::remove_dir_all(&dir);
    }
}
