/* SwitchKit — 前端界面控制逻辑 */

const state = {
  vendors: [],
  slots: [],
  activePlanFile: null,
  planObj: null,
  transportKind: "mock",
  lastDiscover: null,
  lastHealthcheck: null,
  lastApply: null,
  lastAiPlan: null,
  lastAiInvestigate: null,
  lastAiDiagnose: null,
  lastAiTranslate: null,
  lastHandoverHtml: "",
  aiSettings: { active_profile: "", profiles: [], presets: [], config_exists: false },
  updateSettings: { source: "auto", custom_mirror_prefix: "" },
  logHighlight: localStorage.getItem("switchkit_v2_log_highlight") !== "0",
  editingProfileId: null,
  importFiles: [],
  importOverrides: {},
  importPreview: null,
};

/* ==================== 0. 界面语言（简体中文 / English） ==================== */
// 轻量内聚 i18n：字典与模式规则均保存在 app.js，无需新增静态资源，桌面与 --web 双模式零 404。
const I18N_LANG_KEY = "switchkit_v2_lang";
const I18N_EN = {
  "SwitchKit v2 — 现场多品牌交换机调试工作台": "SwitchKit v2 — Field Multi-Vendor Switch Debugging Workbench",
  "方案与槽位": "Plans & Slots",
  "连接与摸底": "Connect & Discovery",
  "只读一键体检": "Read-Only Health Check",
  "安全下发与 Diff": "Safe Apply & Diff",
  "AI 助手与设置": "AI Assistant & Settings",
  "竣工交付": "Handover",
  "品牌规则包": "Vendor Packs",
  "项目槽位": "Project Slots",
  "便携目录加载中...": "Loading portable directory...",
  "检测中": "Detecting",
  "离线演示 · 华为两阶段": "Offline demo · Huawei two-phase",
  "跟随系统": "System",
  "护眼浅色": "Light",
  "柔和深色": "Dark",
  "快捷搜索": "Quick Search",
  "一键交付报告": "Handover Report",
  "刷新": "Refresh",
  "在浏览器打开": "Open in Browser",
  "兼容模式": "Compatibility Mode",
  "当前环境未检测到 WebView2，已自动切换为系统浏览器模式，全部现场调试与离线功能均可正常使用。": "WebView2 was not detected in this environment. Switched to system browser mode automatically; all field debugging and offline features are fully available.",
  "项目规划与多槽位管理": "Project Planning & Multi-Slot Management",
  "项目方案保存在本地": "Project plans are stored in the local",
  "目录，支持拖放导入与导出 JSON。": "directory; supports drag-and-drop import and JSON export.",
  "+ 新建槽位": "+ New Slot",
  "导入 JSON": "Import JSON",
  "导出当前 JSON": "Export Current JSON",
  "AI 辅助生成方案": "AI-Assisted Plan Generation",
  "需人工核对后保存": "Review manually before saving",
  "用自然语言描述网段、设备与点位需求，生成规划草案后一键填入编辑区": "Describe subnets, devices and site requirements in natural language; generate a draft plan and fill it into the editor with one click",
  "默认设备品牌": "Default Device Vendor",
  "基于当前方案修改": "Modify Based on Current Plan",
  "填入示例需求": "Fill Sample Request",
  "生成规划草案": "Generate Draft Plan",
  "将现场规划": "Drag the field plan",
  "文件直接拖放到此处，或使用右上角导入": "file here, or use Import at the top right",
  "支持多个弱电间项目槽位独立并存，点击下方卡片即可瞬时切换": "Multiple weak-current room project slots coexist independently; click a card below to switch instantly",
  "未选择方案": "No Plan Selected",
  "只读/待选": "Read-only / Pending",
  "可视化填表": "Visual Form",
  "JSON 原文": "JSON Source",
  "8 品牌规则包速览": "8 Vendor Packs Overview",
  "保存方案": "Save Plan",
  "删除槽位": "Delete Slot",
  "项目名称 (project)": "Project Name (project)",
  "站点/弱电间 (site)": "Site / Room (site)",
  "管理 VLAN (management_vlan)": "Management VLAN (management_vlan)",
  "更新日期 (updated)": "Updated (updated)",
  "VLAN 规划表": "VLAN Plan",
  "+ 添加 VLAN": "+ Add VLAN",
  "名称": "Name",
  "网段 (Subnet)": "Subnet",
  "网关": "Gateway",
  "备注": "Notes",
  "交换机台账与快捷生成": "Switch Inventory & Quick Generate",
  "+ 添加设备": "+ Add Device",
  "主机名": "Hostname",
  "角色": "Role",
  "品牌方言": "Vendor Dialect",
  "型号": "Model",
  "管理 IP": "Management IP",
  "动作": "Actions",
  "设备连接与冷门机只读自动摸底": "Device Connection & Read-Only Auto Discovery",
  "支持串口 Console、SSH 与离线演示模式；设备摸底仅执行只读查询并自动隐藏敏感信息。": "Supports serial Console, SSH and offline demo mode; discovery only runs read-only queries and hides sensitive information automatically.",
  "切换至离线演示": "Switch to Offline Demo",
  "探测连接与提示符": "Probe Connection & Prompt",
  "设备连接方式（同时用于体检与安全下发）": "Connection Method (used for health check and safe apply)",
  "离线演示模式": "Offline Demo Mode",
  "串口 Console (COM)": "Serial Console (COM)",
  "SSH 远程连接": "SSH Remote Connection",
  "内置演示设备场景": "Built-in Demo Scenario",
  "华为 VRP 两阶段提交 + 多页回显演示": "Huawei VRP two-phase commit + multi-page output demo",
  "思科 IOS 漏启用端口 + 策略未生效演示": "Cisco IOS missing port activation + policy not effective demo",
  "未知冷门工业交换机只读摸底演示": "Unknown industrial switch read-only discovery demo",
  "无硬件现场预演 / 教学模式": "Hardware-free Field Rehearsal / Training Mode",
  "无需真实设备即可体验自动翻页、设备摸底、4 项巡检、防失联预审与配置生效核验。": "Try auto-paging, discovery, 4 health checks, preflight review and activation verification without real hardware.",
  "本机串口 (COM)": "Local Serial Port (COM)",
  "波特率 (Baud)": "Baud Rate",
  "9600（主流默认）": "9600 (common default)",
  "38400（TP-Link JetStream 常见）": "38400 (common on TP-Link JetStream)",
  "115200（部分新款/高速口）": "115200 (some newer/high-speed ports)",
  "多波特率自动探测勾选": "Auto-probe Multiple Baud Rates",
  "探测时依次尝试 9600/115200/38400/57600": "Try 9600/115200/38400/57600 in order when probing",
  "单步超时 (ms)": "Step Timeout (ms)",
  "设备管理 IP / 主机": "Device Management IP / Host",
  "SSH 端口": "SSH Port",
  "用户名": "Username",
  "密码（仅用于本次连接，不保存）": "Password (this connection only, not saved)",
  "点击右上角「探测连接与提示符」验证当前通道连通性与设备提示符。": "Click \"Probe Connection & Prompt\" at the top right to verify connectivity and the device prompt.",
  "冷门机 / 未知机型只读自动探命令": "Read-Only Auto-Probe for Uncommon / Unknown Devices",
  "依次尝试": "Tries",
  "与多品牌只读命令，自动拦截非只读操作": "and multi-vendor read-only commands in order; blocks non-read-only operations",
  "自动隐藏密码 / IP / SN / MAC": "Auto-hide password / IP / SN / MAC",
  "开始只读摸底": "Start Read-Only Discovery",
  "附加只读探测命令（可选，逗号或换行分隔；仅允许 display/show/?/help）": "Extra Read-Only Commands (optional, comma or newline separated; display/show/?/help only)",
  "测试安全拦截": "Test Safety Block",
  "尚未执行摸底。可选择离线演示场景或连接串口/SSH 后点击「开始只读摸底」。": "Discovery has not been run. Choose an offline demo scenario or connect via serial/SSH, then click \"Start Read-Only Discovery\".",
  "老项目排障 · 只读一键体检": "Legacy Site Troubleshooting · One-Click Read-Only Health Check",
  "覆盖端口错包/err-disable、PoE 过载、MAC/ARP 表项与 STP 阻塞环路；支持跨格式 MAC/IP 快速定位": "Covers port errors/err-disable, PoE overload, MAC/ARP entries and STP blocking loops; supports cross-format MAC/IP lookup",
  "开始只读体检": "Start Health Check",
  "体检范围（可多选，全不勾选默认跑全部 4 项）": "Health Check Scope (multi-select; all 4 items run when none selected)",
  "端口与光衰/错包": "Ports & Optical Power / Errors",
  "PoE 供电预算": "PoE Power Budget",
  "MAC / ARP 表": "MAC / ARP Table",
  "STP 生成树状态": "STP Status",
  "MAC / IP / 端口快速定位（自动兼容冒号、短横线等 MAC 格式）": "Quick MAC / IP / Port Lookup (handles colon, hyphen and other MAC formats)",
  "填入示例 MAC": "Fill Sample MAC",
  "快捷排查命令片段": "Quick Troubleshooting Snippets",
  "华为 VRP": "Huawei VRP",
  "随左上角所选厂商自动切换 · 支持一键带入只读检查、复制与自定义保存": "Switches with the vendor selected above · insert into read-only check, copy, or save custom snippets",
  "+ 添加到当前厂商": "+ Add to Current Vendor",
  "综合健康评级": "Overall Health Rating",
  "待体检": "Pending",
  "高危异常 (Critical)": "Critical",
  "提醒关注 (Warning)": "Warning",
  "正常分项 (Healthy)": "Healthy",
  "点击右上角「执行只读体检」获取设备 4 大项分级诊断与折叠原始回显。": "Click \"Start Health Check\" at the top right to get graded diagnostics for 4 categories and collapsible raw output.",
  "AI 自动只读排障": "AI Read-Only Troubleshooting",
  "仅执行只读查询并自动隐藏敏感信息；任何修复建议均需人工核对后再决定是否下发": "Runs read-only queries only and hides sensitive information automatically; review any remediation suggestion manually before applying",
  "填入示例故障": "Fill Sample Fault",
  "开始只读排障": "Start Read-Only Troubleshooting",
  "故障现象描述": "Symptom Description",
  "最大自动排查步数": "Max Auto Steps",
  "1 步": "1 step",
  "2 步": "2 steps",
  "3 步（推荐）": "3 steps (recommended)",
  "4 步": "4 steps",
  "5 步（上限）": "5 steps (max)",
  "输入故障现象后点击「开始只读排障」，将自动分步查询设备状态、定位异常端口并给出带风险标注的建议命令。": "Enter a symptom and click \"Start Read-Only Troubleshooting\"; SwitchKit will query device status step by step, locate abnormal ports and suggest commands with risk labels.",
  "安全下发 · 防失联预审 · 生效核验与配置对比": "Safe Apply · Preflight · Activation Verification & Config Diff",
  "下发前自动检查高危断网风险，下发中监测告警与未提交提示，下发后自动比对改前与改后运行配置。": "Checks high-risk disconnect risks before apply, watches warnings and uncommitted prompts during apply, and compares before/after running config automatically.",
  "导出项目竣工交付包 (ZIP)": "Export Handover Package (ZIP)",
  "待下发 CLI 命令清单": "Pending CLI Command List",
  "示例：华为未提交+未生效策略": "Sample: Huawei uncommitted + policy not effective",
  "示例：思科漏 add 防失联拦截": "Sample: Cisco missing add preflight block",
  "目标品牌方言": "Target Vendor Dialect",
  "保护管理 VLAN": "Protected Management VLAN",
  "自动补发生效命令": "Auto-send Activation Commands",
  "自动补发匹配的激活/提交命令": "Auto-send matching activation/commit commands",
  "1. 防失联预审": "1. Preflight Review",
  "2. 仅预演检查": "2. Dry-Run Check",
  "3. 下发并核验生效": "3. Apply & Verify Activation",
  "配置生效核验报告": "Configuration Activation Verification Report",
  "一键送 AI 诊断未生效原因": "Send to AI Diagnosis",
  "执行预演或下发后，此处展示未提交提示、生效补全建议，以及与最新运行配置的核验差异。": "After a dry-run or apply, this area shows uncommitted hints, activation suggestions and verification differences against the latest running config.",
  "改前 vs 改后运行配置高亮 Diff": "Before vs After Running Config Highlighted Diff",
  "尚未对比": "Not compared yet",
  "选择历史改前快照...": "Select a previous before snapshot...",
  "选择历史改后快照...": "Select a previous after snapshot...",
  "刷新快照": "Refresh Snapshots",
  "对比所选快照": "Compare Selected Snapshots",
  "下发完成后自动高亮展示改前与改后配置差异，也可从右上角选择历史快照进行对比。": "After apply, before/after config differences are highlighted automatically; you can also compare historical snapshots from the top right.",
  "接口配置仅保存在本机，不会上传；未配置 AI 时，串口调试、体检与导出等本地功能均可正常使用。": "API settings are stored locally and never uploaded; when AI is not configured, serial debugging, health checks, exports and other local features still work.",
  "检查更新": "Check for Updates",
  "导出脱敏反馈包 (ZIP)": "Export Sanitized Feedback Package (ZIP)",
  "AI 模型与接口设置（OpenAI 兼容接口）": "AI Model & API Settings (OpenAI-compatible API)",
  "读取配置状态中...": "Loading configuration status...",
  "快捷服务商预设：": "Quick Provider Presets:",
  "已保存模型槽位": "Saved Model Slots",
  "+ 新建自定义": "+ New Custom",
  "编辑模型配置": "Edit Model Profile",
  "未配置密钥": "No API Key Configured",
  "配置标识 (ID)": "Profile ID",
  "显示名称": "Display Name",
  "服务商标记 (Provider)": "Provider",
  "接口地址 (Base URL，支持任意自定义网关)": "Base URL (any custom gateway supported)",
  "模型 ID (Model，自由填写任意模型名)": "Model ID (any model name)",
  "请求超时 (秒，3~300)": "Request Timeout (seconds, 3–300)",
  "API Key（仅保存在本机；留空保存将保留原密钥）": "API Key (stored locally only; leave blank to keep the existing key)",
  "本地免密钥服务（如 Ollama / LM Studio）": "Local keyless service (e.g. Ollama / LM Studio)",
  "清空已保存的 API Key": "Clear saved API Key",
  "保存并设为当前模型": "Save & Set as Active Model",
  "测试连接": "Test Connection",
  "删除此配置": "Delete Profile",
  "配置未生效 / 报错智能诊断（自动隐藏敏感信息）": "Smart Diagnosis for Config Not Effective / Errors (auto-hides sensitive info)",
  "提交 AI 诊断": "Submit AI Diagnosis",
  "设备品牌方言": "Device Vendor Dialect",
  "附加": "Extra",
  "探测回显（可选）": "Probe Output (optional)",
  "AI 仅提供排查建议与参考命令，不会自动向设备下发任何改动。": "AI only provides troubleshooting suggestions and reference commands; it never applies changes to devices automatically.",
  "跨品牌旧配置一键翻译迁移": "Cross-Vendor Config Translation & Migration",
  "翻译为目标品牌 CLI": "Translate to Target Vendor CLI",
  "源设备品牌": "Source Vendor",
  "目标设备品牌": "Target Vendor",
  "翻译后的目标品牌 CLI 草案与迁移注意事项将显示在此处。": "The translated target-vendor CLI draft and migration notes will appear here.",
  "软件更新源设置": "Software Update Source Settings",
  "断网机房环境下静默跳过，不影响启动与本地调试功能": "Skips silently in offline equipment rooms; does not affect startup or local debugging",
  "保存更新源": "Save Update Source",
  "立即检查更新": "Check Now",
  "更新源模式": "Update Source Mode",
  "自动（国内镜像优先，GitHub 直连兜底）": "Auto (China mirror first, GitHub direct fallback)",
  "GitHub 直连": "GitHub direct",
  "自定义加速前缀": "Custom Mirror Prefix",
  "自定义加速前缀（选填，仅保存在本机）": "Custom Mirror Prefix (optional, stored locally only)",
  "当前策略：自动（国内镜像优先兜底）": "Current policy: Auto (China mirror first with fallback)",
  "反馈冷门机型 · 导出脱敏诊断包 (ZIP)": "Report Uncommon Device · Export Sanitized Diagnostic Package (ZIP)",
  "导出前自动隐藏密码、密钥、团体字、管理 IP、序列号与 MAC 地址": "Automatically hides passwords, keys, community strings, management IPs, serial numbers and MAC addresses before export",
  "生成并下载脱敏诊断包": "Generate & Download Sanitized Package",
  "冷门机品牌线索": "Uncommon Device Vendor Hint",
  "设备型号线索": "Device Model Hint",
  "现象说明": "Symptom Notes",
  "项目竣工验收与甲方交付中心": "Project Acceptance & Client Handover Center",
  "填写项目与双方验收信息，一键在线预览打印 A4 竣工验收单或导出完整归档压缩包。": "Fill in project and acceptance details to preview/print the A4 acceptance report online or export the complete archive package.",
  "直接打印 / 另存为 PDF": "Print / Save as PDF",
  "弹窗放大预览": "Enlarge Preview",
  "交付报告信息": "Handover Report Details",
  "离线可生成": "Offline Ready",
  "规划方案：待加载": "Plan: Pending",
  "体检摘要：未采集": "Health Check: Not collected",
  "配置对比：未采集": "Config Diff: Not collected",
  "关联项目方案": "Linked Project Plan",
  "项目名称": "Project Name",
  "验收日期": "Acceptance Date",
  "甲方单位": "Client Organization",
  "施工单位": "Contractor",
  "报告抬头 / 交付单位（选填；留空则使用通用标题与项目名作为文件名前缀）": "Report Header / Delivery Unit (optional; leave blank to use the generic title and project name as filename prefix)",
  "现场工程师": "Field Engineer",
  "备注说明": "Notes",
  "报告与压缩包包含内容": "Report & Package Contents",
  "项目规划与 VLAN 表": "Project Plan & VLAN Table",
  "设备台账": "Device Inventory",
  "最近一次只读体检摘要": "Latest Read-Only Health Check Summary",
  "改前改后配置 Diff": "Before/After Config Diff",
  "原始配置备份": "Raw Configuration Backups",
  "显示页脚工具标识（取消勾选后完全无水印导出）": "Show footer tool mark (uncheck for a completely watermark-free export)",
  "在线预览 A4 验收报告": "Preview A4 Acceptance Report",
  "一键导出甲方交付包 (ZIP)": "Export Client Handover Package (ZIP)",
  "A4 验收报告在线预览": "A4 Acceptance Report Online Preview",
  "点击左侧按钮或修改信息后刷新预览": "Click the button on the left or edit details to refresh the preview",
  "A4 竣工验收单预览": "A4 Acceptance Report Preview",
  "关闭": "Close",
  "选择": "Select",
  "执行 / 复制命令": "Execute / Copy command",
  "A4 竣工验收单全屏预览": "A4 Acceptance Report Fullscreen Preview",
  "A4 竣工验收单全屏预览画布": "A4 Acceptance Report Fullscreen Preview Canvas",
  "全局快捷命令面板": "Global Command Palette",
  "输入关键字搜索：视图切换、主题、快捷片段或 8 大厂商常用命令...": "Type keywords: views, themes, snippets or common commands for 8 vendors...",
  "主工作区导航": "Main workspace navigation",
  "方案与项目槽位 (Alt+1)": "Plans & project slots (Alt+1)",
  "设备连接与冷门机只读摸底 (Alt+2)": "Device connection & read-only discovery (Alt+2)",
  "只读一键体检与 MAC/IP 定位 (Alt+3)": "Read-only health check & MAC/IP lookup (Alt+3)",
  "防失联预审、安全下发与配置对比 (Alt+4)": "Preflight, safe apply & config diff (Alt+4)",
  "AI 助手与设置 (Alt+5)": "AI assistant & settings (Alt+5)",
  "甲方竣工验收报告与交付包 (Alt+6)": "Client acceptance report & handover package (Alt+6)",
  "便携数据根目录": "Portable data root",
  "点击切换连接方式或离线演示模式": "Click to switch connection method or offline demo mode",
  "界面主题切换": "UI theme switcher",
  "自动跟随 Windows 系统浅色/深色设置": "Follow Windows light/dark system setting",
  "暖米白护眼浅色主题": "Warm off-white eye-friendly light theme",
  "低眩光柔和深色主题": "Low-glare soft dark theme",
  "打开全局快捷命令面板 (Ctrl+K)": "Open global command palette (Ctrl+K)",
  "一键打开甲方交付报告预览与导出中心 (Alt+6)": "Open the client handover preview & export center (Alt+6)",
  "刷新本地状态与方案数据": "Refresh local status and plan data",
  "在系统默认浏览器中打开当前页面": "Open this page in the system default browser",
  "新建文件名，如 b2_cctv.json": "New filename, e.g. b2_cctv.json",
  "例如：帮我规划 B 栋 3 层弱电间：办公网 VLAN 10（192.168.10.0/24），监控网 VLAN 20（192.168.20.0/24），管理 VLAN 99；1 台华为核心交换机和 2 台接入交换机，上联做 Trunk 放行全部业务和管理 VLAN...": "e.g. Plan the 3F weak-current room of Building B: Office VLAN 10 (192.168.10.0/24), CCTV VLAN 20 (192.168.20.0/24), Management VLAN 99; one Huawei core switch and two access switches, uplink Trunk allowing all service and management VLANs...",
  "如：A栋办公与安防网": "e.g. Building A Office & Security Network",
  "如：3F 弱电间": "e.g. 3F Weak-Current Room",
  "在此编辑或粘贴项目规划 JSON...": "Edit or paste project plan JSON here...",
  "现场输入会话密码": "Enter session password on site",
  "例如：show version, display device": "e.g. show version, display device",
  "测试安全拦截（模拟发送写命令）": "Test safety block (simulate a write command)",
  "输入终端 MAC、IP 或接口名过滤定位...": "Enter terminal MAC, IP or interface to filter...",
  "自定义片段名称（如：查电源状态）": "Custom snippet name (e.g. Check power status)",
  "只读命令（如：display power）": "Read-only command (e.g. display power)",
  "如：3 楼监控画面卡顿、部分摄像头时通时断，怀疑端口错包或 PoE 供电告警": "e.g. 3F CCTV video stutters and some cameras flap; suspect port errors or PoE power alarms",
  "每行一条 CLI 命令，例如：\nsystem-view\nvlan 200\nquit": "One CLI command per line, e.g.:\nsystem-view\nvlan 200\nquit",
  "如 zhipu 或 my-gateway": "e.g. zhipu or my-gateway",
  "如 智谱 GLM / 公司内网网关": "e.g. Zhipu GLM / Corporate Gateway",
  "如 glm-4.5-flash / deepseek-chat / qwen2.5:7b": "e.g. glm-4.5-flash / deepseek-chat / qwen2.5:7b",
  "请输入您的 API Key（本地模型可留空）": "Enter your API Key (optional for local models)",
  "可选填入设备 ? 帮助输出辅助定位语法": "Optionally paste device ? help output to assist syntax diagnosis",
  "粘贴或从「安全下发」带入设备回显（发送前自动隐藏密码、IP、SN 与 MAC）...": "Paste or carry device output from \"Safe Apply\" (passwords, IPs, SNs and MACs are hidden before sending)...",
  "粘贴旧交换机配置片段（如思科 VLAN / Trunk / SVI 配置，敏感密码会自动隐藏）...": "Paste legacy switch config snippets (e.g. Cisco VLAN / Trunk / SVI; sensitive passwords are hidden automatically)...",
  "例如：https://gh-proxy.com/": "e.g. https://gh-proxy.com/",
  "如：迈普 / 迪普 / 某工业导轨交换机": "e.g. Maipu / DPtech / an industrial DIN-rail switch",
  "如：MP-S4320-28P": "e.g. MP-S4320-28P",
  "如：某子视图需额外执行 confirm 才生效": "e.g. a sub-view needs an extra confirm to take effect",
  "自动带入当前项目方案名称": "Auto-filled from the current project plan name",
  "如：某某园区物业管理有限公司": "e.g. XX Park Property Management Co., Ltd.",
  "如：某某网络集成工程公司": "e.g. XX Network Integration Engineering Co.",
  "如：华东弱电集成工程部（可选）": "e.g. East China Integration Dept. (optional)",
  "填写实施负责人姓名": "Enter the implementation lead's name",
  "可填写现场贴标说明、割接时间、遗留跟进项等...": "Labeling notes, cutover time, follow-up items, etc...",
  "(无提示符)": "(no prompt)",
  "(无输出)": "(no output)",
  "3 楼监控画面卡顿、部分摄像头时通时断，请排查端口错包、PoE 供电与生成树阻塞情况。": "3F CCTV video stutters and some cameras flap; check port errors, PoE power and STP blocking.",
  "无步骤输出": "No step output",
  "AI 规划草案（未保存）": "AI Plan Draft (unsaved)",
  "AI 诊断请求失败": "AI diagnosis request failed",
  "Alt+1 · 项目规划与多槽位管理": "Alt+1 · Project planning & multi-slot management",
  "Alt+2 · 串口 Console / SSH / 只读摸底": "Alt+2 · Serial Console / SSH / read-only discovery",
  "Alt+3 · 4 大项体检与快捷命令片段": "Alt+3 · 4-category health check & quick snippets",
  "Alt+4 · 防失联预审、下发核验与对比": "Alt+4 · Preflight, apply verification & diff",
  "Alt+5 · 模型设置、诊断翻译与更新源": "Alt+5 · Model settings, diagnosis/translation & update source",
  "Alt+6 · A4 验收报告预览与交付包": "Alt+6 · A4 acceptance report preview & handover package",
  "Cisco IOS/IOS-XE 多数命令即时生效，但部分 VLAN 数据库/子视图在 exit 退出后才落盘至 running-config；接口默认可能 shutdown，结束需 write memory。": "Most Cisco IOS/IOS-XE commands take effect immediately, but some VLAN database/sub-view changes are written to running-config only after exiting; interfaces may default to shutdown, and write memory is required at the end.",
  "Cisco 部分版本 VLAN 创建/改名在退出 config-vlan 视图后才提交生效": "On some Cisco versions, VLAN create/rename is committed only after exiting the config-vlan view",
  "Comware V7 支持 save force；旧版 V5 可能需要 save 后响应 y。": "Comware V7 supports save force; older V5 may require save followed by y.",
  "H3C Comware 通常即时生效，部分安全/ACL/QoS/聚合或视图配置需在退出视图或执行确认动作后才应用，结束后执行 save force 保存。": "H3C Comware commands usually take effect immediately, but some security/ACL/QoS/aggregation or view configurations apply only after exiting the view or confirming; run save force at the end.",
  "JSON 解析提示：": "JSON parse notice: ",
  "RGOS 命令与 Cisco IOS 高度相似，部分版本使用 show mac-address-table。": "RGOS commands are very similar to Cisco IOS; some versions use show mac-address-table.",
  "TP-Link JetStream 默认串口波特率多为 38400，CLI 为类 Cisco 风格；多数命令即时生效，需进入配置视图（configure）下发并执行 copy running-config startup-config 保存。": "TP-Link JetStream serial baud defaults to 38400 and its CLI is Cisco-like; most commands take effect immediately, but you must enter configure mode to apply them and run copy running-config startup-config to save.",
  "TP-Link JetStream 默认波特率常见为 38400，若探测无响应请尝试 9600 / 115200。": "TP-Link JetStream commonly defaults to 38400 baud; if probing gets no response, try 9600 / 115200.",
  "Trunk 增补 VLAN 务必使用 switchport trunk allowed vlan add <vlan-id>，禁止直接覆盖。": "When adding VLANs to a Trunk, always use switchport trunk allowed vlan add <vlan-id>; never overwrite the list.",
  "Trunk 增补 VLAN 请使用 switchport trunk allowed vlan add <vlan-id>，避免覆盖原管理 VLAN。": "Use switchport trunk allowed vlan add <vlan-id> when adding Trunk VLANs to avoid overwriting the management VLAN.",
  "Trunk 放行新 VLAN 时务必使用 port trunk allow-pass vlan，切勿误覆写原管理 VLAN。": "Use port trunk allow-pass vlan when allowing new VLANs on a Trunk; never overwrite the existing management VLAN.",
  "VLAN 创建/改名建议退出 config-vlan 视图后再核验": "After creating/renaming a VLAN, exit the config-vlan view before verifying",
  "VLAN 配置建议退出视图后核验运行配置": "After VLAN configuration, exit the view and verify the running config",
  "VRP 区分传统即时生效（S 系列 VRPv5）与两阶段提交（CloudEngine / 部分 VRPv8），请以提示符与实际回显为准。": "VRP distinguishes legacy immediate mode (S-series VRPv5) from two-phase commit (CloudEngine / some VRPv8); rely on the prompt and actual output.",
  "ZXR10 不同软件版本的 VLAN / MAC 表命令可能略有差异，可先用 ? 只读探测确认。": "VLAN / MAC table commands differ slightly across ZXR10 software versions; confirm with read-only ? probing first.",
  "[未生效告警]": "[Not effective]",
  "· 已隐藏敏感信息": " · sensitive info hidden",
  "· 当前激活": " · Active",
  "一键填入当前方案": "Fill Current Plan",
  "一键带入下发区（自动预审）": "Send to Apply (auto preflight)",
  "三层口或新启接口完成后通常需执行 no shutdown": "Layer-3 or newly enabled interfaces usually require no shutdown",
  "下发后建议比对 display current-configuration 与预期关键项。": "After apply, compare display current-configuration against the expected key items.",
  "下发后自动比对 show running-config，确保 VLAN 与接口状态均符合预期。": "After apply, automatically compare show running-config to confirm VLAN and interface states.",
  "下发后自动比对 show running-config，确保配置项真实生效。": "After apply, automatically compare show running-config to confirm the configuration is effective.",
  "下发执行失败": "Apply failed",
  "下载 ZIP": "Download ZIP",
  "下载脱敏 ZIP": "Download Sanitized ZIP",
  "不影响复制与导出原始纯文本": "Copying and exporting the original plain text is unaffected",
  "两阶段提交": "Two-phase commit",
  "中兴 ZTE-ROS / ZXR10": "ZTE-ROS / ZXR10",
  "中兴 ZTE-ROS（ZXR10 系列）采用类 Cisco CLI，多数命令即时生效；接口默认可能处于 shutdown，配置完成后需执行 write 保存。": "ZTE ZTE-ROS (ZXR10 series) uses a Cisco-like CLI; most commands take effect immediately, interfaces may default to shutdown, and write is required to save.",
  "主机名 / 提示符": "Hostname / Prompt",
  "主题": "Theme",
  "主题：护眼浅色": "Theme: Light",
  "主题：柔和深色": "Theme: Dark",
  "主题：跟随系统": "Theme: System",
  "低眩光深色主题": "Low-glare dark theme",
  "体检失败": "Health check failed",
  "体检摘要：已就绪": "Health Check: Ready",
  "保存 AI 配置失败": "Failed to save AI configuration",
  "保存命令为 copy running-config startup-config，部分型号会询问确认。": "The save command is copy running-config startup-config; some models ask for confirmation.",
  "保存当前运行配置至启动文件（强制无交互确认）": "Save the running config to the startup file (forced, no interactive prompt)",
  "保存方案失败": "Failed to save plan",
  "保存更新源设置失败": "Failed to save update source settings",
  "健康正常": "Healthy",
  "免密钥": "Keyless",
  "全程只读安全": "Fully read-only and safe",
  "全部预期配置已确认生效": "All expected configuration confirmed effective",
  "关键字": "Keyword",
  "冷门工业机": "Uncommon industrial switch",
  "冷门机型请先使用只读探测（? / help / show version）与脱敏反馈包收集规则，再在 vendors/ 下新增或调整 JSON 方言。": "For uncommon devices, use read-only probing (? / help / show version) and the sanitized feedback package to collect rules, then add or adjust a JSON dialect under vendors/.",
  "切换到：AI 助手与设置": "Switch to: AI Assistant & Settings",
  "切换到：只读一键体检": "Switch to: Read-Only Health Check",
  "切换到：安全下发与 Diff": "Switch to: Safe Apply & Diff",
  "切换到：方案与槽位": "Switch to: Plans & Slots",
  "切换到：竣工交付": "Switch to: Handover",
  "切换到：连接与摸底": "Switch to: Connect & Discovery",
  "初始化连接本地服务异常：": "Failed to initialize local service: ",
  "删": "Del",
  "删除": "Delete",
  "删除失败": "Delete failed",
  "删除配置失败": "Failed to delete profile",
  "办公网": "Office network",
  "华三 Comware": "H3C Comware",
  "华三 H3C Comware": "H3C Comware",
  "华为 Huawei VRP": "Huawei VRP",
  "华为 VRP 部分机型（如 CloudEngine / VRPv8）采用两阶段提交，提示符出现 [*...] 或 [~...] 时须执行 commit 才生效；传统 VRPv5 立即生效但需 save 持久化。": "Some Huawei VRP models (e.g. CloudEngine / VRPv8) use two-phase commit: when the prompt shows [*...] or [~...], run commit to activate; legacy VRPv5 takes effect immediately but needs save to persist.",
  "华为两阶段": "Huawei two-phase",
  "只读排障结论": "Read-only troubleshooting conclusion",
  "只读摸底未完成": "Read-only discovery incomplete",
  "可读写项目": "Read/write project",
  "命中波特率：": "Matched baud rate: ",
  "命令未被设备接受，请用 ? 或 help 只读核对当前机型语法": "The device rejected the command; use ? or help (read-only) to check the syntax for this model",
  "命令语法不被识别，建议结合 ? 只读探测确认": "Command syntax not recognized; confirm with read-only ? probing",
  "回显出现 IOS 报错、err-disabled 或待确认/未生效提示": "Output contains IOS errors, err-disabled, or pending/not-effective hints",
  "回显出现 JetStream 报错或待确认/未生效提示": "Output contains JetStream errors or pending/not-effective hints",
  "回显出现 Maipu OS 报错或待确认/未生效提示": "Output contains Maipu OS errors or pending/not-effective hints",
  "回显出现 RGOS 报错、err-disabled 或待确认/未生效提示": "Output contains RGOS errors, err-disabled, or pending/not-effective hints",
  "回显出现 ZTE-ROS 报错或待确认/未生效提示": "Output contains ZTE-ROS errors or pending/not-effective hints",
  "回显出现命令不识别或待确认/未生效提示，建议用 ? / help 只读探测": "Output shows an unrecognized command or pending/not-effective hints; probe read-only with ? / help",
  "回显包含告警/未生效/待确认关键词，请复核对应原始输出": "Output contains warning/not-effective/pending keywords; review the corresponding raw output",
  "国内加速源 (gh-proxy)": "China mirror (gh-proxy)",
  "国内加速源 (ghfast)": "China mirror (ghfast)",
  "在两阶段提交模式下将候选配置提交至运行配置": "In two-phase commit mode, commit the candidate config to the running config",
  "型号线索": "Model Hint",
  "复制": "Copy",
  "复制原文": "Copy Original",
  "复制失败：": "Copy failed: ",
  "存在提醒": "Warning",
  "安全保护：已拦截非只读命令": "Safety guard: non-read-only command blocked",
  "定位端口：": "Located ports: ",
  "导入 JSON 失败": "Failed to import JSON",
  "导出交付包失败": "Failed to export handover package",
  "导出脱敏反馈包失败": "Failed to export sanitized feedback package",
  "将 running-config 保存到 startup-config": "Save running-config to startup-config",
  "将 running-config 写入 startup-config": "Write running-config to startup-config",
  "将当前运行配置保存到启动配置": "Save the current running config to the startup config",
  "将当前运行配置保存至启动配置文件": "Save the current running config to the startup configuration file",
  "将运行配置复制到启动配置以持久化": "Copy the running config to the startup config to persist it",
  "尚未配置 AI 接口（未配置时本地功能照常可用）": "AI API not configured yet (local features still work)",
  "尝试保存当前运行配置": "Attempt to save the current running config",
  "已切换至离线演示模式": "Switched to offline demo mode",
  "已删除自定义片段": "Custom snippet deleted",
  "已填入华为两阶段未提交 + 策略未生效演示命令": "Loaded Huawei two-phase uncommitted + policy-not-effective demo commands",
  "已复制原始纯文本": "Copied original plain text",
  "已复制纯文本到剪贴板": "Copied plain text to clipboard",
  "已安全拦截": "Blocked safely",
  "已将设备回显带入 AI 诊断面板": "Device output carried into the AI diagnosis panel",
  "已拦截非只读命令": "Non-read-only command blocked",
  "已是最新": "Up to date",
  "已生成甲方交付包：": "Client handover package generated: ",
  "已生成脱敏诊断包：": "Sanitized diagnostic package generated: ",
  "已确认生效的配置项：": "Confirmed effective items: ",
  "已识别": "Recognized",
  "带入只读检查": "Use in Read-Only Check",
  "常规生效": "Standard activation",
  "当前仍处于配置子视图，注意完成时退出至特权模式并核验": "Still in a configuration sub-view; exit to privileged mode and verify when done",
  "当前厂商片段": "Current Vendor Snippets",
  "当前离线": "Offline",
  "待人工核对铭牌": "Check the device label manually",
  "待核对保存": "Review & save",
  "思科 Cisco IOS/IOS-XE": "Cisco IOS/IOS-XE",
  "思科 IOS": "Cisco IOS",
  "思科未生效": "Cisco not effective",
  "打开浏览器失败": "Failed to open browser",
  "按该设备规划生成基础命令并送入安全下发视图": "Generate basic commands from this device plan and send to Safe Apply",
  "探测失败": "Probe failed",
  "接口配置完成后检查是否需要 undo shutdown": "After interface configuration, check whether undo shutdown is needed",
  "接口配置完成后确认是否需要 no shutdown / undo shutdown 启用端口": "After interface configuration, confirm whether no shutdown / undo shutdown is needed",
  "接口配置完成后确认是否需要 no shutdown 启用端口": "After interface configuration, confirm whether no shutdown is needed",
  "接口配置完成后确认是否需要 undo shutdown 启用端口": "After interface configuration, confirm whether undo shutdown is needed",
  "提示符出现变更未提交标记，请核查是否需要提交/确认": "The prompt shows an uncommitted change marker; check whether commit/confirm is needed",
  "提示符含未提交标记 [*...]": "Prompt contains uncommitted marker [*...]",
  "故障诊断": "Fault diagnosis",
  "新建失败": "Create failed",
  "新建弱电间": "New Weak-Current Room",
  "无密钥": "No key",
  "无需额外查询即得出结论。": "Concluded without additional queries.",
  "日志显示：切换为纯文本": "Log display: switch to plain text",
  "日志显示：开启关键字高亮": "Log display: enable keyword highlighting",
  "显示": "Display",
  "暂无可对比的配置快照": "No configuration snapshots to compare",
  "暂无可带入的命令": "No commands to carry over",
  "暂无规划槽位，请点击右上角新建或拖入 .json 规划文件。": "No plan slots yet. Click New at the top right or drag in a .json plan file.",
  "暖米白柔和浅色主题": "Warm off-white soft light theme",
  "更新源设置已保存至本机": "Update source settings saved locally",
  "未命名项目": "Untitled Project",
  "未在本次回显中匹配到该 MAC / IP / 关键字。": "No match for that MAC / IP / keyword in this output.",
  "未填主机": "No host",
  "未填写，将回退 GitHub 直连": "not set; falling back to GitHub direct",
  "未填站点": "No site",
  "未找到匹配的视图、主题或命令": "No matching views, themes or commands",
  "未检出异常指标。": "No abnormal indicators found.",
  "未检测到本机 COM 口": "No local COM port detected",
  "未知/通用": "Unknown / Generic",
  "未知源": "Unknown source",
  "未知错误": "Unknown error",
  "未选串口": "No serial port selected",
  "未配置密钥（本地功能照常可用）": "No API Key configured (local features still work)",
  "本地免密钥模式": "Local keyless mode",
  "本地状态已刷新": "Local state refreshed",
  "查 CPU / 内存": "CPU / Memory",
  "查 MAC / ARP": "MAC / ARP",
  "查光模块功率": "Optical Power",
  "查接口状态": "Interface Status",
  "查生成树 / 环路": "Spanning Tree / Loop",
  "查看本项原始回显": "View raw output for this category",
  "查看脱敏回显摘要": "View sanitized output summary",
  "桌面模式": "Desktop mode",
  "检测到两阶段配置修改未提交标记 [*...]，需人工确认执行提交命令": "Uncommitted two-phase config marker [*...] detected; confirm and run the commit command",
  "检测到两阶段配置视图 [~...]，请留意是否需要 commit 生效": "Two-phase config view [~...] detected; check whether commit is needed",
  "检测到告警或待确认/未生效提示": "Warning or pending/not-effective hints detected",
  "检测到接口处于管理关闭状态，请确认是否漏执行 no shutdown": "Interface is administratively down; confirm whether no shutdown was missed",
  "检测到接口处于管理关闭状态，请确认是否需要启用端口": "Interface is administratively down; confirm whether it needs to be enabled",
  "正在分析设备回显...": "Analyzing device output...",
  "正在分步执行只读排障查询...": "Running read-only troubleshooting queries step by step...",
  "正在多源顺序检查新版本...": "Checking for updates across sources...",
  "正在执行只读体检...": "Running read-only health check...",
  "正在执行只读设备摸底...": "Running read-only device discovery...",
  "正在探测通道提示符...": "Probing channel prompt...",
  "正在测试模型接口连通性...": "Testing model API connectivity...",
  "正在生成 A4 验收报告预览...": "Generating A4 acceptance report preview...",
  "正在生成规划草案...": "Generating draft plan...",
  "正在转换目标品牌配置...": "Translating target vendor configuration...",
  "浏览器模式": "Browser mode",
  "点击「一键填入当前方案」仅会回填到当前表单与 JSON 编辑区，不会自动覆盖磁盘文件或下发到设备。": "Clicking \"Fill Current Plan\" only fills the form and JSON editor; it will not overwrite disk files or apply to devices.",
  "版本摘要": "Version Summary",
  "生成规划草案失败": "Failed to generate draft plan",
  "生成验收报告预览失败": "Failed to generate acceptance report preview",
  "示例保护": "Example (protected)",
  "示例保护（可改不可删）": "Example protected (editable, not deletable)",
  "离线模式提示：": "Offline mode notice: ",
  "离线跳过": "Offline, skipped",
  "类型：": "Type: ",
  "纯文本": "Plain Text",
  "自动只读排障失败": "Read-only troubleshooting failed",
  "自动跟随 Windows 浅色/深色设置": "Follow Windows light/dark setting",
  "自动（国内镜像优先 → GitHub 直连兜底）": "Auto (China mirror first → GitHub direct fallback)",
  "自动（自定义优先 → 国内镜像 → GitHub 直连兜底）": "Auto (custom first → China mirror → GitHub direct fallback)",
  "自定义": "Custom",
  "自定义 OpenAI 兼容网关": "Custom OpenAI-compatible Gateway",
  "自定义加速源": "Custom mirror",
  "要点摘要：": "Key points: ",
  "规划 B 栋 3 层弱电间：办公网 VLAN 10（192.168.10.0/24）、监控网 VLAN 20（192.168.20.0/24）、访客 Wi-Fi VLAN 30（192.168.30.0/24）、管理网 VLAN 99（192.168.99.0/24）；1 台华为核心交换机 CORE-B3，2 台接入交换机 ACC-B3-1/2，上联 Trunk 放行全部业务和管理 VLAN。": "Plan Building B 3F weak-current room: Office VLAN 10 (192.168.10.0/24), CCTV VLAN 20 (192.168.20.0/24), Guest Wi-Fi VLAN 30 (192.168.30.0/24), Management VLAN 99 (192.168.99.0/24); one Huawei core switch CORE-B3 and two access switches ACC-B3-1/2, uplink Trunk allowing all service and management VLANs.",
  "规划草案已填入编辑区，请核对后手动点击「保存方案」": "Draft plan filled into the editor; review it and click \"Save Plan\" manually",
  "视图": "View",
  "视图规则：": "View rules: ",
  "设备不支持已跳过": "Unsupported, skipped",
  "设备动作：": "Device actions: ",
  "识别品牌方言": "Detected Vendor Dialect",
  "识别提示符：": "Detected prompt: ",
  "该兜底方言仅作最后尝试，若设备为华为/华三风格请改用对应品牌 JSON 或提交新 JSON。": "Use this fallback dialect only as a last resort; if the device is Huawei/H3C-style, switch to the matching vendor JSON or submit a new JSON.",
  "请先在下拉框选择两个要对比的快照文件": "Select two snapshot files to compare first",
  "请先填写故障现象描述": "Enter the symptom description first",
  "请先生成 A4 验收报告预览": "Generate the A4 acceptance report preview first",
  "请先输入待下发的 CLI 命令": "Enter the CLI commands to apply first",
  "请先输入新方案文件名": "Enter a new plan filename first",
  "请先输入项目规划需求描述": "Enter the project planning requirements first",
  "请填写片段名称和只读命令": "Enter the snippet name and read-only command",
  "请求失败": "Request failed",
  "读取方案失败": "Failed to read plan",
  "调用打印失败：": "Print failed: ",
  "迈普 Maipu OS": "Maipu OS",
  "迈普 Maipu OS 采用类 Cisco CLI，多数命令即时生效；接口默认可能处于 shutdown，配置完成后需执行 write 保存。": "Maipu Maipu OS uses a Cisco-like CLI; most commands take effect immediately, interfaces may default to shutdown, and write is required to save.",
  "迈普设备部分型号默认管理地址与口令较特殊，可先用 ? / help 只读探测命令树。": "Some Maipu models have unusual default management addresses and passwords; probe the command tree read-only with ? / help first.",
  "连接未通过：": "Connection failed: ",
  "追加到命令框": "Append to Commands",
  "退出配置视图或下发完毕时，若提示符含未提交标记或存在策略未应用，提示人工确认补发": "On exiting the config view or after apply, prompt for manual confirmation to resend if the prompt shows an uncommitted marker or a policy is unapplied",
  "送入下发": "Send to Apply",
  "通用 / 冷门 CLI": "Generic / Uncommon CLI",
  "通道就绪": "Channel ready",
  "速查": "Quick Reference",
  "部分策略/QoS 视图需应用绑定或退出视图后才生效": "Some policy/QoS views take effect only after applying a binding or exiting the view",
  "配置下发与生效核验": "applying configuration and verifying activation",
  "配置对比：已就绪": "Config Diff: Ready",
  "配置翻译": "Config translation",
  "配置翻译失败": "Config translation failed",
  "锐捷 RGOS 采用类 Cisco CLI，多数命令即时生效；接口默认可能处于 shutdown，VLAN 等视图在退出后才完全落盘，结束需执行 write 保存。": "Ruijie RGOS uses a Cisco-like CLI; most commands take effect immediately, interfaces may default to shutdown, VLAN views commit only after exit, and write is required at the end.",
  "锐捷 Ruijie RGOS": "Ruijie RGOS",
  "防失联红线拦截": "Disconnect red-line block",
  "需人工确认": "Manual confirmation required",
  "非只读命令": "Non-read-only command",
  "面向冷门/未知品牌交换机的兜底方言：兼容类 Cisco 的 show / configure terminal / write 语法，并结合只读探测与改后核验兜底防止未生效。": "Fallback dialect for uncommon/unknown switches: compatible with Cisco-like show / configure terminal / write syntax, combined with read-only probing and post-apply verification.",
  "项目": "Project",
  "预审安全": "Preflight safe",
  "预审通过": "Preflight passed",
  "预演检查": "dry-run check",
  "预演检查完成": "Dry-run complete",
  "预览生成失败": "Preview generation failed",
  "风险提醒": "Risk warning",
  "高亮": "Highlight",
  "高危异常": "Critical",
  "高危风险": "High risk",
  "默认示例方案": "Default example plan",
  "（已自动补发）": "(auto-sent)",
  "（待人工确认）": "(pending manual confirmation)",
  "端口状态体检": "Port Status Check",
  "PoE 供电体检": "PoE Power Check",
  "MAC/ARP 表体检": "MAC/ARP Table Check",
  "STP 生成树体检": "STP Spanning Tree Check",
  "其他体检": "Other Check",
  "端口处于 err-disable / error-down 状态": "Port is in err-disable / error-down state",
  "检测到非零 CRC / FCS 错包": "Non-zero CRC / FCS errors detected",
  "PoE 过载 / 过流 / 供电被拒绝": "PoE overload / over-current / power denied",
  "检测到环路（loopback detected / loopback error）": "Loopback detected (loopback detected / loopback error)",
  "光模块收光功率偏低告警（rx power low）": "Optical module RX power low alarm",
  "STP 端口处于阻塞/丢弃状态（DISCARDING / BLOCKING / BLK）": "STP port is discarding/blocking (DISCARDING / BLOCKING / BLK)",
  "风扇或温度告警": "Fan or temperature alarm",
  "端口处于 down / administratively down 状态": "Port is down / administratively down",
  "未能抓取改后运行配置 after.cfg，无法确认该配置项是否生效": "Could not fetch the after running config (after.cfg); activation cannot be confirmed for this item",
  "设备回显含告警/未应用提示，且改后运行配置 after.cfg 中未找到该配置项": "Device output contains warning/not-applied hints, and this item was not found in after.cfg",
  "最终提示符仍含未提交标记，改后运行配置 after.cfg 中未找到该配置项（可能未提交生效）": "Final prompt still shows an uncommitted marker; this item was not found in after.cfg (it may not be committed yet)",
  "改后运行配置 after.cfg 中未找到该配置项（可能被设备忽略或语法不匹配）": "This item was not found in after.cfg (the device may have ignored it or the syntax does not match)",
  "未能抓取改后运行配置 after.cfg，改后核验结果仅供参考": "Could not fetch the after running config (after.cfg); verification results are for reference only",
  "dry_run 预审模式：未向设备发送任何写命令，改后核验未执行": "dry_run preflight mode: no write command was sent to the device and post-apply verification was skipped",
  "未配置 AI API Key，本地串口/体检/Diff/打包功能不受影响": "AI API Key is not configured; local serial/health-check/Diff/packaging features are unaffected",
  "当前处于离线或网络受限环境，未能连接更新源，本地全部功能正常可用": "Currently offline or network-restricted; could not reach the update source, and all local features work normally",
  "命令列表为空，无可下发内容": "Command list is empty; nothing to apply",
  "非 dry_run 模式必须提供串口、SSH 或 Mock 传输层": "A serial, SSH or Mock transport is required for non-dry_run mode",
  "AI 未返回合法的规划 JSON 对象，请补充描述后重试": "AI did not return a valid plan JSON object; add more detail and retry",
  "AI 生成的规划缺少 project 项目名称": "AI-generated plan is missing the project name",
  "AI 返回结果中缺少有效的 plan 规划对象": "AI response is missing a valid plan object",
  "当前激活模型": "Active model",
  "智谱 GLM": "Zhipu GLM",
  "通义千问": "Qwen",
  "本地 Ollama": "Local Ollama",
  "本地 LM Studio": "Local LM Studio",
  "自定义 OpenAI 兼容": "Custom OpenAI-compatible",
  "<div class='muted mt-6'>无步骤输出</div>": "<div class='muted mt-6'>No step output</div>",
  "当前系统未检测到 WebView2 Runtime，已自动切换为纯浏览器兼容模式，全部功能可正常使用。": "WebView2 Runtime was not detected; switched to pure-browser compatibility mode. All features work normally.",
  "缺少 profile 或 profiles 字段": "Missing profile or profiles field",
  "缺少 AI 服务 base_url": "Missing AI service base_url",
  "不支持的更新源类型（仅支持 auto / github / custom）": "Unsupported update source (only auto / github / custom)",
  "自定义加速前缀必须以 https:// 或 http:// 开头": "Custom mirror prefix must start with https:// or http://",
  "检测到通用未提交提示符标记 [*...]，配置可能尚未提交生效": "Generic uncommitted prompt marker [*...] detected; the configuration may not be committed yet",
  "检测到通用两阶段配置视图提示符 [~...]，请留意是否需要提交/确认": "Generic two-phase config view prompt [~...] detected; check whether commit/confirm is needed",
  "命令为空，拒绝执行": "Empty command rejected",
  "全部": "All",
  "接口": "Interfaces",
  "缺少 text 或 plan 字段": "Missing text or plan field",
  "缺少 file 参数": "Missing file parameter",
  "文件名过长": "Filename too long",
  "文件名包含非法路径字符": "Filename contains illegal path characters",
  "文件名非法": "Invalid filename",
  "仅允许下载 .zip 压缩包": "Only .zip archives may be downloaded",
  "缺少 port_name": "Missing port_name",
  "缺少 host": "Missing host",
  "缺少有效传输层参数（mock / serial port_name / ssh host）": "Missing valid transport parameters (mock / serial port_name / ssh host)",
  "缺少有效传输层参数": "Missing valid transport parameters",
  "只读护栏拦截": "Blocked by read-only guard",
  "缺少 vendor_id": "Missing vendor_id",
  "kind 仅支持 handover 或 feedback": "kind only supports handover or feedback",
  "下载文件不存在": "Download file does not exist",
  "请填写故障现象描述": "Please enter the symptom description",
  "缺少有效设备连接参数": "Missing valid device connection parameters",
  "缺少 active_profile": "Missing active_profile",
  "缺少要删除的 profile id": "Missing profile id to delete",
  "规划对象必须是 JSON Object": "Plan object must be a JSON Object",
  "请填写项目规划需求描述": "Please enter the project planning requirements",
  "已达到最大排查步数，请结合上方只读回显人工确认。": "Maximum troubleshooting steps reached; review the read-only output above manually.",
  "请结合上方各步只读回显人工分析。": "Please analyze the read-only output from the steps above manually.",
  "模型未返回标准 JSON，已按原始回复返回，请人工核对配置语义。": "The model did not return valid JSON; returning the raw reply. Review the configuration semantics manually.",
  "模型未按 JSON 格式返回，已停止自动查询，请人工核查。": "The model did not reply in JSON; automatic querying stopped. Check manually.",
  "当前已是最新版本": "Already up to date",
  "发现新版本": "New version available",
  "切换为简体中文界面": "Switch to Simplified Chinese UI",
  "切换为英文界面": "Switch to English UI",
  "界面语言切换": "UI language",
  // v2.3.0 导入导出与桌面端导航搜索入口条
  "下载导入模板": "Download Import Template",
  "支持多表 .xlsx 或一个/多个 .csv（自动识别 UTF-8 / GBK 编码）": "Supports multi-sheet .xlsx or one/multiple .csv files (auto-detects UTF-8 / GBK)",
  "导入 Excel / CSV": "Import Excel / CSV",
  "下载标准多表 .xlsx 导入模板（设备清单 / VLAN规划 / 端口映射）": "Download standard multi-sheet .xlsx import template (Devices / VLANs / Ports)",
  "表格导入预览（.xlsx 多工作表 / 多 CSV 批量）": "Table Import Preview (multi-sheet .xlsx / batch .csv)",
  "等待解析...": "Parsing...",
  "重新选择文件": "Choose Files Again",
  "取消": "Cancel",
  "确认以下识别结果后再写入：可对每个工作表手动切换归类（设备清单 / VLAN 规划 / 端口映射），带字段告警的行将被跳过并在下方标注。": "Review the recognized results before writing: you can switch the category of each worksheet manually (Devices / VLANs / Ports); rows with field warnings are skipped and marked below.",
  "新建槽位文件名，如 b3_import.xlsx.json": "New slot file name, e.g. b3_import.xlsx.json",
  "导入到新槽位": "Import to New Slot",
  "合并到当前方案": "Merge into Current Plan",
  "设备清单": "Devices",
  "VLAN 规划": "VLANs",
  "端口映射": "Ports",
  "未识别": "Unrecognized",
  "设备配置文本导入 / 导出 (.cfg / .txt)": "Device Config Import / Export (.cfg / .txt)",
  "支持导入本地配置文件作为 Diff 基线，或将当前采集 / 待下发命令脚本一键导出": "Import a local config file as Diff baseline, or export the collected device config / command script in one click",
  "导入设备配置文本（Diff 基线）": "Import Device Config (Diff Baseline)",
  "选择本地交换机配置文件，保存为基线快照并与最近快照自动生成 Diff 预览。": "Choose a local switch config file to save as a baseline snapshot and auto-generate a Diff preview against the latest snapshot.",
  "设备名称，如 CORE-SW1": "Device name, e.g. CORE-SW1",
  "选择 .cfg / .txt": "Choose .cfg / .txt",
  "导出当前设备配置 / 命令脚本": "Export Current Device Config / Command Script",
  "将最近采集的设备运行配置，或当前待下发 CLI 命令脚本导出为 .cfg / .txt（文件名自动带设备名与时间戳）。": "Export the latest collected running config or the current CLI command script as .cfg / .txt (file name includes device name and timestamp).",
  "设备名（可选）": "Device name (optional)",
  "导出当前采集配置": "Export Collected Config",
  "导出命令脚本": "Export Command Script",
  "个人设置脱敏迁移 (JSON)": "Portable Settings Migration (JSON)",
  "导出界面语言、主题、AI Base URL / 模型名与常用偏好；绝不包含真实 API Key、SSH 密码或私钥": "Export UI language, theme, AI Base URL / model name and preferences; never includes real API keys, SSH passwords or private keys",
  "导出便携设置": "Export Portable Settings",
  "导出便携设置 (.json)": "Export Portable Settings (.json)",
  "导出文件自动置空 / 省略所有密钥字段；导入到新环境后请手动补填 API Key。": "Exported files omit all key fields; enter your API key manually in the new environment.",
  "导入便携设置": "Import Portable Settings",
  "导入便携设置 (JSON)": "Import Portable Settings (JSON)",
  "选择便携设置 .json": "Choose Portable Settings .json",
  "导入时若文件中的密钥字段为空，将保留本地已有密钥，不会误覆盖。": "If a key field in the imported file is empty, existing local keys are kept and never overwritten.",
  "文件级提示：": "File-level warning: ",
  "字段告警：": "Field warnings: ",
  "归类：": "Category: ",
  "该工作表暂无可用记录，请手动选择归类后重新解析。": "No usable records in this worksheet; pick a category to re-parse.",
  "正在解析表格与识别编码...": "Parsing sheets and detecting encoding...",
  "识别结果为空，暂无可导入的记录（请检查归类或表头）": "No records to import (check category or headers)",
  "请先选择并解析导入文件": "Select and parse import files first",
  "请先打开一个方案槽位": "Open a plan slot first",
  "合并保存失败": "Failed to merge and save",
  "导入到新槽位失败": "Failed to import into new slot",
  "当前命令清单为空，无法导出": "Command list is empty; nothing to export",
  "尚未采集到设备运行配置，请先在「连接与摸底」执行只读摸底，或先完成一次预演/下发": "No running config collected yet; run a read-only discovery first or complete a dry run/apply",
  "读取文件失败": "Failed to read file",
  "导入失败": "Import failed",
  "导出失败": "Export failed",
  "已导出": "Exported",
  "基线已保存": "Baseline saved",
  "下载": "Download",
  "已下载标准导入模板": "Standard import template downloaded",
  "表格导入方案": "Table Import Plan",
  "解析导入文件失败": "Failed to parse import files",
  "请选择 .xlsx 或 .csv 文件": "Please select .xlsx or .csv files",
  "生成导入模板失败": "Failed to generate import template",
  "导入设备配置失败": "Failed to import device config",
  "命令脚本": "Command Script",
  "采集配置": "Collected Config",
  "尚未采集或填写可导出的设备配置，请先执行只读摸底": "No device config available to export; run a read-only discovery first",
  "导出设备配置失败": "Failed to export device config",
  "导出便携设置失败": "Failed to export portable settings",
  "导入便携设置失败": "Failed to import portable settings",
};
// 带插值的动态文案：[中文分段数组, 英文分段数组]；分段之间按顺序填入运行时变量。
const I18N_PATTERNS = [
  [["命令 '", "' 命中[", "]信号：", "（", "）"], ["Command '", "' matched [", "] signal: ", " (", ")"]],
  [["", " · ", " 台设备 · ", " 个 VLAN"], ["", " · ", " devices · ", " VLANs"]],
  [["命令: ", " (第 ", " 行) → ", ""], ["Command: ", " (line ", ") → ", ""]],
  [["[", "] 第 ", " 行：", ""], ["[", "] Line ", ": ", ""]],
  [["+", " 新增 / -", " 移除 / ", " 未变"], ["+", " added / -", " removed / ", " unchanged"]],
  [["命中写操作/危险词元 '", "'（词元 '", "'，命令 '", "'），已由只读护栏硬拦截"], ["Write/dangerous token '", "' matched (token '", "', command '", "'), hard-blocked by the read-only guard"]],
  [["已匹配视图规则 '", "'（", "）：", ""], ["Matched view rule '", "' (", "): ", ""]],
  [["已生效 ", " 项 · 建议动作 ", " 项"], ["", " effective · ", " suggested actions"]],
  [["只读探测回显明细（共 ", " 步", "）"], ["Read-only probe output (", " steps", ")"]],
  [["[生效规则提醒 · ", "] ", ""], ["[Activation rule reminder · ", "] ", ""]],
  [["", " · ", "（回车复制）"], ["", " · ", " (Enter to copy)"]],
  [["串口 · ", " @ ", ""], ["Serial · ", " @ ", ""]],
  [["已复制 ", " 命令：", ""], ["Copied ", " command: ", ""]],
  [["已匹配视图规则 '", "'（", "），仍需补全生效动作"], ["Matched view rule '", "' (", "); activation actions are still missing"]],
  [["未生效: ", "（", "）"], ["Not effective: ", " (", ")"]],
  [["已下发启用命令 ", " 但 after.cfg 接口 ", " 仍为 shutdown 状态"], ["Activation command ", " was sent, but interface ", " is still shutdown in after.cfg"]],
  [["接口 ", " 在 after.cfg 中仍为 shutdown 状态，缺少启用命令 ", ""], ["Interface ", " is still shutdown in after.cfg; missing activation command ", ""]],
  [["命令 '", "' 执行失败: ", ""], ["Command '", "' failed: ", ""]],
  [["自动激活命令 '", "' 执行失败: ", ""], ["Auto activation command '", "' failed: ", ""]],
  [["只读护栏拦截额外探测命令 '", "': ", ""], ["Read-only guard blocked extra probe command '", "': ", ""]],
  [["只读护栏拦截探测命令 '", "': ", ""], ["Read-only guard blocked probe command '", "': ", ""]],
  [["探测命令 '", "' 执行失败: ", ""], ["Probe command '", "' failed: ", ""]],
  [["只读护栏拦截体检命令 '", "': ", ""], ["Read-only guard blocked health check command '", "': ", ""]],
  [["体检命令 '", "' 执行失败: ", ""], ["Health check command '", "' failed: ", ""]],
  [["只读护栏拦截关闭分页命令 '", "': ", ""], ["Read-only guard blocked disable-paging command '", "': ", ""]],
  [["发现新版本 ", "，当前版本 ", ""], ["New version ", " available; current version ", ""]],
  [["", " 台设备 / ", " VLAN"], ["", " devices / ", " VLAN"]],
  [["规划方案：", " 台设备 / ", " VLAN"], ["", " devices / ", " VLAN"]],
  [["第 ", " 项 VLAN id (", ") 超出 1~4094 范围"], ["VLAN item ", ": id (", ") is outside 1-4094"]],
  [["AI 服务返回 HTTP ", ": ", ""], ["AI service returned HTTP ", ": ", ""]],
  [["已完成 ", " 步只读查询，但汇总诊断失败：", ""], ["Completed ", " read-only query steps, but diagnosis summary failed: ", ""]],
  [["写入交付包 ", " 失败: ", ""], ["Failed to write handover package ", ": ", ""]],
  [["防失联红线预审检出 ", " 项高危失联风险！\n强烈建议先按提示修正命令。确定仍要继续下发吗？"], ["Preflight detected ", " high-risk disconnect findings!\nFix the commands as suggested first. Continue applying anyway?"]],
  [["未发现覆盖 Trunk 原 VLAN、误关管理口/VLAN ", " 或删默认路由风险。"], ["No risk of overwriting Trunk VLANs, shutting down the management port/VLAN ", " or deleting the default route."]],
  [["已从", "带入下发区并完成防失联预审，请人工核对后再决定是否下发"], ["Carried from ", " into Safe Apply with preflight completed; review manually before applying"]],
  [["已将设备 ", " 的基础规划命令载入安全下发工作台"], ["Loaded basic plan commands for device ", " into the Safe Apply workbench"]],
  [["已填入「", "」预设，请按需填写 API Key"], ["Filled preset \"", "\"; enter your API Key as needed"]],
  [["查看全部下发执行日志（共 ", " 条）"], ["View full apply log (", " entries)"]],
  [["确定删除已保存的模型配置「", "」？"], ["Delete saved model profile \"", "\"?"]],
  [["归一化定位结果（命中 ", " 行）"], ["normalized lookup result (", " hits)"]],
  [["已将「", "」带入只读检查输入框"], ["Carried \"", "\" into the read-only check input"]],
  [["", " — A4 竣工验收单预览"], ["", " — A4 Acceptance Report Preview"]],
  [["目标品牌 CLI 草案（", "）"], ["Target vendor CLI draft (", ")"]],
  [["已切换当前激活模型为：", ""], ["Active model switched to: ", ""]],
  [["只读已执行 · ", " ms"], ["Read-only executed · ", " ms"]],
  [["已拦截 ", " 条非只读提议"], ["Blocked ", " non-read-only suggestions"]],
  [["确定删除方案槽位 ", " ？"], ["Delete plan slot ", " ?"]],
  [["检出 ", " 项配置未生效"], ["", " config items not effective"]],
  [["已追加建议生效命令：", ""], ["Appended suggested activation command: ", ""]],
  [["连接成功 · ", " ms"], ["Connected · ", " ms"]],
  [["排查轨迹（共 ", " 步）"], ["Troubleshooting trail (", " steps)"]],
  [["已在系统浏览器打开 ", ""], ["Opened in system browser: ", ""]],
  [["已添加到当前厂商：", ""], ["Added to current vendor: ", ""]],
  [["包含 ", " 个归档文件"], ["Contains ", " archive files"]],
  [["甲方交付包已生成：", ""], ["Client handover package generated: ", ""]],
  [["脱敏诊断包已生成：", ""], ["Sanitized diagnostic package generated: ", ""]],
  [["自定义加速前缀（", "）"], ["Custom mirror prefix (", ")"]],
  [["已保存密钥 (", ")"], ["Saved key (", ")"]],
  [["已保存并启用「", "」"], ["Saved and activated \"", "\""]],
  [["已删除模型配置 ", ""], ["Deleted model profile ", ""]],
  [["已复制保存命令：", ""], ["Copied save command: ", ""]],
  [["已导入方案槽位 ", ""], ["Imported plan slot ", ""]],
  [["离线演示 · ", ""], ["Offline demo · ", ""]],
  [["正在执行", "..."], ["Running ", "..."]],
  [["当前激活模型：", ""], ["Active model: ", ""]],
  [["", " 个 VLAN"], ["", " VLANs"]],
  [["", " · 保存配置"], ["", " · Save Config"]],
  [["已创建并打开 ", ""], ["Created and opened ", ""]],
  [["已复制命令：", ""], ["Copied command: ", ""]],
  [["已更新 · ", ""], ["Updated · ", ""]],
  [["端口/上联：", ""], ["Ports/uplinks: ", ""]],
  [["当前版本：v", ""], ["Current version: v", ""]],
  [["已保存方案 ", ""], ["Saved plan ", ""]],
  [["第 ", " 行："], ["Line ", ": "]],
  [["只读执行：", ""], ["Read-only run: ", ""]],
  [["命中命令：", ""], ["Matched command: ", ""]],
  [["安全建议：", ""], ["Safety suggestion: ", ""]],
  [["风险说明：", ""], ["Risk details: ", ""]],
  [["规划草案：", ""], ["Draft plan: ", ""]],
  [["拦截原因：", ""], ["Block reason: ", ""]],
  [["最终诊断：", ""], ["Final diagnosis: ", ""]],
  [["可能根因：", ""], ["Possible causes: ", ""]],
  [["后续建议：", ""], ["Next steps: ", ""]],
  [["诊断结论：", ""], ["Diagnosis: ", ""]],
  [["迁移说明：", ""], ["Migration notes: ", ""]],
  [["当前策略：", ""], ["Current policy: ", ""]],
  [["", " 台设备"], ["", " devices"]],
  [["", " 条链路"], ["", " links"]],
  [["已删除 ", ""], ["Deleted ", ""]],
  [["回复：", ""], ["Reply: ", ""]],
  [["步骤 ", ""], ["Step ", ""]],
  [["目的：", ""], ["Purpose: ", ""]],
  [["第 ", " 步"], ["Step ", ""]],
  [["第 ", " 行"], ["Line ", ""]],
  [["（共 ", " 步）"], ["(", " steps)"]],
  [["（共 ", " 条）"], ["(", " entries)"]],
  [["[未生效告警] ", ""], ["[Not effective] ", ""]],
  [["设备级 ", " 动作待补发"], ["Device-level ", " action pending"]],
  [["最终提示符 ", " 仍含未提交标记 [*...]，配置可能未提交生效"], ["Final prompt ", " still shows an uncommitted marker [*...]; the configuration may not be committed yet"]],
  [["未找到品牌方言: ", ""], ["Vendor dialect not found: ", ""]],
  [["当前已是最新版本（", "）"], ["Already up to date (", ")"]],
  [["共 ", " 条"], ["", " entries"]],
  [["共 ", " 步"], ["", " steps"]],
  [["未找到指定 AI 配置: ", ""], ["AI profile not found: ", ""]],
  [["未找到要删除的 AI 配置: ", ""], ["AI profile to delete not found: ", ""]],
  [["不支持的 action: ", ""], ["Unsupported action: ", ""]],
  [["第 ", " 项 VLAN 缺少合法数字 id"], ["VLAN item ", ": missing valid numeric id"]],
  [["规划方案：", ""], ["Plan: ", ""]],
  [["当前系统未检测到 WebView2 Runtime，已自动切换为纯浏览器兼容模式（", "），全部功能可正常使用。"], ["WebView2 Runtime was not detected; switched to pure-browser compatibility mode (", "). All features work normally."]],
  [["抓取改前运行配置 before.cfg 失败: ", ""], ["Failed to fetch before running config before.cfg: ", ""]],
  [["抓取改后运行配置 after.cfg 失败: ", ""], ["Failed to fetch after running config after.cfg: ", ""]],
  [["检测到命令拼接或换行注入字符 '", "'，已硬拦截"], ["Command chaining/newline injection character '", "' detected and hard-blocked"]],
  [["命令 '", "' 无法解析出有效词元，已拦截"], ["Command '", "' has no valid tokens and was blocked"]],
  [["命令 '", "' 不在只读白名单内（仅允许 ? / help / display / show / 临时关分页命令）"], ["Command '", "' is not in the read-only allowlist (only ? / help / display / show / temporary paging-off commands)"]],
  [["不支持的体检分类: ", ""], ["Unsupported health check category: ", ""]],
  [["回显命中通用告警/未生效关键词 '", "'"], ["Output matched generic warning/not-effective keyword '", "'"]],
  [["不支持的传输层类型: ", ""], ["Unsupported transport type: ", ""]],
  [["串口探测任务失败: ", ""], ["Serial probe task failed: ", ""]],
  [["序列化探测结果失败: ", ""], ["Failed to serialize probe result: ", ""]],
  [["序列化下发报告失败: ", ""], ["Failed to serialize apply report: ", ""]],
  [["序列化体检报告失败: ", ""], ["Failed to serialize health check report: ", ""]],
  [["序列化 Diff 结果失败: ", ""], ["Failed to serialize Diff result: ", ""]],
  [["序列化预检结果失败: ", ""], ["Failed to serialize preflight result: ", ""]],
  [["读取下载文件失败: ", ""], ["Failed to read download file: ", ""]],
  [["创建配置目录失败: ", ""], ["Failed to create config directory: ", ""]],
  [["序列化 AI 配置失败: ", ""], ["Failed to serialize AI config: ", ""]],
  [["写入 config.toml 失败: ", ""], ["Failed to write config.toml: ", ""]],
  [["初始化 HTTP 客户端失败: ", ""], ["Failed to initialize HTTP client: ", ""]],
  [["请求 AI 服务失败: ", ""], ["AI service request failed: ", ""]],
  [["无法解析 AI 响应内容: ", ""], ["Failed to parse AI response content: ", ""]],
  [["规划 JSON 结构校验未通过: ", ""], ["Plan JSON schema validation failed: ", ""]],
  [["已完成 ", " 步只读排查。"], ["Completed ", " read-only troubleshooting steps."]],
  [["命令执行失败: ", ""], ["Command execution failed: ", ""]],
  [["读取项目规划失败: ", ""], ["Failed to read project plan: ", ""]],
  [["创建交付包输出目录失败: ", ""], ["Failed to create handover output directory: ", ""]],
  [["序列化规划失败: ", ""], ["Failed to serialize plan: ", ""]],
  [["拉起系统浏览器失败: ", ""], ["Failed to launch system browser: ", ""]],
  [["发现新版本 ", ""], ["New version available: ", ""]],
  [["（当前/历史提示符命中 when_prompt_regex）"], [" (current/history prompt matched when_prompt_regex)"]],
  [["当前/历史提示符命中 when_prompt_regex"], ["current/history prompt matched when_prompt_regex"]],
  [["识别到 ", " 个工作表 / ", " 条记录"], ["Recognized ", " sheets / ", " records"]],
  [["", " 条记录"], ["", " records"]],
  [["已导出 ", ""], ["Exported ", ""]],
  [["已导入到新槽位 ", "（", " 台设备 / ", " 个 VLAN）"], ["Imported to new slot ", " (", " devices / ", " VLANs)"]],
  [["已合并到当前方案：新增 ", " 台设备 / ", " 个 VLAN"], ["Merged into current plan: added ", " devices / ", " VLANs"]],
  [["已导入设备配置基线 ", ""], ["Imported device config baseline ", ""]],
  [["已导出脱敏便携设置 ", ""], ["Exported sanitized portable settings ", ""]],
  [["", " · ", " 个模型配置 · 已脱敏"], ["", " · ", " model profiles · sanitized"]],
];


