//! 多表 Excel（.xlsx）与 CSV 批量导入：编码识别、RFC 4180 解析、字段归一化、模板生成。
//!
//! 编码兼容：UTF-8、UTF-8 BOM 与国内 Excel / WPS 常见的 GBK / GB18030（通过已有依赖 encoding_rs）。

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::xlsx::{build_xlsx, read_xlsx, WorkbookSheet};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImportFileInput {
    #[serde(default)]
    pub name: String,
    #[serde(default, alias = "dataBase64")]
    pub data_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedTable {
    pub file: String,
    pub sheet: String,
    pub sheet_type: String,
    pub headers: Vec<String>,
    pub columns: Vec<String>,
    pub records: Vec<Value>,
    pub row_count: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreviewResponse {
    pub ok: bool,
    pub tables: Vec<ParsedTable>,
    pub warnings: Vec<String>,
}

/// 识别字节流编码并解码为字符串：UTF-8 BOM → UTF-8 → GB18030（兼容 GBK / GB2312）。
pub fn decode_text_bytes(bytes: &[u8]) -> (String, String) {
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        let text = String::from_utf8_lossy(&bytes[3..]).into_owned();
        return (text, "utf-8-bom".to_string());
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return (text.to_string(), "utf-8".to_string());
    }
    let (decoded, _, _) = encoding_rs::GB18030.decode(bytes);
    (decoded.into_owned(), "gb18030".to_string())
}

/// 解析 RFC 4180 CSV：支持双引号包裹字段、字段内逗号与换行、双引号转义（""）。
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if field.is_empty() => in_quotes = true,
            ',' => {
                row.push(std::mem::take(&mut field));
            }
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\n' => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            other => field.push(other),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    // 去掉全空行，裁剪单元格首尾空白
    rows.into_iter()
        .map(|r| r.into_iter().map(|c| c.trim().to_string()).collect::<Vec<_>>())
        .filter(|r| r.iter().any(|c| !c.is_empty()))
        .collect()
}

fn normalize_header(raw: &str) -> String {
    raw.trim()
        .trim_start_matches('\u{feff}')
        .to_ascii_lowercase()
        .chars()
        .filter(|c| !matches!(c, ' ' | '_' | '-' | '\t' | '（' | '）' | '(' | ')' | '/' | '·'))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Id,
    Hostname,
    Role,
    Vendor,
    Model,
    MgmtIp,
    MgmtMask,
    DefaultGw,
    Baud,
    VlanId,
    VlanName,
    Subnet,
    Gateway,
    Note,
    Device,
    Port,
    PortType,
    Vlan,
    AllowVlans,
    Desc,
    Unused,
}

fn map_header(header: &str, sheet_type: &str) -> Field {
    let h = normalize_header(header);
    if h.is_empty() {
        return Field::Unused;
    }
    let has = |keys: &[&str]| keys.iter().any(|k| h == *k || h.contains(k));
    match sheet_type {
        "vlans" => {
            if has(&["vlanid", "vlan编号", "vlan号", "vlan", "编号", "id"]) {
                return Field::VlanId;
            }
            if has(&["vlan名称", "名称", "name"]) {
                return Field::VlanName;
            }
            if has(&["网段", "subnet", "cidr"]) {
                return Field::Subnet;
            }
            if has(&["网关", "gateway"]) {
                return Field::Gateway;
            }
            if has(&["备注", "说明", "note", "remark", "desc"]) {
                return Field::Note;
            }
        }
        "ports" => {
            if has(&["设备", "交换机", "device", "hostname", "switch"]) {
                return Field::Device;
            }
            if has(&["放行", "allow", "trunkvlan", "allowed"]) {
                return Field::AllowVlans;
            }
            if has(&["类型", "模式", "type", "mode"]) {
                return Field::PortType;
            }
            if has(&["端口", "接口", "port", "interface"]) {
                return Field::Port;
            }
            if has(&["vlan"]) {
                return Field::Vlan;
            }
            if has(&["描述", "说明", "备注", "desc", "note"]) {
                return Field::Desc;
            }
        }
        _ => {
            if has(&["管理ip", "mgmtip", "管理地址", "ip地址", "ip"]) {
                return Field::MgmtIp;
            }
            if has(&["掩码", "mask"]) {
                return Field::MgmtMask;
            }
            if has(&["网关", "gateway", "gw"]) {
                return Field::DefaultGw;
            }
            if has(&["设备名称", "主机名", "hostname", "设备名", "名称", "name"]) {
                return Field::Hostname;
            }
            if has(&["设备id", "deviceid", "id"]) {
                return Field::Id;
            }
            if has(&["角色", "role"]) {
                return Field::Role;
            }
            if has(&["品牌", "厂商", "vendor", "方言"]) {
                return Field::Vendor;
            }
            if has(&["型号", "model"]) {
                return Field::Model;
            }
            if has(&["波特率", "baud"]) {
                return Field::Baud;
            }
            if has(&["备注", "说明", "note", "remark", "desc"]) {
                return Field::Note;
            }
        }
    }
    Field::Unused
}

