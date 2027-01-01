# SwitchKit v2（Rust）夜间无人值守推进任务单

- **制定时间**：2027-01-01
- **适用仓库**：`E:\Gemini\SwitchKit-Rust\`
- **软件名称与版权署名**：`SwitchKit` · `Copyright (c) 2027 AgileAim`（MIT License）
- **前置条件**：阶段 2（8 品牌外置方言 + 串口/SSH/Mock 传输层 + 冷门机只读探测 + 配置未生效通用防漏三道保险）已验收通过并提交本地 commit。
- **执行方式**：按顺序自主完成 **阶段 3 → 阶段 4**，无需等待人工交互；每完成一阶段即做本地 `git commit` 并写入对应回执文件。

---

## P0 铁律（全程最高优先级，任一条违反即中止并记录）

1. **绝不触碰 v1 与 U 盘**：严禁修改 `E:\Gemini\现场交换机调试Agent\`、`E:\Gemini\_USB母盘备份\` 及任何 U 盘文件。
2. **零密钥打包红线（极其重要）**：
   - 代码、前端资源、发行包、`config.toml.example` 及 Git 历史中**绝对禁止**出现任何真实 API Key 或密码。
   - AI 功能严格走 **BYOK（用户自带 Key）** 模式：由用户在界面设置页自行填写，仅保存在用户本地同级目录 `config.toml` 中。
   - `.gitignore` 与所有打包脚本必须**强制排除** `config.toml`、`.env`、`*.key`、`*secret*`。
   - 阶段 4 产出发布包前，必须对整个仓库与 `dist\` 目录执行正则密钥扫描，确认 **`SECRET_HITS=0`** 才算通过。
3. **只读硬护栏与通用防漏原则**：
   - 体检与 AI 自动排障路径只允许调用只读命令（强制经过 `assert_readonly_cmd()`），写操作必须由前端人工二次确认。
   - 配置「未生效」核验不得写死 `commit` 单一词，统一基于 `vendors/*.json` 的 `activation_policy` + 原始回显监测 + `after.cfg` 比对。
4. **不执行 `git push`、不修改系统全局配置**：所有测试均在本地 Mock/临时端口完成，测完立即释放进程与端口；PowerShell 输出强制 UTF-8（`chcp 65001`）。

---

## 阶段 3：高颜值前端重构 + 核心高阶业务 + BYOK AI 副驾

### 3.1 前端视觉自由发挥（高审美原生桌面工具质感）
- **设计定位**：由当前模型自由发挥，打造一套**现代、干净、克制、有专业工程软件质感**的界面（不要做成粗糙后台模板）。
- **核心视觉要求**：
  - **主题策略**：首次打开默认**跟随 Windows 系统浅色/深色自动切换**（`prefers-color-scheme`），同时支持右上角手动一键切换「跟随系统 / 暖米白护眼浅色 / 柔和深色」；高分屏清晰，排版层次分明、高信息密度但不拥挤。
  - 左侧精简图标导航 + 顶部一体化状态栏（显示当前运行模式、串口连接状态胶囊、**「在浏览器打开」**按钮、以及无 WebView2 退化浏览器时的温和兼容提示条）。
  - 主工作区清晰划分为 5 个核心视图：
    1. **方案与槽位**：100% 兼容 v1 `plans/*.json`（可视化编辑、多项目槽位切换/删除、JSON 拖放导入与导出）。
    2. **设备连接与摸底**：COM 口刷新、一键探测（支持「离线 Mock 演示模式」一键切换）、冷门机只读探命令（展示脱敏摸底摘要与命中品牌）。
    3. **只读一键体检**：4 大项（端口/PoE/MAC-ARP/STP）一键或单项体检、MAC/IP 关键字快速定位、红/黄/绿状态仪表卡与折叠原始回显。
    4. **安全下发与高亮 Diff**：下发前自动跑「防失联红线预审」、下发后展示「配置未生效通用核验报告（`verify_report`）」、以及改前 vs 改后绿/红高亮 Diff 对比，并支持一键导出「项目竣工交付包 (ZIP)」。
    5. **AI 副驾与设置**：BYOK AI 接口配置页，**内置快捷服务商预设**（智谱 GLM / DeepSeek / 通义千问 / OpenAI / 本地 Ollama & LM Studio / 自定义 OpenAI 兼容——选预设仅自动填入公开 Base URL 与推荐模型名，**API Key 永远留空**；不填 Key 时友好提示离线基础功能照常可用）、未生效回显一键诊断、跨品牌旧配置一键翻译、以及「导出脱敏反馈包（便于提交冷门机型 Issue）」和「检查更新（GitHub Releases 只读查询，指向 `AgileAim`，可手动触发，离线不报错）」。

### 3.2 Rust 后端补齐高阶引擎与 API（`src-tauri/src/`）
1. **只读体检引擎**（`ops/healthcheck.rs` → `POST /api/healthcheck`）：
   - 读取对应品牌 `vendors/*.json` 的只读体检命令，强制经过 `assert_readonly_cmd()`，自动分级识别高危异常（`err-disable`/`error-down`/CRC 错包/PoE 过载/环路）与提醒异常（光衰/STP 阻塞/非管理性 down），支持 MAC/IP 关键字归一化命中，支持 `mock: true`。
2. **改前改后配置 Diff**（`ops/diff.rs` → `GET /api/backups`、`POST /api/diff`）：
   - 使用 `similar` crate 计算行级 `added / removed / unchanged` 差异，严格限制在便携 `backups/` 单层目录防路径穿越。
3. **项目竣工交付包**（`ops/handover.rs` → `POST /api/export-handover`）：
   - 使用 `zip` crate 生成 `SwitchKit_Handover_<项目名>_<日期>.zip`，内含无外链可打印 `00_项目竣工验收单.html`、`01_项目规划.json`、`02_配置与Diff/`、`03_只读体检与摸底报告/`。
4. **下发前「防失联红线预审」**（`ops/preflight.rs` → `POST /api/preflight`）：
   - 静态规则扫描待下发命令：重点拦截/标红告警「Trunk 放行列表可能覆盖原 VLAN（如思科忘加 `add`）」「删除/关闭管理 VLAN 或管理接口」「误删默认路由」「全量清空 ACL」等高危变更。
5. **脱敏反馈包导出**（`ops/feedback.rs` → `POST /api/export-feedback`）：
   - 将最近一次摸底/体检/未生效告警日志经过 `sanitize_output()` 自动抹除密码、管理 IP、SN、Key 后打包成轻量 ZIP，方便社区用户提 Issue。
6. **BYOK AI 客户端**（`ai/client.rs` → `GET/POST /api/settings/ai`、`POST /api/ai/diagnose`、`POST /api/ai/translate`）：
   - 使用 `reqwest`（强制 `rustls-tls`，禁外部 OpenSSL DLL）直连任意 OpenAI 兼容接口。
   - 从便携目录 `config.toml` 读取配置（仅在用户保存时创建）；`GET /api/settings/ai` 返回掩码后的 Key 状态（`has_key: bool`，**不回传明文 Key**）。
   - 未配置 Key 时优雅返回 `{ ok: false, offline_hint: true, message: "未配置 AI API Key，本地串口/体检/Diff/打包功能不受影响" }`。

### 3.3 阶段 3 验收门槛
- `cargo test` 全绿（覆盖：体检分级与关键字定位、Diff 与路径穿越拦截、竣工 ZIP 完整性、防失联预审拦截、脱敏反馈包零敏感词、BYOK 无 Key 优雅降级）。
- `node --check` 校验前端 JS 语法 0 报错。
- `cargo build` 0 error，本地 HTTP 冒烟验证全部阶段 3 API（Mock 模式）通过并清理进程。
- 更新 `STATUS.md`，本地 `git commit`（不 push），写入回执：
  `E:\Gemini\_回执\20270101-Antigravity-SwitchKit-Rust阶段3全功能与高颜值前端.md`

---

## 阶段 4：Release 瘦身打包（绿色单 exe + 可选 NSIS 安装包）+ 开源合规 + 零密钥终审

### 4.1 开源发布门面补齐
- 软件名称固定为 **`SwitchKit`**，版权与作者署名固定为 **`AgileAim`**（`LICENSE` 使用 MIT 协议：`Copyright (c) 2027 AgileAim`）。
- 完善 `README.md`（项目定位、桌面壳+网页双模式用法、BYOK AI 快捷预设配置说明、离线使用说明、社区如何贡献 `vendors/*.json` 冷门机型）。
- 确认 `LICENSE`（MIT）与 `config.toml.example`（仅空字段占位，绝无真实 Key）齐备。
- 自动生成第三方 Rust 依赖许可证清单 `THIRD_PARTY_LICENSES.txt`（从 `Cargo.lock` 提取全部 crate 名称、版本与许可证信息）。

### 4.2 编译瘦身与双格式产物产出（输出至 `E:\Gemini\SwitchKit-Rust\dist\`）
1. 在 `Cargo.toml` 的 `[profile.release]` 配置体积与性能优化（`opt-level = "z"`、`lto = true`、`codegen-units = 1`、`strip = true`），并确认 `.cargo/config.toml` 静态链接 CRT（如不影响 Tauri/WebView2 链接；若 CRT 静态链接与某个依赖冲突则记录原因并采用默认稳定 release 构建）。
2. 执行 `cargo build --release`，组装 **绿色便携版** 至 `dist\portable\`：
   - `switchkit.exe`
   - `vendors\`（全部 8 个品牌 JSON）
   - `plans\plan.example.json`
   - `config.toml.example`
   - `LICENSE`、`THIRD_PARTY_LICENSES.txt`、`README.md`
   - **严格核验**：`dist\portable\` 中绝不包含 `config.toml`、`.env` 或任何测试临时文件。
3. **可选 NSIS 安装包**：若本机已具备 Tauri NSIS 打包条件（如 `cargo tauri build --bundles nsis` 可直接产出），生成 `SwitchKit-Setup.exe` 并拷入 `dist\`；若缺少 NSIS 工具则不阻塞流程，在回执中明确说明即可。

### 4.3 终极安全门禁与 Release 实测
1. 启动 `dist\portable\switchkit.exe --web --no-open --port 18830`，执行完整只读与 Mock 端到端冒烟测试（`/`, `/api/health`, `/api/vendors`, `/api/plans`, `/api/probe`, `/api/discover`, `/api/healthcheck`, `/api/preflight`, `/api/apply`, `/api/export-handover`, `/api/export-feedback`），测完立即关闭进程并确认端口释放。
2. **强制执行全仓与 `dist\` 密钥扫描**：扫描常见密钥模式（`sk-`、智谱 Key 格式、`api_key\s*=\s*"[^"]+` 等），确保 **`SECRET_HITS=0`** 且无 `config.toml` 混入打包目录或 Git 追踪列表。
3. 更新 `STATUS.md`，提交本地 `git commit`（不 push），写入终验回执：
   `E:\Gemini\_回执\20270101-Antigravity-SwitchKit-Rust阶段4发布打包与终验.md`
