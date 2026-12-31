use std::fmt;
use std::sync::OnceLock;
use std::time::Duration;

use async_trait::async_trait;
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

pub mod mock;
pub mod serial;
pub mod ssh;

pub const DEFAULT_MORE_PATTERNS: &[&str] = &[
    "--More--",
    "---- More ----",
    "-- More --",
    "Press any key to continue",
];

#[derive(Debug, Clone)]
pub enum TransportError {
    Io(String),
    Timeout(String),
    Port(String),
    Auth(String),
    Protocol(String),
    Closed(String),
    Unsupported(String),
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransportError::Io(m) => write!(f, "IO 错误: {m}"),
            TransportError::Timeout(m) => write!(f, "超时: {m}"),
            TransportError::Port(m) => write!(f, "串口错误: {m}"),
            TransportError::Auth(m) => write!(f, "认证失败: {m}"),
            TransportError::Protocol(m) => write!(f, "协议错误: {m}"),
            TransportError::Closed(m) => write!(f, "会话已关闭: {m}"),
            TransportError::Unsupported(m) => write!(f, "不支持的操作: {m}"),
        }
    }
}

impl std::error::Error for TransportError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandExecResult {
    pub command: String,
    pub output: String,
    pub raw_output: String,
    pub prompt_before: Option<String>,
    pub prompt_after: Option<String>,
    pub pages_turned: u32,
    pub duration_ms: u64,
}

#[async_trait]
pub trait SwitchTransport: Send {
    async fn send_command(&mut self, cmd: &str) -> Result<CommandExecResult, TransportError>;
    async fn probe_prompt(&mut self) -> Result<Option<String>, TransportError>;
    fn current_prompt(&self) -> Option<String>;
    fn set_timeout(&mut self, timeout: Duration);
    async fn close(&mut self) -> Result<(), TransportError>;
}

fn prompt_bracket_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:<[^<>\s]{1,64}>|\[(?:~|\*)?[^\[\]\s]{1,64}\])$").expect("valid prompt regex")
    })
}

fn prompt_common_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^[A-Za-z0-9][A-Za-z0-9_.\-]*(?:\([^()\s]{1,48}\))?[>#]$")
            .expect("valid prompt regex")
    })
}

fn match_prompt_line(line: &str) -> Option<String> {
    let candidate = line.trim();
    if candidate.is_empty() || candidate.contains(char::is_whitespace) {
        return None;
    }
    if prompt_bracket_regex().is_match(candidate) || prompt_common_regex().is_match(candidate) {
        Some(candidate.to_string())
    } else {
        None
    }
}

/// 从回显文本中识别结尾提示符（支持 `<SW>`、`[SW]`、`[~SW]`、`[*SW]`、`SW>`、`SW#`、`SW(config)#`、`SW(config-if)#`）。
pub fn detect_prompt(text: &str) -> Option<String> {
    let normalized = text.replace('\r', "");
    for line in normalized.lines().rev().take(8) {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(prompt) = match_prompt_line(line) {
            return Some(prompt);
        }
    }
    None
}

fn build_ci_regex(pattern: &str) -> Option<Regex> {
    RegexBuilder::new(pattern).case_insensitive(true).build().ok()
}

fn pattern_matches(pattern: &str, text: &str) -> bool {
    let pat = pattern.trim();
    if pat.is_empty() {
        return false;
    }
    match build_ci_regex(pat) {
        Some(re) => re.is_match(text),
        None => text.to_ascii_lowercase().contains(&pat.to_ascii_lowercase()),
    }
}

/// 判断文本中是否包含分页提示符（内置 `--More--` / `---- More ----` / `-- More --` / `Press any key to continue` 以及额外模式）。
pub fn contains_more_prompt(text: &str, extra_patterns: &[String]) -> bool {
    let lower = text.to_ascii_lowercase();
    for pat in DEFAULT_MORE_PATTERNS {
        if lower.contains(&pat.to_ascii_lowercase()) {
            return true;
        }
    }
    extra_patterns.iter().any(|pat| pattern_matches(pat, text))
}