/// 根据工作表名与表头关键词打分判断数据类型：devices / vlans / ports。
pub fn classify_table(sheet_name: &str, headers: &[String]) -> String {
    let name = normalize_header(sheet_name);
    let mut score = [0i32; 3]; // devices, vlans, ports
    if name.contains("vlan") || name.contains("网段") {
        score[1] += 6;
    }
    if name.contains("端口") || name.contains("port") || name.contains("接口") || name.contains("映射") {
        score[2] += 6;
    }
    if name.contains("设备") || name.contains("switch") || name.contains("清单") || name.contains("台账") || name.contains("device") {
        score[0] += 6;
    }
    for h in headers {
        let n = normalize_header(h);
        if n.is_empty() {
            continue;
        }
        if n.contains("vlan") && (n.contains("id") || n.contains("编号")) {
            score[1] += 3;
        }
        if n.contains("网段") || n.contains("subnet") || n.contains("cidr") {
            score[1] += 3;
        }
        if n.contains("放行") || n.contains("allowvlan") || n.contains("trunkvlan") {
            score[2] += 4;
        }
        if n.contains("端口") || n.contains("接口") || n.contains("port") || n.contains("interface") {
            score[2] += 3;
        }
        if n.contains("管理ip") || n.contains("mgmtip") || n.contains("主机名") || n.contains("hostname") || n.contains("设备名称") {
            score[0] += 3;
        }
        if n.contains("型号") || n.contains("model") || n.contains("品牌") || n.contains("vendor") {
            score[0] += 2;
        }
        if n == "vlan" || n == "vlanid" || n.contains("vlanid") {
            score[1] += 2;
        }
        if n.contains("vlan") && (n.contains("名称") || n.contains("name")) {
            score[1] += 2;
        }
    }
    let max = score.iter().copied().max().unwrap_or(0);
    if max <= 0 {
        return "unknown".to_string();
    }
    let idx = score.iter().position(|&s| s == max).unwrap_or(0);
    match idx {
        0 => "devices".to_string(),
        1 => "vlans".to_string(),
        _ => "ports".to_string(),
    }
}

fn is_valid_ipv4(s: &str) -> bool {
    let parts: Vec<&str> = s.trim().split('.').collect();
    parts.len() == 4
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()) && p.parse::<u16>().map(|v| v <= 255).unwrap_or(false))
}

