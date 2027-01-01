use std::collections::VecDeque;
use std::time::{Duration, Instant};

use async_trait::async_trait;

use super::{
    detect_prompt, strip_more_prompts, CommandExecResult, SwitchTransport, TransportError,
    DEFAULT_MORE_PATTERNS,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MockScenario {
    HuaweiTwoPhase,
    CiscoMissingActivation,
    UnknownColdSwitch,
}

impl MockScenario {
    pub fn from_name(name: Option<&str>) -> Self {
        let normalized = name.map(|n| n.trim().to_ascii_lowercase()).unwrap_or_default();
        match normalized.as_str() {
            "cisco_missing_activation" | "cisco" => Self::CiscoMissingActivation,
            "unknown_cold_switch" | "unknown" | "cold" => Self::UnknownColdSwitch,
            _ => Self::HuaweiTwoPhase,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::HuaweiTwoPhase => "huawei_two_phase",
            Self::CiscoMissingActivation => "cisco_missing_activation",
            Self::UnknownColdSwitch => "unknown_cold_switch",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HwMode {
    User,
    System,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CsMode {
    Exec,
    Global,
    Interface(String),
}

#[derive(Debug, Clone)]
struct CiscoIface {
    name: String,
    ip: Option<String>,
    shutdown: bool,
    extra: Vec<String>,
}

pub struct MockTransport {
    scenario: MockScenario,
    prompt: String,
    timeout: Duration,
    closed: bool,
    paging_enabled: bool,
    more_patterns: Vec<String>,
    continue_key: String,
    pending_pages: VecDeque<String>,
    sent_commands: Vec<String>,
    hw_mode: HwMode,
    hw_uncommitted: bool,
    hw_pending: Vec<String>,
    hw_running: Vec<String>,
    cs_mode: CsMode,
    cs_ifaces: Vec<CiscoIface>,
    cs_global_lines: Vec<String>,
    cold_config_mode: bool,
    cold_running: Vec<String>,
}

fn normalize_ws(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl MockTransport {
    pub fn new(scenario: MockScenario) -> Self {
        let initial_prompt = match scenario {
            MockScenario::HuaweiTwoPhase => "<HW-CORE-01>",
            MockScenario::CiscoMissingActivation => "CISCO-ACC-01#",
            MockScenario::UnknownColdSwitch => "IND-SW-24G#",
        };
        Self {
            scenario,
            prompt: initial_prompt.to_string(),
            timeout: Duration::from_millis(3000),
            closed: false,
            paging_enabled: true,
            more_patterns: DEFAULT_MORE_PATTERNS.iter().map(|s| (*s).to_string()).collect(),
            continue_key: " ".to_string(),
            pending_pages: VecDeque::new(),
            sent_commands: Vec::new(),
            hw_mode: HwMode::User,
            hw_uncommitted: false,
            hw_pending: Vec::new(),
            hw_running: Vec::new(),
            cs_mode: CsMode::Exec,
            cs_ifaces: vec![CiscoIface {
                name: "GigabitEthernet1/0/1".to_string(),
                ip: None,
                shutdown: false,
                extra: vec![
                    "switchport mode trunk".to_string(),
                    "switchport trunk allowed vlan 10,20,99".to_string(),
                ],
            }],
            cs_global_lines: Vec::new(),
            cold_config_mode: false,
            cold_running: Vec::new(),
        }
    }

    pub fn from_name(name: Option<&str>) -> Self {
        Self::new(MockScenario::from_name(name))
    }

    pub fn scenario(&self) -> MockScenario {
        self.scenario
    }

    pub fn scenario_name(&self) -> &'static str {
        self.scenario.name()
    }

    pub fn sent_commands(&self) -> &[String] {
        &self.sent_commands
    }

    fn marker(&self) -> &'static str {
        match self.scenario {
            MockScenario::HuaweiTwoPhase => "---- More ----",
            _ => "--More--",
        }
    }

    fn render_body(&mut self, body: &str, page_size: usize) -> String {
        if body.is_empty() {
            return String::new();
        }
        if !self.paging_enabled {
            return format!("{body}\r\n");
        }
        let lines: Vec<&str> = body.lines().collect();
        if lines.len() <= page_size {
            return format!("{body}\r\n");
        }
        let pages: Vec<String> = lines
            .chunks(page_size)
            .map(|chunk| chunk.join("\r\n"))
            .collect();
        let marker = self.marker();
        let first = pages[0].clone();
        for page in &pages[1..] {
            self.pending_pages.push_back(page.clone());
        }
        format!("{first}\r\n{marker}\r\n")
    }

    fn finish(&mut self, echo: &str, body: &str, page_size: usize) -> String {
        let rendered = self.render_body(body, page_size);
        let mut out = String::new();
        if !echo.is_empty() {
            out.push_str(echo);
            out.push_str("\r\n");
        }
        out.push_str(&rendered);
        if self.pending_pages.is_empty() {
            out.push_str(&self.prompt);
            out.push_str("\r\n");
        }
        out
    }

    fn respond(&mut self, cmd: &str) -> String {
        let trimmed = cmd.trim();
        if !self.pending_pages.is_empty() {
            let cont = self.continue_key.trim();
            let is_continue = trimmed == cont || trimmed.is_empty() || trimmed == " ";
            if is_continue {
                let page = self.pending_pages.pop_front().unwrap_or_default();
                if self.pending_pages.is_empty() {
                    return format!("{page}\r\n{}\r\n", self.prompt);
                }
                let marker = self.marker();
                return format!("{page}\r\n{marker}\r\n");
            }
            let marker = self.marker();
            return format!("\r\n{marker}\r\n");
        }

        match self.scenario {
            MockScenario::HuaweiTwoPhase => self.respond_huawei(trimmed),
            MockScenario::CiscoMissingActivation => self.respond_cisco(trimmed),
            MockScenario::UnknownColdSwitch => self.respond_cold(trimmed),
        }
    }

    // ---------- Huawei VRP two-phase preset ----------

    fn hw_prompt(&self) -> String {
        match self.hw_mode {
            HwMode::User => "<HW-CORE-01>".to_string(),
            HwMode::System => {
                if self.hw_uncommitted {
                    "[*HW-CORE-01]".to_string()
                } else {
                    "[~HW-CORE-01]".to_string()
                }
            }
        }
    }

    fn hw_sync_prompt(&mut self) {
        self.prompt = self.hw_prompt();
    }

    fn hw_running_config(&self) -> String {
        let mut lines: Vec<String> = vec![
            "#".to_string(),
            "sysname HW-CORE-01".to_string(),
            "#".to_string(),
            "vlan batch 10 20 99".to_string(),
            "#".to_string(),
            "interface Vlanif99".to_string(),
            " ip address 192.168.99.2 255.255.255.0".to_string(),
            "#".to_string(),
            "interface GigabitEthernet0/0/1".to_string(),
            " port link-type trunk".to_string(),
            " port trunk allow-pass vlan 10 20 99".to_string(),
            "#".to_string(),
        ];
        for line in &self.hw_running {
            lines.push(line.clone());
        }
        lines.push("#".to_string());
        lines.push("return".to_string());
        lines.join("\r\n")
    }

    fn hw_version_text() -> String {
        [
            "Huawei Versatile Routing Platform Software",
            "VRP (R) software, Version 5.170 (S5735 V200R019C10SPC500)",
            "Copyright (C) 2000-2027 HUAWEI TECH CO., LTD",
            "HUAWEI S5735-L48T4X-A1 Routing Switch uptime is 12 days, 3 hours, 5 minutes",
        ]
        .join("\r\n")
    }

    fn hw_interface_brief_text() -> String {
        let mut lines = vec![
            "PHY: Physical".to_string(),
            "Interface                   PHY   Protocol  InUti OutUti   inErrors  outErrors"
                .to_string(),
        ];
        for idx in 1..=48 {
            let (phy, proto, in_err) = match idx {
                12 => ("down", "down", 128),
                1..=24 => ("up  ", "up  ", 0),
                _ => ("down", "down", 0),
            };
            lines.push(format!(
                "GigabitEthernet0/0/{:<3}          {}  {}       0.01%  0.01%        {:3}          0",
                idx, phy, proto, in_err
            ));
        }
        lines.join("\r\n")
    }

    fn hw_interface_description_text() -> String {
        [
            "Interface                   PHY   Protocol Description",
            "GigabitEthernet0/0/1        up    up       to-office-uplink",
            "GigabitEthernet0/0/2        up    up       to-ap-2",
            "GigabitEthernet0/0/12       down  down     ERROR-DOWN(CRC: 128) to-ap-12",
            "GigabitEthernet0/0/22       up    up       to-acc-h3c-1 trunk",
            "GigabitEthernet0/0/23       up    up       to-acc-cisco-1 trunk",
            "GigabitEthernet0/0/24       down  down     spare",
            "GigabitEthernet0/0/25       down  down     unused",
        ]
        .join("\r\n")
    }

    fn hw_poe_power_text() -> String {
        [
            "Port                    PowerOn  PowerStatus   Power(W)  Current(mA)",
            "GigabitEthernet0/0/1    enable   delivering      6.5       130",
            "GigabitEthernet0/0/2    enable   PoE overload   30.0         0",
            "GigabitEthernet0/0/3    disable  power-deny      0.0         0",
            "GigabitEthernet0/0/4    enable   delivering     12.0       240",
        ]
        .join("\r\n")
    }

    fn hw_poe_device_text() -> String {
        [
            "Slot  Sub  Type              Online  Power(W)  Current(mA)  Peak(W)",
            "0     -    S5735-L48T4X-A1   Present 390       120          180",
            "PoE Power: 120W used / 390W total",
        ]
        .join("\r\n")
    }

    fn hw_mac_address_text() -> String {
        [
            "MAC Address    VLAN/VSI/BD   Learned-From        Type",
            "------------------------------------------------------------------------------",
            "00e0-fc12-3456 10/-/-        GE0/0/1             dynamic",
            "00e0-fc12-3478 20/-/-        GE0/0/2             dynamic",
            "5489-98ab-cdef 99/-/-        GE0/0/22            dynamic",
        ]
        .join("\r\n")
    }

    fn hw_arp_text() -> String {
        [
            "IP ADDRESS      MAC ADDRESS     EXPIRE(M) TYPE INTERFACE      VPN-INSTANCE",
            "                                          VLAN/CEVLAN",
            "------------------------------------------------------------------------------",
            "192.168.10.88   00e0-fc12-3456            I -         GE0/0/1        10/-",
            "192.168.99.10   5489-98ab-cdef            I -         GE0/0/22       99/-",
            "192.168.20.31   00e0-fc12-3478            I -         GE0/0/2        20/-",
        ]
        .join("\r\n")
    }

    fn hw_stp_brief_text() -> String {
        [
            " MSTID  Port                    Role  STP State     Protection",
            "   0    GigabitEthernet0/0/22   ROOT  FORWARDING    NONE",
            "   0    GigabitEthernet0/0/23   DESI  FORWARDING    NONE",
            "   0    GigabitEthernet0/0/24   ALTE  DISCARDING    NONE",
        ]
        .join("\r\n")
    }

    fn hw_stp_region_text() -> String {
        [
            " Active region name: (null)",
            "",
            " Configuration digest: 0A1B2C3D4E5F60718293A4B5C6D7E8F9",
            " Region configuration:",
            "  revision-level: 0",
            "  instance 0 vlan-mapping: 1 to 4094",
        ]
        .join("\r\n")
    }

    fn hw_vlan_text(&self) -> String {
        let mut lines = vec![
            "The total number of vlans is 3".to_string(),
            "--------------------------------------------------------------------------------"
                .to_string(),
            "VID  Type    Status  Property  MAC-LRN Statistics Description".to_string(),
            "--------------------------------------------------------------------------------"
                .to_string(),
            "10   common  enable  default   enable  disable    VLAN 0010".to_string(),
            "20   common  enable  default   enable  disable    VLAN 0020".to_string(),
            "99   common  enable  default   enable  disable    VLAN 0099".to_string(),
        ];
        for line in &self.hw_running {
            let lower = line.to_ascii_lowercase();
            if let Some(rest) = lower.strip_prefix("vlan ") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 && parts[1].chars().all(|c| c.is_ascii_digit()) {
                    let _ = rest;
                    lines.push(format!(
                        "{:<4} common  enable  default   enable  disable    VLAN {}",
                        parts[1], parts[1]
                    ));
                }
            }
        }
        lines.join("\r\n")
    }

    fn hw_help_text() -> String {
        [
            "  display version",
            "  display interface brief",
            "  display current-configuration",
            "  display vlan",
            "  system-view",
            "  commit",
            "  save",
            "  return",
        ]
        .join("\r\n")
    }

    fn respond_huawei(&mut self, cmd: &str) -> String {
        let norm = normalize_ws(cmd);
        let lower = norm.to_ascii_lowercase();

        match lower.as_str() {
            "" => return self.finish("", "", 100),
            "?" | "help" => return self.finish(cmd, &Self::hw_help_text(), 100),
            "screen-length 0 temporary" | "screen-length disable" => {
                self.paging_enabled = false;
                return self.finish(cmd, "", 100);
            }
            "display version" => return self.finish(cmd, &Self::hw_version_text(), 100),
            "display interface brief" => {
                let body = Self::hw_interface_brief_text();
                return self.finish(cmd, &body, 12);
            }
            "display interface description" => {
                let body = Self::hw_interface_description_text();
                return self.finish(cmd, &body, 100);
            }
            "display poe power-state" | "display poe interface" | "display poe power" => {
                let body = Self::hw_poe_power_text();
                return self.finish(cmd, &body, 100);
            }
            "display poe device" => {
                let body = Self::hw_poe_device_text();
                return self.finish(cmd, &body, 100);
            }
            "display mac-address" | "display mac address-table" => {
                let body = Self::hw_mac_address_text();
                return self.finish(cmd, &body, 100);
            }
            "display arp" => {
                let body = Self::hw_arp_text();
                return self.finish(cmd, &body, 100);
            }
            "display stp brief" => {
                let body = Self::hw_stp_brief_text();
                return self.finish(cmd, &body, 100);
            }
            "display stp region-configuration" => {
                let body = Self::hw_stp_region_text();
                return self.finish(cmd, &body, 100);
            }
            "display vlan" => {
                let body = self.hw_vlan_text();
                return self.finish(cmd, &body, 100);
            }
            "display current-configuration" => {
                let body = self.hw_running_config();
                return self.finish(cmd, &body, 8);
            }
            "system-view" | "sys" => {
                self.hw_mode = HwMode::System;
                self.hw_sync_prompt();
                return self.finish(cmd, "", 100);
            }
            "return" | "quit" | "exit" => {
                self.hw_mode = HwMode::User;
                self.hw_sync_prompt();
                return self.finish(cmd, "", 100);
            }
            "commit" => {
                if !self.hw_pending.is_empty() {
                    for line in self.hw_pending.drain(..) {
                        self.hw_running.push(line);
                    }
                }
                self.hw_uncommitted = false;
                self.hw_sync_prompt();
                return self.finish(cmd, "Info: Committed the configuration.", 100);
            }
            "save" => {
                return self.finish(
                    cmd,
                    "Now saving the current configuration to the slot 0.\r\nSave the configuration successfully.",
                    100,
                );
            }
            "traffic-policy tp-office inbound" => {
                return self.finish(
                    cmd,
                    "Warning: traffic-policy TP-OFFICE not applied because classifier is empty.",
                    100,
                );
            }
            _ => {}
        }

        if lower.starts_with("traffic-policy ") && lower.contains("tp-office") {
            return self.finish(
                cmd,
                "Warning: traffic-policy TP-OFFICE not applied because classifier is empty.",
                100,
            );
        }

        if lower.starts_with("display poe ") {
            let body = Self::hw_poe_power_text();
            return self.finish(cmd, &body, 100);
        }

        if self.hw_mode == HwMode::System {
            if !self.hw_pending.iter().any(|p| p.eq_ignore_ascii_case(&norm)) {
                self.hw_pending.push(norm);
            }
            self.hw_uncommitted = true;
            self.hw_sync_prompt();
            return self.finish(
                cmd,
                "Info: Configuration uncommitted, will take effect after commit.",
                100,
            );
        }

        self.finish(cmd, "Error: Unrecognized command found at '^' position.", 100)
    }

    // ---------- Cisco IOS missing activation preset ----------

    fn cs_prompt(&self) -> String {
        match &self.cs_mode {
            CsMode::Exec => "CISCO-ACC-01#".to_string(),
            CsMode::Global => "CISCO-ACC-01(config)#".to_string(),
            CsMode::Interface(_) => "CISCO-ACC-01(config-if)#".to_string(),
        }
    }

    fn cs_sync_prompt(&mut self) {
        self.prompt = self.cs_prompt();
    }

    fn cs_find_iface(&mut self, name: &str) -> &mut CiscoIface {
        if let Some(pos) = self
            .cs_ifaces
            .iter()
            .position(|i| i.name.eq_ignore_ascii_case(name))
        {
            return &mut self.cs_ifaces[pos];
        }
        self.cs_ifaces.push(CiscoIface {
            name: name.to_string(),
            ip: None,
            shutdown: true,
            extra: Vec::new(),
        });
        self.cs_ifaces.last_mut().expect("just pushed iface")
    }

    fn cs_running_config(&self) -> String {
        let mut lines = vec![
            "Building configuration...".to_string(),
            String::new(),
            "Current configuration : 1420 bytes".to_string(),
            "!".to_string(),
            "hostname CISCO-ACC-01".to_string(),
            "!".to_string(),
            "vlan 10".to_string(),
            " name OFFICE".to_string(),
            "vlan 20".to_string(),
            " name GUEST".to_string(),
            "vlan 99".to_string(),
            " name MGMT".to_string(),
            "!".to_string(),
        ];
        for iface in &self.cs_ifaces {
            lines.push(format!("interface {}", iface.name));
            if let Some(ip) = &iface.ip {
                lines.push(format!(" {ip}"));
            }
            for extra in &iface.extra {
                lines.push(format!(" {extra}"));
            }
            if iface.shutdown {
                lines.push(" shutdown".to_string());
            }
            lines.push("!".to_string());
        }
        for line in &self.cs_global_lines {
            lines.push(line.clone());
        }
        lines.push("end".to_string());
        lines.join("\r\n")
    }

    fn cs_version_text() -> String {
        [
            "Cisco IOS Software, C2960X Software (C2960X-UNIVERSALK9-M), Version 15.2(7)E4, RELEASE SOFTWARE (fc1)",
            "Technical Support: http://www.cisco.com/techsupport",
            "Copyright (c) 1986-2027 by Cisco Systems, Inc.",
            "ROM: Bootstrap program is C2960X boot loader",
            "BOOTLDR: C2960X Boot Loader (C2960X-HBOOT-M) Version 15.2(4r)E5, RELEASE SOFTWARE (fc4)",
            "",
            "cisco WS-C2960X-24TS-L (APM86XXX) processor (revision F0) with 524288K bytes of memory.",
            "Processor board ID FOC1234X567",
        ]
        .join("\r\n")
    }

    fn cs_ip_brief_text(&self) -> String {
        let mut lines = vec![
            "Interface              IP-Address      OK? Method Status                Protocol"
                .to_string(),
        ];
        for iface in &self.cs_ifaces {
            let (ip, ok, method) = match &iface.ip {
                Some(line) => {
                    let addr = line
                        .split_whitespace()
                        .nth(2)
                        .unwrap_or("unassigned")
                        .to_string();
                    (addr, "YES", "manual")
                }
                None => ("unassigned".to_string(), "YES", "unset"),
            };
            let (status, proto) = if iface.shutdown {
                ("administratively down", "down")
            } else {
                ("up", "up")
            };
            lines.push(format!(
                "{:<22} {:<15} {} {:<6} {:<21} {}",
                iface.name, ip, ok, method, status, proto
            ));
        }
        lines.push(
            "Vlan99                 192.168.99.3    YES manual up                    up".to_string(),
        );
        lines.join("\r\n")
    }

    fn cs_interface_status_text(&self) -> String {
        let mut lines = vec![
            "Port      Name               Status       Vlan       Duplex  Speed Type".to_string(),
        ];
        for iface in &self.cs_ifaces {
            let short = iface.name.replace("GigabitEthernet", "Gi");
            let status = if iface.shutdown { "disabled" } else { "connected" };
            let vlan = if iface.name.eq_ignore_ascii_case("GigabitEthernet1/0/1") {
                "trunk"
            } else {
                "10"
            };
            lines.push(format!(
                "{:<9}                    {:<12} {:<10} a-full  a-1000 10/100/1000BaseTX",
                short, status, vlan
            ));
        }
        lines.join("\r\n")
    }

    fn cs_vlan_text() -> String {
        [
            "VLAN Name                             Status    Ports",
            "---- -------------------------------- --------- -------------------------------",
            "10   OFFICE                           active    Gi1/0/1",
            "20   GUEST                            active",
            "99   MGMT                             active",
        ]
        .join("\r\n")
    }

    fn cs_interfaces_description_text() -> String {
        [
            "Interface                      Status         Protocol Description",
            "Gi1/0/1                        up             up       uplink-to-core",
            "Gi1/0/2                        err-disabled   down     port-security CRC: 128",
            "Gi1/0/10                       administratively down down    spare",
            "Vlan99                         up             up       MGMT",
        ]
        .join("\r\n")
    }

    fn cs_power_inline_text() -> String {
        [
            "Available:370.0(w)  Used:30.0(w)  Remaining:340.0(w)",
            "Interface Admin  Oper       Power   Device              Class Max",
            "--------- ------ ---------- ------- ------------------- ----- ----",
            "Gi1/0/1   auto   on         15.4    IP Phone            3     30.0",
            "Gi1/0/4   auto   on         30.0    IP Camera           4     30.0",
            "Gi1/0/5   auto   off        power-deny  n/a             n/a   15.4",
        ]
        .join("\r\n")
    }

    fn cs_mac_table_text() -> String {
        [
            "          Mac Address Table",
            "-------------------------------------------",
            "Vlan    Mac Address       Type        Ports",
            "----    -----------       --------    -----",
            "  10    00e0.fc12.3456    DYNAMIC     Gi1/0/1",
            "  20    00e0.fc12.3478    DYNAMIC     Gi1/0/10",
            "  99    5489.98ab.cdef    DYNAMIC     Gi1/0/24",
            "Total Mac Addresses for this criterion: 3",
        ]
        .join("\r\n")
    }

    fn cs_arp_text() -> String {
        [
            "Protocol  Address          Age (min)  Hardware Addr   Type   Interface",
            "Internet  192.168.10.88          12   00e0.fc12.3456  ARPA   GigabitEthernet1/0/1",
            "Internet  192.168.99.10           3   5489.98ab.cdef  ARPA   GigabitEthernet1/0/24",
            "Internet  192.168.20.31           7   00e0.fc12.3478  ARPA   GigabitEthernet1/0/10",
        ]
        .join("\r\n")
    }

    fn cs_spanning_tree_text() -> String {
        [
            "VLAN0010",
            "  Spanning tree enabled protocol ieee",
            "  Root ID    Priority    32778",
            "             Address     00e0.fc12.3456",
            "             This bridge is the root",
            "  Bridge ID  Priority    32778  (priority 32768 sys-id-ext 10)",
            "  Interface           Role Sts Cost      Prio.Nbr Type",
            "  ------------------- ---- --- --------- -------- --------------------------------",
            "  Gi1/0/24            Desg BLK 4         128.24   P2p",
        ]
        .join("\r\n")
    }

    fn cs_spanning_tree_summary_text() -> String {
        [
            "Switch is in pvst mode",
            "Root bridge for: VLAN0010, VLAN0020",
            "Total number of spanning-tree instances configured: 3",
        ]
        .join("\r\n")
    }

    fn cs_help_text() -> String {
        [
            "  show version",
            "  show ip interface brief",
            "  show interface status",
            "  show vlan brief",
            "  show running-config",
            "  configure terminal",
            "  interface <name>",
            "  no shutdown",
            "  write memory",
        ]
        .join("\r\n")
    }

    fn respond_cisco(&mut self, cmd: &str) -> String {
        let norm = normalize_ws(cmd);
        let lower = norm.to_ascii_lowercase();

        match lower.as_str() {
            "" => return self.finish("", "", 100),
            "?" | "help" => return self.finish(cmd, &Self::cs_help_text(), 100),
            "terminal length 0" => {
                self.paging_enabled = false;
                return self.finish(cmd, "", 100);
            }
            "show version" => return self.finish(cmd, &Self::cs_version_text(), 100),
            "show ip interface brief" | "show ip int brief" => {
                let body = self.cs_ip_brief_text();
                return self.finish(cmd, &body, 100);
            }
            "show interface status" | "show interfaces status" => {
                let body = self.cs_interface_status_text();
                return self.finish(cmd, &body, 100);
            }
            "show interfaces description" | "show interface description" => {
                return self.finish(cmd, &Self::cs_interfaces_description_text(), 100);
            }
            "show power inline" => {
                return self.finish(cmd, &Self::cs_power_inline_text(), 100);
            }
            "show mac address-table" | "show mac-address-table" => {
                return self.finish(cmd, &Self::cs_mac_table_text(), 100);
            }
            "show arp" | "show ip arp" => {
                return self.finish(cmd, &Self::cs_arp_text(), 100);
            }
            "show spanning-tree" | "show spanning-tree brief" => {
                return self.finish(cmd, &Self::cs_spanning_tree_text(), 100);
            }
            "show spanning-tree summary" => {
                return self.finish(cmd, &Self::cs_spanning_tree_summary_text(), 100);
            }
            "show vlan brief" | "show vlan" => {
                return self.finish(cmd, &Self::cs_vlan_text(), 100);
            }
            "show running-config" => {
                let body = self.cs_running_config();
                return self.finish(cmd, &body, 10);
            }
            "configure terminal" | "conf t" => {
                self.cs_mode = CsMode::Global;
                self.cs_sync_prompt();
                return self.finish(cmd, "", 100);
            }
            "end" => {
                self.cs_mode = CsMode::Exec;
                self.cs_sync_prompt();
                return self.finish(cmd, "", 100);
            }
            "exit" => {
                self.cs_mode = match self.cs_mode {
                    CsMode::Interface(_) => CsMode::Global,
                    _ => CsMode::Exec,
                };
                self.cs_sync_prompt();
                return self.finish(cmd, "", 100);
            }
            "write memory" | "write" | "copy running-config startup-config" => {
                return self.finish(cmd, "Building configuration...\r\n[OK]", 100);
            }
            _ => {}
        }

        let iface_prefix = lower.strip_prefix("interface ").map(|s| s.trim().to_string());
        if let Some(name) = iface_prefix {
            if !name.is_empty() {
                let original_name = norm
                    .split_whitespace()
                    .skip(1)
                    .collect::<Vec<_>>()
                    .join(" ");
                let canonical = self
                    .cs_ifaces
                    .iter()
                    .find(|i| i.name.eq_ignore_ascii_case(&original_name))
                    .map(|i| i.name.clone())
                    .unwrap_or(original_name);
                self.cs_find_iface(&canonical);
                self.cs_mode = CsMode::Interface(canonical);
                self.cs_sync_prompt();
                return self.finish(cmd, "", 100);
            }
        }

        if let CsMode::Interface(iface_name) = self.cs_mode.clone() {
            if lower.starts_with("ip address ") {
                let rest = norm.split_whitespace().skip(2).collect::<Vec<_>>().join(" ");
                let ip_line = format!("ip address {rest}");
                let prompt_after = self.cs_prompt();
                let shutdown = {
                    let iface = self.cs_find_iface(&iface_name);
                    iface.ip = Some(ip_line);
                    iface.shutdown
                };
                self.prompt = prompt_after;
                let body = if shutdown {
                    format!(
                        "Warning: Interface {} is currently administratively shutdown",
                        iface_name
                    )
                } else {
                    String::new()
                };
                return self.finish(cmd, &body, 100);
            }
            if lower == "no shutdown" {
                let iface = self.cs_find_iface(&iface_name);
                iface.shutdown = false;
                let body = format!(
                    "%LINK-5-CHANGED: Interface {}, changed state to up",
                    iface_name
                );
                return self.finish(cmd, &body, 100);
            }
            if lower == "shutdown" {
                let iface = self.cs_find_iface(&iface_name);
                iface.shutdown = true;
                return self.finish(cmd, "", 100);
            }
            if lower.starts_with("service-policy ") {
                let policy = norm
                    .split_whitespace()
                    .last()
                    .unwrap_or("POLICY")
                    .to_string();
                return self.finish(cmd, &format!("Warning: policy {policy} not applied"), 100);
            }
            let iface = self.cs_find_iface(&iface_name);
            if !iface.extra.iter().any(|e| e.eq_ignore_ascii_case(&norm)) {
                iface.extra.push(norm);
            }
            return self.finish(cmd, "", 100);
        }

        if self.cs_mode == CsMode::Global {
            if !self.cs_global_lines.iter().any(|l| l.eq_ignore_ascii_case(&norm)) {
                self.cs_global_lines.push(norm);
            }
            return self.finish(cmd, "", 100);
        }

        self.finish(cmd, "% Invalid input detected at '^' marker.", 100)
    }

    // ---------- Unknown cold switch preset ----------

    fn cold_running_config(&self) -> String {
        let mut lines = vec![
            "!".to_string(),
            "hostname IND-SW-24G".to_string(),
            "!".to_string(),
            "vlan 10".to_string(),
            " name OFFICE".to_string(),
            "vlan 20".to_string(),
            " name GUEST".to_string(),
            "vlan 99".to_string(),
            " name MGMT".to_string(),
            "!".to_string(),
        ];
        for line in &self.cold_running {
            lines.push(line.clone());
        }
        lines.push("end".to_string());
        lines.join("\r\n")
    }

    fn cold_version_text() -> String {
        [
            "Industrial Ethernet Switch",
            "Model: TP-IND-24G-POE",
            "Software Version: 2.4.1-build20270101",
            "Hardware Version: V1.2",
            "SN: IND202701018899",
            "Serial Number: IND202701018899",
            "Management IP: 192.168.88.254",
            "MAC Address: 00:1A:2B:3C:4D:5E",
            "username admin password cipher Swk@2027",
        ]
        .join("\r\n")
    }

    fn cold_interface_status_text() -> String {
        let lines = vec![
            "Port      Status    Speed   Duplex  Vlan  Description".to_string(),
            "GE1/0/1   up        1000    full    10    uplink".to_string(),
            "GE1/0/2   down      auto    auto    20    access".to_string(),
            "GE1/0/3   down      auto    auto    20    access".to_string(),
            "GE1/0/4   up        1000    full    99    mgmt".to_string(),
            "GE1/0/5   down      auto    auto    1     ".to_string(),
        ];
        lines.join("\r\n")
    }

    fn cold_vlan_text() -> String {
        [
            "VLAN  Name        Status  Ports",
            "10    OFFICE      active  GE1/0/1",
            "20    GUEST       active  GE1/0/2 GE1/0/3",
            "99    MGMT        active  GE1/0/4",
        ]
        .join("\r\n")
    }

    fn cold_poe_text() -> String {
        [
            "Port      PoE Admin  PoE Status   Power(W)  Class",
            "GE1/0/1   enable     delivering     6.5      3",
            "GE1/0/2   enable     delivering     4.0      2",
            "GE1/0/3   disable    off            0.0      0",
        ]
        .join("\r\n")
    }

    fn cold_mac_table_text() -> String {
        [
            "MAC Address        VLAN  Port       Type",
            "00:1a:2b:3c:4d:5e  10    GE1/0/1    dynamic",
            "00:1a:2b:3c:4d:60  20    GE1/0/2    dynamic",
        ]
        .join("\r\n")
    }

    fn cold_arp_text() -> String {
        [
            "IP Address       MAC Address        VLAN  Interface",
            "192.168.10.88    00:1a:2b:3c:4d:5e  10    GE1/0/1",
            "192.168.88.2     00:1a:2b:3c:4d:60  20    GE1/0/2",
        ]
        .join("\r\n")
    }

    fn cold_spanning_tree_text() -> String {
        [
            "VLAN 10",
            "  Spanning tree enabled",
            "  Interface   Role  State       Cost",
            "  GE1/0/1     Root  FORWARDING  20000",
            "  GE1/0/2     Desg  DISCARDING  20000",
        ]
        .join("\r\n")
    }

    fn cold_help_text() -> String {
        [
            "  show version",
            "  show interface status",
            "  show vlan brief",
            "  show running-config",
            "  help",
            "  ?",
        ]
        .join("\r\n")
    }

    fn respond_cold(&mut self, cmd: &str) -> String {
        let norm = normalize_ws(cmd);
        let lower = norm.to_ascii_lowercase();

        match lower.as_str() {
            "" => return self.finish("", "", 100),
            "?" | "help" => return self.finish(cmd, &Self::cold_help_text(), 100),
            "terminal length 0" | "screen-length 0 temporary" => {
                self.paging_enabled = false;
                return self.finish(cmd, "", 100);
            }
            "show version" => return self.finish(cmd, &Self::cold_version_text(), 100),
            "show interface status" | "show interface brief" => {
                return self.finish(cmd, &Self::cold_interface_status_text(), 100);
            }
            "show poe status" | "show power inline" => {
                return self.finish(cmd, &Self::cold_poe_text(), 100);
            }
            "show mac-address-table" | "show mac address-table" => {
                return self.finish(cmd, &Self::cold_mac_table_text(), 100);
            }
            "show arp" | "show ip arp" => {
                return self.finish(cmd, &Self::cold_arp_text(), 100);
            }
            "show spanning-tree" | "show stp brief" | "show spanning-tree brief" => {
                return self.finish(cmd, &Self::cold_spanning_tree_text(), 100);
            }
            "show vlan brief" | "show vlan" => {
                return self.finish(cmd, &Self::cold_vlan_text(), 100);
            }
            "show running-config" => {
                let body = self.cold_running_config();
                return self.finish(cmd, &body, 8);
            }
            "configure terminal" | "conf t" => {
                self.cold_config_mode = true;
                self.prompt = "IND-SW-24G(config)#".to_string();
                return self.finish(cmd, "", 100);
            }
            "end" => {
                self.cold_config_mode = false;
                self.prompt = "IND-SW-24G#".to_string();
                return self.finish(cmd, "", 100);
            }
            "write" | "write memory" | "save" => {
                return self.finish(cmd, "Configuration saved.", 100);
            }
            _ => {}
        }

        if self.cold_config_mode {
            if !self.cold_running.iter().any(|l| l.eq_ignore_ascii_case(&norm)) {
                self.cold_running.push(norm);
            }
            return self.finish(cmd, "", 100);
        }

        if lower.starts_with("show ")
            || lower.starts_with("display ")
            || lower.starts_with("screen-length")
        {
            return self.finish(cmd, "% Invalid input detected at '^' marker.", 100);
        }

        self.finish(cmd, "% Invalid input detected at '^' marker.", 100)
    }
}

#[async_trait]
impl SwitchTransport for MockTransport {
    async fn send_command(&mut self, cmd: &str) -> Result<CommandExecResult, TransportError> {
        if self.closed {
            return Err(TransportError::Closed("Mock 会话已关闭".to_string()));
        }
        let started = Instant::now();
        let prompt_before = self.current_prompt();
        let cleaned = cmd.trim_end_matches(['\r', '\n']);
        self.sent_commands.push(cmd.to_string());

        let mut raw = self.respond(cleaned);
        let mut pages: u32 = 0;
        let cont_key = if self.continue_key.is_empty() {
            " ".to_string()
        } else {
            self.continue_key.clone()
        };
        while !self.pending_pages.is_empty() && pages < 64 {
            raw.push_str(&self.respond(&cont_key));
            pages += 1;
        }

        let output = strip_more_prompts(&raw, &self.more_patterns);
        let prompt_after = detect_prompt(&output).or_else(|| self.current_prompt());
        if let Some(p) = &prompt_after {
            self.prompt = p.clone();
        }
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
            return Err(TransportError::Closed("Mock 会话已关闭".to_string()));
        }
        let raw = self.respond("");
        let prompt = detect_prompt(&raw).unwrap_or_else(|| self.prompt.clone());
        self.prompt = prompt.clone();
        Ok(Some(prompt))
    }

    fn current_prompt(&self) -> Option<String> {
        Some(self.prompt.clone())
    }

    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }

    async fn close(&mut self) -> Result<(), TransportError> {
        self.closed = true;
        self.pending_pages.clear();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::SwitchTransport;

    #[tokio::test]
    async fn huawei_mock_auto_pages_with_space_and_two_phase_commit() {
        let mut t = MockTransport::from_name(Some("huawei_two_phase"));
        assert_eq!(t.current_prompt().as_deref(), Some("<HW-CORE-01>"));

        let r = t.send_command("display interface brief").await.expect("ok");
        assert!(r.pages_turned >= 1, "expected paging pages_turned >= 1");
        assert!(r.raw_output.contains("---- More ----"));
        assert!(!r.output.contains("---- More ----"));
        assert!(r.output.contains("GigabitEthernet0/0/1"));
        assert_eq!(r.prompt_after.as_deref(), Some("<HW-CORE-01>"));

        let r = t.send_command("screen-length 0 temporary").await.expect("ok");
        assert_eq!(r.prompt_after.as_deref(), Some("<HW-CORE-01>"));

        let r = t.send_command("display current-configuration").await.expect("ok");
        assert_eq!(r.pages_turned, 0);
        assert!(r.output.contains("sysname HW-CORE-01"));

        let r = t.send_command("system-view").await.expect("ok");
        assert_eq!(r.prompt_after.as_deref(), Some("[~HW-CORE-01]"));

        let r = t.send_command("vlan 200").await.expect("ok");
        assert_eq!(r.prompt_after.as_deref(), Some("[*HW-CORE-01]"));
        assert!(r.output.contains("uncommitted"));

        let r = t.send_command("traffic-policy TP-OFFICE inbound").await.expect("ok");
        assert!(r.output.contains("Warning: traffic-policy TP-OFFICE not applied"));

        let r = t.send_command("display current-configuration").await.expect("ok");
        assert!(!r.output.contains("vlan 200"), "uncommitted config must not be in running config");

        let r = t.send_command("commit").await.expect("ok");
        assert_eq!(r.prompt_after.as_deref(), Some("[~HW-CORE-01]"));

        let r = t.send_command("display current-configuration").await.expect("ok");
        assert!(r.output.contains("vlan 200"));
        assert!(!r.output.contains("traffic-policy TP-OFFICE inbound"));
    }

    #[tokio::test]
    async fn mock_scenarios_from_name() {
        assert_eq!(MockScenario::from_name(None), MockScenario::HuaweiTwoPhase);
        assert_eq!(
            MockScenario::from_name(Some("cisco_missing_activation")),
            MockScenario::CiscoMissingActivation
        );
        assert_eq!(
            MockScenario::from_name(Some("unknown_cold_switch")),
            MockScenario::UnknownColdSwitch
        );
        assert_eq!(MockTransport::from_name(None).scenario_name(), "huawei_two_phase");
    }
}