function detectInitialLang() {
  try {
    const saved = localStorage.getItem(I18N_LANG_KEY);
    if (saved === "zh-CN" || saved === "en") return saved;
  } catch {}
  const nav = String((navigator && navigator.languages && navigator.languages[0]) || (navigator && navigator.language) || "").toLowerCase();
  return nav.startsWith("zh") ? "zh-CN" : "en";
}

state.lang = detectInitialLang();

function isEn() {
  return state.lang === "en";
}

function hasCjk(str) {
  return /[\u3400-\u9fff]/.test(str);
}

function t(zh, en) {
  return isEn() ? en : zh;
}

// 动态文案模式匹配：将含插值的字符串按占位符拆段，命中规则时返回英文分段，否则返回 null。
function matchPatternEn(text) {
  if (!isEn()) return null;
  return matchPatternEnForced(text);
}

function matchPatternEnForced(text) {
  if (typeof text !== "string" || !hasCjk(text)) return null;
  for (const [zhSegs, enSegs] of I18N_PATTERNS) {
    if (zhSegs.length < 2 || enSegs.length !== zhSegs.length) continue;
    const first = zhSegs[0];
    const last = zhSegs[zhSegs.length - 1];
    if (first && !text.startsWith(first)) continue;
    if (last && !text.endsWith(last)) continue;
    let rest = text.slice(first.length, last ? text.length - last.length : text.length);
    if (rest.length < 0) continue;
    const parts = [];
    let ok = true;
    for (let i = 1; i < zhSegs.length - 1; i++) {
      const sep = zhSegs[i];
      const idx = rest.indexOf(sep);
      if (idx < 0) { ok = false; break; }
      parts.push(rest.slice(0, idx));
      rest = rest.slice(idx + sep.length);
    }
    if (!ok) continue;
    parts.push(rest);
    let out = enSegs[0];
    for (let i = 0; i < parts.length; i++) {
      out += translateCore(parts[i]) + enSegs[i + 1];
    }
    return out;
  }
  return null;
}

