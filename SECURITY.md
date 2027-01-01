# Security Policy

## Supported Versions

SwitchKit is actively maintained on the latest `main` branch and the most recent GitHub Release. Security fixes are applied to the latest release; older versions are not guaranteed to receive backports.

| Version | Supported |
| :--- | :--- |
| Latest release | Yes |
| Older releases | Best effort |

## Reporting a Vulnerability

Please **do not** open a public GitHub Issue for security vulnerabilities.

Use GitHub's **Private Vulnerability Reporting** for this repository:

1. Open the repository's **Security** tab on GitHub;
2. Click **Report a vulnerability** under "Private vulnerability reporting";
3. Describe the issue with enough detail to reproduce it: affected version, Windows version, steps, expected vs. actual behavior, and any sanitized logs or screenshots.

If private vulnerability reporting is not available to you, open a minimal public issue asking the maintainers for a private contact channel — without disclosing exploit details, credentials, or sensitive device information.

## What to Include

- Affected SwitchKit version and how it was launched (desktop mode or `--web` browser mode);
- The vendor dialect in use, if the issue involves configuration parsing, preflight checks, or read-only guardrails;
- A minimal reproduction. **Sanitize before sharing**: remove passwords, SNMP community strings, tokens, API keys, private keys, IPv4 addresses, serial numbers, and MAC addresses. The built-in "sanitized diagnostics package" export does this automatically;
- Whether the issue can be triggered offline or requires network access.

## Scope

In scope:

- Bypass of the read-only command guardrail in discovery or health checks;
- Preflight safety checks that fail to flag a destructive command, or false positives that block safe workflows;
- Leaks of credentials, API keys, or device secrets in logs, exports, diagnostics packages, or handover reports;
- Web server or local API vulnerabilities in `--web` mode (for example, unauthenticated access from other hosts or path traversal);
- Supply-chain or release-package integrity issues.

Out of scope:

- Issues that require an attacker to already have local administrative access to the machine running SwitchKit;
- Vulnerabilities in third-party switch firmware or in user-supplied AI provider endpoints;
- Social engineering or physical access attacks.

## Our Commitment

- We aim to acknowledge reports within 3 business days;
- We will keep you informed as we investigate and fix the issue;
- We will credit reporters in the release notes unless you prefer to remain anonymous;
- Please allow us a reasonable window to ship a fix before public disclosure.

## Security Design Notes

- **Zero preconfigured keys**: release packages never include `config.toml` or any API key;
- **Local only by default**: the desktop app binds its local web server to loopback; `config.toml` is excluded from version control and from release packaging;
- **Read-only guardrail**: all discovery and health-check commands pass a whitelist + blacklist hard guardrail, and tests enforce this for every vendor dialect;
- **Human confirmation**: AI-suggested commands always require explicit human confirmation and are never applied automatically;
- **Release integrity**: official packages are built by public GitHub Actions workflows and published with `SHA256SUMS.txt`.

Thank you for helping keep SwitchKit and its users safe.
