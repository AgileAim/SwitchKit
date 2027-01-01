# SwitchKit

[简体中文](README.md) | English

[![Release](https://img.shields.io/github/v/release/AgileAim/SwitchKit?label=release)](https://github.com/AgileAim/SwitchKit/releases)
[![License](https://img.shields.io/badge/license-MIT-blue)](./LICENSE)
[![Windows x64](https://img.shields.io/badge/Windows%20x64-~8%20MB%20single%20file-0078D6?logo=windows)](https://github.com/AgileAim/SwitchKit/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/AgileAim/SwitchKit/ci.yml?label=CI)](https://github.com/AgileAim/SwitchKit/actions/workflows/ci.yml)

**A portable multi-vendor switch debugging workbench for the field** — green/portable, fully local, zero preconfigured keys, with hard read-only guardrails, three-layer protection against configuration that silently fails to take effect, and an optional BYOK AI copilot. Eight vendor dialects included; download and run.

![SwitchKit end-to-end demo: connect to a simulated device, run read-only health checks, use Ctrl+K quick search, preflight safety review, and hand over a completion report](docs/assets/demo.gif)

---

## Quick Start (3 Minutes to the Core Workflows)

### Zero-friction setup: download and run, no real device required

1. Open [GitHub Releases](https://github.com/AgileAim/SwitchKit/releases) and download the **portable ZIP** or the **NSIS installer**;
2. Extract or install, then double-click `switchkit.exe` to open the native desktop window. If WebView2 Runtime is missing, SwitchKit automatically switches to system browser mode with the full feature set;
3. **No switch on hand?** In "Connect & Discovery", pick the built-in **simulation mode** (for example the "Huawei two-phase" scenario) and click "Connect & read-only discovery" to try the full flow. Health checks, preflight review, configuration comparison, and handover reports all work without a real device, account, or API key.

- **Interface language**: switch between Simplified Chinese / English with one click in the top bar; the first launch follows the system language and your manual choice is remembered locally.

### Use case 1: Read-only health check for an unfamiliar site, with log highlighting and command snippets

Walking into an unfamiliar equipment room with a switch of unknown history is risky — a single stray write command can take down production. In "Read-only Health Check", choose the vendor and click "Run health check". SwitchKit uses **read-only commands only** to check port errors/err-disable, PoE overload, MAC/ARP tables, and STP blocking, then grades findings as critical, warning, or healthy.

- `UP`/`OK`/`PASS` are highlighted green, `DOWN`/`ERR`/`FAIL` red, and `WARN`/`BLOCK` amber; IPv4 addresses, VLANs, and port numbers get a subtle accent so key lines stand out. Switch back to "Plain text" or "Copy original" at any time;
- Expand the "Quick troubleshooting snippets" bar for 8 vendors × 5 high-frequency read-only scenarios (interface status, optical module power, MAC/ARP, spanning tree, CPU/memory). Snippets switch with the selected vendor and can be inserted into a check or copied with one click; save your own snippets too.

![Read-only health check workbench: simulated device connected, green/amber/red keyword highlighting, and quick command snippets](docs/assets/ui-workbench.png)

### Use case 2: Multi-vendor preflight for configuration that fails to take effect, plus `Ctrl+K` quick search

The commands were typed, but the service still does not work — often the configuration is sitting in a "typed but not committed/saved" state, or a sub-view needs an extra activation command. In "Safe Apply & Diff", SwitchKit provides a **preflight review** that flags high-risk commands such as a Cisco Trunk command missing `add` (which would overwrite existing VLANs), shutting down or deleting the management VLAN, deleting the default route, or resetting the device. It also reminds you which commit, apply, or save actions are still needed according to each vendor's activation policy, stopping "configuration not taking effect" before you click apply.

Need to look up a command quickly? Press `Ctrl+K` (`Cmd+K` on macOS) or click "Quick search" in the top bar. Type keywords such as "vlan" or "save" to fuzzy-search views, themes, highlight toggles, current vendor snippets, and common commands for all 8 vendors; use arrow keys to select and Enter to jump.

![Safe apply preflight: risk labels, reminders for configuration that may not take effect, and a before/after Diff](docs/assets/ui-preflight.png)

<details>
<summary>Expand to view the <code>Ctrl+K</code> global command palette screenshot</summary>

![Ctrl+K global command palette: typing "保存" matches save-configuration commands for all 8 vendors](docs/assets/ui-ctrlk.png)

</details>

### Use case 3: Before/after Diff and one-click handover, with customizable header and footer mark

Before and after every apply, SwitchKit captures running-config snapshots and saves them to disk, then shows a **line-level green/red Diff** so you can confirm the change really landed in the running configuration. Any items that did not take effect are listed explicitly with a reminder to apply them again.

At acceptance time, switch to "Handover". Enter the project name, client, contractor, field engineer, and notes, select the sections to include, then preview the A4 acceptance report online and print or save it as PDF, or export a complete client handover package ZIP (printable acceptance report, project plan, before/after configurations and Diff, health-check report). The report header/delivery unit is customizable, and the footer tool mark can be toggled off for a clean, unbranded formal deliverable.

![Handover: light-theme A4 acceptance report preview with customizable header and footer mark toggle](docs/assets/ui-handover.png)

---

## Why SwitchKit: How It Differs from a Traditional SSH Client

| Capability | Traditional SSH / serial terminal | SwitchKit |
| :--- | :--- | :--- |
| Learning curve | Memorize commands, prompts, and vendor quirks | 8 vendor dialects shipped as external JSON; pick a vendor and go; simulation mode for zero-friction trial |
| Read-only safety | Relies on operator discipline; write commands are easy to mistype | Read-only discovery and health checks pass through a whitelist + blacklist dual hard guardrail |
| Config not taking effect | Must judge manually whether to commit/save and whether it reached running config | Three layers: real-time prompt/echo monitoring, external activation-policy reminders, before/after Diff verification |
| Lockout prevention | You find out after shutting the management port or deleting a VLAN | Static preflight blocks Trunk commands missing `add`, management VLAN shutdown, device reset, and other red lines |
| Log readability | White text on black; key lines found by eye | Real-time green/red/amber keyword highlighting; one-click copy of the original plain text |
| Command lookup | Notes or web search | `Ctrl+K` palette with fuzzy search across commands, snippets, and views |
| Handover documents | Manually collect screenshots, configs, and acceptance forms | One-click A4 acceptance report and handover ZIP; customizable header and footer mark |
| Runtime | Depends on local environment and online accounts | Single-file portable, fully local, zero preconfigured keys; falls back to browser mode when WebView2 is missing |
| Extending vendors | Wait for a client release | Edit or add `vendors/*.json`; no recompilation needed |
| AI capability | Usually an online subscription | Optional BYOK with multiple model slots; core features work fully offline |

### Supported Vendors and Dialects

| Vendor | Dialect ID | OS / CLI |
| :--- | :--- | :--- |
| Huawei | `huawei_vrp` | VRP |
| H3C | `h3c_comware` | Comware |
| Cisco | `cisco_ios` | IOS / IOS-XE |
| Ruijie | `ruijie_os` | RGOS |
| TP-Link | `tplink_jetstream` | JetStream |
| ZTE | `zte_ros` | ROS / ZXR10 |
| Maipu | `maipu_os` | Maipu OS |
| Generic CLI | `generic_cli` | Unknown or niche command-line switches |

All dialects are provided as external `vendors/*.json` files, so adding a vendor or niche model requires no program changes.

---

## Download and Installation

Go to [GitHub Releases](https://github.com/AgileAim/SwitchKit/releases) and download the latest stable release. Each release ships two Windows x64 packages plus `SHA256SUMS.txt` for verification:

| Package | Example filename | Best for | Highlights |
| :--- | :--- | :--- | :--- |
| **Portable ZIP** | `SwitchKit-v2.0.0-windows-x64-portable.zip` | USB drive, temporary field PCs | Extract and run; no registry writes; all data stays in the same folder |
| **NSIS installer** | `SwitchKit-v2.0.0-windows-x64-Setup.exe` | Personal laptop, long-term office PC | Simplified Chinese / English wizard, per-user install without admin rights, custom path, standard uninstall |

- **Fully local, zero preconfigured keys**: neither package contains `config.toml` or any API key; all core debugging workflows work without internet access;
- **Works without WebView2**: if WebView2 Runtime is not installed, SwitchKit starts in system browser mode with the full offline feature set;
- **Friendly multi-source update check**: prefers a China-friendly mirror, falls back to direct GitHub access, or uses a custom acceleration prefix, with a short per-source timeout and a quiet, friendly notice when offline;
- **Verify integrity**: in PowerShell, run `Get-FileHash .\SwitchKit-v2.0.0-windows-x64-portable.zip -Algorithm SHA256` and compare with `SHA256SUMS.txt`.

### Portable Folder Layout

Extract the ZIP to a USB drive or any local folder and run it — **no registry writes and no `%APPDATA%` traces on the system drive**:

```text
SwitchKit/
├── switchkit.exe               # Single executable (all frontend assets embedded)
├── vendors/                    # External vendor dialects and activation policies (8 vendors)
├── plans/                      # Project plan slots
│   └── plan.example.json
├── config.toml.example         # BYOK AI multi-model configuration template (no keys)
├── LICENSE                     # MIT license
├── THIRD_PARTY_LICENSES.txt    # Third-party Rust dependency licenses
└── README.md
```

### Launch Options

```powershell
# 1. Default: double-click or run directly to open the native desktop window
#    (falls back to browser mode if WebView2 is missing)
.\switchkit.exe

# 2. Browser mode: serve on a free local port and open the default system browser
.\switchkit.exe --web

# 3. Choose a listening port and portable data root
.\switchkit.exe --web --port 18830 --data-dir .
```

---

## BYOK AI Configuration and Fully Offline Use

- **Fully offline**: with no API key, no `config.toml`, and even no network at all, plan editing, serial/SSH connections, read-only discovery for niche switches, the 4 health checks, preflight safety review, apply with three-layer verification, highlighted Diff, handover package export, and sanitized feedback package export **all work 100% normally**.
- **Bring your own key (BYOK)**:
  1. Open **"AI Copilot & Settings"** in the left sidebar;
  2. Click a provider preset (Zhipu GLM, DeepSeek, Qwen, OpenAI, local Ollama, local LM Studio) or **"+ New custom"**;
  3. Fill in or adjust `Base URL`, `Model ID`, timeout, and your own `API Key` (tick "local keyless service" for local Ollama / LM Studio);
  4. Click **"Test connection"** to check latency and response, then **"Save and activate"** to write `config.toml` next to the executable (multiple profiles can be saved and switched with one click);
  5. You can also copy `config.toml.example` to `config.toml` manually. **Never commit `config.toml` containing your keys to Git or share it with others.**
- Every AI-suggested command requires explicit human confirmation and is never applied automatically.

---

## Contributing Niche Switch Dialects

You do not need to know Rust to contribute a new or updated `vendors/*.json`. See [CONTRIBUTING.md](./CONTRIBUTING.md). If you prefer not to write rules by hand, submit sanitized clues through the [niche switch adaptation form](./.github/ISSUE_TEMPLATE/cold-switch-report.yml).

1. **Collect and sanitize on site**: connect to the switch, run read-only discovery in "Connect & Discovery", then click **"Generate and download sanitized diagnostics package"** at the bottom of "AI Copilot & Settings". Passwords, community strings, tokens, IPv4 addresses, serial numbers, and MAC addresses are scrubbed automatically; only safe `?`/`help` syntax features and unapplied-echo structures remain, ready to attach to a GitHub Issue;
2. **Add a vendor JSON**: copy the closest existing file (for example `vendors/huawei_vrp.json` or `vendors/cisco_ios.json`) to `vendors/<vendor_id>.json`:
   - Fill in the base read-only commands `commands` and paging suppression/prompt patterns `paging`;
   - Declare the vendor's commit/activate/save actions (`device_actions`), sub-view completion rules (`view_rules`), unapplied indicators (`unapplied_signals`), and post-apply verification commands (`post_apply_verify`) in `activation_policy`;
   - Fill in **read-only only** health-check and discovery commands under `healthcheck` and `discover_probes` (automated checks ensure every command passes the read-only hard guardrail);
3. Open a Pull Request. Once merged, users can drop the new JSON into the portable `vendors/` folder or download the next release — no program update required.

---

## Open-Source Security and Building from Source

- All official release packages are built automatically by public GitHub Actions workflows and ship with SHA-256 checksums;
- Report vulnerabilities privately through GitHub Private Vulnerability Reporting as described in [SECURITY.md](./SECURITY.md); please do not disclose sensitive details in public issues;
- SwitchKit is open source under the [MIT License](./LICENSE), Copyright (c) 2027 AgileAim. Third-party dependency licenses are listed in [THIRD_PARTY_LICENSES.txt](./THIRD_PARTY_LICENSES.txt).

Building from source requires Windows 10/11, Visual Studio Build Tools (C++ desktop workload + Windows SDK), and Rust stable (`x86_64-pc-windows-msvc`):

```powershell
# Run the full automated checks
cargo test

# Build the optimized single-file release
cargo build --release
```

---

## Community & Acknowledgments

- Thanks to the [LINUX DO](https://linux.do/) community for open-source discussion and feedback. Issues, PRs, and less-common switch dialect clues are always welcome.
- Built on the shoulders of great open-source projects: [Tauri](https://tauri.app/) (lightweight desktop shell), [Axum](https://github.com/tokio-rs/axum) & [Tokio](https://tokio.rs/) (local web server and async runtime), [russh](https://github.com/Eugeny/russh) (pure-Rust SSH client), [serialport](https://github.com/serialport/serialport-rs) (serial communication), [similar](https://github.com/mitsuhiko/similar) (line-level diff), and [rust-embed](https://github.com/pyrossh/rust-embed) (single-binary frontend asset embedding). See [THIRD_PARTY_LICENSES.txt](./THIRD_PARTY_LICENSES.txt) for the full dependency license manifest.
