use std::io::{ErrorKind, Read, Write};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serialport::{ClearBuffer, DataBits, FlowControl, Parity, SerialPort, SerialPortType, StopBits};

use super::{
    contains_more_prompt, detect_prompt, strip_first_more_prompt, strip_more_prompts,
    CommandExecResult, SwitchTransport, TransportError,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerialPortDto {
    pub port_name: String,
    pub port_type: String,
    pub vid: Option<u16>,
    pub pid: Option<u16>,
    pub serial_number: Option<String>,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SerialProbeResult {
    pub port: String,
    pub baud: u32,
    pub prompt: Option<String>,
}

pub fn default_candidate_bauds() -> Vec<u32> {
    vec![9600, 115200, 38400, 57600]
}

/// 枚举本机可用串口（含 USB VID/PID/厂商/产品描述）。
pub fn list_serial_ports() -> Result<Vec<SerialPortDto>, TransportError> {
    let ports = serialport::available_ports()
        .map_err(|e| TransportError::Port(format!("枚举串口失败: {e}")))?;
    Ok(ports
        .into_iter()
        .map(|info| {
            let mut dto = SerialPortDto {
                port_name: info.port_name,
                port_type: "unknown".to_string(),
                vid: None,
                pid: None,
                serial_number: None,
                manufacturer: None,
                product: None,
            };
            match info.port_type {
                SerialPortType::UsbPort(usb) => {
                    dto.port_type = "usb".to_string();
                    dto.vid = Some(usb.vid);
                    dto.pid = Some(usb.pid);
                    dto.serial_number = usb.serial_number;
                    dto.manufacturer = usb.manufacturer;
                    dto.product = usb.product;
                }
                SerialPortType::PciPort => dto.port_type = "pci".to_string(),
                SerialPortType::BluetoothPort => dto.port_type = "bluetooth".to_string(),
                SerialPortType::Unknown => {}
            }
            dto
        })
        .collect())
}

fn open_serial(port_name: &str, baud: u32, read_slice: Duration) -> Result<Box<dyn SerialPort>, TransportError> {
    serialport::new(port_name, baud)
        .data_bits(DataBits::Eight)
        .parity(Parity::None)
        .stop_bits(StopBits::One)
        .flow_control(FlowControl::None)
        .timeout(read_slice)
        .open()
        .map_err(|e| TransportError::Port(format!("无法打开串口 {port_name} ({baud}): {e}")))
}

fn read_until_prompt_or_timeout(port: &mut dyn SerialPort, timeout: Duration) -> String {
    let deadline = Instant::now() + timeout;
    let mut buf = String::new();
    let mut tmp = [0u8; 1024];
    loop {
        match port.read(&mut tmp) {
            Ok(n) if n > 0 => {
                buf.push_str(&String::from_utf8_lossy(&tmp[..n]));
                if detect_prompt(&buf).is_some() {
                    break;
                }
            }
            Ok(_) => {}
            Err(ref e) if e.kind() == ErrorKind::TimedOut || e.kind() == ErrorKind::Interrupted => {}
            Err(_) => break,
        }
        if Instant::now() >= deadline {
            break;
        }
    }
    buf
}

/// 逐个波特率发送回车探测有效提示符，返回命中的波特率与提示符。
pub fn probe_serial_port(
    port_name: &str,
    candidate_bauds: &[u32],
    timeout: Duration,
) -> Result<SerialProbeResult, TransportError> {
    let bauds: Vec<u32> = if candidate_bauds.is_empty() {
        default_candidate_bauds()
    } else {
        candidate_bauds.to_vec()
    };
    let slice = Duration::from_millis(50);
    let mut open_error: Option<String> = None;

    for baud in bauds {
        let mut port = match open_serial(port_name, baud, slice) {
            Ok(p) => p,
            Err(e) => {
                open_error = Some(e.to_string());
                continue;
            }
        };
        let _ = port.clear(ClearBuffer::Input);
        for attempt in 0..2 {
            let _ = port.write_all(b"\r");
            let _ = port.flush();
            let text = read_until_prompt_or_timeout(&mut *port, timeout);
            if let Some(prompt) = detect_prompt(&text) {
                return Ok(SerialProbeResult {
                    port: port_name.to_string(),
                    baud,
                    prompt: Some(prompt),
                });
            }
            if attempt == 0 {
                std::thread::sleep(Duration::from_millis(80));
            }
        }
    }

    match open_error {
        Some(e) => Err(TransportError::Port(e)),
        None => Err(TransportError::Port(format!(
            "串口 {port_name} 未在候选波特率上探测到有效提示符"
        ))),
    }
}

pub struct SerialTransport {
    port: Box<dyn SerialPort>,
    port_name: String,
    baud: u32,
    timeout: Duration,
    prompt: Option<String>,
    more_patterns: Vec<String>,
    continue_key: String,
    closed: bool,
}

impl SerialTransport {
    pub fn open(port_name: &str, baud: u32, timeout: Duration) -> Result<Self, TransportError> {
        let port = open_serial(port_name, baud, Duration::from_millis(50))?;
        Ok(Self {
            port,
            port_name: port_name.to_string(),
            baud,
            timeout,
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

    pub fn port_name(&self) -> &str {
        &self.port_name
    }

    pub fn baud(&self) -> u32 {
        self.baud
    }
}

#[async_trait]
impl SwitchTransport for SerialTransport {
    async fn send_command(&mut self, cmd: &str) -> Result<CommandExecResult, TransportError> {
        if self.closed {
            return Err(TransportError::Closed("串口会话已关闭".to_string()));
        }
        let started = Instant::now();
        let prompt_before = self.prompt.clone();
        let effective_timeout = self.timeout.max(Duration::from_millis(200));

        let _ = self.port.clear(ClearBuffer::Input);
        let payload = format!("{}\r", cmd.trim_end_matches(['\r', '\n']));
        self.port
            .write_all(payload.as_bytes())
            .map_err(|e| TransportError::Io(format!("串口写入失败: {e}")))?;
        let _ = self.port.flush();

        let cont_key = if self.continue_key.is_empty() {
            " ".to_string()
        } else {
            self.continue_key.clone()
        };
        let mut raw = String::new();
        let mut clean = String::new();
        let mut pages: u32 = 0;
        let mut deadline = Instant::now() + effective_timeout;
        let mut detected: Option<String> = None;
        let mut tmp = [0u8; 1024];

        loop {
            match self.port.read(&mut tmp) {
                Ok(n) if n > 0 => {
                    let chunk = String::from_utf8_lossy(&tmp[..n]).into_owned();
                    raw.push_str(&chunk);
                    clean.push_str(&chunk);
                    if contains_more_prompt(&clean, &self.more_patterns) {
                        let stripped = strip_first_more_prompt(&clean, &self.more_patterns);
                        if stripped != clean {
                            clean = stripped;
                            pages += 1;
                            if pages > 64 {
                                break;
                            }
                            let _ = self.port.write_all(cont_key.as_bytes());
                            let _ = self.port.flush();
                            deadline = Instant::now() + effective_timeout;
                        }
                    }
                    if let Some(p) = detect_prompt(&clean) {
                        detected = Some(p);
                        break;
                    }
                }
                Ok(_) => {}
                Err(ref e) if e.kind() == ErrorKind::TimedOut || e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(TransportError::Io(format!("串口读取失败: {e}"))),
            }
            if Instant::now() >= deadline {
                break;
            }
        }

        let prompt_after = match detected {
            Some(p) => {
                self.prompt = Some(p.clone());
                Some(p)
            }
            None => {
                return Err(TransportError::Timeout(format!(
                    "等待命令 '{}' 提示符超时",
                    cmd.trim()
                )));
            }
        };
        let output = strip_more_prompts(&clean, &self.more_patterns);
        Ok(CommandExecResult {
            command: cmd.to_string(),
            output,
            raw_output: raw,
            prompt_before,
            prompt_after,
            pages_turned: pages,
            duration_ms: started.elapsed().as_millis() as u64,
        })
    }

    async fn probe_prompt(&mut self) -> Result<Option<String>, TransportError> {
        if self.closed {
            return Err(TransportError::Closed("串口会话已关闭".to_string()));
        }
        let _ = self.port.clear(ClearBuffer::Input);
        let _ = self.port.write_all(b"\r");
        let _ = self.port.flush();
        let text = read_until_prompt_or_timeout(&mut *self.port, self.timeout.max(Duration::from_millis(200)));
        let prompt = detect_prompt(&text);
        if prompt.is_some() {
            self.prompt = prompt.clone();
        }
        Ok(prompt)
    }

    fn current_prompt(&self) -> Option<String> {
        self.prompt.clone()
    }

    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
        let _ = self.port.set_timeout(Duration::from_millis(50));
    }

    async fn close(&mut self) -> Result<(), TransportError> {
        self.closed = true;
        Ok(())
    }
}
