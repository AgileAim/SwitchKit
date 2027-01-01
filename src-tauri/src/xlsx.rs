//! 轻量 .xlsx 多工作表读写（仅复用已有 `zip` crate，不新增任何依赖）。
//!
//! 读取：解析 `xl/workbook.xml` + 关系表 + `sharedStrings.xml` + 各 `worksheets/sheetN.xml`，
//! 支持共享字符串、内联字符串、富文本与数值单元格。
//! 写入：生成标准 OOXML 包（内联字符串 + 粗体表头样式），可直接用 Excel / WPS / LibreOffice 打开。

use std::io::{Cursor, Read, Write};
use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkbookSheet {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

fn sheet_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<sheet\b[^>]*>").expect("sheet tag regex"))
}

fn attr_re(name: &str) -> Regex {
    Regex::new(&format!(r#"(?:^|\s){name}="([^"]*)""#)).expect("attr regex")
}

fn rel_tag_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<Relationship\b[^>]*>").expect("rel tag regex"))
}

fn si_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<si\b[^>]*>(.*?)</si>").expect("si regex"))
}

fn t_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<t\b[^>]*>(.*?)</t>").expect("t regex"))
}

fn row_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<row\b[^>]*>(.*?)</row>").expect("row regex"))
}

fn cell_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<c\b([^>]*)>(.*?)</c>").expect("cell regex"))
}

fn v_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<v\b[^>]*>(.*?)</v>").expect("v regex"))
}

fn is_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)<is\b[^>]*>(.*?)</is>").expect("is regex"))
}

fn r_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?:^|\s)r="([^"]*)""#).expect("r attr regex"))
}

fn t_attr_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"(?:^|\s)t="([^"]*)""#).expect("t attr regex"))
}

/// 解码 XML 预定义实体与数字字符引用。
pub fn xml_unescape(input: &str) -> String {
    if !input.contains('&') {
        return input.to_string();
    }
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(semi) = input[i..].find(';') {
                let entity = &input[i + 1..i + semi];
                let decoded = match entity {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                        u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32)
                    }
                    _ if entity.starts_with('#') => {
                        entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                    }
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += semi + 1;
                    continue;
                }
            }
        }
        // 按 UTF-8 字符边界推进
        let ch = input[i..].chars().next().unwrap_or('&');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if (c as u32) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