function translateText(text) {
  if (!isEn() || typeof text !== "string") return text;
  return translateTextEn(text);
}

// 无视当前界面语言，始终按英文字典翻译（供 Ctrl+K 中英文关键词双向检索使用）。
function translateTextEn(text) {
  if (typeof text !== "string") return text;
  const trimmed = text.trim();
  if (!trimmed || !hasCjk(trimmed)) return text;
  if (Object.prototype.hasOwnProperty.call(I18N_EN, trimmed)) return I18N_EN[trimmed];
  const pat = matchPatternEnForced(trimmed);
  if (pat) return pat;
  return text;
}

// 保留首尾空白，仅翻译核心文本。
function translateCore(raw) {
  if (!raw || !hasCjk(raw)) return raw;
  const lead = raw.match(/^\s*/)[0];
  const tail = raw.match(/\s*$/)[0];
  const core = raw.slice(lead.length, raw.length - tail.length);
  let out = core;
  if (Object.prototype.hasOwnProperty.call(I18N_EN, core)) out = I18N_EN[core];
  else {
    const pat = matchPatternEn(core);
    if (pat) out = pat;
  }
  return lead + out + tail;
}

// 仅改写文本节点与可见属性（title / placeholder / aria-label），跳过代码块与编辑框；
// 原文记录在 WeakMap 中，切回中文时可无损恢复（含动态渲染的节点）。
const I18N_SKIP_TAGS = new Set(["CODE", "PRE", "SCRIPT", "STYLE", "TEXTAREA"]);
const I18N_ATTRS = ["title", "placeholder", "aria-label"];
const i18nTextState = new WeakMap();
const i18nAttrState = new WeakMap();
let i18nObserver = null;
let i18nBusy = false;

