# SwitchKit-Rust（SwitchKit v2）STATUS

- **当前阶段**：阶段 2 已完成（2027-01-01）
- **仓库位置**：`E:\Gemini\SwitchKit-Rust\`（独立 Git 管理，未推送远端）
- **架构规格**：`docs/SPEC_V2.md`（v2.1.0，含第七节产品化分发与开源社区规范）

## 已完成
1. 阶段 1：Tauri v2 + Axum + Tokio + `rust-embed` 双模式骨架、`--web`/无 WebView2 自动退化、`plans/` 兼容 v1 API、3 个示例品牌方言、`LICENSE`（MIT）。
2. 阶段 2 方言：补齐 8 个品牌方言 JSON（`huawei_vrp` / `h3c_comware` / `cisco_ios` / `ruijie_os` / `tplink_jetstream` / `zte_ros` / `maipu_os` / `generic_cli`），新增 `paging` / `healthcheck` / `discover_probes` 字段并全部通过只读护栏单测。
3. 阶段 2 传输层：`src-tauri/src/transport/` 实现 `SwitchTransport`（串口 `serialport` 多波特率探测 + 自动翻页、SSH `russh` ring 后端、Mock 三种场景）。
4. 阶段 2 只读探测：`src-tauri/src/discover.rs` 实现 `assert_readonly_cmd` 白名单 + 黑名单双闸、`sanitize_output` 脱敏与 `discover_device` 多方言只读探测。
5. 阶段 2 防漏引擎：`src-tauri/src/apply.rs` 实现配置「未生效」三道保险（实时信号、外置规则建议/自动补发、before/after 运行配置核验与接口 `shutdown` 反义检查），支持 `dry_run` 只读预审。
6. 阶段 2 API：`server.rs` 挂载 `GET /api/ports`、`POST /api/probe`、`POST /api/discover`、`POST /api/apply`；`/api/health` 暴露 `webview2_available` / `webview2_version` / `compat_mode` / `compat_notice`，前端顶栏展示兼容模式提示。
7. 验证：`cargo test`（23/23 PASS，0 warning）、`cargo build` 通过。

## 卡点
- 无

## 下一步（阶段 3）
- 下发前防失联红线预审（Trunk 覆盖、管理口/VLAN、批量清空等静态扫描）。
- 改前/改后高亮 Diff 与只读健康体检（基于 `healthcheck` 命令组）。
- 竣工交付包导出与 `GET /api/update/check`、`POST /api/feedback/export` 接口。
