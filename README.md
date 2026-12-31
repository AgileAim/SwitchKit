# SwitchKit-Rust（SwitchKit v2）

现场多品牌交换机调试便携工作台（v2 架构：Rust + Axum + Tokio + `rust-embed` + Tauri v2 桌面壳/网页双模式）。

## 目录结构

- `docs/SPEC_V2.md`：v2 正式架构规格文档（双模式、`vendors/*.json` 外置方言、通用「未生效」防漏三道保险、AI 副驾、产品化分发与开源社区规范）。
- `vendors/`：外置品牌方言插件目录（8 个品牌 JSON，含通用 `activation_policy`、`paging`、`discover_probes`、`healthcheck`）。
- `plans/`：项目规划 JSON 目录（100% 兼容 v1 规划文件结构）。
- `frontend/`：内嵌静态前端资源（编译时由 `rust-embed` 打入二进制）。
- `src-tauri/`：Tauri v2 原生桌面壳 + Axum 本地 HTTP 后端。

## 启动参数

- 默认（双击启动）：打开 Tauri v2 原生桌面窗口，同时启动本地空闲端口 `127.0.0.1:<port>` 服务；顶栏提供「在浏览器打开」按钮。
- `--web`：跳过桌面窗口，直接启动本地 HTTP 服务并打开系统默认浏览器（若系统缺少 WebView2 Runtime 或窗口创建失败，也会自动退化为此模式）。
- `--port <端口号>`：指定本地监听端口（默认 `0` 自动分配空闲端口）。
- `--data-dir <路径>`：显式指定便携数据根目录（默认自动解析为可执行文件同级或包含 `plans/`、`vendors/` 的项目根目录）。
- `--no-open`：纯网页模式下不自动弹出系统浏览器（便于自动化验证）。

## 本地开发与验证

```powershell
cargo test
cargo build
```

## 阶段 1 API

- `GET /api/health`：健康检查与运行状态（版本、模式、便携目录、端口、方案/品牌数量）。
- `GET /api/plans`：列出 `plans/*.json` 方案槽位（兼容 v1 `{ ok, files, slots }` 返回格式）。
- `POST /api/plans`：新建或保存规划方案（兼容 `{ file, text }` 或 `{ file, plan }`）。
- `GET /api/plan?file=...`：读取单个规划方案原文（兼容 v1）。
- `POST /api/plan`：保存单个规划方案原文（兼容 v1）。
- `POST /api/plan/delete`：删除非示例方案（`plan.example.json` 受保护，兼容 v1）。
- `GET /api/vendors`：实时加载同级 `vendors/*.json` 品牌方言包及 `activation_policy`。
- `POST /api/open-browser`：使用系统默认浏览器打开当前本地工作台 URL。

## 阶段 2 API 与模块

- `GET /api/health` 扩展字段：`webview2_available`、`webview2_version`、`compat_mode`、`compat_notice`（缺少 WebView2 退化为网页模式时前端顶栏展示兼容提示）。
- `GET /api/ports`：枚举本机串口（含 USB VID/PID、厂商与产品描述）。
- `POST /api/probe`：串口（多波特率）/ SSH / Mock 提示符探测（`mock`、`mock_scenario`、`port_name`、`bauds`、`host`、`username`、`password` 等）。
- `POST /api/discover`：冷门机只读探测（`extra_readonly_cmds` 全部经过只读硬护栏，危险命令返回 HTTP 400；`sanitize` 默认开启脱敏）。
- `POST /api/apply`：三道防线下发与改后核验（`vendor_id`、`commands`、`dry_run`、`auto_activate`，支持 `mock` / 串口 / SSH）。
- 核心模块：`src-tauri/src/transport/`（`SwitchTransport`、串口、SSH、Mock）、`src-tauri/src/discover.rs`（只读护栏与脱敏探测）、`src-tauri/src/apply.rs`（「未生效」三道保险引擎）。
