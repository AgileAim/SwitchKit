# SwitchKit-Rust（SwitchKit v2）STATUS

- **当前阶段**：阶段 1 最小可运行双模式骨架已完成（2027-01-01）
- **仓库位置**：`E:\Gemini\SwitchKit-Rust\`（独立 Git 管理，未推送远端）
- **架构规格**：`docs/SPEC_V2.md`

## 已完成
1. 本机编译环境就绪：VS Build Tools 2022（`17.14.38010.16`）、MSVC `cl.exe`/`link.exe` `14.44.35230.0`、Windows SDK `10.0.26100.0`、Rust `1.101.0`（`stable-x86_64-pc-windows-msvc`）。
2. 完成 `docs/SPEC_V2.md` 正式架构规格落盘（双模式、`vendors/*.json` 外置方言与通用 `activation_policy`、配置「未生效」防漏三道保险、AI 只读副驾与 v1 兼容约定）。
3. 完成阶段 1 骨架：Tauri v2 + Axum + Tokio + `rust-embed` 双模式后端，支持默认桌面窗口、顶栏「在浏览器打开」、`--web` 与无 WebView2 自动退化。
4. 内置 3 个示例品牌方言 JSON（`huawei_vrp` / `h3c_comware` / `cisco_ios`，均含 `activation_policy`）与兼容 v1 的 `plans/plan.example.json`。
5. `cargo test`（6/6 PASS）、`cargo build`（0 error / 0 warning，产出 `target/debug/switchkit.exe` 17.04 MB）与运行时 HTTP 冒烟验证全部通过。

## 卡点
- 无

## 下一步（阶段 2）
- 补齐其余 5 个品牌方言 JSON（`ruijie_os` / `tplink_jetstream` / `zte_ros` / `maipu_os` / `generic_cli`）。
- 接入 Rust 串口（`serialport`）与 SSH 传输层。
- 落地配置「未生效」防漏三道保险引擎与模拟设备单测。
