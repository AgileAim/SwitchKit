# SwitchKit v2 正式架构规格文档（SPEC_V2）

- **版本**：v2.0.0-draft（阶段 1 基线）
- **日期**：2027-01-01
- **定位**：便携、离线优先、开源友好、多品牌通用的现场交换机调试工作台（桌面壳 + 网页双模式）
- **v1 保护原则**：本仓库 `E:\Gemini\SwitchKit-Rust\` 独立演进，严禁修改 v1 `E:\Gemini\现场交换机调试Agent\`、冷备母盘与 U 盘既有文件；规划数据与 v1 100% 互通。

---

## 一、双模式便携架构

### 1.1 技术栈
- **后端核心**：Rust + `tokio` + `axum` + `serde` / `serde_json` + `rust-embed`。
- **桌面壳**：Tauri v2（原生窗口封装，调用系统 WebView2 Runtime，安装包极小且无 Electron 冗余体积）。
- **静态资源**：前端 `frontend/` 编译期由 `rust-embed` 内嵌进单个可执行文件，运行时无需额外 Node/Python 环境即可离线打开。

### 1.2 运行与降级策略
1. **本地空闲端口服务**：启动时固定监听 `127.0.0.1:<port>`（默认 `port=0` 由操作系统分配空闲端口，杜绝端口冲突），同时挂载 API 与内嵌前端资源。
2. **默认桌面模式**：双击可执行文件直接打开独立 Tauri v2 桌面窗口，顶栏内置「在浏览器打开」按钮，点击通过 `POST /api/open-browser` 拉起系统默认浏览器访问同一实例地址。
3. **纯网页模式（`--web`）**：传入 `--web` 时跳过桌面窗口创建，直接启动 HTTP 服务并在系统默认浏览器打开（测试场景可叠加 `--no-open` 抑制弹窗）。
4. **无 WebView2 自动退化**：Windows 启动时仅做只读检测（查询注册表 `EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}` 与 `EdgeWebView\Application` 目录，绝不写入注册表）。若目标现场老旧机器未安装 WebView2 Runtime，或 Tauri 窗口初始化失败，程序自动降级为纯浏览器模式并打开默认浏览器，确保基础功能在任何 Win7/10/11 环境下均能交付使用。

---

## 二、外置品牌方言插件 `vendors/*.json`

### 2.1 设计目标
将 8 大品牌/家族全部外置为 `vendors/<vendor_id>.json` 数据插件，彻底解耦代码与厂商语法，社区贡献者无需安装 Rust 工具链或重新编译二进制，仅通过提交 JSON 即可扩展冷门型号与小众品牌。

| 品牌 ID | 品牌 / 操作系统 | 默认波特率 | CLI 命令族 | 典型 Netmiko / 串口标识 |
| :--- | :--- | :--- | :--- | :--- |
| `huawei_vrp` | 华为 VRP（含 CloudEngine/S 系列） | `9600` | `huawei` | `huawei_vrp_serial` |
| `h3c_comware` | 华三 H3C Comware | `9600` | `h3c` | `hp_comware_serial` |
| `ruijie_os` | 锐捷 RGOS | `9600` | `cisco` | `ruijie_os_serial` |
| `cisco_ios` | 思科 Cisco IOS / IOS-XE | `9600` | `cisco` | `cisco_ios_serial` |
| `tplink_jetstream` | TP-Link JetStream | `38400` | `cisco` | `tplink_jetstream_serial` |
| `zte_ros` | 中兴 ZTE-ROS（ZXR10） | `9600` | `cisco` | `zte_zxros_serial` |
| `maipu_os` | 迈普 Maipu OS | `9600` | `generic` | `maipu_serial` |
| `generic_cli` | 通用 / 冷门品牌（支持指定 `cli_family`） | `9600` | `huawei` / `cisco` | `generic_serial` |

> 阶段 1 先内置 `huawei_vrp.json`、`h3c_comware.json`、`cisco_ios.json` 三个完整示例 JSON，后续阶段补齐其余 5 个品牌文件。

### 2.2 通用 `activation_policy`（生效 / 提交 / 激活策略）
严禁在引擎代码中写死某一厂商的单一命令词（如仅硬编码 `commit` 或 `write`）。每个品牌 JSON 必须声明通用的 `activation_policy` 对象，包含四类结构：

1. **设备级生效策略（`device_actions`）**：
   - 声明提交/激活/保存等跨全局或两阶段配置模式动作（例如 `commit`、`save`、`save force`、`write memory`）；
   - 包含 `id`、`stage`（`commit` / `activate` / `save`）、`command`、`optional`、`require_confirm`、`when_prompt_regex`（可选，例如仅在提示符匹配两阶段标记时触发）、`auto_responses`（交互式确认提示匹配与应答，如 `[Y/N]` → `y`）、`description`。
2. **子视图 / 功能块级生效规则（`view_rules`）**：
   - 声明进入特定配置块或子视图后，需要额外补发才能生效的厂商语法动作（例如按实际语法配置 `apply`、`confirm`、`activate`、`commit`、`enable`、`undo shutdown`、`no shutdown`、`exit_view_trigger` 退出视图触发等）；
   - 包含 `id`、`scope`（如 `interface`、`vlan`、`acl`、`security_policy`、`routing`、`management` 等）、`match_commands`（触发关键词/模式）、`required_actions`（候选生效命令列表）、`trigger`（`after_block` / `on_exit_view` / `after_command`）、`auto_prompt`（是否在 UI 高亮提醒并等待人工确认）。
3. **未生效 / 待确认 / 告警提示特征（`unapplied_signals`）**：
   - 包含两类特征规则：
     - `prompt_patterns`：提示符变化特征（如两阶段未提交标记 `[*...]`、`[~...]`）；
     - `output_patterns`：回显关键词/正则特征（如 `Warning`、`Error`、`uncommitted`、`not applied`、`take effect`、`confirm`、`disabled`、`shutdown` 等），带 `severity`（`error` / `warn` / `info`）与可读提示 `hint`。
4. **改后核验策略（`post_apply_verify`）**：
   - 声明抓运行配置的只读命令 `fetch_running_cmd`、关闭分页命令 `disable_paging_cmd`、配置对比忽略行模式 `ignore_line_patterns` 以及支持按功能块局部复核的模板。

---

## 三、配置「未生效」通用防漏三道保险（核心设计）

为彻底杜绝现场下发后“命令敲进去了、但实际没生效/忘提交/忘开端口/忘退出视图触发”的常见事故，SwitchKit v2 在执行引擎层面建立三道不绑定特定命令词的通用防漏防线：

### 第一道：回显与提示符实时监测
- 每次发送一条命令并收齐回显后，引擎实时执行两项检查：
  1. **提示符状态机比对**：与 `activation_policy.unapplied_signals.prompt_patterns` 比对，捕捉如华为 VRP 两阶段模式的 `[*Sysname]`、`[~Sysname]` 等未提交状态变化；
  2. **回显异常/待生效词扫瞄**：与 `output_patterns` 比对，捕捉 `Warning`、`Error`、`uncommitted`、`not applied`、`take effect`、`confirm`、`disabled`、`shutdown` 等信号。
- 命中后第一时间在终端与任务卡片上按等级标亮（红/橙/黄），记录触发的原始命令、提示符前后快照与完整回显片段。

### 第二道：外置规则自动补全 / 提醒
- 在渲染预览与逐块下发阶段，引擎根据 `vendors/*.json` 中的 `activation_policy.view_rules` 与 `device_actions` 自动识别已配置的视图或功能块：
  - 若目标配置块缺失对应的生效/激活/开启/退出触发/保存动作（如接口配了 IP 却仍处 `shutdown` 状态、两阶段系统未追加 `commit`、策略视图未触发 `apply`/`confirm`/`activate`），在执行前和子视图结束时**主动提醒**，并提供「确认补发」按钮；
  - 涉及改变链路或保存覆写的动作必须经过**人工确认**后才补发，避免静默误操作。

### 第三道：下发后「预期 vs 实际运行配置（`after.cfg`）」自动生效核验（Post-Apply Verify）
- 批次下发完成后，引擎按 `post_apply_verify.fetch_running_cmd` 自动只读抓取最新运行配置（落盘为 `*_after.cfg`），与本次下发的预期关键配置项做结构化核验：
  - 区分三态：**已确认生效（绿色）**、**语法差异/需人工复核（黄色）**、**已下发但未生效（红色告警）**；
  - 所有未生效条目直接标红展示，并附带该条命令下发时的**原始设备回显**与提示符记录；
  - 提供「**一键交给 AI 诊断缺失生效步骤**」入口：在严格只读护栏下，结合设备原始回显、`after.cfg` 差异以及现场 `?` / `help` 只读探测结果，定位是否缺失提交/激活/使能/退出触发等步骤，给出建议补发命令，经人工确认后方可执行并再次复核。

---

## 四、AI 副驾与开源友好设计

1. **AI 只读自动排障闭环**：
   - AI 默认与强制运行在**严格只读护栏**之下（仅允许 `display`/`show`/`dir`/`ping` 等只读与 `?`/`help` 探测命令），引擎层硬拦截任何写操作、重启、清配置与擦除命令；
   - AI 给出的修复或补齐建议必须转为待审命令清单，经现场工程师逐条或批量人工确认后，才由执行引擎下发。
2. **下发前防失联红线预审**：
   - 下发前自动静态扫描命令清单，拦截或强警告以下高危风险：
     - 覆盖 Trunk 原有放行 VLAN（例如在已有 Trunk 口使用不含 `add` 的全量替换语句）；
     - 误删/关闭管理接口、管理 VLAN（`management_vlan`）或当前默认路由；
     - 批量重置/清空或影响上联聚合口的变更。
3. **跨品牌旧配置一键翻译**：
   - 解析旧设备导出配置至品牌无关中间表示（IR：VLAN、SVI、Trunk/Access 端口、静态路由、管理服务），再按目标品牌 `vendors/*.json` 模板与 `activation_policy` 生成新配置草案并标注不可直译项。
4. **BYOK（自带密钥）与离线可用**：
   - 支持任意 OpenAI 兼容接口（智谱 GLM、DeepSeek、本地 Ollama 等），用户自行配置 `base_url` / `model` / `api_key`（密钥仅留本地非入库配置或环境变量）；
   - **断网离线状态下，所有基础核心功能（规划编辑、校验、配置生成、串口/SSH 下发、防漏三道保险、改前/改后 Diff、竣工交付包）100% 可用**。

---

## 五、数据 100% 兼容 v1 与零侵入便携原则

1. **v1 规划文件互通**：
   - 直接读写同级目录 `plans/*.json`，无损兼容 v1 字段：`project`、`site`、`updated`、`management_vlan`、`vlans`、`monitoring`、`devices`、`links`；
   - 反序列化与序列化均保留未知扩展字段（`flatten`），确保 v1/v2 双向打开编辑不会丢字段。
2. **路径与安全边界**：
   - 所有文件访问均严格限制在便携数据目录内，防路径穿越（拒绝 `..`、绝对路径、非 `.json` 后缀）；
   - 默认保护 `plans/plan.example.json` 示例模板不可被接口误删。
3. **便携零留痕**：
   - 配置、规划（`plans/`）、品牌规则（`vendors/`）、日志、备份快照与竣工交付包全部保存在程序同级便携目录；
   - **零注册表写入、零 C 盘 `%APPDATA%` 留痕**，拷贝到任意 U 盘或新电脑即可开箱使用。

---

## 六、分阶段实施路线图

- **阶段 1（当前已完成）**：本机 Rust + MSVC 编译环境搭建；独立仓库与 `SPEC_V2.md` 落盘；Tauri v2 桌面壳 + Axum/Tokio/`rust-embed` 双模式骨架；`--web` 与无 WebView2 自动退化；`plans/` 兼容读写 API、`vendors/*.json` 通用 `activation_policy` 加载 API（含 3 个示例 JSON）；轻量双主题前端（含顶栏「在浏览器打开」按钮）；单元测试与冒烟验证。
- **阶段 2**：补齐其余 5 个品牌方言 JSON（`ruijie_os` / `tplink_jetstream` / `zte_ros` / `maipu_os` / `generic_cli`）；接入 Rust 串口（`serialport`）与 SSH 传输层；落地配置渲染与「未生效」三道保险引擎（含模拟设备单测）。
- **阶段 3**：落地下发前防失联红线预审、改前/改后高亮 Diff、只读健康体检与竣工交付包导出。
- **阶段 4**：接入 BYOK AI 副驾（只读排障闭环、未生效根因诊断与跨品牌配置翻译）及完整 CI/Release 便携打包。