fn parse_vlan_list(raw: &str) -> Vec<u16> {
    let mut out = Vec::new();
    for part in raw.split(|c| c == ',' || c == '，' || c == ';' || c == '、') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some((a, b)) = p.split_once('-').or_else(|| p.split_once('~')) {
            if let (Ok(a), Ok(b)) = (a.trim().parse::<u16>(), b.trim().parse::<u16>()) {
                if a >= 1 && b <= 4094 && a <= b {
                    for v in a..=b {
                        out.push(v);
                    }
                }
            }
        } else if let Ok(v) = p.parse::<u16>() {
            if v >= 1 && v <= 4094 {
                out.push(v);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn slug_id(raw: &str, fallback: &str) -> String {
    let mut out = String::new();
    let mut last_dash = false;
    for c in raw.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.chars().take(32).collect()
    }
}

/// 将原始二维表（首行表头）归一化为记录列表与字段告警。
pub fn table_to_records(
    sheet_type: &str,
    rows: &[Vec<String>],
    warnings: &mut Vec<String>,
) -> (Vec<String>, Vec<String>, Vec<Value>) {
    if rows.is_empty() {
        warnings.push("工作表为空，未发现表头".to_string());
        return (Vec::new(), Vec::new(), Vec::new());
    }
    let headers: Vec<String> = rows[0].iter().map(|h| h.trim().to_string()).collect();
    let mut fields: Vec<Field> = headers.iter().map(|h| map_header(h, sheet_type)).collect();

    // 缺少表头时按位置兜底
    let required_present = match sheet_type {
        "devices" => fields.iter().any(|f| matches!(f, Field::Hostname | Field::Id | Field::MgmtIp)),
        "vlans" => fields.iter().any(|f| *f == Field::VlanId),
        "ports" => fields.iter().any(|f| matches!(f, Field::Port | Field::Device)),
        _ => false,
    };
    if !required_present {
        warnings.push(format!(
            "未识别到「{sheet_type}」必需表头，已按列顺序兜底解析，请核对列映射"
        ));
        fields = match sheet_type {
            "vlans" => vec![Field::VlanId, Field::VlanName, Field::Subnet, Field::Gateway, Field::Note],
            "ports" => vec![Field::Device, Field::Port, Field::PortType, Field::Vlan, Field::AllowVlans, Field::Desc],
            _ => vec![Field::Id, Field::Hostname, Field::Role, Field::Vendor, Field::Model, Field::MgmtIp, Field::MgmtMask, Field::DefaultGw],
        };
    }

    let mut records = Vec::new();
    let mut seen_keys: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (r_idx, row) in rows.iter().enumerate().skip(1) {
        let row_no = r_idx + 1;
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let get = |f: Field| -> String {
            fields
                .iter()
                .enumerate()
                .find(|(_, x)| **x == f)
                .and_then(|(i, _)| row.get(i))
                .map(|s| s.trim().to_string())
                .unwrap_or_default()
        };
        match sheet_type {
            "devices" => {
                let hostname = {
                    let h = get(Field::Hostname);
                    if h.is_empty() {
                        get(Field::Id)
                    } else {
                        h
                    }
                };
                let id_raw = get(Field::Id);
                let mgmt_ip = get(Field::MgmtIp);
                if hostname.is_empty() && mgmt_ip.is_empty() {
                    warnings.push(format!("第 {row_no} 行缺少设备名称与管理 IP，已跳过"));
                    continue;
                }
                let id = if id_raw.is_empty() {
                    slug_id(&hostname, &format!("dev-{row_no}"))
                } else {
                    id_raw
                };
                if !seen_keys.insert(id.to_ascii_lowercase()) {
                    warnings.push(format!("第 {row_no} 行设备 id/名称「{id}」重复"));
                }
                if !mgmt_ip.is_empty() && !is_valid_ipv4(&mgmt_ip) {
                    warnings.push(format!("第 {row_no} 行管理 IP「{mgmt_ip}」格式可疑，请核对"));
                }
                let mut obj = Map::new();
                obj.insert("id".into(), json!(id));
                obj.insert("hostname".into(), json!(if hostname.is_empty() { id.clone() } else { hostname }));
                obj.insert("role".into(), json!(if get(Field::Role).is_empty() { "access".to_string() } else { get(Field::Role) }));
                obj.insert("vendor".into(), json!(if get(Field::Vendor).is_empty() { "huawei_vrp".to_string() } else { get(Field::Vendor) }));
                let model = get(Field::Model);
                if !model.is_empty() {
                    obj.insert("model".into(), json!(model));
                }
                if !mgmt_ip.is_empty() {
                    obj.insert("mgmt_ip".into(), json!(mgmt_ip));
                }
                let mask = get(Field::MgmtMask);
                if !mask.is_empty() {
                    obj.insert("mgmt_mask".into(), json!(mask));
                }
                let gw = get(Field::DefaultGw);
                if !gw.is_empty() {
                    obj.insert("default_gw".into(), json!(gw));
                }
                let baud = get(Field::Baud);
                if let Ok(b) = baud.parse::<u32>() {
                    if (300..=921600).contains(&b) {
                        obj.insert("baud".into(), json!(b));
                    }
                }
                let note = get(Field::Note);
                if !note.is_empty() {
                    obj.insert("note".into(), json!(note));
                }
                records.push(Value::Object(obj));
            }
            "vlans" => {
                let id_raw = get(Field::VlanId);
                let Ok(id) = id_raw.parse::<u16>() else {
                    warnings.push(format!("第 {row_no} 行 VLAN ID「{id_raw}」不是数字，已跳过"));
                    continue;
                };
                if id == 0 || id > 4094 {
                    warnings.push(format!("第 {row_no} 行 VLAN ID {id} 超出 1~4094 范围，已跳过"));
                    continue;
                }
                if !seen_keys.insert(id.to_string()) {
                    warnings.push(format!("第 {row_no} 行 VLAN {id} 重复"));
                }
                let mut obj = Map::new();
                obj.insert("id".into(), json!(id));
                obj.insert("name".into(), json!(get(Field::VlanName)));
                obj.insert("subnet".into(), json!(get(Field::Subnet)));
                obj.insert("gateway".into(), json!(get(Field::Gateway)));
                obj.insert("note".into(), json!(get(Field::Note)));
                records.push(Value::Object(obj));
            }
            "ports" => {
                let device = get(Field::Device);
                let port = get(Field::Port);
                if port.is_empty() {
                    warnings.push(format!("第 {row_no} 行缺少端口/接口名，已跳过"));
                    continue;
                }
                let allow_raw = get(Field::AllowVlans);
                let allow = parse_vlan_list(&allow_raw);
                if !allow_raw.trim().is_empty() && allow.is_empty() {
                    warnings.push(format!("第 {row_no} 行放行 VLAN「{allow_raw}」无法解析"));
                }
                let vlan_raw = get(Field::Vlan);
                let vlan = vlan_raw.trim().parse::<u16>().ok();
                if !vlan_raw.trim().is_empty() && vlan.is_none() {
                    warnings.push(format!("第 {row_no} 行 VLAN「{vlan_raw}」不是数字"));
                }
                let raw_type = get(Field::PortType).to_ascii_lowercase();
                let port_type = if raw_type.contains("trunk") || raw_type.contains("干道") || raw_type.contains("上联") {
                    "trunk".to_string()
                } else if raw_type.contains("access") || raw_type.contains("接入") {
                    "access".to_string()
                } else if !allow.is_empty() && vlan.is_none() {
                    "trunk".to_string()
                } else {
                    "access".to_string()
                };
                let mut obj = Map::new();
                obj.insert("device".into(), json!(device));
                obj.insert("port".into(), json!(port));
                obj.insert("type".into(), json!(port_type));
                if let Some(v) = vlan {
                    obj.insert("vlan".into(), json!(v));
                }
                if !allow.is_empty() {
                    obj.insert("allow_vlans".into(), json!(allow));
                }
                obj.insert("desc".into(), json!(get(Field::Desc)));
                records.push(Value::Object(obj));
            }
            _ => {}
        }
    }
    let columns: Vec<String> = match sheet_type {
        "devices" => [
            "id", "hostname", "role", "vendor", "model", "mgmt_ip", "mgmt_mask", "default_gw", "baud", "note",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect(),
        "vlans" => ["id", "name", "subnet", "gateway", "note"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        "ports" => ["device", "port", "type", "vlan", "allow_vlans", "desc"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        _ => headers.clone(),
    };
    (headers, columns, records)
}

fn parse_single_workbook(bytes: &[u8], file_name: &str) -> Result<Vec<(String, Vec<Vec<String>>)>, String> {
    let lower = file_name.to_ascii_lowercase();
    if lower.ends_with(".xlsx") {
        let sheets = read_xlsx(bytes)?;
        Ok(sheets.into_iter().map(|s| (s.name, s.rows)).collect())
    } else if lower.ends_with(".csv") || lower.ends_with(".txt") {
        let (text, encoding) = decode_text_bytes(bytes);
        let rows = parse_csv(&text);
        let sheet = if lower.ends_with(".txt") { "CSV".to_string() } else { format!("CSV ({encoding})") };
        Ok(vec![(sheet, rows)])
    } else {
        Err(format!("不支持的文件类型：{file_name}（仅支持 .xlsx / .csv）"))
    }
}

/// 解析多个导入文件（.xlsx / .csv）并返回前端预览结构。
pub fn preview_import(files: &[ImportFileInput]) -> Result<ImportPreviewResponse, String> {
    preview_import_with_overrides(files, &std::collections::HashMap::new())
}

/// 解析多个导入文件，并允许前端在预览阶段手动指定某个工作表的数据类型。
pub fn preview_import_with_overrides(
    files: &[ImportFileInput],
    overrides: &std::collections::HashMap<String, String>,
) -> Result<ImportPreviewResponse, String> {
    if files.is_empty() {
        return Err("请至少选择一个 .xlsx 或 .csv 文件".to_string());
    }
    if files.len() > 20 {
        return Err("单次最多导入 20 个文件".to_string());
    }
    let mut tables: Vec<ParsedTable> = Vec::new();
    let mut global_warnings: Vec<String> = Vec::new();
    for file in files {
        let name = file.name.trim();
        if name.is_empty() {
            global_warnings.push("存在未命名的导入文件，已跳过".to_string());
            continue;
        }
        let b64 = file.data_base64.trim();
        if b64.is_empty() {
            global_warnings.push(format!("{name}: 文件内容为空，已跳过"));
            continue;
        }
        let bytes = crate::ops::decode_base64(b64)
            .map_err(|e| format!("{name}: 文件内容不是合法 Base64: {e}"))?;
        if bytes.len() > 8 * 1024 * 1024 {
            return Err(format!("{name}: 单个文件超过 8 MB 限制"));
        }
        let sheets = match parse_single_workbook(&bytes, name) {
            Ok(s) => s,
            Err(e) => {
                global_warnings.push(format!("{name}: {e}"));
                continue;
            }
        };
        for (sheet_name, rows) in sheets {
            if rows.is_empty() {
                global_warnings.push(format!("{name} / {sheet_name}: 工作表为空，已忽略"));
                continue;
            }
            let headers: Vec<String> = rows[0].iter().map(|h| h.trim().to_string()).collect();
            let override_key = format!("{name}|{sheet_name}");
            let forced = overrides
                .get(&override_key)
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| matches!(s.as_str(), "devices" | "vlans" | "ports"));
            let sheet_type = forced.unwrap_or_else(|| classify_table(&sheet_name, &headers));
            let mut warnings = Vec::new();
            if sheet_type == "unknown" {
                warnings.push("无法根据工作表名或表头自动识别数据类型，请手动选择归类".to_string());
            }
            let (headers, columns, records) = if sheet_type == "unknown" {
                (headers.clone(), headers.clone(), Vec::new())
            } else {
                table_to_records(&sheet_type, &rows, &mut warnings)
            };
            let row_count = records.len();
            tables.push(ParsedTable {
                file: name.to_string(),
                sheet: sheet_name,
                sheet_type,
                headers,
                columns,
                records,
                row_count,
                warnings,
            });
        }
    }
    if tables.is_empty() {
        let detail = if global_warnings.is_empty() {
            String::new()
        } else {
            format!("：{}", global_warnings.join("；"))
        };
        return Err(format!("未从所选文件中解析出任何工作表{detail}"));
    }
    Ok(ImportPreviewResponse {
        ok: true,
        tables,
        warnings: global_warnings,
    })
}

/// 生成可直接填写并重新导入的标准多表 .xlsx 模板（附 1~2 行示例数据）。
pub fn build_import_template_xlsx() -> Result<Vec<u8>, String> {
    let sheets = vec![
        WorkbookSheet {
            name: "设备清单".into(),
            rows: vec![
                vec![
                    "设备ID".into(), "设备名称".into(), "角色".into(), "品牌".into(), "型号".into(),
                    "管理IP".into(), "掩码".into(), "默认网关".into(), "波特率".into(), "备注".into(),
                ],
                vec![
                    "core-sw1".into(), "CORE-SW1".into(), "core".into(), "huawei_vrp".into(), "S5735-L24T4X-A".into(),
                    "192.168.99.1".into(), "255.255.255.0".into(), "".into(), "9600".into(), "核心交换机".into(),
                ],
                vec![
                    "acc-sw1".into(), "ACC-SW1".into(), "access".into(), "cisco_ios".into(), "Catalyst 2960X".into(),
                    "192.168.99.11".into(), "255.255.255.0".into(), "192.168.99.1".into(), "9600".into(), "接入交换机".into(),
                ],
            ],
        },
        WorkbookSheet {
            name: "VLAN规划".into(),
            rows: vec![
                vec!["VLAN ID".into(), "名称".into(), "网段".into(), "网关".into(), "备注".into()],
                vec!["10".into(), "OFFICE".into(), "192.168.10.0/24".into(), "192.168.10.1".into(), "办公终端".into()],
                vec!["20".into(), "CCTV".into(), "192.168.20.0/24".into(), "192.168.20.1".into(), "视频监控".into()],
            ],
        },
        WorkbookSheet {
            name: "端口映射".into(),
            rows: vec![
                vec![
                    "设备".into(), "端口".into(), "类型".into(), "VLAN".into(), "放行VLAN".into(), "描述".into(),
                ],
                vec!["CORE-SW1".into(), "GigabitEthernet0/0/22".into(), "trunk".into(), "".into(), "10,20,99".into(), "上联 ACC-SW1".into()],
                vec!["ACC-SW1".into(), "GigabitEthernet1/0/1".into(), "access".into(), "10".into(), "".into(), "办公电脑".into()],
            ],
        },
    ];
    build_xlsx(&sheets)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(data: &[u8]) -> String {
        crate::ops::encode_base64(data)
    }

    #[test]
    fn parse_csv_handles_quotes_commas_newlines_and_escaped_quotes() {
        let text = "设备,端口,描述\r\nSW1,G1/0/1,\"机房A, 机柜1\"\r\nSW1,G1/0/2,\"含\"\"引号\"\"与\n换行\"\r\n";
        let rows = parse_csv(text);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], vec!["设备", "端口", "描述"]);
        assert_eq!(rows[1], vec!["SW1", "G1/0/1", "机房A, 机柜1"]);
        assert_eq!(rows[2][2], "含\"引号\"与\n换行");
    }

    #[test]
    fn decode_csv_supports_utf8_bom_and_gbk() {
        // UTF-8 BOM
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice("设备,端口\n核心交换机,G1/0/1\n".as_bytes());
        let (text_bom, enc_bom) = decode_text_bytes(&bom);
        assert_eq!(enc_bom, "utf-8-bom");
        assert!(text_bom.starts_with("设备,端口"));

        // GBK：将 "设备,端口\n核心交换机,G1/0/1\n" 用 GBK 编码
        let (encoded, _, had_errors) = encoding_rs::GBK.encode("设备,端口\n核心交换机,G1/0/1\n");
        assert!(!had_errors);
        let (text_gbk, enc_gbk) = decode_text_bytes(&encoded);
        assert_eq!(enc_gbk, "gb18030");
        assert!(text_gbk.starts_with("设备,端口"));
        assert!(text_gbk.contains("核心交换机"));
        let rows = parse_csv(&text_gbk);
        assert_eq!(rows[1], vec!["核心交换机", "G1/0/1"]);
    }

    #[test]
    fn preview_multi_sheet_xlsx_classifies_and_normalizes_records() {
        let sheets = vec![
            WorkbookSheet {
                name: "Switches".into(),
                rows: vec![
                    vec!["Hostname".into(), "Role".into(), "Vendor".into(), "Mgmt IP".into()],
                    vec!["CORE-SW1".into(), "core".into(), "huawei_vrp".into(), "192.168.99.1".into()],
                ],
            },
            WorkbookSheet {
                name: "VLANs".into(),
                rows: vec![
                    vec!["VLAN ID".into(), "Name".into(), "Subnet".into(), "Gateway".into()],
                    vec!["10".into(), "OFFICE".into(), "192.168.10.0/24".into(), "192.168.10.1".into()],
                    vec!["9999".into(), "BAD".into(), "".into(), "".into()],
                ],
            },
            WorkbookSheet {
                name: "Ports".into(),
                rows: vec![
                    vec!["Device".into(), "Port".into(), "Type".into(), "VLAN".into(), "Allow VLANs".into(), "Desc".into()],
                    vec!["CORE-SW1".into(), "G1/0/22".into(), "trunk".into(), "".into(), "10,20,99".into(), "uplink".into()],
                    vec!["ACC-SW1".into(), "G1/0/1".into(), "access".into(), "10".into(), "".into(), "office".into()],
                ],
            },
        ];
        let bytes = build_xlsx(&sheets).unwrap();
        let res = preview_import(&[ImportFileInput {
            name: "site.xlsx".into(),
            data_base64: b64(&bytes),
        }])
        .unwrap();
        assert_eq!(res.tables.len(), 3);
        assert_eq!(res.tables[0].sheet_type, "devices");
        assert_eq!(res.tables[0].records[0]["hostname"], "CORE-SW1");
        assert_eq!(res.tables[0].records[0]["mgmt_ip"], "192.168.99.1");
        assert_eq!(res.tables[1].sheet_type, "vlans");
        assert_eq!(res.tables[1].records.len(), 1);
        assert!(res.tables[1].warnings.iter().any(|w| w.contains("9999")));
        assert_eq!(res.tables[2].sheet_type, "ports");
        assert_eq!(res.tables[2].records[0]["type"], "trunk");
        assert_eq!(res.tables[2].records[0]["allow_vlans"], json!([10, 20, 99]));
        assert_eq!(res.tables[2].records[1]["type"], "access");
        assert_eq!(res.tables[2].records[1]["vlan"], 10);
    }

    #[test]
    fn preview_csv_batch_supports_gbk_and_utf8_bom() {
        let (gbk_bytes, _, _) = encoding_rs::GBK.encode("设备名称,角色,管理IP\nACC-1,access,192.168.99.21\n");
        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice("VLAN ID,名称,网段,备注\n10,办公网,192.168.10.0/24,\"办公, 终端\"\n".as_bytes());
        let res = preview_import(&[
            ImportFileInput { name: "devices.csv".into(), data_base64: b64(&gbk_bytes) },
            ImportFileInput { name: "vlans.csv".into(), data_base64: b64(&bom) },
        ])
        .unwrap();
        assert_eq!(res.tables.len(), 2);
        let dev = res.tables.iter().find(|t| t.sheet_type == "devices").expect("devices table");
        assert_eq!(dev.records[0]["hostname"], "ACC-1");
        let vlan = res.tables.iter().find(|t| t.sheet_type == "vlans").expect("vlans table");
        assert_eq!(vlan.records[0]["name"], "办公网");
        assert_eq!(vlan.records[0]["note"], "办公, 终端");
    }

    #[test]
    fn single_csv_unknown_type_requires_manual_classification() {
        let csv = "foo,bar\n1,2\n";
        let res = preview_import(&[ImportFileInput {
            name: "misc.csv".into(),
            data_base64: b64(csv.as_bytes()),
        }])
        .unwrap();
        assert_eq!(res.tables[0].sheet_type, "unknown");
        assert!(res.tables[0].warnings.iter().any(|w| w.contains("手动选择归类")));
    }

    #[test]
    fn manual_override_reclassifies_single_csv() {
        let csv = "主机名,管理IP\nSW-1,192.168.99.31\n".as_bytes();
        let files = vec![ImportFileInput {
            name: "switches.csv".into(),
            data_base64: b64(csv),
        }];
        let auto = preview_import(&files).unwrap();
        let key = format!("{}|{}", auto.tables[0].file, auto.tables[0].sheet);
        // 表头含「主机名/管理IP」会识别为 devices；强制切换为 vlans 后按 VLAN 表头兜底解析
        let mut overrides = std::collections::HashMap::new();
        overrides.insert(key.clone(), "vlans".to_string());
        let forced = preview_import_with_overrides(&files, &overrides).unwrap();
        assert_eq!(forced.tables[0].sheet_type, "vlans");
        assert!(forced.tables[0]
            .warnings
            .iter()
            .any(|w| w.contains("兜底")));
        // 切回 devices 后字段正确
        overrides.insert(key, "devices".to_string());
        let back = preview_import_with_overrides(&files, &overrides).unwrap();
        assert_eq!(back.tables[0].sheet_type, "devices");
        assert_eq!(back.tables[0].records[0]["hostname"], "SW-1");
        assert_eq!(back.tables[0].records[0]["mgmt_ip"], "192.168.99.31");
    }

    #[test]
    fn template_xlsx_is_valid_and_reimportable() {
        let bytes = build_import_template_xlsx().unwrap();
        let res = preview_import(&[ImportFileInput {
            name: "SwitchKit-Import-Template.xlsx".into(),
            data_base64: b64(&bytes),
        }])
        .unwrap();
        assert_eq!(res.tables.len(), 3);
        assert_eq!(res.tables[0].sheet_type, "devices");
        assert_eq!(res.tables[0].row_count, 2);
        assert_eq!(res.tables[1].sheet_type, "vlans");
        assert_eq!(res.tables[1].row_count, 2);
        assert_eq!(res.tables[2].sheet_type, "ports");
        assert_eq!(res.tables[2].row_count, 2);
    }
}