function isSkippedByTag(node) {
  let p = node.parentElement;
  while (p) {
    if (I18N_SKIP_TAGS.has(p.tagName)) return true;
    p = p.parentElement;
  }
  return false;
}

// 记录节点上次被我们写入的值（applied）与其中文原文（orig）。
// 若当前值与 applied 相同，说明不是外部代码重写，可继续用 orig 还原；否则视为外部新写入，重置 orig。
function syncTextNode(node) {
  if (isSkippedByTag(node)) return;
  const cur = node.nodeValue;
  let st = i18nTextState.get(node);
  if (!st || cur !== st.applied) {
    st = { orig: cur, applied: cur };
    i18nTextState.set(node, st);
  }
  const want = isEn() ? translateCore(st.orig) : st.orig;
  if (cur !== want) {
    i18nBusy = true;
    try { node.nodeValue = want; } finally { i18nBusy = false; }
  }
  st.applied = want;
}

function syncAttr(el, attr) {
  const cur = el.getAttribute(attr);
  if (cur === null) return;
  let st = i18nAttrState.get(el);
  if (!st) {
    st = {};
    i18nAttrState.set(el, st);
  }
  let rec = st[attr];
  if (!rec || cur !== rec.applied) {
    rec = { orig: cur, applied: cur };
    st[attr] = rec;
  }
  const want = isEn() ? translateCore(rec.orig) : rec.orig;
  if (cur !== want) {
    i18nBusy = true;
    try { el.setAttribute(attr, want); } finally { i18nBusy = false; }
  }
  rec.applied = want;
}

function translateNode(root) {
  if (!root || i18nBusy) return;
  if (root.nodeType === 3) {
    syncTextNode(root);
    return;
  }
  if (root.nodeType !== 1 && root.nodeType !== 9 && root.nodeType !== 11) return;

  const els = [];
  if (root.nodeType === 1) els.push(root);
  if (root.querySelectorAll) root.querySelectorAll("*").forEach((el) => els.push(el));
  els.forEach((el) => {
    I18N_ATTRS.forEach((attr) => {
      if (el.hasAttribute(attr)) syncAttr(el, attr);
    });
  });

  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode(node) {
      return isSkippedByTag(node) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT;
    },
  });
  const nodes = [];
  while (walker.nextNode()) nodes.push(walker.currentNode);
  nodes.forEach(syncTextNode);
}

// 英文模式下用 MutationObserver 自动翻译后续 innerHTML / textContent 渲染出的新文案。
function startI18nObserver() {
  if (i18nObserver || !document.body || typeof MutationObserver === "undefined") return;
  i18nObserver = new MutationObserver((muts) => {
    if (!isEn() || i18nBusy) return;
    muts.forEach((m) => {
      if (m.type === "childList") {
        m.addedNodes.forEach((n) => { if (n.isConnected) translateNode(n); });
      } else if (m.type === "characterData") {
        translateNode(m.target);
      } else if (m.type === "attributes") {
        translateNode(m.target);
      }
    });
  });
  i18nObserver.observe(document.body, {
    childList: true,
    subtree: true,
    characterData: true,
    attributes: true,
    attributeFilter: I18N_ATTRS,
  });
}

function stopI18nObserver() {
  if (i18nObserver) {
    i18nObserver.disconnect();
    i18nObserver = null;
  }
}

function applyLanguage(lang, persist = true) {
  const target = lang === "en" ? "en" : "zh-CN";
  state.lang = target;
  if (persist) {
    try { localStorage.setItem(I18N_LANG_KEY, target); } catch {}
  }
  document.documentElement.lang = target;
  document.title = t("SwitchKit v2 — 现场多品牌交换机调试工作台", "SwitchKit v2 — Field Multi-Vendor Switch Debugging Workbench");
  document.querySelectorAll("[data-lang-pref]").forEach((btn) => {
    const active = btn.dataset.langPref === (target === "en" ? "en" : "zh");
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-pressed", active ? "true" : "false");
  });
  if (target === "en") startI18nObserver();
  else stopI18nObserver();
  translateNode(document.body);
  rerenderForLanguage();
}

function rerenderForLanguage() {
  try { refreshConnSummaryPill(); } catch {}
  try {
    // 语言切换重载厂商下拉时保留用户当前选择
    const vendorSelectIds = ["hcVendorSelect", "applyVendorSelect", "diagVendorSelect", "transSourceVendor", "transTargetVendor", "aiPlanVendorSelect"];
    const savedVendors = {};
    vendorSelectIds.forEach((id) => { const el = document.getElementById(id); if (el) savedVendors[id] = el.value; });
    loadVendors().then(() => {
      vendorSelectIds.forEach((id) => {
        const el = document.getElementById(id);
        if (el && savedVendors[id] && [...el.options].some((o) => o.value === savedVendors[id])) el.value = savedVendors[id];
      });
    }).catch(() => {});
  } catch {}
  try { renderSnippetsBar(); } catch {}
  try { renderSlotsStrip(); } catch {}
  try {
    // 保留 AI 表单里尚未保存的输入，避免切换语言时被 renderAiSettings 重置
    const aiIds = ["aiIdInput", "aiNameInput", "aiProviderInput", "aiBaseUrlInput", "aiModelInput", "aiTimeoutInput", "aiKeyInput"];
    const saved = {};
    aiIds.forEach((id) => { const el = document.getElementById(id); if (el) saved[id] = el.value; });
    const clearEl = document.getElementById("aiClearKeyCheck");
    const allowEl = document.getElementById("aiAllowEmptyKeyCheck");
    const savedChecks = { clear: clearEl?.checked, allow: allowEl?.checked };
    renderAiSettings();
    aiIds.forEach((id) => { const el = document.getElementById(id); if (el && saved[id] !== undefined) el.value = saved[id]; });
    if (clearEl && savedChecks.clear !== undefined) clearEl.checked = savedChecks.clear;
    if (allowEl && savedChecks.allow !== undefined) allowEl.checked = savedChecks.allow;
  } catch {}
  try { renderUpdateSettingsHint(); } catch {}
  try { refreshHandoverReadyStatus(); } catch {}
  try { if (state.slots && state.slots.length) syncHandoverPlanSelect(); } catch {}
  // 已生成的 A4 验收单按新语言重新生成（含 iframe 内报告）
  if (state.lastHandoverHtml) {
    try { previewHandoverReport(false); } catch {}
  }
  // 模式徽章与兼容提示由 loadHealth 渲染；语言切换时重载一次
  try { loadHealth(); } catch {}
  try {
    if (state.activePlanFile) {
      const badge = document.getElementById("activePlanBadge");
      if (badge) badge.textContent = state.activePlanIsExample ? t("示例保护（可改不可删）", "Example protected (editable, not deletable)") : t("可读写项目", "Read/write project");
    }
  } catch {}
  if (isEn()) {
    // 重新渲染后立即翻译，避免闪烁
    try { translateNode(document.body); } catch {}
  }
}

const rawLogStore = new Map();
let rawLogSeq = 1;

const LOG_HIGHLIGHT_RE =
  /(\b(?:err-disabled|shutdown|error|failed|fail|deny|down|err)\b)|(\b(?:warning|warn|blocking|blocked|block)\b)|(\b(?:established|passed|pass|up|ok)\b)|(\b(?:\d{1,3}\.){3}\d{1,3}\b)|(\b(?:vlanif|gigabitethernet|tengigabitethernet|fastethernet|ethernet|xge|10ge|ge|gi|fa|te|eth)\s*\d+(?:\/\d+)*(?:\.\d+)?\b)|(\bvlan\s+\d{1,4}\b)/gi;

function formatHighlightedLog(rawText) {
  const escaped = esc(rawText);
  return escaped.replace(LOG_HIGHLIGHT_RE, (m, gErr, gWarn, gOk, gIp, gPort, gVlan) => {
    if (gErr) return `<span class="hl-err">${m}</span>`;
    if (gWarn) return `<span class="hl-warn">${m}</span>`;
    if (gOk) return `<span class="hl-ok">${m}</span>`;
    if (gIp) return `<span class="hl-ip">${m}</span>`;
    if (gPort) return `<span class="hl-port">${m}</span>`;
    if (gVlan) return `<span class="hl-vlan">${m}</span>`;
    return m;
  });
}

function renderLogPreBlock(rawText) {
  const text = String(rawText ?? "");
  const id = `log-${rawLogSeq++}`;
  rawLogStore.set(id, text);
  if (rawLogStore.size > 300) {
    const oldest = rawLogStore.keys().next().value;
    rawLogStore.delete(oldest);
  }
  const content = state.logHighlight ? formatHighlightedLog(text) : esc(text);
  const toggleLabel = state.logHighlight ? "纯文本" : "高亮";
  return `
    <div class="log-block">
      <div class="log-toolbar">
        <button class="btn btn-xs" type="button" data-log-toggle="${id}">${toggleLabel}</button>
        <button class="btn btn-xs" type="button" data-log-copy="${id}">复制原文</button>
      </div>
      <pre class="cli-pre" data-log-id="${id}">${content}</pre>
    </div>
  `;
}

function applyLogHighlightMode(enabled) {
  state.logHighlight = !!enabled;
  try {
    localStorage.setItem("switchkit_v2_log_highlight", state.logHighlight ? "1" : "0");
  } catch {}
  document.querySelectorAll("pre.cli-pre[data-log-id]").forEach((pre) => {
    const id = pre.dataset.logId;
    const raw = rawLogStore.get(id);
    if (raw == null) return;
    pre.innerHTML = state.logHighlight ? formatHighlightedLog(raw) : esc(raw);
  });
  document.querySelectorAll("[data-log-toggle]").forEach((btn) => {
    btn.textContent = state.logHighlight ? "纯文本" : "高亮";
  });
}

async function copyPlainText(text, okMsg = "已复制纯文本到剪贴板") {
  const str = String(text ?? "");
  try {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(str);
    } else {
      const ta = document.createElement("textarea");
      ta.value = str;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      document.execCommand("copy");
      ta.remove();
    }
    toast(okMsg);
  } catch (e) {
    toast("复制失败：" + e.message, true);
  }
}

document.addEventListener("click", (e) => {
  const toggleBtn = e.target.closest?.("[data-log-toggle]");
  if (toggleBtn) {
    applyLogHighlightMode(!state.logHighlight);
    return;
  }
  const copyBtn = e.target.closest?.("[data-log-copy]");
  if (copyBtn) {
    const raw = rawLogStore.get(copyBtn.dataset.logCopy) ?? "";
    copyPlainText(raw, "已复制原始纯文本");
  }
});

/* ==================== 快捷排查命令片段（8 厂商 x 5+ 高频只读场景 + 本地自定义） ==================== */
const CUSTOM_SNIPPETS_KEY = "switchkit_v2_custom_snippets";
const BUILTIN_SNIPPETS = {
  huawei_vrp: [
    { label: "查接口状态", command: "display interface brief" },
    { label: "查光模块功率", command: "display transceiver verbose" },
    { label: "查 MAC / ARP", command: "display mac-address" },
    { label: "查生成树 / 环路", command: "display stp brief" },
    { label: "查 CPU / 内存", command: "display cpu-usage" },
  ],
  h3c_comware: [
    { label: "查接口状态", command: "display interface brief" },
    { label: "查光模块功率", command: "display transceiver diagnosis interface" },
    { label: "查 MAC / ARP", command: "display mac-address" },
    { label: "查生成树 / 环路", command: "display stp brief" },
    { label: "查 CPU / 内存", command: "display cpu-usage" },
  ],
  cisco_ios: [
    { label: "查接口状态", command: "show interfaces status" },
    { label: "查光模块功率", command: "show interfaces transceiver detail" },
    { label: "查 MAC / ARP", command: "show mac address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree summary" },
    { label: "查 CPU / 内存", command: "show processes cpu sorted" },
  ],
  ruijie_os: [
    { label: "查接口状态", command: "show interfaces status" },
    { label: "查光模块功率", command: "show interfaces transceiver" },
    { label: "查 MAC / ARP", command: "show mac-address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree summary" },
    { label: "查 CPU / 内存", command: "show cpu" },
  ],
  tplink_jetstream: [
    { label: "查接口状态", command: "show interface status" },
    { label: "查光模块功率", command: "show fiber-module ddm" },
    { label: "查 MAC / ARP", command: "show mac address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree active" },
    { label: "查 CPU / 内存", command: "show system-info" },
  ],
  zte_ros: [
    { label: "查接口状态", command: "show interface brief" },
    { label: "查光模块功率", command: "show optical-module info" },
    { label: "查 MAC / ARP", command: "show mac" },
    { label: "查生成树 / 环路", command: "show spanning-tree" },
    { label: "查 CPU / 内存", command: "show processor" },
  ],
  maipu_os: [
    { label: "查接口状态", command: "show interface brief" },
    { label: "查光模块功率", command: "show interface transceiver" },
    { label: "查 MAC / ARP", command: "show mac-address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree brief" },
    { label: "查 CPU / 内存", command: "show cpu" },
  ],
  generic_cli: [
    { label: "查接口状态", command: "show interface brief" },
    { label: "查光模块功率", command: "show transceiver" },
    { label: "查 MAC / ARP", command: "show mac address-table" },
    { label: "查生成树 / 环路", command: "show spanning-tree" },
    { label: "查 CPU / 内存", command: "show version" },
  ],
};

function loadCustomSnippets() {
  try {
    const raw = JSON.parse(localStorage.getItem(CUSTOM_SNIPPETS_KEY) || "{}");
    return raw && typeof raw === "object" ? raw : {};
  } catch {
    return {};
  }
}

function saveCustomSnippets(map) {
  try {
    localStorage.setItem(CUSTOM_SNIPPETS_KEY, JSON.stringify(map));
  } catch {}
}

function getSnippetsForVendor(vendorId) {
  const vid = vendorId && BUILTIN_SNIPPETS[vendorId] ? vendorId : "huawei_vrp";
  const builtins = (BUILTIN_SNIPPETS[vid] || []).map((item) => ({ ...item, custom: false }));
  const customMap = loadCustomSnippets();
  const customs = (Array.isArray(customMap[vid]) ? customMap[vid] : []).map((item, idx) => ({
    ...item,
    custom: true,
    customIdx: idx,
  }));
  return [...builtins, ...customs];
}

function renderSnippetsBar() {
  const grid = document.getElementById("snippetsGrid");
  const badge = document.getElementById("snippetsVendorBadge");
  if (!grid || !badge) return;
  const vendorId = document.getElementById("hcVendorSelect")?.value || "huawei_vrp";
  const vendorObj = state.vendors.find((v) => v.id === vendorId);
  badge.textContent = vendorObj ? vendorObj.name : vendorId;

  const list = getSnippetsForVendor(vendorId);
  grid.innerHTML = list
    .map(
      (item, idx) => `
      <div class="snippet-chip">
        <div class="snippet-top">
          <strong>${esc(translateText(item.label))}</strong>
          ${item.custom ? `<span class="tag tag-ok">自定义</span>` : ""}
        </div>
        <div class="snippet-cmd">${esc(item.command)}</div>
        <div class="snippet-actions">
          <button class="btn btn-xs btn-primary" type="button" data-snip-use="${idx}">带入只读检查</button>
          <button class="btn btn-xs" type="button" data-snip-copy="${idx}">复制</button>
          ${item.custom ? `<button class="btn btn-xs btn-danger" type="button" data-snip-del="${item.customIdx}">删除</button>` : ""}
        </div>
      </div>`
    )
    .join("");

  grid.querySelectorAll("[data-snip-use]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const item = list[Number(btn.dataset.snipUse)];
      if (!item) return;
      const input = document.getElementById("discoverExtraCmds");
      if (input) {
        input.value = item.command;
      }
      switchView("connect");
      toast(`已将「${item.label}」带入只读检查输入框`);
    });
  });
  grid.querySelectorAll("[data-snip-copy]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const item = list[Number(btn.dataset.snipCopy)];
      if (item) copyPlainText(item.command, `已复制命令：${item.command}`);
    });
  });
  grid.querySelectorAll("[data-snip-del]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const delIdx = Number(btn.dataset.snipDel);
      const map = loadCustomSnippets();
      if (!Array.isArray(map[vendorId])) return;
      map[vendorId].splice(delIdx, 1);
      saveCustomSnippets(map);
      renderSnippetsBar();
      toast("已删除自定义片段");
    });
  });
}

function addCustomSnippet() {
  const vendorId = document.getElementById("hcVendorSelect")?.value || "huawei_vrp";
  const label = document.getElementById("newSnippetLabel").value.trim();
  const command = document.getElementById("newSnippetCmd").value.trim();
  if (!label || !command) {
    toast("请填写片段名称和只读命令", true);
    return;
  }
  const map = loadCustomSnippets();
  if (!Array.isArray(map[vendorId])) map[vendorId] = [];
  map[vendorId].push({ label, command });
  saveCustomSnippets(map);
  document.getElementById("newSnippetLabel").value = "";
  document.getElementById("newSnippetCmd").value = "";
  renderSnippetsBar();
  toast(`已添加到当前厂商：${label}`);
}

function esc(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

let toastTimer = null;
function toast(msg, isError = false) {
  const el = document.getElementById("globalToast");
  el.textContent = translateText(msg);
  el.className = "toast-bar " + (isError ? "toast-err" : "toast-ok");
  if (toastTimer) clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.add("hidden"), 5200);
}

function injectLangIntoBody(options) {
  if (!options || !options.body || typeof options.body !== "string") return options;
  const method = String(options.method || "GET").toUpperCase();
  if (!["POST", "PUT", "PATCH"].includes(method)) return options;
  try {
    const obj = JSON.parse(options.body);
    if (obj && typeof obj === "object" && !Array.isArray(obj) && !("lang" in obj)) {
      return { ...options, body: JSON.stringify({ ...obj, lang: state.lang }) };
    }
  } catch {}
  return options;
}

async function api(url, options = {}) {
  const opts = injectLangIntoBody(options);
  const resp = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...opts,
  });
  const text = await resp.text();
  try {
    return JSON.parse(text);
  } catch {
    return { ok: resp.ok, error: text || `HTTP ${resp.status}` };
  }
}

/* ==================== 1. 三态主题（默认跟随系统 prefers-color-scheme） ==================== */
const darkMedia = window.matchMedia("(prefers-color-scheme: dark)");

function resolveEffectiveTheme(pref) {
  if (pref === "light" || pref === "dark") return pref;
  return darkMedia.matches ? "dark" : "light";
}

function setThemePreference(pref) {
  const validPref = ["system", "light", "dark"].includes(pref) ? pref : "system";
  localStorage.setItem("switchkit_v2_theme_pref", validPref);
  document.documentElement.setAttribute("data-theme", resolveEffectiveTheme(validPref));
  document.querySelectorAll(".seg-btn[data-theme-pref]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.themePref === validPref);
  });
}

darkMedia.addEventListener("change", () => {
  const pref = localStorage.getItem("switchkit_v2_theme_pref") || "system";
  if (pref === "system") {
    document.documentElement.setAttribute("data-theme", resolveEffectiveTheme("system"));
  }
});

/* ==================== 2. 左侧导航与全局通道参数组装 ==================== */
function switchView(viewId) {
  document.querySelectorAll(".nav-item[data-view]").forEach((b) => {
    b.classList.toggle("active", b.dataset.view === viewId);
  });
  document.querySelectorAll(".view-pane").forEach((p) => {
    p.classList.toggle("active", p.id === `view-${viewId}`);
  });
  if (viewId === "handover") {
    refreshHandoverReadyStatus();
    if (!state.lastHandoverHtml) {
      previewHandoverReport(false);
    }
  }
}

function buildTransportPayload() {
  if (state.transportKind === "serial") {
    const port_name = document.getElementById("serialPortSelect").value;
    const baud = Number(document.getElementById("serialBaudSelect").value) || 9600;
    const timeout_ms = Number(document.getElementById("serialTimeoutInput").value) || 4000;
    const autoBaud = document.getElementById("serialAutoBaudCheck").checked;
    return {
      transport: "serial",
      mock: false,
      port_name,
      baud,
      bauds: autoBaud ? [9600, 115200, 38400, 57600] : [baud],
      timeout_ms,
    };
  }
  if (state.transportKind === "ssh") {
    return {
      transport: "ssh",
      mock: false,
      host: document.getElementById("sshHostInput").value.trim(),
      port: Number(document.getElementById("sshPortInput").value) || 22,
      username: document.getElementById("sshUserInput").value.trim(),
      password: document.getElementById("sshPassInput").value,
      timeout_ms: 8000,
    };
  }
  const scenario = document.getElementById("mockScenarioSelect").value || "huawei_two_phase";
  return {
    transport: "mock",
    mock: true,
    mock_scenario: scenario,
  };
}

function refreshConnSummaryPill() {
  const dot = document.getElementById("connDot");
  const txt = document.getElementById("connSummaryText");
  if (state.transportKind === "serial") {
    const p = document.getElementById("serialPortSelect").value || "未选串口";
    const b = document.getElementById("serialBaudSelect").value;
    dot.className = "dot dot-live";
    txt.textContent = `串口 · ${p} @ ${b}`;
  } else if (state.transportKind === "ssh") {
    const h = document.getElementById("sshHostInput").value.trim() || "未填主机";
    dot.className = "dot dot-live";
    txt.textContent = `SSH · ${h}`;
  } else {
    const sc = document.getElementById("mockScenarioSelect").value;
    const scLabels = {
      huawei_two_phase: "华为两阶段",
      cisco_missing_activation: "思科未生效",
      unknown_cold_switch: "冷门工业机",
    };
    dot.className = "dot dot-mock";
    txt.textContent = `离线演示 · ${scLabels[sc] || sc}`;
  }
}

function setTransportKind(kind) {
  state.transportKind = kind;
  document.querySelectorAll("#transportKindTabs .sub-tab").forEach((b) => {
    b.classList.toggle("active", b.dataset.transport === kind);
  });
  document.querySelectorAll(".transport-form").forEach((f) => {
    f.classList.toggle("active", f.id === `tf-${kind}`);
  });
  refreshConnSummaryPill();
}

/* ==================== 3. 健康状态与 8 品牌方言 ==================== */
async function loadHealth() {
  const h = await api("/api/health");
  document.getElementById("modeBadge").textContent = h.mode === "desktop" ? t("桌面模式", "Desktop mode") : t("浏览器模式", "Browser mode");
  document.getElementById("railVersion").textContent = h.version ? `v${h.version}` : "v2.0";
  document.getElementById("railPlansCount").textContent = String(h.plans_count ?? 0);
  document.getElementById("railVendorsCount").textContent = String(h.vendors_count ?? 0);
  document.getElementById("railDataDir").textContent = h.data_dir || "";

  const banner = document.getElementById("compatBanner");
  if (h.compat_mode || h.compat_notice) {
    banner.classList.remove("hidden");
    if (h.compat_notice) {
      document.getElementById("compatNoticeText").textContent = translateText(h.compat_notice);
    }
  } else {
    banner.classList.add("hidden");
  }
}

