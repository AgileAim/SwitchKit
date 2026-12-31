use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use russh::client::{self, Handle, Msg};
use russh::keys::PublicKeyOrCertificate;
use russh::{Channel, ChannelMsg, Disconnect};
use serde::{Deserialize, Serialize};
use tokio::time::timeout;

use super::{
    contains_more_prompt, detect_prompt, strip_first_more_prompt, strip_more_prompts,
    CommandExecResult, SwitchTransport, TransportError,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConnectOptions {
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_ssh_port")]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_ssh_timeout_ms")]
    pub timeout_ms: u64,
}

impl Default for SshConnectOptions {
    fn default() -> Self {
        Self {
            host: String::new(),
            port: default_ssh_port(),
            username: String::new(),
            password: String::new(),
            timeout_ms: default_ssh_timeout_ms(),
        }
    }
}

fn default_ssh_port() -> u16 {
    22
}

fn default_ssh_timeout_ms() -> u64 {
    8000
}

struct ClientHandler;

impl client::Handler for ClientHandler {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        _server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }
}

pub struct SshTransport {
    handle: Handle<ClientHandler>,
    channel: Channel<Msg>,
    timeout: Duration,
    prompt: Option<String>,
    more_patterns: Vec<String>,
    continue_key: String,
    closed: bool,
}

impl SshTransport {
    pub async fn connect(options: &SshConnectOptions) -> Result<Self, TransportError> {
        if options.host.trim().is_empty() {
            return Err(TransportError::Port("SSH host 不能为空".to_string()));
        }
        let timeout_ms = if options.timeout_ms == 0 {
            default_ssh_timeout_ms()
        } else {
            options.timeout_ms
        };
        let timeout_dur = Duration::from_millis(timeout_ms);
        let config = Arc::new(client::Config::default());
        let addr = (options.host.trim().to_string(), options.port.max(1));

        let mut handle = timeout(timeout_dur, client::connect(config, addr, ClientHandler))
            .await
            .map_err(|_| TransportError::Timeout(format!("SSH 连接 {} 超时", options.host)))?
            .map_err(|e| TransportError::Io(format!("SSH 连接失败: {e}")))?;

        let auth = timeout(
            timeout_dur,
            handle.authenticate_password(options.username.clone(), options.password.clone()),
        )
        .await
        .map_err(|_| TransportError::Timeout("SSH 认证超时".to_string()))?
        .map_err(|e| TransportError::Auth(format!("SSH 认证失败: {e}")))?;
        if !auth.success() {
            return Err(TransportError::Auth("SSH 用户名或密码错误".to_string()));
        }

        let channel = timeout(timeout_dur, handle.channel_open_session())
            .await
            .map_err(|_| TransportError::Timeout("SSH 打开会话超时".to_string()))?
            .map_err(|e| TransportError::Protocol(format!("SSH 打开会话失败: {e}")))?;

        channel
            .request_pty(true, "vt100", 200, 48, 0, 0, &[])
            .await
            .map_err(|e| TransportError::Protocol(format!("SSH 请求 PTY 失败: {e}")))?;
        channel
            .request_shell(true)
            .await
            .map_err(|e| TransportError::Protocol(format!("SSH 请求 Shell 失败: {e}")))?;

        Ok(Self {
            handle,
            channel,
            timeout: timeout_dur,
            prompt: None,
            more_patterns: Vec::new(),
            continue_key: " ".to_string(),
            closed: false,
        })
    }

    pub fn set_paging(mut self, more_patterns: Vec<String>, continue_key: String) -> Self {
        self.more_patterns = more_patterns;
        if !continue_key.is_empty() {
            self.continue_key = continue_key;
        }
        self
    }

    async fn collect_response(
        &mut self,
        cmd: &str,
        prompt_before: Option<String>,
        started: Instant,
    ) -> Result<CommandExecResult, TransportError> {
        let cont_key = if self.continue_key.is_empty() {
            " ".to_string()
        } else {
            self.continue_key.clone()
        };
        let mut raw = String::new();
        let mut clean = String::new();
        let mut pages: u32 = 0;
        let mut deadline = tokio::time::Instant::now() + self.timeout;

        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }
            let msg = match timeout(remaining, self.channel.wait()).await {
                Ok(m) => m,
                Err(_) => break,
            };
            match msg {
                Some(ChannelMsg::Data { data }) => {
                    let chunk = String::from_utf8_lossy(&data).into_owned();
                    raw.push_str(&chunk);
                    clean.push_str(&chunk);
                }
                Some(ChannelMsg::ExtendedData { data, .. }) => {
                    let chunk = String::from_utf8_lossy(&data).into_owned();
                    raw.push_str(&chunk);
                    clean.push_str(&chunk);
                }
                Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => {
                    return Err(TransportError::Closed("SSH 通道已被对端关闭".to_string()));
                }
                Some(_) => continue,
            }

            if contains_more_prompt(&clean, &self.more_patterns) {
                let stripped = strip_first_more_prompt(&clean, &self.more_patterns);
                if stripped != clean {
                    clean = stripped;
                    pages += 1;
                    if pages > 64 {
                        break;
                    }
                    let _ = self.channel.data_bytes(cont_key.clone().into_bytes()).await;
                    deadline = tokio::time::Instant::now() + self.timeout;
                }
            }

            if let Some(prompt) = detect_prompt(&clean) {
                self.prompt = Some(prompt.clone());
                let output = strip_more_prompts(&clean, &self.more_patterns);
                return Ok(CommandExecResult {
                    command: cmd.to_string(),
                    output,
                    raw_output: raw,
                    prompt_before,
                    prompt_after: Some(prompt),
                    pages_turned: pages,
                    duration_ms: started.elapsed().as_millis() as u64,
                });
            }
        }

        Err(TransportError::Timeout(format!(
            "等待 SSH 命令 '{}' 回显提示符超时",
            cmd.trim()
        )))
    }
}

#[async_trait]
impl SwitchTransport for SshTransport {
    async fn send_command(&mut self, cmd: &str) -> Result<CommandExecResult, TransportError> {
        if self.closed {
            return Err(TransportError::Closed("SSH 会话已关闭".to_string()));
        }
        let started = Instant::now();
        let prompt_before = self.prompt.clone();
        let payload = format!("{}\r", cmd.trim_end_matches(['\r', '\n']));
        self.channel
            .data_bytes(payload.into_bytes())
            .await
            .map_err(|e| TransportError::Io(format!("SSH 发送命令失败: {e}")))?;
        self.collect_response(cmd, prompt_before, started).await
    }

    async fn probe_prompt(&mut self) -> Result<Option<String>, TransportError> {
        if self.closed {
            return Err(TransportError::Closed("SSH 会话已关闭".to_string()));
        }
        let started = Instant::now();
        let prompt_before = self.prompt.clone();
        self.channel
            .data_bytes(b"\r".to_vec())
            .await
            .map_err(|e| TransportError::Io(format!("SSH 发送回车失败: {e}")))?;
        match self.collect_response("", prompt_before, started).await {
            Ok(res) => Ok(res.prompt_after),
            Err(TransportError::Timeout(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn current_prompt(&self) -> Option<String> {
        self.prompt.clone()
    }

    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout.max(Duration::from_millis(200));
    }

    async fn close(&mut self) -> Result<(), TransportError> {
        if self.closed {
            return Ok(());
        }
        self.closed = true;
        let _ = self.channel.eof().await;
        let _ = self.channel.close().await;
        let _ = self
            .handle
            .disconnect(Disconnect::ByApplication, "SwitchKit closed session", "en")
            .await;
        Ok(())
    }
}