fn column_letters(mut idx: usize) -> String {
    let mut chars = Vec::new();
    loop {
        chars.push(b'A' + (idx % 26) as u8);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    chars.reverse();
    String::from_utf8(chars).unwrap_or_else(|_| "A".to_string())
}

fn column_index(cell_ref: &str) -> Option<usize> {
    let letters: String = cell_ref
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect();
    if letters.is_empty() {
        return None;
    }
    let mut idx = 0usize;
    for b in letters.bytes() {
        idx = idx * 26 + (b.to_ascii_uppercase() - b'A' + 1) as usize;
    }
    idx.checked_sub(1)
}

fn zip_read_text(zip: &mut zip::ZipArchive<Cursor<Vec<u8>>>, name: &str) -> Option<String> {
    let mut file = zip.by_name(name).ok()?;
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

fn collect_t_texts(fragment: &str) -> String {
    let mut out = String::new();
    for cap in t_re().captures_iter(fragment) {
        if let Some(m) = cap.get(1) {
            out.push_str(&xml_unescape(m.as_str()));
        }
    }
    out
}

fn parse_shared_strings(xml: &str) -> Vec<String> {
    si_re()
        .captures_iter(xml)
        .map(|cap| {
            let inner = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            collect_t_texts(inner)
        })
        .collect()
}

fn parse_sheet_rows(xml: &str, shared: &[String]) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for row_cap in row_re().captures_iter(xml) {
        let row_xml = row_cap.get(1).map(|m| m.as_str()).unwrap_or("");
        let mut cells: Vec<(usize, String)> = Vec::new();
        let mut seq = 0usize;
        for cell_cap in cell_re().captures_iter(row_xml) {
            let attrs = cell_cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let inner = cell_cap.get(2).map(|m| m.as_str()).unwrap_or("");
            let col = r_attr_re()
                .captures(attrs)
                .and_then(|c| column_index(c.get(1)?.as_str()))
                .unwrap_or(seq);
            seq = col + 1;
            let cell_type = t_attr_re()
                .captures(attrs)
                .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
                .unwrap_or_default();
            let value = match cell_type.as_str() {
                "s" => v_re()
                    .captures(inner)
                    .and_then(|c| c.get(1))
                    .and_then(|m| m.as_str().trim().parse::<usize>().ok())
                    .and_then(|idx| shared.get(idx).cloned())
                    .unwrap_or_default(),
                "inlineStr" => is_re()
                    .captures(inner)
                    .map(|c| collect_t_texts(c.get(1).map(|m| m.as_str()).unwrap_or("")))
                    .unwrap_or_default(),
                "b" => v_re()
                    .captures(inner)
                    .and_then(|c| c.get(1))
                    .map(|m| {
                        if m.as_str().trim() == "1" {
                            "TRUE".to_string()
                        } else {
                            "FALSE".to_string()
                        }
                    })
                    .unwrap_or_default(),
                _ => v_re()
                    .captures(inner)
                    .and_then(|c| c.get(1))
                    .map(|m| xml_unescape(m.as_str()))
                    .unwrap_or_default(),
            };
            cells.push((col, value));
        }
        if cells.is_empty() {
            continue;
        }
        let max_col = cells.iter().map(|(c, _)| *c).max().unwrap_or(0);
        let mut row = vec![String::new(); max_col + 1];
        for (c, v) in cells {
            if c < row.len() {
                row[c] = v;
            }
        }
        if row.iter().all(|v| v.trim().is_empty()) {
            continue;
        }
        rows.push(row);
    }
    rows
}

fn resolve_target(target: &str) -> String {
    let t = target.trim().replace('\\', "/");
    if let Some(rest) = t.strip_prefix('/') {
        return rest.to_string();
    }
    if t.starts_with("xl/") {
        return t;
    }
    format!("xl/{}", t.trim_start_matches("./"))
}

/// 读取 .xlsx 字节流，返回按工作簿顺序排列的全部工作表。
pub fn read_xlsx(bytes: &[u8]) -> Result<Vec<WorkbookSheet>, String> {
    let cursor = Cursor::new(bytes.to_vec());
    let mut zip = zip::ZipArchive::new(cursor).map_err(|e| format!("不是有效的 .xlsx 压缩包: {e}"))?;

    let workbook_xml = zip_read_text(&mut zip, "xl/workbook.xml")
        .ok_or_else(|| "缺少 xl/workbook.xml，无法识别工作表".to_string())?;
    let rels_xml = zip_read_text(&mut zip, "xl/_rels/workbook.xml.rels").unwrap_or_default();
    let shared_xml = zip_read_text(&mut zip, "xl/sharedStrings.xml").unwrap_or_default();
    let shared = parse_shared_strings(&shared_xml);

    let mut rels: Vec<(String, String)> = Vec::new();
    for cap in rel_tag_re().captures_iter(&rels_xml) {
        let tag = cap.get(0).map(|m| m.as_str()).unwrap_or("");
        let id = attr_re("Id").captures(tag).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
        let target = attr_re("Target").captures(tag).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
        if let (Some(id), Some(target)) = (id, target) {
            rels.push((id, resolve_target(&target)));
        }
    }

    let mut sheets: Vec<(String, String)> = Vec::new();
    for cap in sheet_tag_re().captures_iter(&workbook_xml) {
        let tag = cap.get(0).map(|m| m.as_str()).unwrap_or("");
        let name = attr_re("name")
            .captures(tag)
            .and_then(|c| c.get(1))
            .map(|m| xml_unescape(m.as_str()))
            .unwrap_or_default();
        let rid = attr_re("r:id")
            .captures(tag)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str().to_string())
            .or_else(|| attr_re("id").captures(tag).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()));
        let target = rid
            .as_ref()
            .and_then(|id| rels.iter().find(|(rid, _)| rid == id).map(|(_, t)| t.clone()));
        if let Some(target) = target {
            sheets.push((name, target));
        }
    }
    if sheets.is_empty() {
        // 无关系表时按 worksheetN.xml 顺序兜底
        let mut names: Vec<String> = zip
            .file_names()
            .filter_map(|n| n.ok().map(|c| c.to_string()))
            .filter(|n| n.starts_with("xl/worksheets/") && n.ends_with(".xml"))
            .collect();
        names.sort();
        for (i, name) in names.into_iter().enumerate() {
            sheets.push((format!("Sheet{}", i + 1), name));
        }
    }

    let mut out = Vec::new();
    for (name, target) in sheets {
        let xml = zip_read_text(&mut zip, &target)
            .ok_or_else(|| format!("缺少工作表文件 {target}"))?;
        let rows = parse_sheet_rows(&xml, &shared);
        out.push(WorkbookSheet { name, rows });
    }
    if out.is_empty() {
        return Err("工作簿中未找到任何工作表".to_string());
    }
    Ok(out)
}