async function loadVendors() {
  const res = await api("/api/vendors");
  state.vendors = res.vendors || [];
  const optsHtml = state.vendors
    .map((v) => `<option value="${esc(v.id)}">${esc(translateText(v.name))} (${esc(v.id)})</option>`)
    .join("");

  [
    "hcVendorSelect",
    "applyVendorSelect",
    "diagVendorSelect",
    "transSourceVendor",
    "transTargetVendor",
    "aiPlanVendorSelect",
  ].forEach(
    (id, idx) => {
      const el = document.getElementById(id);
      if (!el) return;
      el.innerHTML = optsHtml;
      if (idx === 3 && state.vendors.some((v) => v.id === "cisco_ios")) el.value = "cisco_ios";
      if (idx === 4 && state.vendors.some((v) => v.id === "huawei_vrp")) el.value = "huawei_vrp";
      if (idx === 5 && state.vendors.some((v) => v.id === "huawei_vrp")) el.value = "huawei_vrp";
    }
  );
  renderSnippetsBar();

  const grid = document.getElementById("vendorsCardsGrid");
  grid.innerHTML = state.vendors
    .map((v) => {
      const ap = v.activation_policy || {};
      const acts = (ap.device_actions || []).map((a) => `<code>${esc(a.command)}</code>`).join(" ");
      const rules = (ap.view_rules || [])
        .map((r) => `${esc(r.scope)}→${(r.required_actions || []).map((c) => `<code>${esc(c)}</code>`).join("/")}`)
        .join("；");
      return `
        <div class="vendor-item">
          <div class="slot-top">
            <span>${esc(translateText(v.name))}</span>
            <span class="tag ${ap.two_phase_commit ? "tag-warn" : "tag-ok"}">${ap.two_phase_commit ? t("两阶段提交", "Two-phase commit") : t("常规生效", "Standard activation")}</span>
          </div>
          <div class="muted mono">${esc(v.id)} · baud=${esc(v.default_baud)} · family=${esc(v.cli_family)}</div>
          <div class="mt-6">${esc(ap.summary || "")}</div>
          <div class="mt-6"><strong>设备动作：</strong>${acts || "-"}</div>
          <div><strong>视图规则：</strong>${rules || "-"}</div>
        </div>
      `;
    })
    .join("");
}

/* ==================== 4. 视图 1：方案与槽位管理 ==================== */
function renderSlotsStrip() {
  const grid = document.getElementById("slotsGrid");
  if (!state.slots.length) {
    grid.innerHTML = `<div class="empty-box">暂无规划槽位，请点击右上角新建或拖入 .json 规划文件。</div>`;
    return;
  }
  grid.innerHTML = state.slots
    .map((s) => {
      const active = s.file === state.activePlanFile ? "slot-card active" : "slot-card";
      const tag = s.is_example ? `<span class="tag">示例保护</span>` : `<span class="tag tag-ok">项目槽位</span>`;
      return `
        <div class="${active}" data-plan-file="${esc(s.file)}">
          <div class="slot-top"><span>${esc(s.project)}</span>${tag}</div>
          <div class="muted">${esc(s.site || "未填站点")} · ${s.devices} 台设备 · ${s.vlans} 个 VLAN</div>
          <div class="muted mono">${esc(s.file)}</div>
        </div>
      `;
    })
    .join("");

  grid.querySelectorAll(".slot-card").forEach((el) => {
    el.addEventListener("click", () => openPlanFile(el.dataset.planFile));
  });
}

function vendorSelectOptions(selected) {
  const list = state.vendors.length
    ? state.vendors
    : [
        { id: "huawei_vrp", name: "华为 VRP" },
        { id: "h3c_comware", name: "华三 Comware" },
        { id: "cisco_ios", name: "思科 IOS" },
      ];
  return list
    .map((v) => `<option value="${esc(v.id)}" ${v.id === selected ? "selected" : ""}>${esc(v.id)}</option>`)
    .join("");
}

function syncVisualFromPlanObj() {
  const p = state.planObj || {};
  document.getElementById("pfProject").value = p.project || "";
  document.getElementById("pfSite").value = p.site || "";
  document.getElementById("pfMgmtVlan").value = p.management_vlan ?? 99;
  document.getElementById("pfUpdated").value = p.updated || "";

  const vlans = Array.isArray(p.vlans) ? p.vlans : [];
  const vTbody = document.querySelector("#vlanVisualTable tbody");
  vTbody.innerHTML = vlans
    .map(
      (v, idx) => `
      <tr data-v-idx="${idx}">
        <td><input class="cell-in mono" data-vk="id" type="number" value="${esc(v.id ?? "")}" /></td>
        <td><input class="cell-in" data-vk="name" value="${esc(v.name ?? "")}" /></td>
        <td><input class="cell-in mono" data-vk="subnet" value="${esc(v.subnet ?? "")}" /></td>
        <td><input class="cell-in mono" data-vk="gateway" value="${esc(v.gateway ?? "")}" /></td>
        <td><input class="cell-in" data-vk="note" value="${esc(v.note ?? "")}" /></td>
        <td><button class="btn btn-xs btn-danger" data-del-vlan="${idx}">删</button></td>
      </tr>`
    )
    .join("");

  const devs = Array.isArray(p.devices) ? p.devices : [];
  const dTbody = document.querySelector("#deviceVisualTable tbody");
  dTbody.innerHTML = devs
    .map(
      (d, idx) => `
      <tr data-d-idx="${idx}">
        <td><input class="cell-in mono" data-dk="hostname" value="${esc(d.hostname || d.id || "")}" /></td>
        <td><input class="cell-in" data-dk="role" value="${esc(d.role || "access")}" /></td>
        <td><select class="cell-in mono" data-dk="vendor">${vendorSelectOptions(d.vendor)}</select></td>
        <td><input class="cell-in mono" data-dk="model" value="${esc(d.model || "")}" /></td>
        <td><input class="cell-in mono" data-dk="mgmt_ip" value="${esc(d.mgmt_ip || "")}" /></td>
        <td class="row-gap">
          <button class="btn btn-xs" data-gen-cli="${idx}" title="按该设备规划生成基础命令并送入安全下发视图">送入下发</button>
          <button class="btn btn-xs btn-danger" data-del-dev="${idx}">删</button>
        </td>
      </tr>`
    )
    .join("");

  vTbody.querySelectorAll("input").forEach((inp) => {
    inp.addEventListener("input", pullPlanObjFromVisual);
  });
  vTbody.querySelectorAll("[data-del-vlan]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.planObj.vlans.splice(Number(btn.dataset.delVlan), 1);
      syncEditorAndVisual();
    });
  });

  dTbody.querySelectorAll("input, select").forEach((inp) => {
    inp.addEventListener("input", pullPlanObjFromVisual);
    inp.addEventListener("change", pullPlanObjFromVisual);
  });
  dTbody.querySelectorAll("[data-del-dev]").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.planObj.devices.splice(Number(btn.dataset.delDev), 1);
      syncEditorAndVisual();
    });
  });
  dTbody.querySelectorAll("[data-gen-cli]").forEach((btn) => {
    btn.addEventListener("click", () => sendDevicePlanToApply(Number(btn.dataset.genCli)));
  });
}

function pullPlanObjFromVisual() {
  if (!state.planObj) state.planObj = {};
  state.planObj.project = document.getElementById("pfProject").value.trim();
  state.planObj.site = document.getElementById("pfSite").value.trim();
  const mv = Number(document.getElementById("pfMgmtVlan").value);
  if (mv > 0) state.planObj.management_vlan = mv;
  state.planObj.updated = document.getElementById("pfUpdated").value.trim();

  if (!Array.isArray(state.planObj.vlans)) state.planObj.vlans = [];
  document.querySelectorAll("#vlanVisualTable tbody tr").forEach((tr) => {
    const idx = Number(tr.dataset.vIdx);
    const target = state.planObj.vlans[idx] || {};
    tr.querySelectorAll("[data-vk]").forEach((el) => {
      const k = el.dataset.vk;
      target[k] = k === "id" ? Number(el.value) || 1 : el.value;
    });
    state.planObj.vlans[idx] = target;
  });

  if (!Array.isArray(state.planObj.devices)) state.planObj.devices = [];
  document.querySelectorAll("#deviceVisualTable tbody tr").forEach((tr) => {
    const idx = Number(tr.dataset.dIdx);
    const target = state.planObj.devices[idx] || {};
    tr.querySelectorAll("[data-dk]").forEach((el) => {
      const k = el.dataset.dk;
      target[k] = el.value;
      if (k === "hostname" && !target.id) target.id = el.value.toLowerCase();
    });
    state.planObj.devices[idx] = target;
  });

  document.getElementById("planJsonEditor").value = JSON.stringify(state.planObj, null, 2);
}

function syncEditorAndVisual() {
  document.getElementById("planJsonEditor").value = JSON.stringify(state.planObj, null, 2);
  syncVisualFromPlanObj();
}

function sendDevicePlanToApply(devIdx) {
  const dev = state.planObj?.devices?.[devIdx];
  if (!dev) return;
  const vendorId = dev.vendor || "huawei_vrp";
  const vlans = (state.planObj?.vlans || []).map((v) => v.id).filter(Boolean);
  const isHuaweiLike = vendorId === "huawei_vrp" || vendorId === "h3c_comware";
  const lines = [];
  if (isHuaweiLike) {
    lines.push("system-view");
    if (dev.hostname) lines.push(`sysname ${dev.hostname}`);
    vlans.forEach((id) => {
      lines.push(`vlan ${id}`);
      lines.push("quit");
    });
    lines.push("return");
  } else {
    lines.push("configure terminal");
    if (dev.hostname) lines.push(`hostname ${dev.hostname}`);
    vlans.forEach((id) => {
      lines.push(`vlan ${id}`);
      lines.push("exit");
    });
    lines.push("end");
  }
  document.getElementById("applyVendorSelect").value = vendorId;
  document.getElementById("applyMgmtVlanInput").value = state.planObj?.management_vlan ?? 99;
  document.getElementById("applyCommandsEditor").value = lines.join("\n");
  switchView("apply");
  toast(`已将设备 ${dev.hostname || dev.id} 的基础规划命令载入安全下发工作台`);
}

async function openPlanFile(file) {
  const res = await api("/api/plan?file=" + encodeURIComponent(file));
  if (!res.ok) {
    toast(res.error || "读取方案失败", true);
    return;
  }
  state.activePlanFile = res.file;
  document.getElementById("activePlanTitle").textContent = res.file;
  const slot = state.slots.find((s) => s.file === res.file);
  const isEx = !!(slot && slot.is_example);
  document.getElementById("activePlanBadge").textContent = isEx ? "示例保护（可改不可删）" : "可读写项目";
  document.getElementById("savePlanBtn").disabled = false;
  document.getElementById("deletePlanBtn").disabled = isEx;
  document.getElementById("planJsonEditor").value = res.text;
  try {
    state.planObj = JSON.parse(res.text);
    syncVisualFromPlanObj();
  } catch (e) {
    state.planObj = null;
    toast("JSON 解析提示：" + e.message, true);
  }
  renderSlotsStrip();
}

async function loadPlans(keepActive = true) {
  const res = await api("/api/plans");
  state.slots = res.slots || [];
  renderSlotsStrip();
  syncHandoverPlanSelect();
  if (keepActive && state.activePlanFile && state.slots.some((s) => s.file === state.activePlanFile)) {
    return;
  }
  if (state.slots.length > 0) {
    await openPlanFile(state.slots[0].file);
  }
}

/* ==================== 4.1 多表 Excel / CSV 导入与标准模板（v2.3.0） ==================== */
function arrayBufferToBase64(buf) {
  const bytes = new Uint8Array(buf);
  const chunk = 0x8000;
  let binary = "";
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode.apply(null, bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

function importSheetKey(t) {
  return `${t.file}|${t.sheet}`;
}

function sheetTypeLabel(type) {
  const map = { devices: "设备清单", vlans: "VLAN 规划", ports: "端口映射", unknown: "未识别" };
  return map[type] || "未识别";
}

function buildPlanFromImport(preview) {
  const plan = {
    project: "表格导入方案",
    site: "",
    updated: todayDateStr(),
    management_vlan: 99,
    vlans: [],
    devices: [],
    links: [],
  };
  const vlanSet = new Map();
  const devMap = new Map();
  const devices = [];
  const vlans = [];
  const portRecords = [];

  for (const t of preview.tables || []) {
    if (t.sheet_type === "vlans") {
      for (const r of t.records || []) {
        const id = Number(r.id);
        if (!id || vlanSet.has(id)) continue;
        const v = {
          id,
          name: r.name || "",
          subnet: r.subnet || "",
          gateway: r.gateway || "",
          note: r.note || "",
        };
        vlanSet.set(id, v);
        vlans.push(v);
      }
    } else if (t.sheet_type === "devices") {
      for (const r of t.records || []) {
        const key = String(r.id || r.hostname || "").toLowerCase();
        if (!key || devMap.has(key)) continue;
        const d = {
          id: r.id || key,
          hostname: r.hostname || r.id || key,
          role: r.role || "access",
          vendor: r.vendor || "huawei_vrp",
          model: r.model || "",
          mgmt_ip: r.mgmt_ip || "",
        };
        if (r.mgmt_mask) d.mgmt_mask = r.mgmt_mask;
        if (r.default_gw) d.default_gw = r.default_gw;
        if (r.baud) d.baud = Number(r.baud);
        devMap.set(key, d);
        devices.push(d);
      }
    } else if (t.sheet_type === "ports") {
      for (const r of t.records || []) portRecords.push(r);
    }
  }

  // 端口映射挂到匹配的设备（按 hostname / id 不区分大小写）；设备不存在时自动补建
  for (const r of portRecords) {
    const key = String(r.device || "").trim().toLowerCase();
    let dev = devMap.get(key);
    if (!dev && key) {
      dev = {
        id: key.replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "") || "device-" + (devices.length + 1),
        hostname: r.device,
        role: "access",
        vendor: "huawei_vrp",
        model: "",
        mgmt_ip: "",
      };
      devMap.set(key, dev);
      devices.push(dev);
    }
    if (!dev) continue;
    if (r.type === "trunk") {
      if (!Array.isArray(dev.trunks)) dev.trunks = [];
      const dup = dev.trunks.some((t) => t.port === r.port);
      if (!dup) {
        dev.trunks.push({
          port: r.port,
          allow_vlans: Array.isArray(r.allow_vlans) ? r.allow_vlans : [],
          desc: r.desc || "",
        });
      }
    } else {
      if (!Array.isArray(dev.access)) dev.access = [];
      const dup = dev.access.some((a) => a.ports === r.port && a.vlan === r.vlan);
      if (!dup) {
        dev.access.push({ ports: r.port, vlan: Number(r.vlan) || 1, desc: r.desc || "" });
      }
    }
  }

  plan.vlans = vlans;
  plan.devices = devices;
  return plan;
}

function renderImportPreview() {
  const box = document.getElementById("importPreviewBox");
  const meta = document.getElementById("tabularImportMeta");
  const preview = state.importPreview;
  if (!box) return;
  if (!preview) {
    box.innerHTML = "";
    if (meta) meta.textContent = "等待解析...";
    return;
  }
  const tables = preview.tables || [];
  const totalRows = tables.reduce((s, t) => s + (t.row_count || 0), 0);
  if (meta) {
    meta.textContent = `识别到 ${tables.length} 个工作表 / ${totalRows} 条记录`;
  }
  const typeOptions = ["devices", "vlans", "ports"];
  const globalWarn = (preview.warnings || []).length
    ? `<div class="finding-row warn mb-10"><strong>文件级提示：</strong>${esc((preview.warnings || []).join("；"))}</div>`
    : "";
  box.innerHTML =
    globalWarn +
    tables
      .map((t, ti) => {
        const key = importSheetKey(t);
        const type = state.importOverrides[key] || t.sheet_type || "unknown";
        const warns = (t.warnings || []).length
          ? `<div class="finding-row warn mt-6"><strong>字段告警：</strong>${esc((t.warnings || []).join("；"))}</div>`
          : "";
        const rows = (t.records || []).slice(0, 8);
        const cols = t.columns && t.columns.length ? t.columns : t.headers || [];
        const previewTable = rows.length
          ? `<div class="import-preview-table-wrap"><table class="import-preview-table"><thead><tr>${cols
              .map((c) => `<th>${esc(c)}</th>`)
              .join("")}</tr></thead><tbody>${rows
              .map(
                (r) =>
                  `<tr>${cols
                    .map((c) => {
                      const v = r[c];
                      return `<td>${esc(Array.isArray(v) ? v.join(",") : v ?? "")}</td>`;
                    })
                    .join("")}</tr>`
              )
              .join("")}</tbody></table></div>`
          : `<div class="muted mt-6">该工作表暂无可用记录，请手动选择归类后重新解析。</div>`;
        return `<div class="asset-transfer-card mb-10" data-import-table="${ti}">
          <div class="row-gap">
            <strong>${esc(t.file)} / ${esc(t.sheet)}</strong>
            <span class="tag ${type === "unknown" ? "tag-warn" : "tag-ok"}">${(t.row_count || 0)} 条记录</span>
            <label class="row-gap muted">归类：
              <select class="import-sheet-select" data-import-type="${ti}">
                ${typeOptions
                  .map((opt) => `<option value="${opt}" ${opt === type ? "selected" : ""}>${sheetTypeLabel(opt)}</option>`)
                  .join("")}
              </select>
            </label>
          </div>
          ${warns}
          ${previewTable}
        </div>`;
      })
      .join("");

  box.querySelectorAll("[data-import-type]").forEach((sel) => {
    sel.addEventListener("change", async () => {
      const ti = Number(sel.dataset.importType);
      const t = tables[ti];
      if (!t) return;
      const key = importSheetKey(t);
      state.importOverrides[key] = sel.value;
      await parseImportPreview();
    });
  });
}

async function parseImportPreview() {
  if (!state.importFiles.length) return;
  const payload = {
    files: state.importFiles,
    overrides: state.importOverrides,
  };
  const box = document.getElementById("importPreviewBox");
  if (box) box.innerHTML = `<span class="muted">正在解析表格与识别编码...</span>`;
  const res = await api("/api/import/preview", {
    method: "POST",
    body: JSON.stringify(payload),
  });
  if (!res.ok) {
    state.importPreview = null;
    if (box) box.innerHTML = `<div class="finding-row critical">${esc(res.error || "解析导入文件失败")}</div>`;
    return;
  }
  state.importPreview = res;
  renderImportPreview();
}

async function handleTabularFiles(fileList) {
  const files = Array.from(fileList || []);
  if (!files.length) return;
  const valid = files.filter((f) => /\.(xlsx|csv)$/i.test(f.name));
  if (!valid.length) {
    toast("请选择 .xlsx 或 .csv 文件", true);
    return;
  }
  const entries = [];
  for (const f of valid) {
    const buf = await f.arrayBuffer();
    entries.push({ name: f.name, data_base64: arrayBufferToBase64(buf) });
  }
  state.importFiles = entries;
  state.importOverrides = {};
  document.getElementById("tabularImportCard").classList.remove("hidden");
  await parseImportPreview();
}

function openImportFilePicker() {
  document.getElementById("importTabularFileInput")?.click();
}

function base64ToText(b64) {
  try {
    const bin = atob(b64);
    const bytes = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
    return new TextDecoder("utf-8").decode(bytes);
  } catch {
    return "";
  }
}

async function downloadTemplateXlsx() {
  const res = await api("/api/import/template");
  if (!res.ok) {
    toast(res.error || "生成导入模板失败", true);
    return;
  }
  const a = document.createElement("a");
  a.href = res.download_url;
  a.download = res.file_name || "SwitchKit-Import-Template.xlsx";
  a.click();
  toast(t("已下载标准导入模板", "Standard import template downloaded"));
}

/* ==================== 4.2 设备配置文本导入导出（.cfg / .txt） ==================== */
function currentCollectedConfig() {
  const d = state.lastApply;
  if (d && (d.after_cfg || d.before_cfg)) {
    return {
      content: d.after_cfg || d.before_cfg,
      name: state.lastApply.vendor_id || "device",
    };
  }
  const disc = state.lastDiscover;
  if (disc && disc.config_text) {
    return {
      content: disc.config_text,
      name: disc.hostname || disc.prompt || "device",
    };
  }
  return null;
}

async function applyImportPreviewToPlan() {
  const preview = state.importPreview;
  if (!preview) {
    toast("请先选择并解析导入文件", true);
    return;
  }
  if (state.importFiles.length) {
    // 使用最新归类覆盖重新解析一次，确保与界面选择一致
    const re = await api("/api/import/preview", {
      method: "POST",
      body: JSON.stringify({ files: state.importFiles, overrides: state.importOverrides }),
    });
    if (!re.ok) {
      toast(re.error || "解析导入文件失败", true);
      return;
    }
    state.importPreview = re;
    renderImportPreview();
  }
  const plan = buildPlanFromImport(state.importPreview);
  if (!plan.vlans.length && !plan.devices.length) {
    toast("识别结果为空，暂无可导入的记录（请检查归类或表头）", true);
    return;
  }
  return plan;
}

async function applyImportToNewSlot() {
  const plan = await applyImportPreviewToPlan();
  if (!plan) return;
  let name = document.getElementById("importTargetPlanName").value.trim();
  if (!name) {
    const base = (state.importFiles[0]?.name || "import").replace(/\.[^.]+$/, "");
    name = `${base}_${Date.now() % 100000}.json`;
  }
  if (!name.toLowerCase().endsWith(".json")) name += ".json";
  plan.project = name.replace(/\.json$/i, "");
  const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: name, plan }) });
  if (!res.ok) {
    toast(res.error || "导入到新槽位失败", true);
    return;
  }
  state.activePlanFile = res.file;
  await Promise.all([loadHealth(), loadPlans(true)]);
  await openPlanFile(res.file);
  resetImportPreview();
  toast(`已导入到新槽位 ${res.file}（${plan.devices.length} 台设备 / ${plan.vlans.length} 个 VLAN）`);
}

async function applyImportMergeToCurrent() {
  if (!state.activePlanFile || !state.planObj) {
    toast("请先打开一个方案槽位", true);
    return;
  }
  const imported = await applyImportPreviewToPlan();
  if (!imported) return;
  let current;
  try {
    current = JSON.parse(document.getElementById("planJsonEditor").value);
  } catch {
    current = state.planObj;
  }
  if (!Array.isArray(current.vlans)) current.vlans = [];
  if (!Array.isArray(current.devices)) current.devices = [];
  const existVlanIds = new Set(current.vlans.map((v) => Number(v.id)));
  let addedVlans = 0;
  for (const v of imported.vlans) {
    if (!existVlanIds.has(Number(v.id))) {
      current.vlans.push(v);
      existVlanIds.add(Number(v.id));
      addedVlans += 1;
    }
  }
  const existDevKeys = new Set(current.devices.map((d) => String(d.id || d.hostname || "").toLowerCase()));
  let addedDevices = 0;
  for (const d of imported.devices) {
    const key = String(d.id || d.hostname || "").toLowerCase();
    if (!key || existDevKeys.has(key)) continue;
    current.devices.push(d);
    existDevKeys.add(key);
    addedDevices += 1;
  }
  const res = await api("/api/plans", {
    method: "POST",
    body: JSON.stringify({ file: state.activePlanFile, text: JSON.stringify(current, null, 2) }),
  });
  if (!res.ok) {
    toast(res.error || "合并保存失败", true);
    return;
  }
  state.planObj = current;
  document.getElementById("planJsonEditor").value = JSON.stringify(current, null, 2);
  syncVisualFromPlanObj();
  await Promise.all([loadHealth(), loadPlans(true)]);
  resetImportPreview();
  toast(`已合并到当前方案：新增 ${addedDevices} 台设备 / ${addedVlans} 个 VLAN`);
}

function resetImportPreview() {
  state.importFiles = [];
  state.importOverrides = {};
  state.importPreview = null;
  const card = document.getElementById("tabularImportCard");
  if (card) card.classList.add("hidden");
  const box = document.getElementById("importPreviewBox");
  if (box) box.innerHTML = "";
}

async function importDeviceConfigFile(file) {
  if (!file) return;
  const text = await file.text();
  const device_name = document.getElementById("deviceCfgImportName").value.trim();
  const res = await api("/api/device-config/import", {
    method: "POST",
    body: JSON.stringify({
      device_name,
      file_name: file.name,
      content: text,
      ext: file.name.toLowerCase().endsWith(".txt") ? "txt" : "cfg",
    }),
  });
  const box = document.getElementById("deviceCfgImportResult");
  if (!res.ok) {
    box.innerHTML = `<span class="tag tag-crit">导入失败</span> <span class="ml-8">${esc(res.error || "")}</span>`;
    toast(res.error || "导入设备配置失败", true);
    return;
  }
  box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">基线已保存</span> <code class="ml-8">${esc(res.baseline_file)}</code><div class="muted mt-6">${esc(res.diff_summary || "")}（${res.lines} 行 / ${res.chars} 字符）</div></div>`;
  if (res.diff && res.diff.ok) {
    renderDiffReport(res.diff);
  }
  await refreshBackupsList();
  toast(`已导入设备配置基线 ${res.baseline_file}`);
}

async function exportDeviceConfigFrom(content, deviceName, sourceLabel) {
  if (!content || !content.trim()) {
    toast(sourceLabel === "命令脚本" ? "当前命令清单为空，无法导出" : "尚未采集或填写可导出的设备配置，请先执行只读摸底", true);
    return;
  }
  const ext = document.getElementById("deviceCfgExportFormat").value || "cfg";
  const res = await api("/api/device-config/export", {
    method: "POST",
    body: JSON.stringify({
      device_name: deviceName || "",
      content,
      ext,
      source_label: sourceLabel,
    }),
  });
  const box = document.getElementById("deviceCfgExportResult");
  if (!res.ok) {
    box.innerHTML = `<span class="tag tag-crit">导出失败</span> <span class="ml-8">${esc(res.error || "")}</span>`;
    toast(res.error || "导出设备配置失败", true);
    return;
  }
  box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">已导出</span> <code class="ml-8">${esc(res.file_name)}</code> <a class="btn btn-xs ml-8" href="${esc(res.download_url)}" download="${esc(res.file_name)}">下载</a></div>`;
  const a = document.createElement("a");
  a.href = res.download_url;
  a.download = res.file_name;
  a.click();
  toast(`已导出 ${res.file_name}`);
}

