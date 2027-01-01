# 参与贡献 SwitchKit

欢迎向 SwitchKit 贡献新的交换机品牌方言或冷门机型适配规则！**不懂 Rust 也没有关系**——绝大多数机型适配只需要新增或修改一个 `vendors/*.json` 文件即可生效。

## 一、如何贡献冷门品牌方言（4 步 PR 流程）

1. **复制现有模板**
   在 `vendors/` 目录中找一个命令行风格最接近的 JSON 复制为 `<vendor_id>.json`（例如 `huawei_vrp.json`、`cisco_ios.json` 或 `generic_cli.json`）。
2. **填写关键字段**
   - `id`、`name`、`os_family`、`cli_family`、`default_baud`：基础标识与默认串口波特率；
   - `commands`：关闭分页、查看版本/运行配置/VLAN/接口、进入/退出配置态与保存配置命令；
   - `paging`：分页抑制命令、翻页提示正则（如 `--More--` / `---- More ----`）及翻页键（通常为空格）；
   - `discover_probes` 与 `healthcheck`：冷门机只读摸底与 4 大项体检（`ports` / `poe` / `mac_arp` / `stp`）命令；
   - `activation_policy`：声明该品牌的生效策略（`two_phase_commit`、`device_actions`、`view_rules`、`unapplied_signals` 与 `post_apply_verify`）。
3. **验证与提交 PR**
   - 如本地装有 Rust，可运行 `cargo test` 验证 JSON 解析与只读安全校验；
   - 如本地没有编译环境，直接提交 Pull Request，GitHub Actions CI 会自动执行全部单测与安全门禁扫描。
4. **合并即可使用**
   规则包合入后，用户无需改动代码，直接把新 JSON 放进便携版 `vendors/` 目录或下载新版本即可生效。

## 二、只读安全规范（必过门禁）

- `discover_probes` 与 `healthcheck` 中的每一条命令**必须是纯只读查询命令**（如 `display ...`、`show ...`、`?`、`help` 或临时关闭分页命令）。
- 严禁在只读探测/体检列表中写入任何配置态命令或危险命令（如 `system-view`、`configure`、`undo`、`no`、`reboot`、`reload`、`reset`、`erase`、`format`、`shutdown`、`save`、`commit` 等）。
- 测试套件 `cargo test` 会通过 `assert_readonly_cmd()` 自动扫描 `vendors/*.json` 里的每一条只读命令，不合规将直接拦截 PR。

## 三、零密钥与脱敏规范

- 严禁提交 `config.toml`、`.env`、`*.key`、真实 API Key、私钥或任何内部凭据。
- 在 Issue 或 PR 中附带设备回显时，请优先使用软件内「导出脱敏诊断包 (ZIP)」功能，并再次确认已抹除密码、SNMP 团体字、管理 IP、序列号 SN 与 MAC 地址。
- 若您暂时不方便编写 JSON，也可以直接使用 GitHub Issue 的「冷门交换机适配反馈」表单提交脱敏线索，由社区协助补齐。
