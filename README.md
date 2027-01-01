# SwitchKit

简体中文 | [English](README_EN.md)

[![Release](https://img.shields.io/github/v/release/AgileAim/SwitchKit?label=release)](https://github.com/AgileAim/SwitchKit/releases)
[![License](https://img.shields.io/badge/license-MIT-blue)](./LICENSE)
[![Windows x64](https://img.shields.io/badge/Windows%20x64-~8%20MB%20single%20file-0078D6?logo=windows)](https://github.com/AgileAim/SwitchKit/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/AgileAim/SwitchKit/ci.yml?label=CI)](https://github.com/AgileAim/SwitchKit/actions/workflows/ci.yml)

**现场多品牌交换机便携调试工作台**——绿色便携、纯本地运行、零预置密钥，内置只读安全拦截、防配置漏生效三道保险与可选自带密钥 AI 副驾，支持 8 大厂商方言，下载即用。

![SwitchKit 完整流程演示：连接模拟设备、只读体检、Ctrl+K 速查、防漏预审与竣工交付](docs/assets/demo.gif)

---

## 快速上手（3 分钟体验核心功能）

### 零门槛开箱：下载即用，没有真机也能体验

1. 打开 [GitHub Releases](https://github.com/AgileAim/SwitchKit/releases)，下载 **绿色便携 ZIP** 或 **NSIS 安装包**；
2. 解压或安装后双击 `switchkit.exe` 即可打开原生桌面窗口；如果电脑缺少 WebView2 运行库，程序会自动切换到系统浏览器模式，功能完整可用；
3. **手边没有交换机？** 在「连接与摸底」里选择内置的**模拟模式**（例如「华为两阶段」场景），点击「连接并只读摸底」即可体验完整流程——所有体检、预审、配置对比与交付报告都能照常演练，无需任何真机、账号或 API Key。

- **界面语言**：支持顶栏一键切换简体中文 / English 界面，首次打开按系统语言自动选择，手动选择后记忆在本机。

### 功能一：陌生机房，一键只读体检 + 日志高亮 + 快捷片段

第一次进陌生机房，面对一台说不清配置历史的交换机，最怕误碰业务。在「只读一键体检」里选好品牌，点击「开始只读体检」，SwitchKit 会用**纯只读命令**完成端口错包/err-disable、PoE 过载、MAC/ARP 表与 STP 阻塞四项检查，并按高危、关注、正常分级给出结论。

- 回显中的 `UP`/`OK`/`PASS` 绿色高亮，`DOWN`/`ERR`/`FAIL` 红色高亮，`WARN`/`BLOCK` 琥珀黄高亮，IPv4、VLAN 与端口号柔和强调，一眼抓住关键行；右上角可随时切回「纯文本」或「复制原文」；
- 展开「快捷排查命令片段」栏，8 大厂商 × 5 个高频只读场景（接口状态、光模块功率、MAC/ARP、生成树、CPU/内存）随品牌自动切换，一键带入检查或复制；也可以把常用命令存成自己的片段。

![只读一键体检工作台：模拟设备已连接、绿黄红关键字高亮与快捷命令片段栏](docs/assets/ui-workbench.png)

### 功能二：多厂商防漏生效预审 + `Ctrl+K` 全局速查

配置明明敲进去了，业务却没通——多半是命令停在「已输入但未提交/未保存」的状态，或者某个子视图需要额外补一条激活命令。SwitchKit 在「安全下发与 Diff」中提供**改前预审**：自动识别思科 Trunk 漏写 `add` 覆盖原 VLAN、误关或误删管理 VLAN、误删默认路由、整机重置等高危命令，并用风险标签提醒；同时按各品牌生效策略提示需要补发的提交、启用或保存动作，把「配置漏生效」挡在点击下发之前。

临时想查某条命令怎么写？按 `Ctrl+K`（macOS 为 `Cmd+K`）或点击顶栏「快捷搜索」，输入「vlan」「保存」等关键词即可模糊检索视图、主题、高亮开关、当前厂商片段与 8 大厂商常用命令，方向键选中、回车直达。

![安全下发预审：风险标签、防漏生效提醒与改前改后 Diff](docs/assets/ui-preflight.png)

<details>
<summary>展开查看 <code>Ctrl+K</code> 全局命令面板截图</summary>

![Ctrl+K 全局命令面板：输入「保存」匹配 8 大厂商保存配置命令](docs/assets/ui-ctrlk.png)

</details>

### 功能三：改前改后 Diff + 一键竣工交付，抬头与页脚标识可自定义

每次下发前后，SwitchKit 自动抓取运行配置快照并落盘，在界面中给出**行级绿/红高亮 Diff**，直观确认改动是否真正进入运行配置；若发现遗漏项，会精确列出未生效条目并提示补发。

验收阶段切到「竣工交付」，填写项目名称、甲方单位、施工单位、现场工程师与备注，勾选要包含的内容，即可在线预览 A4 竣工验收单并打印或另存 PDF，也可以一键导出完整的甲方交付包 ZIP（内含可打印验收单、项目规划、改前改后配置与 Diff、体检报告）。报告抬头/交付单位可自定义，页脚工具标识可一键开关——需要正式无水印交付时取消勾选即可。

![竣工交付：浅色主题下的 A4 验收报告预览与自定义抬头、页脚标识开关](docs/assets/ui-handover.png)

---

## 为什么选择 SwitchKit：与传统 SSH 客户端的差异

| 能力维度 | 传统 SSH / 串口终端 | SwitchKit |
| :--- | :--- | :--- |
| 上手门槛 | 需要记命令、记提示符、记各厂商差异 | 8 大厂商外置方言，选品牌即用；模拟模式零门槛体验 |
| 只读安全 | 全靠人工自觉，容易误敲写命令 | 只读探测与体检强制经过只读安全拦截，杜绝误发写命令 |
| 配置漏生效 | 需人工判断是否提交/保存、是否进入运行配置 | 三道保险：实时提示符与回显监测、外置生效策略提醒、改前改后 Diff 核验 |
| 防失联 | 误关管理口、误删 VLAN 才发现断网 | 下发前静态预审，拦截 Trunk 漏写 `add`、误关管理 VLAN、整机重置等红线 |
| 日志可读性 | 黑底白字，关键行靠肉眼找 | 绿/红/黄关键字实时高亮，一键复制原始纯文本 |
| 命令速查 | 翻笔记或网页搜索 | `Ctrl+K` 全局面板，模糊检索命令、片段与视图 |
| 竣工资料 | 手工整理截图、配置与验收单 | 一键导出 A4 验收单与交付包 ZIP，抬头与页脚标识可自定义 |
| 运行方式 | 依赖本机环境与在线账号 | 单文件绿色便携、纯本地运行、零预置密钥；缺 WebView2 自动切换浏览器模式 |
| 扩展新品牌 | 等客户端发版 | 直接编辑或新增 `vendors/*.json`，无需重新编译 |
| AI 能力 | 多为在线订阅 | 可选自带密钥，多模型槽位自由切换；完全离线时核心功能不受影响 |

### 支持的厂商与方言

| 厂商 | 方言 ID | 适用系统 |
| :--- | :--- | :--- |
| 华为 | `huawei_vrp` | VRP |
| 华三 | `h3c_comware` | Comware |
| 思科 | `cisco_ios` | IOS / IOS-XE |
| 锐捷 | `ruijie_os` | RGOS |
| TP-Link | `tplink_jetstream` | JetStream |
| 中兴 | `zte_ros` | ROS / ZXR10 |
| 迈普 | `maipu_os` | Maipu OS |
| 通用冷门 CLI | `generic_cli` | 未知或冷门品牌命令行 |

以上方言均以 `vendors/*.json` 外置提供，新增品牌或冷门型号无需改动程序。

---

## 下载与安装

前往 [GitHub Releases](https://github.com/AgileAim/SwitchKit/releases) 下载最新正式版，每个版本提供两种 Windows x64 发行包，并附带 `SHA256SUMS.txt` 供校验：

| 发行格式 | 文件名示例 | 适用场景 | 特点 |
| :--- | :--- | :--- | :--- |
| **绿色便携版 ZIP** | `SwitchKit-v2.0.0-windows-x64-portable.zip` | U 盘随身携带、现场临时电脑 | 解压即用、零注册表写入、数据全部留在同级目录 |
| **NSIS 安装包** | `SwitchKit-v2.0.0-windows-x64-Setup.exe` | 个人固定笔记本、长期办公机 | 简中/英文向导、默认当前用户免提权安装、支持自定义路径与标准卸载 |

- **纯本地运行，零预置密钥**：两个发行包都不包含 `config.toml` 或任何 API Key，不联网也能完成全部核心调试工作；
- **无 WebView2 也能用**：若目标电脑未安装 WebView2 Runtime，启动后自动切换为系统默认浏览器模式，离线调试功能完整可用；
- **国内友好多源更新**：内置更新检查支持国内镜像优先、GitHub 直连与自定义加速前缀三种方式，单源短超时，断网时静默给出友好提示，不影响正常使用；
- 校验文件完整性：下载后可在 PowerShell 中运行 `Get-FileHash .\SwitchKit-v2.0.0-windows-x64-portable.zip -Algorithm SHA256`，与 `SHA256SUMS.txt` 中的值比对。

### 便携版目录结构

将 ZIP 解压到 U 盘或本地任意目录即可运行，**零注册表写入、零 C 盘 `%APPDATA%` 留痕**：

```text
SwitchKit/
├── switchkit.exe               # 单文件主程序（内嵌全部前端资源）
├── vendors/                    # 8 大品牌外置方言与生效策略 JSON
├── plans/                      # 项目规划槽位目录
│   └── plan.example.json
├── config.toml.example         # 自带密钥 AI 多模型配置模板（不含任何密钥）
├── LICENSE                     # MIT 开源许可证
├── THIRD_PARTY_LICENSES.txt    # 第三方 Rust 依赖许可证清单
└── README.md
```

### 启动方式

```powershell
# 1. 默认模式：双击或直接运行，打开原生桌面窗口（缺 WebView2 时自动退化为浏览器模式）
.\switchkit.exe

# 2. 纯浏览器模式：启动本地空闲端口服务并自动拉起系统默认浏览器
.\switchkit.exe --web

# 3. 指定监听端口与便携数据根目录
.\switchkit.exe --web --port 18830 --data-dir .
```

---

## 自带密钥 AI 配置与完全离线说明

- **完全离线可用**：不配置任何 API Key、不创建 `config.toml`、甚至完全断网时，规划槽位编辑、串口/SSH 连接、冷门机只读摸底、4 项只读体检、防失联预审、配置下发与三道保险核验、高亮 Diff、竣工交付包导出与脱敏反馈包导出**全部 100% 正常可用**。
- **配置自带密钥**：
  1. 打开界面左侧「**AI 助手与设置**」视图；
  2. 点击顶部的服务商预设芯片（智谱 GLM / DeepSeek / 通义千问 / OpenAI / 本地 Ollama / 本地 LM Studio）或点击「**+ 新建自定义**」；
  3. 自由填写或修改 `Base URL`、`Model ID`、超时秒数与你自己的 `API Key`（本地 Ollama / LM Studio 可勾选「本地免密钥服务」）；
  4. 点击「**测试连接**」验证延迟与响应，点击「**保存并设为当前激活模型**」即可写入同级 `config.toml`（可保存多套配置随时一键切换）；
  5. 也可手动将 `config.toml.example` 复制为 `config.toml` 进行编辑。**请勿将含有个人密钥的 `config.toml` 提交到 Git 或分享给他人。**
- 所有 AI 生成的建议命令都强制要求人工二次确认，不会自动下发到设备。

---

## 如何向社区贡献冷门机型方言

不懂 Rust 也可以直接新增或修改 `vendors/*.json` 参与贡献，详见 [CONTRIBUTING.md](./CONTRIBUTING.md)。若暂时不想手写规则，可直接使用仓库中的 [冷门交换机适配反馈表单](./.github/ISSUE_TEMPLATE/cold-switch-report.yml) 提交脱敏线索。

1. **现场采集并自动脱敏**：连接冷门交换机后，在「连接与摸底」运行一次只读摸底，随后在「AI 助手与设置」底部点击「**生成并下载脱敏诊断包**」——程序会自动抹除密码、团体字、令牌、IPv4、序列号 SN 与 MAC 地址，仅保留安全的 `?`/`help` 语法特征与未生效回显结构，可直接附在 GitHub Issue 中；
2. **新增品牌 JSON**：参照 `vendors/huawei_vrp.json` 或 `vendors/cisco_ios.json`，在 `vendors/` 下新建 `<vendor_id>.json`：
   - 填写基础只读命令 `commands`、分页抑制与翻页提示符 `paging`；
   - 在 `activation_policy` 中声明该品牌的提交/激活/保存动作（`device_actions`）、子视图补全规则（`view_rules`）、未生效提示特征（`unapplied_signals`）与改后核验命令（`post_apply_verify`）；
   - 在 `healthcheck` 与 `discover_probes` 中填写**纯只读**体检与探测命令（自动化校验会确保所有命令通过只读安全拦截）；
3. 提交 Pull Request 即可，合并后用户无需更新程序，直接把新 JSON 放进便携版 `vendors/` 目录或下载新版本即可生效。

---

## 开源安全与自行构建

- 所有正式发行包均由 GitHub Actions 公开流水线自动构建并附带 SHA-256 校验；
- 漏洞反馈请按 [SECURITY.md](./SECURITY.md) 通过 GitHub Private Vulnerability Reporting 私下提交，请勿在公开 Issue 中披露敏感细节；
- 本项目基于 [MIT License](./LICENSE) 开源，Copyright (c) 2027 AgileAim。第三方依赖许可证清单详见 [THIRD_PARTY_LICENSES.txt](./THIRD_PARTY_LICENSES.txt)。

自行构建需要 Windows 10/11 + Visual Studio Build Tools（C++ 桌面开发工作负载 + Windows SDK）+ Rust stable（`x86_64-pc-windows-msvc`）：

```powershell
# 运行全套自动化校验
cargo test

# 编译 Release 优化单文件
cargo build --release
```

---

## 社区与鸣谢

- 感谢 [LINUX DO](https://linux.do/) 社区的技术交流与开源氛围支持，欢迎在社区与 GitHub Issues 中反馈使用体验与冷门交换机适配线索。
- 感谢以下核心开源项目为 SwitchKit 提供底层支持：[Tauri](https://tauri.app/)（轻量桌面容器）、[Axum](https://github.com/tokio-rs/axum) 与 [Tokio](https://tokio.rs/)（本地 Web 服务与异步运行时）、[russh](https://github.com/Eugeny/russh)（纯 Rust SSH 协议栈）、[serialport](https://github.com/serialport/serialport-rs)（串口通信）、[similar](https://github.com/mitsuhiko/similar)（行级 Diff 算法）以及 [rust-embed](https://github.com/pyrossh/rust-embed)（单文件前端资源内嵌）。完整第三方依赖清单详见 [THIRD_PARTY_LICENSES.txt](./THIRD_PARTY_LICENSES.txt)。