/* ==================== 4.3 个人设置脱敏迁移（JSON） ==================== */
function collectLocalPortableUi() {
  let customSnippets = {};
  try {
    customSnippets = JSON.parse(localStorage.getItem("switchkit_v2_custom_snippets") || "{}");
  } catch {}
  let handoverMeta = {};
  try {
    handoverMeta = JSON.parse(localStorage.getItem("switchkit_v2_handover_meta") || "{}");
  } catch {}
  return {
    lang: state.lang === "en" ? "en" : "zh-CN",
    theme: localStorage.getItem("switchkit_v2_theme_pref") || "system",
    log_highlight: state.logHighlight,
    custom_snippets: customSnippets,
    handover_meta: handoverMeta,
  };
}

async function exportPortableSettings() {
  const res = await api("/api/settings/portable/export", {
    method: "POST",
    body: JSON.stringify({ ui: collectLocalPortableUi() }),
  });
  const hint = document.getElementById("portableExportHint");
  if (!res.ok) {
    hint.textContent = res.error || "导出失败";
    toast(res.error || "导出便携设置失败", true);
    return;
  }
  hint.textContent = `${res.file_name} · ${res.profile_count} 个模型配置 · 已脱敏`;
  const a = document.createElement("a");
  a.href = res.download_url;
  a.download = res.file_name;
  a.click();
  toast(`已导出脱敏便携设置 ${res.file_name}`);
}

function applyPortableUi(ui) {
  if (!ui) return;
  if (ui.theme && ["system", "light", "dark"].includes(ui.theme)) {
    setThemePreference(ui.theme);
  }
  if (typeof ui.log_highlight === "boolean") {
    applyLogHighlightMode(ui.log_highlight);
  }
  if (ui.custom_snippets && typeof ui.custom_snippets === "object") {
    try {
      localStorage.setItem("switchkit_v2_custom_snippets", JSON.stringify(ui.custom_snippets));
    } catch {}
  }
  if (ui.handover_meta && typeof ui.handover_meta === "object") {
    try {
      const prev = JSON.parse(localStorage.getItem("switchkit_v2_handover_meta") || "{}");
      localStorage.setItem("switchkit_v2_handover_meta", JSON.stringify({ ...prev, ...ui.handover_meta }));
    } catch {}
  }
  if (ui.lang && (ui.lang === "en" || ui.lang === "zh-CN")) {
    const target = ui.lang === "en" ? "en" : "zh-CN";
    if (state.lang !== target) applyLanguage(target, true);
  } else if (isEn()) {
    // 英文模式下导入后重新翻译一次，确保新出现的动态文案为英文
    translateNode(document.body);
  }
  try { renderSnippetsBar(); } catch {}
  try { loadHandoverMeta(); } catch {}
  try { rerenderForLanguage(); } catch {}
}

async function importPortableSettingsFile(file) {
  if (!file) return;
  const hint = document.getElementById("portableImportHint");
  let raw = "";
  try {
    raw = await file.text();
  } catch {
    hint.textContent = "读取文件失败";
    return;
  }
  const res = await api("/api/settings/portable/import", {
    method: "POST",
    body: JSON.stringify({ raw }),
  });
  if (!res.ok) {
    hint.textContent = res.error || "导入失败";
    toast(res.error || "导入便携设置失败", true);
    return;
  }
  if (res.ai_settings) {
    state.aiSettings = res.ai_settings;
    renderAiSettings();
  }
  if (res.update_source) {
    state.updateSettings = {
      source: res.update_source,
      custom_mirror_prefix: res.update_mirror || "",
    };
    const sel = document.getElementById("updateSourceSelect");
    const inp = document.getElementById("updateMirrorInput");
    if (sel) sel.value = state.updateSettings.source;
    if (inp) inp.value = state.updateSettings.custom_mirror_prefix;
    renderUpdateSettingsHint();
  }
  applyPortableUi(res.ui);
  const msg = t(
    `已导入便携设置：新增 ${res.profiles_added ?? 0} 个配置、更新 ${res.profiles_updated ?? 0} 个配置，保留本地密钥 ${res.keys_preserved ?? 0} 个`,
    `Imported portable settings: ${res.profiles_added ?? 0} profile(s) added, ${res.profiles_updated ?? 0} updated, ${res.keys_preserved ?? 0} local key(s) preserved`
  );
  hint.textContent = msg;
  toast(msg);
}

/* ==================== 5. 视图 2：串口、探测与只读摸底 ==================== */
async function loadSerialPorts() {
  const res = await api("/api/ports");
  const sel = document.getElementById("serialPortSelect");
  const ports = res.ports || [];
  if (!ports.length) {
    sel.innerHTML = `<option value="">未检测到本机 COM 口</option>`;
    return;
  }
  sel.innerHTML = ports
    .map((p) => {
      const desc = [p.port_name, p.product || p.manufacturer || p.port_type].filter(Boolean).join(" · ");
      return `<option value="${esc(p.port_name)}">${esc(desc)}</option>`;
    })
    .join("");
}

async function runProbe() {
  const strip = document.getElementById("probeResultStrip");
  strip.innerHTML = `<span class="muted">正在探测通道提示符...</span>`;
  const res = await api("/api/probe", {
    method: "POST",
    body: JSON.stringify(buildTransportPayload()),
  });
  if (!res.ok) {
    strip.innerHTML = `<span class="tag tag-crit">探测失败</span> <span class="ml-8">${esc(res.error)}</span>`;
    return;
  }
  strip.innerHTML = `
    <span class="tag tag-ok">通道就绪</span>
    <span class="ml-8">类型：<code>${esc(res.transport)}</code></span>
    ${res.baud ? `<span class="ml-8">命中波特率：<code>${esc(res.baud)}</code></span>` : ""}
    <span class="ml-8">识别提示符：<code>${esc(res.prompt || "(无提示符)")}</code></span>
  `;
}

async function runDiscover(overrideExtraCmds = null) {
  const box = document.getElementById("discoverOutputArea");
  box.innerHTML = `<span class="muted">正在执行只读设备摸底...</span>`;
  const rawExtra =
    overrideExtraCmds !== null ? overrideExtraCmds : document.getElementById("discoverExtraCmds").value;
  const extra_readonly_cmds = rawExtra
    .split(/[,\n]/)
    .map((s) => s.trim())
    .filter(Boolean);
  const sanitize = document.getElementById("discoverSanitizeCheck").checked;

  const res = await api("/api/discover", {
    method: "POST",
    body: JSON.stringify({
      ...buildTransportPayload(),
      extra_readonly_cmds,
      sanitize,
    }),
  });

  if (!res.ok) {
    box.innerHTML = `
      <div class="finding-row critical">
        <strong>${res.blocked ? "安全保护：已拦截非只读命令" : "只读摸底未完成"}</strong>
        <div class="mt-6 mono">${esc(res.error || res.block_reason || "未知错误")}</div>
      </div>
    `;
    toast(res.error || "已拦截非只读命令", true);
    return;
  }

  state.lastDiscover = res;
  if (res.detected_vendor_id && state.vendors.some((v) => v.id === res.detected_vendor_id)) {
    document.getElementById("hcVendorSelect").value = res.detected_vendor_id;
    document.getElementById("applyVendorSelect").value = res.detected_vendor_id;
  }

  const stepsHtml = (res.steps || [])
    .map(
      (st) => `
      <details class="raw-fold">
        <summary><code>${esc(st.command)}</code> · ${st.recognized ? t("已识别", "Recognized") : t("设备不支持已跳过", "Unsupported, skipped")} (${st.duration_ms} ms)</summary>
        ${renderLogPreBlock(st.output)}
      </details>`
    )
    .join("");

  box.className = "";
  box.innerHTML = `
    <div class="form-grid-4 mb-10">
      <div class="subcard"><span class="muted">识别品牌方言</span><div><strong>${esc(res.detected_vendor_id || "未知/通用")}</strong> (${esc(res.cli_family || "-")})</div></div>
      <div class="subcard"><span class="muted">主机名 / 提示符</span><div class="mono"><strong>${esc(res.hostname || "-")}</strong> · ${esc(res.prompt || "-")}</div></div>
      <div class="subcard"><span class="muted">型号线索</span><div class="mono"><strong>${esc(res.model_hint || "待人工核对铭牌")}</strong></div></div>
      <div class="subcard"><span class="muted">版本摘要</span><div>${esc(res.version_summary || "-")}</div></div>
    </div>
    <div class="subcard">
      <strong>只读探测回显明细（共 ${(res.steps || []).length} 步${sanitize ? " · 已隐藏敏感信息" : ""}）</strong>
      ${stepsHtml || "<div class='muted mt-6'>无步骤输出</div>"}
    </div>
  `;
}

/* ==================== 6. 视图 3：只读一键体检 ==================== */
async function runHealthcheck() {
  const vendor_id = document.getElementById("hcVendorSelect").value || "huawei_vrp";
  const categories = Array.from(document.querySelectorAll("input[name='hcCat']:checked")).map((c) => c.value);
  const kw = document.getElementById("hcKeywordInput").value.trim();
  const listBox = document.getElementById("hcSectionsList");
  listBox.innerHTML = `<span class="muted">正在执行只读体检...</span>`;

  const res = await api("/api/healthcheck", {
    method: "POST",
    body: JSON.stringify({
      ...buildTransportPayload(),
      vendor_id,
      categories,
      keyword: kw || null,
    }),
  });

  if (!res.ok) {
    listBox.innerHTML = `<div class="finding-row critical">${esc(res.error || "体检失败")}</div>`;
    return;
  }

  state.lastHealthcheck = res;
  const counts = res.summary_counts || { critical: 0, warn: 0, ok: 0 };
  const statusMap = { critical: "高危异常", warn: "存在提醒", ok: "健康正常", healthy: "健康正常" };
  document.getElementById("hcOverallVal").textContent = statusMap[res.overall_status] || res.overall_status;
  document.getElementById("hcCritCount").textContent = String(counts.critical ?? 0);
  document.getElementById("hcWarnCount").textContent = String(counts.warn ?? 0);
  document.getElementById("hcOkCount").textContent = String(counts.ok ?? 0);

  const hitsBox = document.getElementById("hcKeywordHitsBox");
  const hits = res.keyword_hits || [];
  if (kw) {
    hitsBox.classList.remove("hidden");
    hitsBox.className = "card mt-14";
    hitsBox.innerHTML = `
      <strong>关键字 <code>${esc(kw)}</code> 归一化定位结果（命中 ${hits.length} 行）</strong>
      ${
        hits.length
          ? hits
              .map(
                (h) =>
                  `<div class="finding-row"><span class="tag">${esc(h.category)}</span> <code>${esc(h.command)}</code> 第 ${h.line_number} 行：<code class="ml-8">${esc(h.line)}</code></div>`
              )
              .join("")
          : `<div class="muted mt-6">未在本次回显中匹配到该 MAC / IP / 关键字。</div>`
      }
    `;
  } else {
    hitsBox.classList.add("hidden");
  }

  listBox.className = "mt-14";
  listBox.innerHTML = (res.sections || [])
    .map((sec) => {
      const badgeCls = sec.status === "critical" ? "tag-crit" : sec.status === "warn" ? "tag-warn" : "tag-ok";
      const findingsHtml = (sec.findings || [])
        .map(
          (f) => `
          <div class="finding-row ${esc(f.severity)}">
            <strong>[${esc(f.severity.toUpperCase())}] ${esc(f.message)}</strong>
            <div class="mono muted">命令: ${esc(f.command)} (第 ${f.line_number} 行) → ${esc(f.line)}</div>
          </div>`
        )
        .join("");
      return `
        <div class="hc-sec-card">
          <div class="slot-top">
            <strong>${esc(sec.title)} (${esc(sec.category)})</strong>
            <span class="tag ${badgeCls}">${esc(sec.status.toUpperCase())}</span>
          </div>
          <div class="muted mono">只读执行：${esc((sec.commands_run || []).join(" ; "))}</div>
          ${findingsHtml || `<div class="muted mt-6">未检出异常指标。</div>`}
          <details class="raw-fold">
            <summary>查看本项原始回显</summary>
            ${renderLogPreBlock(sec.raw_output)}
          </details>
        </div>
      `;
    })
    .join("");
}

/* ==================== 7. 视图 4：防失联预审、安全下发、高亮 Diff 与交付入口 ==================== */
function getApplyCommandsList() {
  return document
    .getElementById("applyCommandsEditor")
    .value.split("\n")
    .map((s) => s.trimEnd())
    .filter((s) => s.trim().length > 0);
}

async function runPreflight() {
  const vendor_id = document.getElementById("applyVendorSelect").value || "huawei_vrp";
  const management_vlan = Number(document.getElementById("applyMgmtVlanInput").value) || 99;
  const commands = getApplyCommandsList();
  const box = document.getElementById("preflightResultBox");

  const res = await api("/api/preflight", {
    method: "POST",
    body: JSON.stringify({ vendor_id, management_vlan, commands }),
  });

  if (res.passed && (res.warn_count || 0) === 0) {
    box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">预审通过</span> <span class="ml-8">未发现覆盖 Trunk 原 VLAN、误关管理口/VLAN ${management_vlan} 或删默认路由风险。</span></div>`;
  } else {
    box.innerHTML = (res.findings || [])
      .map(
        (f) => `
        <div class="finding-row ${esc(f.severity)}">
          <strong>[${f.severity === "critical" ? "防失联红线拦截" : "风险提醒"}] 第 ${f.line_index + 1} 行：${esc(f.title)}</strong>
          <div class="mono mt-6">命中命令：${esc(f.command)}</div>
          <div class="mt-6">${esc(f.detail)}</div>
          <div class="muted mt-6">安全建议：${esc(f.suggestion)}</div>
        </div>`
      )
      .join("");
  }
  return res;
}

function renderDiffReport(diffRes) {
  const box = document.getElementById("diffViewerBox");
  const badge = document.getElementById("diffStatsBadge");
  if (!diffRes || !diffRes.ok) {
    box.className = "diff-viewer empty-box";
    box.textContent = diffRes?.error || "暂无可对比的配置快照";
    return;
  }
  const st = diffRes.stats || { added: 0, removed: 0, unchanged: 0 };
  badge.textContent = `+${st.added} 新增 / -${st.removed} 移除 / ${st.unchanged} 未变`;
  box.className = "diff-viewer";
  box.innerHTML = (diffRes.lines || [])
    .map((ln) => {
      const cls = ln.tag === "insert" ? "diff-insert" : ln.tag === "delete" ? "diff-delete" : "";
      const sym = ln.tag === "insert" ? "+" : ln.tag === "delete" ? "-" : " ";
      return `<div class="diff-line ${cls}"><span class="diff-num">${ln.old_line ?? ""}</span><span class="diff-num">${ln.new_line ?? ""}</span><span>${sym}</span><span>${esc(ln.content.replace(/\r?\n$/, ""))}</span></div>`;
    })
    .join("");
}

async function refreshBackupsList() {
  const res = await api("/api/backups");
  const files = res.backups || [];
  const opts = files.map((f) => `<option value="${esc(f.name)}">${esc(f.name)} (${f.size_bytes} B)</option>`).join("");
  document.getElementById("backupBeforeSelect").innerHTML = `<option value="">选择历史改前快照...</option>` + opts;
  document.getElementById("backupAfterSelect").innerHTML = `<option value="">选择历史改后快照...</option>` + opts;
}

async function runApply(dry_run) {
  const commands = getApplyCommandsList();
  if (!commands.length) {
    toast("请先输入待下发的 CLI 命令", true);
    return;
  }

  // 下发前自动跑防失联红线预审
  const pf = await runPreflight();
  if (!dry_run && !pf.passed) {
    const goOn = confirm(
      translateText(`防失联红线预审检出 ${pf.critical_count} 项高危失联风险！\n强烈建议先按提示修正命令。确定仍要继续下发吗？`)
    );
    if (!goOn) return;
  }

  const vendor_id = document.getElementById("applyVendorSelect").value || "huawei_vrp";
  const auto_activate = document.getElementById("applyAutoActivateCheck").checked;
  const vbox = document.getElementById("verifyReportBox");
  vbox.innerHTML = `<span class="muted">正在执行${dry_run ? "预演检查" : "配置下发与生效核验"}...</span>`;

  const res = await api("/api/apply", {
    method: "POST",
    body: JSON.stringify({
      ...buildTransportPayload(),
      vendor_id,
      commands,
      auto_activate,
      dry_run,
    }),
  });

  if (!res.ok) {
    vbox.innerHTML = `<div class="finding-row critical">${esc(res.error || "下发执行失败")}</div>`;
    return;
  }

  state.lastApply = res;
  const vr = res.verify_report || {};
  const missing = vr.missing_items || [];
  const effective = vr.effective_items || [];
  const suggs = res.activation_suggestions || [];

  const diagBtn = document.getElementById("sendToAiDiagnoseBtn");
  diagBtn.classList.toggle("hidden", missing.length === 0 && !(vr.warnings || []).length);

  const suggHtml = suggs
    .map(
      (s) => `
      <div class="finding-row warn">
        <div class="slot-top">
          <strong>[生效规则提醒 · ${esc(s.scope_or_stage)}] ${esc((s.suggested_commands || []).join(" / "))}</strong>
          <button class="btn btn-xs" data-append-cmd="${esc((s.suggested_commands || [])[0] || "")}">追加到命令框</button>
        </div>
        <div>${esc(s.reason)} ${s.auto_executed ? t("（已自动补发）", "(auto-sent)") : t("（待人工确认）", "(pending manual confirmation)")}</div>
      </div>`
    )
    .join("");

  const missHtml = missing
    .map(
      (m) => `
      <div class="finding-row critical">
        <strong>[未生效告警] <code>${esc(m.command)}</code></strong>
        <div class="mt-6">${esc(m.reason)}</div>
        ${m.raw_output ? renderLogPreBlock(m.raw_output) : ""}
      </div>`
    )
    .join("");

  const applyStepsRaw = (res.steps || [])
    .map((s) => `$ ${s.command}\n${s.raw_output || "(无输出)"}`)
    .join("\n----------------------------------------\n");
  const applyStepsLogHtml = applyStepsRaw
    ? `<details class="raw-fold mt-10"><summary>查看全部下发执行日志（共 ${(res.steps || []).length} 条）</summary>${renderLogPreBlock(applyStepsRaw)}</details>`
    : "";

  vbox.className = "";
  vbox.innerHTML = `
    <div class="row-gap mb-10">
      <span class="tag ${dry_run ? "" : vr.all_effective ? "tag-ok" : "tag-crit"}">
        ${dry_run ? "预演检查完成" : vr.all_effective ? "全部预期配置已确认生效" : `检出 ${missing.length} 项配置未生效`}
      </span>
      ${vr.prompt_uncommitted ? `<span class="tag tag-warn">提示符含未提交标记 [*...]</span>` : ""}
      <span class="muted">已生效 ${effective.length} 项 · 建议动作 ${suggs.length} 项</span>
    </div>
    ${missHtml}
    ${suggHtml}
    ${
      effective.length
        ? `<div class="subcard mt-10"><strong>已确认生效的配置项：</strong><div class="mt-6 mono">${effective.map((c) => `<code>${esc(c)}</code>`).join(" ")}</div></div>`
        : ""
    }
    ${applyStepsLogHtml}
  `;

  vbox.querySelectorAll("[data-append-cmd]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const cmd = btn.dataset.appendCmd;
      if (!cmd) return;
      const area = document.getElementById("applyCommandsEditor");
      area.value = area.value.trimEnd() + "\n" + cmd;
      toast(`已追加建议生效命令：${cmd}`);
    });
  });

  if (!dry_run && res.before_cfg != null && res.after_cfg != null) {
    const diffRes = await api("/api/diff", {
      method: "POST",
      body: JSON.stringify({ before_text: res.before_cfg, after_text: res.after_cfg }),
    });
    renderDiffReport(diffRes);
    await refreshBackupsList();
  }
}

/* ==================== 7.5 视图 6：甲方竣工交付中心（预览 / 打印 PDF / ZIP） ==================== */
const HANDOVER_META_KEY = "switchkit_v2_handover_meta";

