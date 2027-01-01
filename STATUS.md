# SwitchKit-Rust（SwitchKit v2）STATUS

- **当前阶段**：阶段 3 全功能高阶引擎与现代原生桌面五视图前端已完成（2027-01-01）
- **仓库位置**：`E:\Gemini\SwitchKit-Rust\`（独立 Git 管理，未推送远端）
- **架构规格**：`docs/SPEC_V2.md`、`docs/OVERNIGHT_PLAN.md`

## 已完成
1. 阶段 1：Tauri v2 + Axum + Tokio + `rust-embed` 双模式骨架、`--web` 与无 WebView2 自动退化、`plans/` 100% 兼容 v1 读写。
2. 阶段 2：8 大品牌外置方言 `vendors/*.json`、`serialport` + 纯 Rust `russh`(`ring`) + `MockTransport`、双闸只读硬护栏 `assert_readonly_cmd()` 与脱敏摸底、配置「未生效」通用防漏三道保险引擎。
3. 阶段 3 后端高阶引擎（`src-tauri/src/ops/` 与 `src-tauri/src/ai/`）：
   - 只读一键体检 `ops/healthcheck.rs`（4 大项红/黄/绿分级 + 跨格式 MAC/IP 归一化定位）；
   - 改前改后快照与行级 Diff `ops/diff.rs`（`similar` 行级差异 + `backups/` 单层目录防穿越）；
   - 下发前防失联红线预审 `ops/preflight.rs`（拦截 Trunk 漏 `add`、误关管理 VLAN/接口、删默认路由、整机重置）；
   - 项目竣工交付包 `ops/handover.rs`（含零外链 A4 可打印竣工验收单 HTML、规划、配置 Diff、体检摸底报告 ZIP）；
   - 社区脱敏反馈包 `ops/feedback.rs`（全量密码/密钥/令牌/IP/SN/MAC 脱敏打包 ZIP）；
   - 多配置灵活 BYOK AI 客户端 `ai/client.rs`（7 大公开预设 + 多套自定义 Base URL/Model/Key/超时增删切换、`POST /api/ai/test` 测试连接、未生效诊断、跨品牌翻译、无 Key 离线优雅降级、`GET /api/update/check` GitHub Releases 只读检查）。
4. 阶段 3 原生桌面五视图前端（`frontend/`）：
   - 默认跟随 Windows 系统浅/深色自动切换（`prefers-color-scheme`）+ 手动三态（跟随系统 / 暖米白护眼浅色 / 柔和深色）；
   - 左侧精简图标导航栏 + 顶部一体化状态栏 + 五大工作区（方案与槽位、连接与摸底、只读体检、安全下发与 Diff、AI 副驾与设置）。
5. 验证：`cargo test`（50/50 PASS）、`node --check`（exit=0）、`cargo build`（0 error）与端口 `18826` 全接口 HTTP 冒烟全绿。

## 卡点
- 无

## 下一步（阶段 4）
- 开源发布门面完善（`README.md`、`THIRD_PARTY_LICENSES.txt` 自动生成）。
- Release 体积优化编译与 `dist\portable\` 绿色便携包组装（+ NSIS 条件核验）。
- 全仓与 `dist\` 正则密钥终审（`SECRET_HITS=0`）与 Release 二进制端到端实测。
