# SwitchKit

**现场多品牌交换机便携调试工作台**（Rust + Axum + Tokio + `rust-embed` + Tauri v2 原生桌面壳 / 网页双模式）

- **开源协议**：MIT License · `Copyright (c) 2027 AgileAim`
- **设计定位**：绿色便携、离线优先、只读护栏、防配置漏生效、支持多品牌外置 JSON 方言与 BYOK AI 副驾

---

## 核心特性

1. **原生桌面壳 + 网页双模式（零环境依赖）**
   - 前端资源经 `rust-embed` 编译进单文件 `switchkit.exe`，双击直接打开 Tauri v2 原生桌面窗口；
   - 顶栏内置「**在浏览器打开**」按钮，支持 `--web` 参数直接启动系统浏览器模式；
   - **缺 WebView2 优雅退化**：在未安装 WebView2 Runtime 的老旧电脑或离线现场，自动退化为系统浏览器模式并在顶栏给出温和兼容提示，保证现场立即可用。
2. **8 大外置品牌方言插件（`vendors/*.json`）**
   - 开箱内置华为（`huawei_vrp`）、华三（`h3c_comware`）、思科（`cisco_ios`）、锐捷（`ruijie_os`）、TP-Link（`tplink_jetstream`）、中兴（`zte_ros`）、迈普（`maipu_os`）与通用冷门 CLI（`generic_cli`）；
   - 无需重编译二进制，直接编辑或新增 JSON 即可扩展新品牌与冷门型号。
3. **配置「未生效」通用防漏三道保险 + 下发前防失联红线预审**
   - **防失联预审**：下发前静态拦截思科 Trunk 漏写 `add` 覆盖原 VLAN、误关/误删管理 VLAN 与管理接口、误删默认路由、整机重置等高危命令；
   - **第一道保险（实时监测）**：逐条捕获两阶段未提交提示符（如 `[*...]`、`[~...]`）与回显中的告警/未应用关键词；
   - **第二道保险（外置策略提醒）**：依据各品牌 `activation_policy` 自动提示或按确认补发提交/启用/保存动作，不硬编码单一命令词；
   - **第三道保险（`before.cfg` vs `after.cfg` 核验）**：下发前后自动抓取运行配置快照、落盘 `backups/`、计算行级绿/红高亮 Diff，并精准列出未进入运行配置的 `missing_items`。
4. **冷门机只读自动摸底 + 老项目只读一键体检 + 竣工交付包**
   - 所有只读探测与体检路径强制经过 `assert_readonly_cmd()` 白名单 + 黑名单双闸硬护栏，严禁发出任何写操作或破坏性命令；
   - 一键体检覆盖端口错包/`err-disable`、PoE 过载、MAC/ARP 表（支持跨格式 MAC 归一化定位）与 STP 阻塞；
   - 一键导出「**项目竣工交付包 (ZIP)**」，内含零外链 A4 可打印竣工验收单 HTML、项目规划 JSON、改前改后配置与 Diff、体检摸底报告。
5. **灵活多配置 BYOK AI 副驾（离线 100% 不受影响）**
   - 内置智谱 GLM、DeepSeek、通义千问、OpenAI、本地 Ollama、本地 LM Studio 等公开接口预设（**API Key 永远留空**），并支持自由创建/切换多套自定义 Base URL、Model ID、超时时间与 API Key；
   - 支持「测试连接」、未生效回显自动脱敏诊断（所有建议命令强制人工二次确认）与跨品牌旧配置翻译。

---

## 下载与安装（双格式）

每次推送 `v*` 版本标签后，GitHub Actions 会自动编译并发布两种 Windows x64 发行包，并附带 `SHA256SUMS.txt` 供校验：

| 发行格式 | 文件名示例 | 适用场景 | 特点 |
| :--- | :--- | :--- | :--- |
| **绿色便携版 ZIP** | `SwitchKit-v2.0.0-windows-x64-portable.zip` | U 盘随身携带、现场临时电脑 | 解压即用、零注册表写入、数据全部留在同级目录 |
| **NSIS 安装包** | `SwitchKit-v2.0.0-windows-x64-Setup.exe` | 个人固定笔记本、长期办公机 | 简中/英文向导、默认当前用户免提权安装、支持自定义路径与标准卸载 |

- 两个版本均**内置零密钥**，不包含 `config.toml` 或任何 API Key；
- 若目标机器未安装 WebView2 Runtime，启动后会自动切换为系统默认浏览器模式，离线调试功能完整可用。

---

## 快速上手（双模式运行）