function todayDateStr() {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

function loadHandoverMeta() {
  let saved = {};
  try {
    saved = JSON.parse(localStorage.getItem(HANDOVER_META_KEY) || "{}");
  } catch {}
  document.getElementById("hoClientName").value = saved.client_name || "";
  document.getElementById("hoContractorName").value = saved.contractor_name || "";
  document.getElementById("hoReportHeader").value = saved.report_header || "";
  document.getElementById("hoOperator").value = saved.operator || "";
  document.getElementById("hoAcceptDate").value = saved.acceptance_date || todayDateStr();
  document.getElementById("hoNotes").value = saved.notes || "";
  document.getElementById("hoShowFooterBrand").checked = saved.show_footer_brand !== false;
  if (saved.project_name) {
    document.getElementById("hoProjectName").value = saved.project_name;
  }
}

function saveHandoverMeta() {
  const meta = {
    project_name: document.getElementById("hoProjectName").value.trim(),
    report_header: document.getElementById("hoReportHeader").value.trim(),
    client_name: document.getElementById("hoClientName").value.trim(),
    contractor_name: document.getElementById("hoContractorName").value.trim(),
    operator: document.getElementById("hoOperator").value.trim(),
    acceptance_date: document.getElementById("hoAcceptDate").value.trim(),
    notes: document.getElementById("hoNotes").value,
    show_footer_brand: document.getElementById("hoShowFooterBrand").checked,
  };
  try {
    localStorage.setItem(HANDOVER_META_KEY, JSON.stringify(meta));
  } catch {}
}

function syncHandoverPlanSelect() {
  const sel = document.getElementById("hoPlanSelect");
  if (!sel) return;
  const prev = sel.value;
  if (!state.slots.length) {
    sel.innerHTML = `<option value="plans/plan.example.json">默认示例方案</option>`;
    return;
  }
  sel.innerHTML = state.slots
    .map((s) => `<option value="${esc(s.file)}">${esc(s.project)} (${esc(s.file)})</option>`)
    .join("");
  if (prev && state.slots.some((s) => s.file === prev)) {
    sel.value = prev;
  } else if (state.activePlanFile && state.slots.some((s) => s.file === state.activePlanFile)) {
    sel.value = state.activePlanFile;
  }
  const projInput = document.getElementById("hoProjectName");
  if (!projInput.value.trim()) {
    const slot = state.slots.find((s) => s.file === sel.value);
    if (slot) projInput.value = slot.project || "";
  }
  refreshHandoverReadyStatus();
}

function refreshHandoverReadyStatus() {
  const sel = document.getElementById("hoPlanSelect");
  const planPill = document.getElementById("hoPillPlan");
  const hcPill = document.getElementById("hoPillHealth");
  const diffPill = document.getElementById("hoPillDiff");
  if (!planPill || !hcPill || !diffPill) return;

  const slot = state.slots.find((s) => s.file === (sel?.value || state.activePlanFile));
  if (slot) {
    planPill.className = "tag tag-ok";
    planPill.textContent = `规划方案：${slot.devices} 台设备 / ${slot.vlans} VLAN`;
  } else {
    planPill.className = "tag";
    planPill.textContent = "规划方案：待加载";
  }

  if (state.lastHealthcheck) {
    hcPill.className = state.lastHealthcheck.overall_status === "critical" ? "tag tag-crit" : "tag tag-ok";
    hcPill.textContent = "体检摘要：已就绪";
  } else {
    hcPill.className = "tag";
    hcPill.textContent = "体检摘要：未采集";
  }

  if (state.lastApply && state.lastApply.before_cfg && state.lastApply.after_cfg) {
    diffPill.className = "tag tag-ok";
    diffPill.textContent = "配置对比：已就绪";
  } else {
    diffPill.className = "tag";
    diffPill.textContent = "配置对比：未采集";
  }
}

function collectHandoverPayload() {
  saveHandoverMeta();
  const planFile =
    document.getElementById("hoPlanSelect")?.value || state.activePlanFile || "plans/plan.example.json";
  return {
    plan_file: planFile,
    project_name: document.getElementById("hoProjectName").value.trim() || null,
    report_header: document.getElementById("hoReportHeader").value.trim() || null,
    client_name: document.getElementById("hoClientName").value.trim() || null,
    contractor_name: document.getElementById("hoContractorName").value.trim() || null,
    operator: document.getElementById("hoOperator").value.trim() || null,
    acceptance_date: document.getElementById("hoAcceptDate").value.trim() || null,
    notes: document.getElementById("hoNotes").value.trim() || null,
    show_footer_brand: document.getElementById("hoShowFooterBrand").checked,
    before_cfg: state.lastApply?.before_cfg || null,
    after_cfg: state.lastApply?.after_cfg || null,
    verify_report: state.lastApply?.verify_report || null,
    healthcheck_report: state.lastHealthcheck || null,
    discover_report: state.lastDiscover || null,
    include_plan_vlans: document.getElementById("hoIncVlans").checked,
    include_devices: document.getElementById("hoIncDevices").checked,
    include_healthcheck: document.getElementById("hoIncHealth").checked,
    include_diff: document.getElementById("hoIncDiff").checked,
    include_raw_backups: document.getElementById("hoIncBackups").checked,
  };
}

async function previewHandoverReport(openModal = false) {
  refreshHandoverReadyStatus();
  const metaLabel = document.getElementById("hoPreviewMeta");
  metaLabel.textContent = "正在生成 A4 验收报告预览...";
  const res = await api("/api/handover/preview", {
    method: "POST",
    body: JSON.stringify(collectHandoverPayload()),
  });
  if (!res.ok) {
    metaLabel.textContent = "预览生成失败";
    toast(res.error || "生成验收报告预览失败", true);
    return;
  }
  state.lastHandoverHtml = res.html || "";
  document.getElementById("handoverPreviewFrame").srcdoc = state.lastHandoverHtml;
  document.getElementById("handoverModalFrame").srcdoc = state.lastHandoverHtml;
  document.getElementById("hoModalTitle").textContent = `${res.project || "项目"} — A4 竣工验收单预览`;
  metaLabel.textContent = `已更新 · ${res.project || "未命名项目"}`;
  if (openModal) {
    document.getElementById("handoverPreviewModal").classList.remove("hidden");
  }
}

function printHandoverFrame(frameId) {
  const frame = document.getElementById(frameId);
  if (!frame || !frame.srcdoc) {
    toast("请先生成 A4 验收报告预览", true);
    return;
  }
  try {
    frame.contentWindow.focus();
    frame.contentWindow.print();
  } catch (e) {
    toast("调用打印失败：" + e.message, true);
  }
}

async function exportHandoverZip(triggerDownload = true) {
  const payload = collectHandoverPayload();
  const res = await api("/api/export-handover", {
    method: "POST",
    body: JSON.stringify(payload),
  });
  const boxApply = document.getElementById("handoverResultBox");
  const boxHo = document.getElementById("hoExportResultBox");
  if (!res.ok) {
    const errHtml = `<div class="finding-row critical">${esc(res.error || "导出交付包失败")}</div>`;
    if (boxHo) boxHo.innerHTML = errHtml;
    if (boxApply) {
      boxApply.classList.remove("hidden");
      boxApply.innerHTML = errHtml;
    }
    toast(res.error || "导出交付包失败", true);
    return;
  }
  const okHtml = `
    <div class="finding-row">
      <div class="slot-top">
        <span>已生成甲方交付包：<code>${esc(res.file_name)}</code> (${res.size_bytes} bytes)</span>
        <a class="btn btn-primary btn-xs" href="${esc(res.download_url)}" download="${esc(res.file_name)}">下载 ZIP</a>
      </div>
      <div class="muted mt-6">包含 ${esc((res.entries || []).length)} 个归档文件</div>
    </div>
  `;
  if (boxHo) boxHo.innerHTML = okHtml;
  if (boxApply) {
    boxApply.classList.remove("hidden");
    boxApply.innerHTML = okHtml;
  }
  toast(`甲方交付包已生成：${res.file_name}`);
  if (triggerDownload && res.download_url) {
    const a = document.createElement("a");
    a.href = res.download_url;
    a.download = res.file_name;
    document.body.appendChild(a);
    a.click();
    a.remove();
  }
}

/* ==================== 8. 视图 5：AI 助手、模型设置、诊断翻译与脱敏反馈 ==================== */
function fillAiFormFromProfile(p, isPreset = false) {
  state.editingProfileId = isPreset ? null : p.id;
  document.getElementById("aiIdInput").value = p.id || "";
  document.getElementById("aiNameInput").value = p.name || "";
  document.getElementById("aiProviderInput").value = p.provider || "custom";
  document.getElementById("aiBaseUrlInput").value = p.base_url || "";
  document.getElementById("aiModelInput").value = p.model || "";
  document.getElementById("aiTimeoutInput").value = p.timeout_sec ?? 30;
  document.getElementById("aiAllowEmptyKeyCheck").checked = !!p.allow_empty_key;
  document.getElementById("aiClearKeyCheck").checked = false;
  // API Key 输入框保持空白，避免明文回显
  document.getElementById("aiKeyInput").value = "";

  const badge = document.getElementById("aiKeyMaskBadge");
  if (!isPreset && p.has_key) {
    badge.className = "tag tag-ok";
    badge.textContent = `已保存密钥 (${p.key_masked})`;
  } else if (p.allow_empty_key) {
    badge.className = "tag tag-ok";
    badge.textContent = "本地免密钥模式";
  } else {
    badge.className = "tag";
    badge.textContent = "未配置密钥（本地功能照常可用）";
  }
}

function renderAiSettings() {
  const s = state.aiSettings;
  document.getElementById("aiConfigStatusHint").textContent = s.config_exists
    ? `当前激活模型：${s.active_profile || "-"}`
    : "尚未配置 AI 接口（未配置时本地功能照常可用）";

  const chips = document.getElementById("aiPresetChips");
  chips.innerHTML = (s.presets || [])
    .map((pr) => `<button class="preset-chip" data-preset-id="${esc(pr.id)}">${esc(pr.name)}</button>`)
    .join("");
  chips.querySelectorAll("[data-preset-id]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const pr = (s.presets || []).find((x) => x.id === btn.dataset.presetId);
      if (!pr) return;
      const existing = (s.profiles || []).find((x) => x.id === pr.id);
      fillAiFormFromProfile(existing || pr, !existing);
      toast(`已填入「${pr.name}」预设，请按需填写 API Key`);
    });
  });

  const list = document.getElementById("aiProfilesList");
  const profiles = s.profiles || [];
  list.innerHTML = profiles
    .map((p) => {
      const isAct = p.id === s.active_profile;
      const keyTag = p.has_key
        ? `<span class="tag tag-ok">${esc(p.key_masked)}</span>`
        : p.allow_empty_key
        ? `<span class="tag tag-ok">免密钥</span>`
        : `<span class="tag">无密钥</span>`;
      return `
        <div class="profile-item ${isAct ? "active" : ""}" data-prof-id="${esc(p.id)}">
          <div class="slot-top">
            <span>${esc(p.name)} ${isAct ? "· 当前激活" : ""}</span>
            ${keyTag}
          </div>
          <div class="muted mono">${esc(p.model)} · ${esc(p.timeout_sec)}s</div>
          <div class="muted mono">${esc(p.base_url)}</div>
        </div>
      `;
    })
    .join("");

  list.querySelectorAll("[data-prof-id]").forEach((el) => {
    el.addEventListener("click", async () => {
      const id = el.dataset.profId;
      const prof = profiles.find((x) => x.id === id);
      if (!prof) return;
      fillAiFormFromProfile(prof, false);
      if (s.config_exists && s.active_profile !== id) {
        const res = await api("/api/settings/ai", {
          method: "POST",
          body: JSON.stringify({ action: "set_active", active_profile: id }),
        });
        if (res.ok) {
          state.aiSettings = res;
          renderAiSettings();
          toast(`已切换当前激活模型为：${prof.name}`);
        }
      }
    });
  });

  const current = profiles.find((x) => x.id === s.active_profile) || profiles[0] || (s.presets || [])[0];
  if (current) fillAiFormFromProfile(current, false);
}

async function loadAiSettings() {
  const res = await api("/api/settings/ai");
  if (res.ok) {
    state.aiSettings = res;
    renderAiSettings();
  }
}

async function saveAiProfile() {
  const id = document.getElementById("aiIdInput").value.trim() || "custom-" + Date.now();
  const rawKey = document.getElementById("aiKeyInput").value.trim();
  const clear_key = document.getElementById("aiClearKeyCheck").checked;
  const profile = {
    id,
    name: document.getElementById("aiNameInput").value.trim() || id,
    provider: document.getElementById("aiProviderInput").value.trim() || "custom",
    base_url: document.getElementById("aiBaseUrlInput").value.trim(),
    model: document.getElementById("aiModelInput").value.trim(),
    timeout_sec: Number(document.getElementById("aiTimeoutInput").value) || 30,
    allow_empty_key: document.getElementById("aiAllowEmptyKeyCheck").checked,
    clear_key,
    keep_existing_key: !clear_key && rawKey === "",
  };
  if (rawKey !== "") {
    profile.api_key = rawKey;
  }

  const res = await api("/api/settings/ai", {
    method: "POST",
    body: JSON.stringify({
      action: "upsert",
      active_profile: id,
      profile,
    }),
  });
  if (!res.ok) {
    toast(res.error || "保存 AI 配置失败", true);
    return;
  }
  state.aiSettings = res;
  renderAiSettings();
  toast(`已保存并启用「${profile.name}」`);
}

async function testAiConnection() {
  const box = document.getElementById("aiTestResultBox");
  box.innerHTML = `<span class="muted">正在测试模型接口连通性...</span>`;
  const rawKey = document.getElementById("aiKeyInput").value.trim();
  const payload = {
    profile_id: document.getElementById("aiIdInput").value.trim() || null,
    base_url: document.getElementById("aiBaseUrlInput").value.trim(),
    model: document.getElementById("aiModelInput").value.trim(),
    timeout_sec: Number(document.getElementById("aiTimeoutInput").value) || 30,
    allow_empty_key: document.getElementById("aiAllowEmptyKeyCheck").checked,
  };
  if (rawKey !== "") payload.api_key = rawKey;

  const res = await api("/api/ai/test", {
    method: "POST",
    body: JSON.stringify(payload),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn"><strong>离线模式提示：</strong>${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical"><strong>连接未通过：</strong>${esc(res.error || "请求失败")}</div>`;
    return;
  }
  box.innerHTML = `<div class="finding-row"><span class="tag tag-ok">连接成功 · ${res.latency_ms} ms</span> <span class="ml-8 mono">${esc(res.model)}</span> <span class="ml-8">回复：${esc(res.reply_preview)}</span></div>`;
}

async function deleteAiProfile() {
  const id = document.getElementById("aiIdInput").value.trim();
  if (!id) return;
  if (!confirm(translateText(`确定删除已保存的模型配置「${id}」？`))) return;
  const res = await api("/api/settings/ai", {
    method: "POST",
    body: JSON.stringify({ action: "delete", profile: { id } }),
  });
  if (!res.ok) {
    toast(res.error || "删除配置失败", true);
    return;
  }
  state.aiSettings = res;
  renderAiSettings();
  toast(`已删除模型配置 ${id}`);
}

/* ==================== 8.1 受控 AI 风险标签与一键带入下发区（自动预审，不自动执行） ==================== */
function riskBadgeHtml(level) {
  if (level === "critical") return `<span class="tag tag-crit">高危风险</span>`;
  if (level === "warn") return `<span class="tag tag-warn">风险提醒</span>`;
  return `<span class="tag tag-ok">预审安全</span>`;
}

function renderSuggestedCommandsHtml(list) {
  return (list || [])
    .map((c) => {
      const reasons = Array.isArray(c.risk_reasons) && c.risk_reasons.length
        ? `<div class="muted mt-6">风险说明：${esc(c.risk_reasons.join("；"))}</div>`
        : "";
      const rowCls = c.risk_level === "critical" ? "critical" : c.risk_level === "warn" ? "warn" : "";
      return `<div class="finding-row ${rowCls}">
        <div class="row-gap">
          <code>${esc(c.command)}</code>
          ${riskBadgeHtml(c.risk_level)}
          <span class="tag tag-warn">需人工确认</span>
          <span class="muted">${esc(c.purpose || "")}</span>
        </div>
        ${reasons}
      </div>`;
    })
    .join("");
}

async function carryCommandsToApply(commandsText, vendorId, sourceLabel) {
  const clean = String(commandsText || "").trim();
  if (!clean) {
    toast("暂无可带入的命令", true);
    return;
  }
  const applyVendor = document.getElementById("applyVendorSelect");
  if (vendorId && state.vendors.some((v) => v.id === vendorId)) {
    applyVendor.value = vendorId;
  }
  document.getElementById("applyCommandsEditor").value = clean;
  switchView("apply");
  await runPreflight();
  toast(`已从${sourceLabel}带入下发区并完成防失联预审，请人工核对后再决定是否下发`);
}

async function runAiPlan() {
  const box = document.getElementById("aiPlanResultBox");
  const requirement = document.getElementById("aiPlanReqInput").value.trim();
  if (!requirement) {
    toast("请先输入项目规划需求描述", true);
    return;
  }
  const basedOnCurrent = document.getElementById("aiPlanBasedOnCurrent").checked;
  const default_vendor = document.getElementById("aiPlanVendorSelect").value || "huawei_vrp";
  box.innerHTML = `<span class="muted">正在生成规划草案...</span>`;

  const res = await api("/api/ai/plan", {
    method: "POST",
    body: JSON.stringify({
      requirement,
      default_vendor,
      current_plan: basedOnCurrent ? state.planObj : null,
    }),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "生成规划草案失败")}</div>`;
    return;
  }
  state.lastAiPlan = res;
  const p = res.plan || {};
  const vlanCount = Array.isArray(p.vlans) ? p.vlans.length : 0;
  const devCount = Array.isArray(p.devices) ? p.devices.length : 0;
  const linkCount = Array.isArray(p.links) ? p.links.length : 0;
  const changesHtml = (res.changes || []).length
    ? `<div class="mt-6"><strong>要点摘要：</strong>${esc(res.changes.join("；"))}</div>`
    : "";
  const portHtml = (res.port_summary || []).length
    ? `<div class="muted mt-6">端口/上联：${esc(res.port_summary.join("；"))}</div>`
    : "";
  box.innerHTML = `
    <div class="subcard">
      <div class="slot-top">
        <strong>规划草案：${esc(p.project || "未命名项目")}</strong>
        <div class="row-gap">
          <span class="tag tag-ok">${vlanCount} 个 VLAN</span>
          <span class="tag tag-ok">${devCount} 台设备</span>
          <span class="tag">${linkCount} 条链路</span>
          <button class="btn btn-primary btn-xs" id="applyAiPlanDraftBtn" type="button">一键填入当前方案</button>
        </div>
      </div>
      <div class="mt-6">${esc(res.summary || "")}</div>
      ${changesHtml}
      ${portHtml}
      <div class="muted mt-6">点击「一键填入当前方案」仅会回填到当前表单与 JSON 编辑区，不会自动覆盖磁盘文件或下发到设备。</div>
    </div>
  `;
  document.getElementById("applyAiPlanDraftBtn").addEventListener("click", () => {
    if (!state.lastAiPlan?.plan) return;
    state.planObj = JSON.parse(JSON.stringify(state.lastAiPlan.plan));
    syncEditorAndVisual();
    if (!state.activePlanFile) {
      document.getElementById("activePlanTitle").textContent = "AI 规划草案（未保存）";
      document.getElementById("activePlanBadge").textContent = "待核对保存";
    }
    document.getElementById("savePlanBtn").disabled = false;
    toast("规划草案已填入编辑区，请核对后手动点击「保存方案」");
  });
}

async function runAiInvestigate() {
  const box = document.getElementById("aiInvResultBox");
  const symptom = document.getElementById("aiInvSymptomInput").value.trim();
  if (!symptom) {
    toast("请先填写故障现象描述", true);
    return;
  }
  const vendor_id = document.getElementById("hcVendorSelect").value || "huawei_vrp";
  const max_steps = Number(document.getElementById("aiInvMaxSteps").value) || 3;
  box.className = "";
  box.innerHTML = `<span class="muted">正在分步执行只读排障查询...</span>`;

  const res = await api("/api/ai/investigate", {
    method: "POST",
    body: JSON.stringify({
      ...buildTransportPayload(),
      vendor_id,
      symptom,
      max_steps,
    }),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "自动只读排障失败")}</div>`;
    return;
  }
  state.lastAiInvestigate = res;

  const stepsHtml = (res.steps || [])
    .map((st) => {
      const cls = st.blocked ? "inv-step inv-step-blocked" : "inv-step";
      const badge = st.blocked
        ? `<span class="tag tag-crit">已安全拦截</span>`
        : `<span class="tag tag-ok">只读已执行 · ${esc(st.duration_ms ?? 0)} ms</span>`;
      const detail = st.blocked
        ? `<div class="mt-6">拦截原因：${esc(st.block_reason || "非只读命令")}</div>`
        : `<details class="raw-fold mt-6"><summary>查看脱敏回显摘要</summary>${renderLogPreBlock(st.output || "(无输出)")}</details>`;
      return `
        <div class="${cls}">
          <div class="slot-top">
            <div class="row-gap">
              <strong>步骤 ${esc(st.step)}</strong>
              <code>${esc(st.command)}</code>
            </div>
            ${badge}
          </div>
          ${st.reason ? `<div class="muted mt-6">目的：${esc(st.reason)}</div>` : ""}
          ${detail}
        </div>
      `;
    })
    .join("");

  const portsHtml = (res.located_ports || []).length
    ? `<div class="row-gap mt-6"><span class="muted">定位端口：</span>${res.located_ports.map((p) => `<span class="tag tag-warn mono">${esc(p)}</span>`).join("")}</div>`
    : "";
  const suggList = res.suggested_commands || [];
  const carryBtnHtml = suggList.length
    ? `<button class="btn btn-primary btn-xs" id="carryInvCmdsBtn" type="button">一键带入下发区（自动预审）</button>`
    : "";

  box.innerHTML = `
    <div class="subcard">
      <div class="slot-top">
        <strong>最终诊断：${esc(res.summary)}</strong>
        <div class="row-gap">
          ${res.blocked_count > 0 ? `<span class="tag tag-crit">已拦截 ${esc(res.blocked_count)} 条非只读提议</span>` : `<span class="tag tag-ok">全程只读安全</span>`}
          ${carryBtnHtml}
        </div>
      </div>
      <div class="mt-6">可能根因：${esc((res.causes || []).join("；") || "-")}</div>
      ${portsHtml}
      ${suggList.length ? `<div class="mt-10">${renderSuggestedCommandsHtml(suggList)}</div>` : ""}
      ${(res.next_steps || []).length ? `<div class="muted mt-6">后续建议：${esc(res.next_steps.join("；"))}</div>` : ""}
    </div>
    <div class="mt-10">
      <strong>排查轨迹（共 ${(res.steps || []).length} 步）</strong>
      ${stepsHtml || `<div class="muted mt-6">无需额外查询即得出结论。</div>`}
    </div>
  `;

  if (suggList.length) {
    document.getElementById("carryInvCmdsBtn").addEventListener("click", () => {
      const text = suggList.map((c) => c.command).filter(Boolean).join("\n");
      carryCommandsToApply(text, res.vendor_id || vendor_id, "只读排障结论");
    });
  }
}

async function runAiDiagnose() {
  const box = document.getElementById("diagResultBox");
  box.innerHTML = `<span class="muted">正在分析设备回显...</span>`;
  const vendor_id = document.getElementById("diagVendorSelect").value;
  const management_vlan = Number(document.getElementById("applyMgmtVlanInput").value) || 99;
  const res = await api("/api/ai/diagnose", {
    method: "POST",
    body: JSON.stringify({
      vendor_id,
      management_vlan,
      raw_echo: document.getElementById("diagEchoInput").value,
      help_output: document.getElementById("diagHelpInput").value,
      verify_report: state.lastApply?.verify_report || null,
    }),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "AI 诊断请求失败")}</div>`;
    return;
  }
  state.lastAiDiagnose = res;
  const suggList = res.suggested_commands || [];
  const cmds = renderSuggestedCommandsHtml(suggList);
  const carryBtnHtml = suggList.length
    ? `<button class="btn btn-primary btn-xs" id="carryDiagCmdsBtn" type="button">一键带入下发区（自动预审）</button>`
    : "";
  box.className = "mt-10";
  box.innerHTML = `
    <div class="subcard">
      <div class="slot-top">
        <strong>诊断结论：${esc(res.summary)}</strong>
        ${carryBtnHtml}
      </div>
      <div class="mt-6">可能根因：${esc((res.causes || []).join("；") || "-")}</div>
      <div class="mt-6">${cmds}</div>
    </div>
  `;
  if (suggList.length) {
    document.getElementById("carryDiagCmdsBtn").addEventListener("click", () => {
      const text = suggList.map((c) => c.command).filter(Boolean).join("\n");
      carryCommandsToApply(text, res.vendor_id || vendor_id, "故障诊断");
    });
  }
}