fn more_pattern_candidates(extra_patterns: &[String]) -> Vec<String> {
    let mut patterns: Vec<String> = DEFAULT_MORE_PATTERNS.iter().map(|s| (*s).to_string()).collect();
    for pat in extra_patterns {
        let trimmed = pat.trim();
        if !trimmed.is_empty() && !patterns.iter().any(|p| p.eq_ignore_ascii_case(trimmed)) {
            patterns.push(trimmed.to_string());
        }
    }
    patterns
}

/// 清除文本中的所有分页提示符（含退格控制字符），用于生成干净的 `output`。
pub fn strip_more_prompts(text: &str, extra_patterns: &[String]) -> String {
    let mut out = text.replace('\u{0008}', "");
    for pat in more_pattern_candidates(extra_patterns) {
        match build_ci_regex(&pat) {
            Some(re) => {
                out = re.replace_all(&out, "").to_string();
            }
            None => {
                out = out.replace(&pat, "");
            }
        }
    }
    out
}

/// 仅剥离首个命中的分页提示符，供流式读取时发送翻页键前调用。
pub fn strip_first_more_prompt(text: &str, extra_patterns: &[String]) -> String {
    let mut best: Option<(usize, usize)> = None;
    for pat in more_pattern_candidates(extra_patterns) {
        let found = match build_ci_regex(&pat) {
            Some(re) => re.find(text).map(|m| (m.start(), m.end())),
            None => text
                .to_ascii_lowercase()
                .find(&pat.to_ascii_lowercase())
                .map(|start| (start, start + pat.len())),
        };
        if let Some((start, end)) = found {
            if end > start && best.map(|(b0, _)| start < b0).unwrap_or(true) {
                best = Some((start, end));
            }
        }
    }
    match best {
        Some((start, end)) => {
            let mut out = String::with_capacity(text.len().saturating_sub(end - start));
            out.push_str(&text[..start]);
            out.push_str(&text[end..]);
            out
        }
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_prompt_recognizes_common_vendor_prompts() {
        assert_eq!(detect_prompt("hello\r\n<SW>\r\n").as_deref(), Some("<SW>"));
        assert_eq!(detect_prompt("x\n[SW]").as_deref(), Some("[SW]"));
        assert_eq!(detect_prompt("x\n[~SW]").as_deref(), Some("[~SW]"));
        assert_eq!(detect_prompt("x\n[*SW]").as_deref(), Some("[*SW]"));
        assert_eq!(detect_prompt("x\nSW>").as_deref(), Some("SW>"));
        assert_eq!(detect_prompt("x\nSW#").as_deref(), Some("SW#"));
        assert_eq!(detect_prompt("x\nSW(config)#").as_deref(), Some("SW(config)#"));
        assert_eq!(detect_prompt("x\nSW(config-if)#").as_deref(), Some("SW(config-if)#"));
        assert_eq!(detect_prompt("x\nCISCO-ACC-01#").as_deref(), Some("CISCO-ACC-01#"));
        assert_eq!(detect_prompt("just some output without prompt"), None);
    }

    #[test]
    fn more_prompt_detection_and_stripping() {
        assert!(contains_more_prompt("line\n---- More ----", &[]));
        assert!(contains_more_prompt("line\n--More--", &[]));
        assert!(contains_more_prompt("line\n-- More --", &[]));
        assert!(contains_more_prompt("Press any key to continue", &[]));
        assert!(contains_more_prompt("CUSTOM BREAK", &["custom break".to_string()]));
        assert!(!contains_more_prompt("normal output", &[]));

        let cleaned = strip_more_prompts("a\r\n---- More ----\r\nb\r\n--More--\r\nc", &[]);
        assert!(!cleaned.contains("More"));
        assert!(cleaned.contains('a') && cleaned.contains('b') && cleaned.contains('c'));

        let once = strip_first_more_prompt("p1\n---- More ----\np2\n---- More ----\np3", &[]);
        assert_eq!(once.matches("---- More ----").count(), 1);
    }
}
