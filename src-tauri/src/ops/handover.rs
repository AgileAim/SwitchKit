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

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HandoverRequest {
    #[serde(default, alias = "planFile")]
    pub plan_file: Option<String>,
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

fn missing_details(v: Option<&Value>) -> Vec<String> {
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
                    s = format!("{s}（原因：{reason}）");
                }
                if !actions.is_empty() {
                    s = format!("{s}；建议：{}", actions.join(" / "));
                }
                s
            } else {
                val_text(item)
            }
        })
        .filter(|s| !s.trim().is_empty())
        .collect()
}

fn status_badge(status: &str) -> String {
    match status {
        "critical" => "<span class=\"badge critical\">严重异常</span>".to_string(),
        "warn" => "<span class=\"badge warn\">存在提醒</span>".to_string(),
        "ok" => "<span class=\"badge ok\">正常</span>".to_string(),
        _ => format!("<span class=\"badge unknown\">{}</span>", esc(status)),
    }
}

struct HtmlContext {
    project: String,
    site: String,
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
}

fn render_vlan_rows(vlans: &[Value]) -> String {
    if vlans.is_empty() {
        return "<tr><td colspan=\"4\" class=\"muted\">规划文档未定义 VLAN</td></tr>".to_string();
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

fn render_device_rows(devices: &[Value]) -> String {
    if devices.is_empty() {
        return "<tr><td colspan=\"5\" class=\"muted\">规划文档未定义交换机台账</td></tr>".to_string();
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

fn render_verify_section(report: Option<&Value>) -> String {
    let Some(v) = report else {
        return "<p class=\"muted\">本交付包未附带配置核验报告（未执行下发后核验或未传入）。</p>"
            .to_string();
    };
    if v.get("available").and_then(Value::as_bool) == Some(false) {
        return "<p class=\"muted\">本交付包未附带配置核验报告。</p>".to_string();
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
    let missing = missing_details(v.get("missing_items"));
    let warnings = list_from_value(v.get("warnings"));

    let badge = if all_effective {
        "<span class=\"badge ok\">全部生效</span>"
    } else {
        "<span class=\"badge critical\">未完全生效</span>"
    };
    let mut html = String::new();
    html.push_str(&format!(
        "<p>核验结论：{badge}　生效项 <strong>{}</strong> 项，缺失项 <strong>{}</strong> 项。</p>",
        effective.len(),
        missing.len()
    ));
    if prompt_uncommitted {
        html.push_str(
            "<p class=\"warn-line\">提示符显示配置可能处于两阶段未提交状态，请确认已执行 commit / save 等提交动作。</p>",
        );
    }
    if !effective.is_empty() {
        html.push_str("<div class=\"sub-title\">已生效检查项</div><ul>");
        for item in effective.iter().take(30) {
            html.push_str(&format!("<li>{}</li>", esc(item)));
        }
        html.push_str("</ul>");
    }
    if !missing.is_empty() {
        html.push_str("<div class=\"sub-title critical-text\">未生效 / 待确认项</div><ul>");
        for item in missing.iter().take(30) {
            html.push_str(&format!("<li>{}</li>", esc(item)));
        }
        html.push_str("</ul>");
    }
    if !warnings.is_empty() {
        html.push_str("<div class=\"sub-title\">核验提示</div><ul>");
        for item in warnings.iter().take(20) {
            html.push_str(&format!("<li>{}</li>", esc(item)));
        }
        html.push_str("</ul>");
    }
    html
}

fn render_healthcheck_section(report: Option<&Value>) -> String {
    let Some(v) = report else {
        return "<p class=\"muted\">本交付包未附带只读体检报告。</p>".to_string();
    };
    if v.get("available").and_then(Value::as_bool) == Some(false) {
        return "<p class=\"muted\">本交付包未附带只读体检报告。</p>".to_string();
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
    html.push_str(&format!(
        "<p>体检总体结论：{}　严重分类 <strong>{}</strong> 项，提醒分类 <strong>{}</strong> 项，正常分类 <strong>{}</strong> 项。</p>",
        status_badge(overall),
        critical_n,
        warn_n,
        ok_n
    ));

    if let Some(sections) = v.get("sections").and_then(Value::as_array) {
        if !sections.is_empty() {
            html.push_str("<table class=\"grid\"><thead><tr><th style=\"width:22%\">体检类别</th><th style=\"width:14%\">状态</th><th style=\"width:16%\">检查命令数</th><th>异常发现</th></tr></thead><tbody>");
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
                    "<span class=\"muted\">无异常</span>".to_string()
                } else {
                    let mut lines = Vec::new();
                    for f in findings.iter().take(5) {
                        let msg = pick_field(f, &["message", "line", "rule"]);
                        let sev = f.get("severity").and_then(Value::as_str).unwrap_or("");
                        let sev_label = match sev {
                            "critical" => "严重",
                            "warn" => "提醒",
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
                        lines.push(format!("…… 另有 {} 条异常", findings.len() - 5));
                    }
                    if lines.is_empty() {
                        "<span class=\"muted\">存在异常记录</span>".to_string()
                    } else {
                        lines.join("<br>")
                    }
                };
                html.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                    esc(&title),
                    status_badge(status),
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
    let dash = |s: &str| {
        if s.trim().is_empty() {
            "—".to_string()
        } else {
            s.to_string()
        }
    };
    let title = if ctx.project.trim().is_empty() {
        "未命名项目".to_string()
    } else {
        ctx.project.clone()
    };
    let notes_html = esc(&ctx.notes).replace('\n', "<br>");
    let verify_html = render_verify_section(ctx.verify_report.as_ref());
    let health_html = render_healthcheck_section(ctx.healthcheck_report.as_ref());
    let diff_html = if let Some(stats) = &ctx.diff_stats {
        format!(
            "<p>改前 / 改后运行配置对比统计：新增 <strong>{}</strong> 行，删除 <strong>{}</strong> 行，未变化 <strong>{}</strong> 行。</p><p class=\"muted\">完整行级差异与统一补丁文本见压缩包内 02_配置与Diff/diff.txt，改前 / 改后原始配置见同目录 before.cfg 与 after.cfg。</p>",
            stats.added, stats.removed, stats.unchanged
        )
    } else {
        "<p class=\"muted\">未同时提供改前与改后运行配置，本次交付包未生成 Diff。</p>".to_string()
    };

    let mut html = String::new();
    html.push_str(
        r#"<!DOCTYPE html>
<html lang="zh-CN">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>项目竣工验收单</title>
<style>
* { box-sizing: border-box; }
body { font-family: "Microsoft YaHei", "PingFang SC", "Segoe UI", Arial, sans-serif; color: #1f2933; margin: 0; background: #eef2f7; font-size: 13px; line-height: 1.6; }
.page { max-width: 960px; margin: 24px auto; background: #ffffff; padding: 28px 34px 24px; box-shadow: 0 2px 12px rgba(15, 23, 42, 0.08); }
h1 { font-size: 24px; text-align: center; margin: 0 0 6px; letter-spacing: 2px; }
.sub { text-align: center; color: #52606d; font-size: 12px; margin-bottom: 18px; }
h2 { font-size: 15px; border-left: 4px solid #2563eb; padding-left: 8px; margin: 22px 0 10px; color: #1e3a8a; }
table { width: 100%; border-collapse: collapse; margin-bottom: 8px; }
table.meta td, table.meta th, table.grid td, table.grid th, table.sign td, table.sign th { border: 1px solid #cbd5e1; padding: 6px 8px; vertical-align: top; }
table.grid th, table.meta th, table.sign th { background: #f1f5f9; font-weight: 600; text-align: left; }
table.meta th { width: 18%; white-space: nowrap; background: #f8fafc; }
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
.sign-note { font-size: 12px; color: #475569; margin: 6px 0 8px; }
table.sign td { height: 64px; }
table.sign th { width: 25%; }
.footer { margin-top: 22px; padding-top: 10px; border-top: 1px dashed #cbd5e1; font-size: 11px; color: #64748b; text-align: center; }
@page { size: A4; margin: 14mm; }
@media print {
  body { background: #ffffff; font-size: 12px; }
  .page { max-width: none; margin: 0; padding: 0; box-shadow: none; }
  h2 { break-after: avoid; }
  table, tr, li { break-inside: avoid; }
}
</style>
</head>
<body>
<div class="page">
"#,
    );
    html.push_str(&format!(
        "  <h1>交换机项目竣工验收单</h1>\n  <div class=\"sub\">SwitchKit v2 现场交付归档 · 项目：{} · 生成时间：{}</div>\n",
        esc(&title),
        esc(&ctx.generated_at)
    ));

    html.push_str("  <h2>一、项目概况</h2>\n  <table class=\"meta\">\n");
    html.push_str(&format!(
        "    <tr><th>项目名称</th><td>{}</td><th>实施站点</th><td>{}</td></tr>\n",
        esc(&title),
        esc(&dash(&ctx.site))
    ));
    html.push_str(&format!(
        "    <tr><th>管理 VLAN</th><td>{}</td><th>规划更新日期</th><td>{}</td></tr>\n",
        esc(&dash(&ctx.management_vlan)),
        esc(&dash(&ctx.plan_updated))
    ));
    html.push_str(&format!(
        "    <tr><th>实施工程师</th><td>{}</td><th>验收日期</th><td>{}</td></tr>\n",
        esc(&dash(&ctx.operator)),
        esc(&ctx.generated_at)
    ));
    html.push_str(&format!(
        "    <tr><th>实施备注</th><td colspan=\"3\">{}</td></tr>\n  </table>\n",
        if notes_html.trim().is_empty() {
            "—".to_string()
        } else {
            notes_html
        }
    ));

    html.push_str("  <h2>二、VLAN 规划表</h2>\n");
    html.push_str("  <table class=\"grid\">\n    <thead><tr><th style=\"width:12%\">VLAN ID</th><th style=\"width:22%\">名称</th><th style=\"width:33%\">用途 / 描述</th><th>网段 / 网关</th></tr></thead>\n    <tbody>\n");
    html.push_str(&render_vlan_rows(&ctx.vlans));
    html.push_str("\n    </tbody>\n  </table>\n");

    html.push_str("  <h2>三、交换机台账</h2>\n");
    html.push_str("  <table class=\"grid\">\n    <thead><tr><th style=\"width:18%\">设备名称</th><th style=\"width:16%\">品牌方言</th><th style=\"width:20%\">型号</th><th style=\"width:18%\">管理地址</th><th>角色 / 位置</th></tr></thead>\n    <tbody>\n");
    html.push_str(&render_device_rows(&ctx.devices));
    html.push_str("\n    </tbody>\n  </table>\n");

    html.push_str("  <h2>四、配置生效核验摘要</h2>\n");
    html.push_str(&verify_html);
    html.push_str("\n");

    html.push_str("  <h2>五、只读体检摘要</h2>\n");
    html.push_str(&health_html);
    html.push_str("\n");

    html.push_str("  <h2>六、配置变更 Diff 摘要</h2>\n");
    html.push_str(&diff_html);
    html.push_str("\n");

    html.push_str(
        r#"  <h2>七、验收结论与双方签字</h2>
  <p class="sign-note">验收结论：上述配置已按项目规划完成下发与核验，设备运行状态及只读体检结果已由甲乙双方现场确认。</p>
  <table class="sign">
    <thead><tr><th>角色</th><th>单位 / 姓名（签字）</th><th>日期</th></tr></thead>
    <tbody>
      <tr><td>甲方（客户）</td><td></td><td></td></tr>
      <tr><td>乙方（实施方）</td><td></td><td></td></tr>
      <tr><td>监理 / 见证方（如有）</td><td></td><td></td></tr>
    </tbody>
  </table>
  <div class="footer">本验收单由 SwitchKit v2 现场交换机调试工作台离线生成，配套规划、配置快照、Diff 与体检摸底报告均归档于同一交付压缩包内。</div>
</div>
</body>
</html>
"#,
    );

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

/// 导出项目竣工交付包（独立 HTML 验收单 + 规划 JSON + 配置 Diff + 体检/摸底/核验报告）。
pub fn export_handover_zip(
    data_dir: &Path,
    req: &HandoverRequest,
) -> Result<ExportZipResult, String> {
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
    let healthcheck_report = normalize_report(req.healthcheck_report.clone())
        .or_else(|| load_json_file(&output.join("latest_healthcheck.json")));
    let discover_report = normalize_report(req.discover_report.clone())
        .or_else(|| load_json_file(&output.join("latest_discover.json")));

    let diff_report = match (before_cfg.as_deref(), after_cfg.as_deref()) {
        (Some(b), Some(a)) => Some(compute_diff(b, a)),
        _ => None,
    };
    let diff_stats = diff_report.as_ref().map(|d| d.stats.clone());
    let diff_text = diff_report
        .as_ref()
        .map(|d| d.unified.clone())
        .unwrap_or_else(|| "未同时提供改前与改后配置，无法生成 Diff。\n".to_string());
    let before_text = before_cfg
        .clone()
        .unwrap_or_else(|| "# 未采集到改前配置\n".to_string());
    let after_text = after_cfg
        .clone()
        .unwrap_or_else(|| "# 未采集到改后配置\n".to_string());

    let now = SystemTime::now();
    let (_date, stamp) = format_timestamps(now);
    let project_display = if doc.project.trim().is_empty() {
        "未命名项目".to_string()
    } else {
        doc.project.trim().to_string()
    };
    let safe_project = sanitize_file_component(&project_display, "project", 32);
    let file_name = format!("SwitchKit_Handover_{safe_project}_{stamp}.zip");

    let ctx = HtmlContext {
        project: project_display,
        site: doc.site.clone(),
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
        discover_report: discover_report.clone(),
        diff_stats,
    };

    let html = render_handover_html(&ctx);

    let files: Vec<(String, Vec<u8>)> = vec![
        ("00_项目竣工验收单.html".to_string(), html.into_bytes()),
        ("01_项目规划.json".to_string(), plan_text.into_bytes()),
        (
            "02_配置与Diff/before.cfg".to_string(),
            before_text.into_bytes(),
        ),
        (
            "02_配置与Diff/after.cfg".to_string(),
            after_text.into_bytes(),
        ),
        (
            "02_配置与Diff/diff.txt".to_string(),
            diff_text.into_bytes(),
        ),
        (
            "03_只读体检与摸底报告/healthcheck.json".to_string(),
            json_entry_or_placeholder(
                ctx.healthcheck_report.as_ref(),
                "本次交付包未附带只读体检报告",
            )
            .into_bytes(),
        ),
        (
            "03_只读体检与摸底报告/discover.json".to_string(),
            json_entry_or_placeholder(ctx.discover_report.as_ref(), "本次交付包未附带设备摸底报告")
                .into_bytes(),
        ),
        (
            "03_只读体检与摸底报告/verify_report.json".to_string(),
            json_entry_or_placeholder(ctx.verify_report.as_ref(), "本次交付包未附带配置核验报告")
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
        };

        let res = export_handover_zip(&dir, &req).expect("export ok");
        assert!(res.ok);
        assert!(res.file_name.starts_with("SwitchKit_Handover_"));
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
        let names: Vec<String> = archive.file_names().map(str::to_string).collect();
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
}