async function runAiTranslate() {
  const box = document.getElementById("transResultBox");
  box.innerHTML = `<span class="muted">正在转换目标品牌配置...</span>`;
  const target_vendor = document.getElementById("transTargetVendor").value;
  const res = await api("/api/ai/translate", {
    method: "POST",
    body: JSON.stringify({
      source_vendor: document.getElementById("transSourceVendor").value,
      target_vendor,
      source_config: document.getElementById("transSourceInput").value,
    }),
  });
  if (res.offline_hint) {
    box.innerHTML = `<div class="finding-row warn">${esc(res.message)}</div>`;
    return;
  }
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "配置翻译失败")}</div>`;
    return;
  }
  state.lastAiTranslate = res;
  const carryBtnHtml = String(res.translated_config || "").trim()
    ? `<button class="btn btn-primary btn-xs" id="carryTransCmdsBtn" type="button">一键带入下发区（自动预审）</button>`
    : "";
  box.className = "mt-10";
  box.innerHTML = `
    <div class="slot-top mb-10">
      <strong>目标品牌 CLI 草案（${esc(res.target_vendor || target_vendor)}）</strong>
      ${carryBtnHtml}
    </div>
    <pre class="cli-pre">${esc(res.translated_config)}</pre>
    <div class="muted mt-6">迁移说明：${esc((res.notes || []).join("；"))}</div>
  `;
  if (String(res.translated_config || "").trim()) {
    document.getElementById("carryTransCmdsBtn").addEventListener("click", () => {
      carryCommandsToApply(res.translated_config, res.target_vendor || target_vendor, "配置翻译");
    });
  }
}

async function exportFeedbackZip() {
  const box = document.getElementById("fbResultBox");
  const res = await api("/api/export-feedback", {
    method: "POST",
    body: JSON.stringify({
      vendor_hint: document.getElementById("fbVendorHint").value.trim(),
      model_hint: document.getElementById("fbModelHint").value.trim(),
      issue_note: document.getElementById("fbIssueNote").value.trim(),
      discover_log: state.lastDiscover ? JSON.stringify(state.lastDiscover, null, 2) : null,
      healthcheck_log: state.lastHealthcheck ? JSON.stringify(state.lastHealthcheck, null, 2) : null,
      unapplied_log: state.lastApply ? JSON.stringify(state.lastApply.verify_report, null, 2) : null,
    }),
  });
  if (!res.ok) {
    box.innerHTML = `<div class="finding-row critical">${esc(res.error || "导出脱敏反馈包失败")}</div>`;
    return;
  }
  box.innerHTML = `
    <div class="finding-row">
      <div class="slot-top">
        <span>已生成脱敏诊断包：<code>${esc(res.file_name)}</code> (${res.size_bytes} bytes)</span>
        <a class="btn btn-primary btn-xs" href="${esc(res.download_url)}" download="${esc(res.file_name)}">下载脱敏 ZIP</a>
      </div>
    </div>
  `;
  toast(`脱敏诊断包已生成：${res.file_name}`);
}

function updateSourceLabel(id) {
  const map = {
    custom_mirror: "自定义加速源",
    mirror_ghproxy: "国内加速源 (gh-proxy)",
    mirror_ghfast: "国内加速源 (ghfast)",
    github_direct: "GitHub 直连",
  };
  return map[id] || id || "未知源";
}

function renderUpdateSettingsHint() {
  const el = document.getElementById("updateSettingsStatus");
  if (!el) return;
  const src = document.getElementById("updateSourceSelect")?.value || "auto";
  const mirror = document.getElementById("updateMirrorInput")?.value.trim() || "";
  const modeText =
    src === "github"
      ? "GitHub 直连"
      : src === "custom"
      ? `自定义加速前缀（${mirror || "未填写，将回退 GitHub 直连"}）`
      : mirror
      ? `自动（自定义优先 → 国内镜像 → GitHub 直连兜底）`
      : "自动（国内镜像优先 → GitHub 直连兜底）";
  el.textContent = `当前策略：${modeText}`;
}

async function loadUpdateSettings() {
  const res = await api("/api/settings/update");
  if (!res.ok) return;
  state.updateSettings = {
    source: res.source || "auto",
    custom_mirror_prefix: res.custom_mirror_prefix || "",
  };
  const sel = document.getElementById("updateSourceSelect");
  const inp = document.getElementById("updateMirrorInput");
  if (sel) sel.value = state.updateSettings.source;
  if (inp) inp.value = state.updateSettings.custom_mirror_prefix;
  renderUpdateSettingsHint();
}

async function saveUpdateSettings() {
  const source = document.getElementById("updateSourceSelect").value || "auto";
  const custom_mirror_prefix = document.getElementById("updateMirrorInput").value.trim();
  const res = await api("/api/settings/update", {
    method: "POST",
    body: JSON.stringify({ source, custom_mirror_prefix }),
  });
  if (!res.ok) {
    toast(res.error || "保存更新源设置失败", true);
    return;
  }
  state.updateSettings = {
    source: res.source,
    custom_mirror_prefix: res.custom_mirror_prefix || "",
  };
  renderUpdateSettingsHint();
  toast("更新源设置已保存至本机");
}

async function checkGithubUpdate() {
  const banner = document.getElementById("updateCheckBanner");
  banner.classList.remove("hidden");
  banner.innerHTML = `<span class="muted">正在多源顺序检查新版本...</span>`;
  const source = document.getElementById("updateSourceSelect")?.value || "";
  const mirror = document.getElementById("updateMirrorInput")?.value.trim() || "";
  const qs = new URLSearchParams();
  if (source) qs.set("source", source);
  if (mirror) qs.set("mirror", mirror);
  const res = await api(`/api/update/check${qs.toString() ? "?" + qs.toString() : ""}`);
  const srcTag = res.source_used
    ? `<span class="tag">${esc(updateSourceLabel(res.source_used))}</span>`
    : `<span class="tag">离线跳过</span>`;
  banner.innerHTML = `
    <div class="slot-top">
      <div>
        <strong>当前版本：v${esc(res.current_version || "2.2.1")}</strong>
        <span class="ml-8">${esc(res.message || "")}</span>
      </div>
      <div class="row-gap">
        ${srcTag}
        <span class="tag ${res.has_update ? "tag-warn" : "tag-ok"}">${res.has_update ? `发现新版本 ${esc(res.latest_version)}` : res.offline ? "当前离线" : "已是最新"}</span>
      </div>
    </div>
  `;
}

/* ==================== 全局快捷命令面板（Ctrl+K） ==================== */
let paletteItems = [];
let paletteActiveIdx = 0;

function buildPaletteCatalog() {
  const items = [
    { group: "视图", title: "切换到：方案与槽位", sub: "Alt+1 · 项目规划与多槽位管理", run: () => switchView("plans") },
    { group: "视图", title: "切换到：连接与摸底", sub: "Alt+2 · 串口 Console / SSH / 只读摸底", run: () => switchView("connect") },
    { group: "视图", title: "切换到：只读一键体检", sub: "Alt+3 · 4 大项体检与快捷命令片段", run: () => switchView("health") },
    { group: "视图", title: "切换到：安全下发与 Diff", sub: "Alt+4 · 防失联预审、下发核验与对比", run: () => switchView("apply") },
    { group: "视图", title: "切换到：AI 助手与设置", sub: "Alt+5 · 模型设置、诊断翻译与更新源", run: () => switchView("ai") },
    { group: "视图", title: "切换到：竣工交付", sub: "Alt+6 · A4 验收报告预览与交付包", run: () => switchView("handover") },
    { group: "主题", title: "主题：跟随系统", sub: "自动跟随 Windows 浅色/深色设置", run: () => setThemePreference("system") },
    { group: "主题", title: "主题：护眼浅色", sub: "暖米白柔和浅色主题", run: () => setThemePreference("light") },
    { group: "主题", title: "主题：柔和深色", sub: "低眩光深色主题", run: () => setThemePreference("dark") },
    {
      group: "显示",
      title: state.logHighlight ? "日志显示：切换为纯文本" : "日志显示：开启关键字高亮",
      sub: "不影响复制与导出原始纯文本",
      run: () => applyLogHighlightMode(!state.logHighlight),
    },
  ];

  const curVendor = document.getElementById("hcVendorSelect")?.value || "huawei_vrp";
  getSnippetsForVendor(curVendor).forEach((s) => {
    items.push({
      group: "当前厂商片段",
      title: `${s.label}`,
      sub: `${curVendor} · ${s.command}（回车复制）`,
      run: () => copyPlainText(s.command, `已复制命令：${s.command}`),
    });
  });

  const vendorIds = Object.keys(BUILTIN_SNIPPETS);
  vendorIds.forEach((vid) => {
    const vObj = state.vendors.find((v) => v.id === vid);
    const vName = vObj ? vObj.name : vid;
    BUILTIN_SNIPPETS[vid].forEach((s) => {
      items.push({
        group: "速查",
        title: `${vName} · ${s.label}`,
        sub: s.command,
        run: () => copyPlainText(s.command, `已复制 ${vName} 命令：${s.command}`),
      });
    });
    if (vObj?.commands?.save_config) {
      const saveCmd = vObj.commands.save_config;
      items.push({
        group: "速查",
        title: `${vName} · 保存配置`,
        sub: saveCmd,
        run: () => copyPlainText(saveCmd, `已复制保存命令：${saveCmd}`),
      });
    }
  });

  return items;
}

function renderPaletteList() {
  const listEl = document.getElementById("cmdPaletteList");
  if (!listEl) return;
  const query = (document.getElementById("cmdPaletteInput")?.value || "").trim().toLowerCase();
  const tokens = query ? query.split(/\s+/).filter(Boolean) : [];
  const all = buildPaletteCatalog();
  const displayItem = (it) => ({
    ...it,
    group: translateText(it.group),
    title: translateText(it.title),
    sub: translateText(it.sub),
  });
  paletteItems = all
    .map((it) => ({ it, shown: displayItem(it) }))
    .filter(({ it, shown }) => {
      if (!tokens.length) return true;
      const enText = (v) => translateTextEn(String(v ?? ""));
      const hay = [it.group, it.title, it.sub, shown.group, shown.title, shown.sub, enText(it.group), enText(it.title), enText(it.sub)].join(" ").toLowerCase();
      return tokens.every((t) => hay.includes(t));
    })
    .map(({ shown }) => shown)
    .slice(0, 40);

  if (paletteActiveIdx >= paletteItems.length) paletteActiveIdx = 0;
  if (!paletteItems.length) {
    listEl.innerHTML = `<div class="empty-box">未找到匹配的视图、主题或命令</div>`;
    return;
  }
  listEl.innerHTML = paletteItems
    .map(
      (it, idx) => `
      <button type="button" class="cmd-palette-item ${idx === paletteActiveIdx ? "active" : ""}" data-pal-idx="${idx}">
        <div class="cmd-palette-main">
          <span class="cmd-palette-title">${esc(it.title)}</span>
          <span class="cmd-palette-sub mono">${esc(it.sub)}</span>
        </div>
        <span class="tag">${esc(it.group)}</span>
      </button>`
    )
    .join("");

  listEl.querySelectorAll("[data-pal-idx]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const item = paletteItems[Number(btn.dataset.palIdx)];
      closeCommandPalette();
      if (item) item.run();
    });
  });
  const activeEl = listEl.querySelector(".cmd-palette-item.active");
  if (activeEl) activeEl.scrollIntoView({ block: "nearest" });
}

function openCommandPalette() {
  const modal = document.getElementById("cmdPaletteModal");
  const inp = document.getElementById("cmdPaletteInput");
  if (!modal || !inp) return;
  paletteActiveIdx = 0;
  inp.value = "";
  modal.classList.remove("hidden");
  renderPaletteList();
  setTimeout(() => inp.focus(), 10);
}

function closeCommandPalette() {
  document.getElementById("cmdPaletteModal")?.classList.add("hidden");
}

/* ==================== 9. 事件绑定与初始化 ==================== */
function bindEvents() {
  // 导航与快捷键 Alt+1..6
  document.querySelectorAll(".nav-item[data-view]").forEach((btn) => {
    btn.addEventListener("click", () => switchView(btn.dataset.view));
  });
  window.addEventListener("keydown", (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      const modal = document.getElementById("cmdPaletteModal");
      if (modal && modal.classList.contains("hidden")) {
        openCommandPalette();
      } else {
        closeCommandPalette();
      }
      return;
    }
    if (e.altKey && ["1", "2", "3", "4", "5", "6"].includes(e.key)) {
      const map = ["plans", "connect", "health", "apply", "ai", "handover"];
      switchView(map[Number(e.key) - 1]);
    }
    if (e.key === "Escape") {
      document.getElementById("handoverPreviewModal")?.classList.add("hidden");
      closeCommandPalette();
    }
  });

  document.getElementById("cmdPaletteTriggerBtn").addEventListener("click", openCommandPalette);
  document.getElementById("cmdPaletteMobileBtn")?.addEventListener("click", openCommandPalette);
  document.getElementById("cmdPaletteModal").addEventListener("click", (e) => {
    if (e.target.id === "cmdPaletteModal") closeCommandPalette();
  });
  document.getElementById("cmdPaletteInput").addEventListener("input", () => {
    paletteActiveIdx = 0;
    renderPaletteList();
  });
  document.getElementById("cmdPaletteInput").addEventListener("keydown", (e) => {
    if (!paletteItems.length) return;
    if (e.key === "ArrowDown") {
      e.preventDefault();
      paletteActiveIdx = (paletteActiveIdx + 1) % paletteItems.length;
      renderPaletteList();
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      paletteActiveIdx = (paletteActiveIdx - 1 + paletteItems.length) % paletteItems.length;
      renderPaletteList();
    } else if (e.key === "Enter") {
      e.preventDefault();
      const item = paletteItems[paletteActiveIdx];
      closeCommandPalette();
      if (item) item.run();
    }
  });

  // 快捷命令片段栏
  document.getElementById("hcVendorSelect").addEventListener("change", renderSnippetsBar);
  document.getElementById("addSnippetBtn").addEventListener("click", addCustomSnippet);

  // 主题切换
  document.querySelectorAll(".seg-btn[data-theme-pref]").forEach((btn) => {
    btn.addEventListener("click", () => setThemePreference(btn.dataset.themePref));
  });

  // 语言切换（中 / EN）
  document.querySelectorAll("[data-lang-pref]").forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.dataset.langPref === "en" ? "en" : "zh-CN";
      if (state.lang === target) return;
      applyLanguage(target, true);
    });
  });

  // 顶栏按钮
  document.getElementById("connPillBtn").addEventListener("click", () => switchView("connect"));
  document.getElementById("quickHandoverBtn").addEventListener("click", () => switchView("handover"));
  document.getElementById("openBrowserBtn").addEventListener("click", async () => {
    const r = await api("/api/open-browser", { method: "POST" });
    toast(r.ok ? `已在系统浏览器打开 ${r.url}` : r.error || "打开浏览器失败", !r.ok);
  });
  document.getElementById("globalRefreshBtn").addEventListener("click", async () => {
    await Promise.all([loadHealth(), loadVendors(), loadPlans(true), loadSerialPorts(), refreshBackupsList()]);
    toast("本地状态已刷新");
  });

  // 方案子标签页与增删存导
  document.querySelectorAll("#planEditModeTabs .sub-tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      document.querySelectorAll("#planEditModeTabs .sub-tab").forEach((t) => t.classList.remove("active"));
      tab.classList.add("active");
      const mode = tab.dataset.planTab;
      document.getElementById("planPaneVisual").classList.toggle("active", mode === "visual");
      document.getElementById("planPaneJson").classList.toggle("active", mode === "json");
      document.getElementById("planPaneVendors").classList.toggle("active", mode === "vendors");
      if (mode === "visual") {
        try {
          state.planObj = JSON.parse(document.getElementById("planJsonEditor").value);
          syncVisualFromPlanObj();
        } catch {}
      }
    });
  });

  ["pfProject", "pfSite", "pfMgmtVlan", "pfUpdated"].forEach((id) => {
    document.getElementById(id).addEventListener("input", pullPlanObjFromVisual);
  });

  document.getElementById("addVlanRowBtn").addEventListener("click", () => {
    if (!state.planObj) state.planObj = { vlans: [], devices: [] };
    if (!Array.isArray(state.planObj.vlans)) state.planObj.vlans = [];
    state.planObj.vlans.push({ id: 100, name: "NEW_VLAN", subnet: "192.168.100.0/24", gateway: "192.168.100.1", note: "" });
    syncEditorAndVisual();
  });

  document.getElementById("addDeviceRowBtn").addEventListener("click", () => {
    if (!state.planObj) state.planObj = { vlans: [], devices: [] };
    if (!Array.isArray(state.planObj.devices)) state.planObj.devices = [];
    state.planObj.devices.push({
      id: "sw-" + (state.planObj.devices.length + 1),
      hostname: "ACC-SW-" + (state.planObj.devices.length + 1),
      role: "access",
      vendor: "huawei_vrp",
      model: "S5735",
      mgmt_ip: "192.168.99.20",
      baud: 9600,
    });
    syncEditorAndVisual();
  });

  document.getElementById("savePlanBtn").addEventListener("click", async () => {
    if (!state.activePlanFile) return;
    const text = document.getElementById("planJsonEditor").value;
    const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: state.activePlanFile, text }) });
    if (!res.ok) {
      toast(res.error || "保存方案失败", true);
      return;
    }
    try {
      state.planObj = JSON.parse(text);
      syncVisualFromPlanObj();
    } catch {}
    await Promise.all([loadHealth(), loadPlans(true)]);
    toast(`已保存方案 ${res.file}`);
  });

  document.getElementById("createPlanBtn").addEventListener("click", async () => {
    let name = document.getElementById("newPlanNameInput").value.trim();
    if (!name) {
      toast("请先输入新方案文件名", true);
      return;
    }
    if (!name.toLowerCase().endsWith(".json")) name += ".json";
    const plan = {
      project: name.replace(/\.json$/i, ""),
      site: "新建弱电间",
      updated: new Date().toISOString().slice(0, 10),
      management_vlan: 99,
      vlans: [{ id: 10, name: "OFFICE", subnet: "192.168.10.0/24", gateway: "192.168.10.1", note: "办公网" }],
      devices: [],
      links: [],
    };
    const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: name, plan }) });
    if (!res.ok) {
      toast(res.error || "新建失败", true);
      return;
    }
    document.getElementById("newPlanNameInput").value = "";
    state.activePlanFile = res.file;
    await Promise.all([loadHealth(), loadPlans(true)]);
    await openPlanFile(res.file);
    toast(`已创建并打开 ${res.file}`);
  });

  document.getElementById("deletePlanBtn").addEventListener("click", async () => {
    if (!state.activePlanFile) return;
    if (!confirm(translateText(`确定删除方案槽位 ${state.activePlanFile} ？`))) return;
    const res = await api("/api/plan/delete", { method: "POST", body: JSON.stringify({ file: state.activePlanFile }) });
    if (!res.ok) {
      toast(res.error || "删除失败", true);
      return;
    }
    state.activePlanFile = null;
    await Promise.all([loadHealth(), loadPlans(false)]);
    toast(`已删除 ${res.file}`);
  });

  document.getElementById("exportPlanJsonBtn").addEventListener("click", () => {
    const text = document.getElementById("planJsonEditor").value;
    if (!text) return;
    const blob = new Blob([text], { type: "application/json;charset=utf-8" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = (state.activePlanFile || "plan.json").split("/").pop();
    a.click();
    URL.revokeObjectURL(a.href);
  });

  async function importFileObj(file) {
    if (!file) return;
    const text = await file.text();
    const res = await api("/api/plans", { method: "POST", body: JSON.stringify({ file: file.name, text }) });
    if (!res.ok) {
      toast(res.error || "导入 JSON 失败", true);
      return;
    }
    state.activePlanFile = res.file;
    await Promise.all([loadHealth(), loadPlans(true)]);
    await openPlanFile(res.file);
    toast(`已导入方案槽位 ${res.file}`);
  }

  document.getElementById("importPlanFileInput").addEventListener("change", (e) => {
    importFileObj(e.target.files?.[0]);
    e.target.value = "";
  });

  const dz = document.getElementById("planDropZone");
  dz.addEventListener("dragover", (e) => {
    e.preventDefault();
    dz.classList.add("dragover");
  });
  dz.addEventListener("dragleave", () => dz.classList.remove("dragover"));
  dz.addEventListener("drop", (e) => {
    e.preventDefault();
    dz.classList.remove("dragover");
    importFileObj(e.dataTransfer?.files?.[0]);
  });

  // 连接与摸底事件
  document.querySelectorAll("#transportKindTabs .sub-tab").forEach((b) => {
    b.addEventListener("click", () => setTransportKind(b.dataset.transport));
  });
  ["mockScenarioSelect", "serialPortSelect", "serialBaudSelect", "sshHostInput"].forEach((id) => {
    document.getElementById(id).addEventListener("change", refreshConnSummaryPill);
    document.getElementById(id).addEventListener("input", refreshConnSummaryPill);
  });
  document.getElementById("quickMockToggleBtn").addEventListener("click", () => {
    setTransportKind("mock");
    toast("已切换至离线演示模式");
  });
  document.getElementById("refreshPortsBtn").addEventListener("click", loadSerialPorts);
  document.getElementById("runProbeBtn").addEventListener("click", runProbe);
  document.getElementById("runDiscoverBtn").addEventListener("click", () => runDiscover(null));
  document.getElementById("testGuardrailBlockBtn").addEventListener("click", () => runDiscover("system-view"));

  // 只读体检事件
  document.getElementById("runHealthcheckBtn").addEventListener("click", runHealthcheck);
  document.getElementById("fillSampleMacBtn").addEventListener("click", () => {
    document.getElementById("hcKeywordInput").value = "00:E0:FC:12:34:56";
  });

  // 安全下发与 Diff 事件
  document.getElementById("tplHuaweiUncommittedBtn").addEventListener("click", () => {
    setTransportKind("mock");
    document.getElementById("mockScenarioSelect").value = "huawei_two_phase";
    refreshConnSummaryPill();
    document.getElementById("applyVendorSelect").value = "huawei_vrp";
    document.getElementById("applyAutoActivateCheck").checked = false;
    document.getElementById("applyCommandsEditor").value = [
      "system-view",
      "vlan 200",
      "traffic-policy TP-OFFICE inbound",
    ].join("\n");
    toast("已填入华为两阶段未提交 + 策略未生效演示命令");
  });

  document.getElementById("tplCiscoLockoutBtn").addEventListener("click", () => {
    document.getElementById("applyVendorSelect").value = "cisco_ios";
    document.getElementById("applyMgmtVlanInput").value = "99";
    document.getElementById("applyCommandsEditor").value = [
      "configure terminal",
      "interface GigabitEthernet1/0/24",
      "switchport trunk allowed vlan 10,20",
      "interface Vlan99",
      "shutdown",
    ].join("\n");
    runPreflight();
  });

  document.getElementById("runPreflightBtn").addEventListener("click", runPreflight);
  document.getElementById("runDryRunBtn").addEventListener("click", () => runApply(true));
  document.getElementById("runLiveApplyBtn").addEventListener("click", () => runApply(false));
  document.getElementById("refreshBackupsBtn").addEventListener("click", refreshBackupsList);
  document.getElementById("compareBackupsBtn").addEventListener("click", async () => {
    const before_file = document.getElementById("backupBeforeSelect").value;
    const after_file = document.getElementById("backupAfterSelect").value;
    if (!before_file || !after_file) {
      toast("请先在下拉框选择两个要对比的快照文件", true);
      return;
    }
    const res = await api("/api/diff", { method: "POST", body: JSON.stringify({ before_file, after_file }) });
    renderDiffReport(res);
  });
  document.getElementById("exportHandoverBtn").addEventListener("click", () => switchView("handover"));

  // 竣工交付中心事件
  document.getElementById("hoPlanSelect").addEventListener("change", () => {
    const slot = state.slots.find((s) => s.file === document.getElementById("hoPlanSelect").value);
    if (slot) {
      document.getElementById("hoProjectName").value = slot.project || "";
    }
    refreshHandoverReadyStatus();
    previewHandoverReport(false);
  });
  ["hoProjectName", "hoReportHeader", "hoClientName", "hoContractorName", "hoOperator", "hoAcceptDate", "hoNotes"].forEach((id) => {
    document.getElementById(id).addEventListener("input", saveHandoverMeta);
    document.getElementById(id).addEventListener("change", saveHandoverMeta);
  });
  document.getElementById("hoShowFooterBrand").addEventListener("change", () => {
    saveHandoverMeta();
    previewHandoverReport(false);
  });
  document.getElementById("previewHandoverBtn").addEventListener("click", () => previewHandoverReport(false));
  document.getElementById("downloadHandoverZipBtn").addEventListener("click", () => exportHandoverZip(true));
  document.getElementById("hoPrintInlineBtn").addEventListener("click", async () => {
    if (!state.lastHandoverHtml) await previewHandoverReport(false);
    printHandoverFrame("handoverPreviewFrame");
  });
  document.getElementById("hoOpenModalBtn").addEventListener("click", () => previewHandoverReport(true));
  document.getElementById("hoModalPrintBtn").addEventListener("click", () => printHandoverFrame("handoverModalFrame"));
  document.getElementById("hoModalCloseBtn").addEventListener("click", () => {
    document.getElementById("handoverPreviewModal").classList.add("hidden");
  });
  document.getElementById("handoverPreviewModal").addEventListener("click", (e) => {
    if (e.target.id === "handoverPreviewModal") {
      e.target.classList.add("hidden");
    }
  });

  document.getElementById("sendToAiDiagnoseBtn").addEventListener("click", () => {
    if (state.lastApply) {
      document.getElementById("diagVendorSelect").value = state.lastApply.vendor_id || "huawei_vrp";
      const echoes = (state.lastApply.steps || [])
        .map((s) => `$ ${s.command}\n${s.raw_output}`)
        .join("\n---\n");
      document.getElementById("diagEchoInput").value = echoes;
    }
    switchView("ai");
    toast("已将设备回显带入 AI 诊断面板");
  });

  // AI 副驾与设置事件
  document.getElementById("newCustomProfileBtn").addEventListener("click", () => {
    fillAiFormFromProfile(
      {
        id: "custom-" + Math.floor(Date.now() / 1000),
        name: "自定义 OpenAI 兼容网关",
        provider: "custom",
        base_url: "https://api.example.com/v1",
        model: "custom-model-id",
        timeout_sec: 30,
        allow_empty_key: false,
      },
      true
    );
  });
  document.getElementById("saveAiProfileBtn").addEventListener("click", saveAiProfile);
  document.getElementById("testAiConnBtn").addEventListener("click", testAiConnection);
  document.getElementById("deleteAiProfileBtn").addEventListener("click", deleteAiProfile);
  document.getElementById("fillSamplePlanReqBtn").addEventListener("click", () => {
    document.getElementById("aiPlanReqInput").value =
      "规划 B 栋 3 层弱电间：办公网 VLAN 10（192.168.10.0/24）、监控网 VLAN 20（192.168.20.0/24）、访客 Wi-Fi VLAN 30（192.168.30.0/24）、管理网 VLAN 99（192.168.99.0/24）；1 台华为核心交换机 CORE-B3，2 台接入交换机 ACC-B3-1/2，上联 Trunk 放行全部业务和管理 VLAN。";
  });
  document.getElementById("runAiPlanBtn").addEventListener("click", runAiPlan);
  document.getElementById("fillSampleInvBtn").addEventListener("click", () => {
    document.getElementById("aiInvSymptomInput").value =
      "3 楼监控画面卡顿、部分摄像头时通时断，请排查端口错包、PoE 供电与生成树阻塞情况。";
  });
  document.getElementById("runAiInvestigateBtn").addEventListener("click", runAiInvestigate);
  document.getElementById("runAiDiagnoseBtn").addEventListener("click", runAiDiagnose);
  document.getElementById("runAiTranslateBtn").addEventListener("click", runAiTranslate);
  document.getElementById("runExportFeedbackBtn").addEventListener("click", exportFeedbackZip);
  document.getElementById("exportFeedbackModalBtn").addEventListener("click", () => {
    document.getElementById("feedbackSection").scrollIntoView({ behavior: "smooth" });
  });
  document.getElementById("checkUpdateBtn").addEventListener("click", checkGithubUpdate);
  document.getElementById("checkUpdateSettingsBtn").addEventListener("click", () => {
    checkGithubUpdate();
    document.getElementById("updateCheckBanner")?.scrollIntoView({ behavior: "smooth", block: "nearest" });
  });
  document.getElementById("saveUpdateSettingsBtn").addEventListener("click", saveUpdateSettings);
  document.getElementById("updateSourceSelect").addEventListener("change", renderUpdateSettingsHint);
  document.getElementById("updateMirrorInput").addEventListener("input", renderUpdateSettingsHint);

  // ==================== v2.3.0 导入导出事件绑定 ====================
  const bindClick = (id, fn) => {
    const el = document.getElementById(id);
    if (el) el.addEventListener("click", fn);
  };
  bindClick("downloadImportTemplateBtn", downloadTemplateXlsx);
  bindClick("chooseTabularFilesBtn", openImportFilePicker);
  bindClick("cancelImportPreviewBtn", resetImportPreview);
  bindClick("applyImportToNewSlotBtn", applyImportToNewSlot);
  bindClick("applyImportToCurrentPlanBtn", applyImportMergeToCurrent);
  const tabularInput = document.getElementById("importTabularFileInput");
  if (tabularInput) {
    tabularInput.addEventListener("change", async (e) => {
      const files = Array.from(e.target.files || []);
      e.target.value = "";
      await handleTabularFiles(files);
    });
  }
  const cfgImportInput = document.getElementById("deviceCfgImportInput");
  if (cfgImportInput) {
    cfgImportInput.addEventListener("change", async (e) => {
      const file = e.target.files?.[0];
      e.target.value = "";
      await importDeviceConfigFile(file);
    });
  }
  bindClick("exportCollectedCfgBtn", async () => {
    const collected = currentCollectedConfig();
    if (!collected) {
      toast("尚未采集到设备运行配置，请先在「连接与摸底」执行只读摸底，或先完成一次预演/下发", true);
      return;
    }
    const typedName = document.getElementById("deviceCfgExportName").value.trim();
    await exportDeviceConfigFrom(collected.content, typedName || collected.name, "采集配置");
  });
  bindClick("exportApplyCmdsBtn", async () => {
    const cmds = getApplyCommandsList().join("\n");
    const typedName = document.getElementById("deviceCfgExportName").value.trim() || "commands";
    await exportDeviceConfigFrom(cmds, typedName, "命令脚本");
  });
  bindClick("exportPortableSettingsBtn", exportPortableSettings);
  const portableInput = document.getElementById("importPortableSettingsInput");
  if (portableInput) {
    portableInput.addEventListener("change", async (e) => {
      const file = e.target.files?.[0];
      e.target.value = "";
      await importPortableSettingsFile(file);
    });
  }
}

(async function init() {
  setThemePreference(localStorage.getItem("switchkit_v2_theme_pref") || "system");
  applyLanguage(state.lang, false);
  loadHandoverMeta();
  bindEvents();
  refreshConnSummaryPill();
  renderSnippetsBar();
  try {
    await Promise.all([
      loadHealth(),
      loadVendors(),
      loadPlans(false),
      loadSerialPorts(),
      refreshBackupsList(),
      loadAiSettings(),
      loadUpdateSettings(),
    ]);
  } catch (e) {
    toast("初始化连接本地服务异常：" + e.message, true);
  }
})();