### 便携绿色版目录结构
将 `dist/portable/`（或同级含 `switchkit.exe`、`vendors/`、`plans/` 的文件夹）拷入 U 盘或本地任意目录即可运行，**零注册表写入、零 C 盘 `%APPDATA%` 留痕**：

```text
SwitchKit/
├── switchkit.exe               # 单文件主程序（内嵌全部前端资源）
├── vendors/                    # 8 大品牌外置方言与生效策略 JSON
├── plans/                      # 项目规划槽位目录（100% 兼容 v1 JSON 格式）
│   └── plan.example.json
├── config.toml.example         # BYOK AI 多模型配置模板（不含任何密钥）
├── LICENSE                     # MIT 开源许可证
├── THIRD_PARTY_LICENSES.txt    # 第三方 Rust 依赖许可证清单
└── README.md
```

### 命令行启动参数

```powershell
# 1. 默认模式：双击或直接运行，打开原生桌面窗口（缺 WebView2 时自动退化为浏览器）
.\switchkit.exe

# 2. 纯浏览器模式：启动本地空闲端口服务并自动拉起系统默认浏览器
.\switchkit.exe --web

# 3. 指定监听端口与便携数据根目录（自动化测试可附加 --no-open）
.\switchkit.exe --web --port 18830 --data-dir .
```

---

## BYOK AI 配置与完全离线说明

- **完全离线可用**：不配置任何 API Key、不创建 `config.toml`、甚至完全断网时，规划槽位编辑、串口/SSH 连接、冷门机只读摸底、4 项只读体检、防失联预审、配置下发与三道保险核验、高亮 Diff、竣工交付包导出与脱敏反馈包导出**全部 100% 正常可用**。
- **配置自带密钥（BYOK）**：
  1. 打开界面左侧「**AI 副驾与设置**」视图；
  2. 点击顶部的服务商预设芯片（智谱 GLM / DeepSeek / 通义千问 / OpenAI / 本地 Ollama / 本地 LM Studio）或点击「**+ 新建自定义**」；
  3. 自由填写或修改 `Base URL`、`Model ID`、超时秒数与你自己的 `API Key`（本地 Ollama / LM Studio 可勾选「本地免密钥服务」）；
  4. 点击「**测试连接**」验证延迟与响应，点击「**保存并设为当前激活模型**」即可写入同级 `config.toml`（可保存多套配置随时一键切换）。
  5. 也可手动将 `config.toml.example` 复制为 `config.toml` 进行编辑。**请勿将含有个人密钥的 `config.toml` 提交到 Git 或分享给他人。**

---

## 如何向社区贡献冷门机型方言（`vendors/*.json`）

不懂 Rust 也可以直接新增或修改 `vendors/*.json` 参与贡献，详见 [CONTRIBUTING.md](./CONTRIBUTING.md)。若暂时不想手写规则，可直接使用仓库中的 [冷门交换机适配反馈表单](./.github/ISSUE_TEMPLATE/cold-switch-report.yml) 提交脱敏线索。

1. **现场采集并自动脱敏**：连接冷门交换机后，在「连接与摸底」运行一次只读摸底，随后在「AI 助手与设置」底部点击「**生成并下载脱敏诊断包**」——程序会自动抹除密码、团体字、令牌、IPv4、序列号 SN 与 MAC 地址，仅保留安全的 `?`/`help` 语法特征与未生效回显结构，可直接附在 GitHub Issue 中。
2. **新增品牌 JSON**：参照 `vendors/huawei_vrp.json` 或 `vendors/cisco_ios.json`，在 `vendors/` 下新建 `<vendor_id>.json`：
   - 填写基础只读命令 `commands`、分页抑制与翻页提示符 `paging`；
   - 在 `activation_policy` 中声明该品牌的提交/激活/保存动作（`device_actions`）、子视图补全规则（`view_rules`）、未生效提示特征（`unapplied_signals`）与改后核验命令（`post_apply_verify`）；
   - 在 `healthcheck` 与 `discover_probes` 中填写**纯只读**体检与探测命令（单元测试 `cargo test` 会自动校验所有命令必须通过 `assert_readonly_cmd()` 只读硬护栏）。

---

## 本地编译与测试

环境要求：Windows 10/11 + Visual Studio Build Tools（C++ 桌面开发工作负载 + Windows SDK）+ Rust stable（`x86_64-pc-windows-msvc`）。

```powershell
# 运行全套单元测试与集成测试
cargo test

# 编译 Release 优化单文件
cargo build --release
```

---

## 版权与许可

本项目基于 [MIT License](./LICENSE) 开源，Copyright (c) 2027 AgileAim。第三方依赖许可证清单详见 [THIRD_PARTY_LICENSES.txt](./THIRD_PARTY_LICENSES.txt)。