fn cell_xml(cell_ref: &str, value: &str, style: Option<u8>) -> String {
    let style_attr = style.map(|s| format!(" s=\"{s}\"")).unwrap_or_default();
    let trimmed = value.trim();
    let is_number = !trimmed.is_empty()
        && trimmed.len() <= 15
        && trimmed
            .chars()
            .enumerate()
            .all(|(i, c)| c.is_ascii_digit() || (c == '.' && i > 0 && !trimmed.ends_with('.')))
        && !(trimmed.len() > 1 && trimmed.starts_with('0') && !trimmed.starts_with("0."));
    if is_number {
        format!("<c r=\"{cell_ref}\"{style_attr}><v>{trimmed}</v></c>")
    } else {
        format!(
            "<c r=\"{cell_ref}\"{style_attr} t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
            xml_escape(value)
        )
    }
}

fn build_sheet_xml(rows: &[Vec<String>]) -> String {
    let max_cols = rows.iter().map(|r| r.len()).max().unwrap_or(0).max(1);
    let max_rows = rows.len().max(1);
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>");
    out.push_str("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">");
    out.push_str(&format!(
        "<dimension ref=\"A1:{}{}\"/>",
        column_letters(max_cols - 1),
        max_rows
    ));
    out.push_str("<sheetViews><sheetView workbookViewId=\"0\"/></sheetViews>");
    out.push_str("<sheetFormatPr defaultRowHeight=\"15\"/>");
    if max_cols > 1 {
        out.push_str("<cols>");
        for i in 0..max_cols {
            out.push_str(&format!(
                "<col min=\"{}\" max=\"{}\" width=\"20\" customWidth=\"1\"/>",
                i + 1,
                i + 1
            ));
        }
        out.push_str("</cols>");
    }
    out.push_str("<sheetData>");
    for (r_idx, row) in rows.iter().enumerate() {
        let rn = r_idx + 1;
        out.push_str(&format!("<row r=\"{rn}\">"));
        for (c_idx, value) in row.iter().enumerate() {
            let cref = format!("{}{}", column_letters(c_idx), rn);
            let style = if r_idx == 0 { Some(1) } else { None };
            out.push_str(&cell_xml(&cref, value, style));
        }
        out.push_str("</row>");
    }
    out.push_str("</sheetData></worksheet>");
    out
}

/// 生成标准多工作表 .xlsx 字节流。
pub fn build_xlsx(sheets: &[WorkbookSheet]) -> Result<Vec<u8>, String> {
    if sheets.is_empty() {
        return Err("至少需要一个工作表".to_string());
    }
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();

    let mut content_types = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n<Default Extension=\"xml\" ContentType=\"application/xml\"/>\n<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\n<Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\n",
    );
    for i in 0..sheets.len() {
        content_types.push_str(&format!(
            "<Override PartName=\"/xl/worksheets/sheet{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\n",
            i + 1
        ));
    }
    content_types.push_str("</Types>");

    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\n</Relationships>";

    let mut workbook = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets>",
    );
    let mut workbook_rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n",
    );
    for (i, sheet) in sheets.iter().enumerate() {
        let name = if sheet.name.trim().is_empty() {
            format!("Sheet{}", i + 1)
        } else {
            sheet.name.trim().chars().take(31).collect::<String>()
        };
        let rid = format!("rId{}", i + 1);
        workbook.push_str(&format!(
            "<sheet name=\"{}\" sheetId=\"{}\" r:id=\"{}\"/>",
            xml_escape(&name),
            i + 1,
            rid
        ));
        workbook_rels.push_str(&format!(
            "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{}.xml\"/>\n",
            rid,
            i + 1
        ));
        files.push((
            format!("xl/worksheets/sheet{}.xml", i + 1),
            build_sheet_xml(&sheet.rows).into_bytes(),
        ));
    }
    let style_rid = format!("rId{}", sheets.len() + 1);
    workbook.push_str("</sheets></workbook>");
    workbook_rels.push_str(&format!(
        "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\n</Relationships>",
        style_rid
    ));

    let styles = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font><font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"2\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/></cellXfs><cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>";

    files.push(("[Content_Types].xml".to_string(), content_types.into_bytes()));
    files.push(("_rels/.rels".to_string(), root_rels.as_bytes().to_vec()));
    files.push(("xl/workbook.xml".to_string(), workbook.into_bytes()));
    files.push((
        "xl/_rels/workbook.xml.rels".to_string(),
        workbook_rels.into_bytes(),
    ));
    files.push(("xl/styles.xml".to_string(), styles.as_bytes().to_vec()));

    let cursor = Cursor::new(Vec::<u8>::new());
    let mut zip = zip::ZipWriter::new(cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);
    for (name, data) in &files {
        zip.start_file(name.as_str(), options)
            .map_err(|e| format!("写入 XLSX 条目 {name} 失败: {e}"))?;
        zip.write_all(data)
            .map_err(|e| format!("写入 XLSX 条目 {name} 内容失败: {e}"))?;
    }
    let cursor = zip.finish().map_err(|e| format!("生成 XLSX 失败: {e}"))?;
    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_and_read_multisheet_roundtrip_with_chinese() {
        let sheets = vec![
            WorkbookSheet {
                name: "设备清单".into(),
                rows: vec![
                    vec!["设备名称".into(), "角色".into(), "管理IP".into()],
                    vec!["CORE-SW1".into(), "core".into(), "192.168.99.1".into()],
                    vec!["ACC-SW1".into(), "access".into(), "192.168.99.11".into()],
                ],
            },
            WorkbookSheet {
                name: "VLAN规划".into(),
                rows: vec![
                    vec!["VLAN ID".into(), "名称".into(), "网段".into()],
                    vec!["10".into(), "OFFICE".into(), "192.168.10.0/24".into()],
                ],
            },
        ];
        let bytes = build_xlsx(&sheets).expect("build xlsx");
        assert!(bytes.starts_with(b"PK"));
        let parsed = read_xlsx(&bytes).expect("read xlsx");
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "设备清单");
        assert_eq!(parsed[0].rows[0], vec!["设备名称", "角色", "管理IP"]);
        assert_eq!(parsed[0].rows[1][0], "CORE-SW1");
        assert_eq!(parsed[1].name, "VLAN规划");
        assert_eq!(parsed[1].rows[1], vec!["10", "OFFICE", "192.168.10.0/24"]);
    }

    #[test]
    fn parses_shared_strings_rich_text_and_entities() {
        let shared = parse_shared_strings(
            r#"<sst><si><t>普通</t></si><si><r><t>富</t></r><r><t>文本</t></r></si><si><t>A&amp;B &lt;C&gt;</t></si></sst>"#,
        );
        assert_eq!(shared, vec!["普通", "富文本", "A&B <C>"]);
        let xml = r#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="C1" t="inlineStr"><is><t>内联</t></is></c></row><row r="2"><c r="B2"><v>42</v></c></row></sheetData></worksheet>"#;
        let rows = parse_sheet_rows(xml, &shared);
        assert_eq!(rows[0], vec!["普通", "", "内联"]);
        assert_eq!(rows[1], vec!["", "42"]);
    }

    #[test]
    fn xml_unescape_handles_numeric_refs() {
        assert_eq!(xml_unescape("&#x4E2D;&#25991;"), "中文");
    }
}
