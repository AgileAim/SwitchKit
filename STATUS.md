# SwitchKit-Rust（SwitchKit v2）STATUS

- **当前阶段**：阶段 1 ~ 阶段 4 全部完成并通过 Release 终验（2027-01-01）
- **软件名称与许可**：`SwitchKit` v2.0.0 · MIT License · `Copyright (c) 2027 AgileAim`
- **仓库位置**：`E:\Gemini\SwitchKit-Rust\`（独立 Git 管理，未推送远端）
- **绿色便携发行包**：`E:\Gemini\SwitchKit-Rust\dist\portable\`（单文件 `switchkit.exe` **7.97 MB** + 8 品牌 `vendors/` + 示例 `plans/` + `config.toml.example` + `LICENSE` + `THIRD_PARTY_LICENSES.txt` + `README.md`，共 14 文件）

## 已完成里程碑
1. **阶段 1（commit `dd84903`）**：本机 VS Build Tools 2022 + MSVC + Windows SDK + Rust 1.101.0 环境就绪；Tauri v2 + Axum + Tokio + `rust-embed` 双模式骨架与 `docs/SPEC_V2.md` 落盘。
2. **阶段 2（commit `9155b75`）**：8 大品牌外置方言 `vendors/*.json`（含通用 `activation_policy`）、`serialport` 串口 + 纯 Rust `russh`(`ring`) SSH + `MockTransport`、双闸只读硬护栏 `assert_readonly_cmd()` 与脱敏冷门机摸底、配置「未生效」防漏三道保险引擎（23/23 单测通过）。
3. **阶段 3（commit `d369da7`）**：只读一键体检（4 大项分级 + 跨格式 MAC/IP 定位）、改前改后行级 Diff、防失联红线预审、A4 可打印竣工交付包 ZIP、全脱敏社区反馈包 ZIP、多模型槽位 BYOK AI 客户端（7 大预设 + 任意自定义接口 + 测试连接 + 离线降级）、跟随系统浅/深色切换的五视图原生桌面工程界面（50/50 单测通过）。
4. **阶段 4（commit `d03cdaa`）**：开源门面 `README.md` 与 543 个依赖 crate 的 `THIRD_PARTY_LICENSES.txt` 生成；LTO + `opt-level="z"` + `strip` Release 瘦身编译；`dist\portable\` 14 文件绿色包免 `--data-dir` 端到端 12 接口冒烟全绿；全仓文本与二进制密钥扫描 **`SECRET_HITS=0`**。
5. **产品文案清洗（commit `b854835`）**：清除前端全部内部开发/测试/打包术语，统一为自然产品中文（`JARGON_HITS=0`）。
6. **响应式毛玻璃 UI 与甲方竣工交付中心增强（commit `47ba091`）**：
   - 全分辨率响应式布局重构（`width: 100%; max-width: 1840px; margin: 0 auto` + `clamp()` 自适应边距），适配 1280×720 / 1080p / 2K / 4K UHD；
   - 现代毛玻璃（Glassmorphism）双主题视觉升级（柔和环境氛围光画布、`backdrop-filter: blur(18px) saturate(140%)`、`1px` 顶部微高光描边、高对比代码与 Diff 保护）；
   - 新增独立 **「竣工交付」** 视图（`Alt+6` + 顶栏「一键交付报告」快捷入口）：支持项目名称/甲方单位/施工单位/现场工程师/验收日期/备注记忆、5 项内容勾选、在线 A4 预览与打印/另存 PDF（`POST /api/handover/preview`）、以及一键导出甲方交付包 ZIP（51/51 单测通过，`SECRET_HITS=0`）。
7. **受控 AI 自动化升级（commit `b279154`）**：
   - 新增 `POST /api/ai/plan` 与【方案与槽位】顶部可折叠「AI 辅助生成方案」卡片（含示例需求、规划摘要与「一键填入当前方案」，不自动覆盖磁盘文件或下发）；
   - 新增 `POST /api/ai/investigate` 与【只读一键体检】「AI 自动只读排障」面板（最多 1~5 步受控循环，每条查询命令强制经过 `assert_readonly_cmd()` 双闸硬护栏、回显强制经 `sanitize_output()` 脱敏、建议命令强制 `require_human_confirm: true` 并附 `preflight` 风险等级标注）；
   - 统一封装「一键带入下发区（自动预审）」按钮接入只读排障、故障诊断与跨品牌配置翻译三处结果卡（绝不自动下发）；原有 `POST /api/ai/diagnose` 同步补充 `preflight` 风险标注；
   - 验收：`cargo test` **54/54 通过**、`node --check frontend/app.js` RC=0、`JARGON_HITS=0`、`SECTION_SYMBOL_HITS=0`、Release `switchkit.exe` **7.97 MB**（`8359936` bytes），`dist\portable\` 保持 14 文件纯净且 `SECRET_HITS=0`。
8. **GitHub Actions CI/发版流水线与开源社区模板（2027-01-01）**：
   - 补齐 `src-tauri/tauri.conf.json` 的 NSIS 打包配置（`targets: ["nsis"]`、`languages: ["SimpChinese", "English"]`、`displayLanguageSelector: false`、`installMode: "currentUser"`、`webviewInstallMode.type: "skip"` 及白名单 `bundle.resources` 排除 `config.toml`）；
   - 新增仓库内受控脚本 `scripts/check_leaks.py`（零密钥与禁传文件门禁）与 `scripts/gen_third_party_licenses.py`（543 个 crate 许可证清单生成/校验）；
   - 新增 `.github/workflows/ci.yml`（PR/Push 自动前端校验、`cargo test --locked` 与零密钥扫描）与 `.github/workflows/release.yml`（`v*` Tag 或手动触发自动产出绿色便携 ZIP、`SwitchKit-<tag>-windows-x64-Setup.exe`、`SHA256SUMS.txt` 并发布 Release，内置前置/暂存/产物三道密钥门禁）；
   - 新增 `.github/ISSUE_TEMPLATE/cold-switch-report.yml`、`CONTRIBUTING.md`，并更新 `README.md` 双格式下载与贡献指引；放宽 `vendors.rs` 单测为 `>= 8` 便于社区直接 PR 新增品牌 JSON。

## 卡点 / 说明
- 无卡点。本机当前未预装 NSIS（`makensis.exe`）与全局 `cargo-tauri` CLI，按 `docs/OVERNIGHT_PLAN.md` 规范不阻塞流程，已产出完整的 `dist\portable\` 绿色便携单 exe 发行包；后续在装有 NSIS 的机器上可直接基于现有 `src-tauri/tauri.conf.json` 生成 `SwitchKit-Setup.exe`。

## 下一步
- 可直接将 `E:\Gemini\SwitchKit-Rust\dist\portable\` 拷入 U 盘或目标 Windows 电脑双击 `switchkit.exe`（或 `switchkit.exe --web`）投入真机串口/SSH 联调与开源仓库发布。
