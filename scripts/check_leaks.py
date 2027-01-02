#!/usr/bin/env python3
"""Zero-secret & forbidden-file gate scanner for SwitchKit CI and Release pipelines.

Checks:
1. Git-tracked files must never include config.toml, .env, *.key, or secrets/*.
2. Repository root and any --check-dir must not contain config.toml, .env, or *.key.
3. Text files across repository root and --check-dir must not contain API keys or private keys.
"""

from __future__ import annotations

import argparse
import pathlib
import re
import subprocess
import sys

SKIP_DIRS = {".git", "target", "node_modules"}
DEFAULT_EXCLUDED_TOP_DIRS = {"dist", "_archive", "_tmp", "_backup"}
TEXT_EXTS = {
    ".rs",
    ".toml",
    ".json",
    ".md",
    ".txt",
    ".html",
    ".css",
    ".js",
    ".mjs",
    ".cjs",
    ".ts",
    ".tsx",
    ".py",
    ".ps1",
    ".cmd",
    ".sh",
    ".yml",
    ".yaml",
    ".nsh",
    ".nsi",
    "",
}


def build_patterns() -> list[tuple[str, re.Pattern[str]]]:
    # Concatenate token prefixes so this script does not match its own source literals.
    openai_prefix = "s" + "k-"
    ghp_prefix = "gh" + "p_"
    gh_pat_prefix = "github" + "_pat_"
    google_prefix = "AI" + "za"
    priv_begin = "-----BEGIN "
    priv_end = " PRIVATE KEY-----"
    return [
        ("openai_or_deepseek_key", re.compile(rf"{openai_prefix}[A-Za-z0-9_-]{{16,}}")),
        ("zhipu_glm_key", re.compile(r"\b[0-9a-fA-F]{32}\.[A-Za-z0-9]{12,}\b")),
        ("non_empty_api_key_assign", re.compile(r'(?i)\bapi[_-]?key\s*=\s*"[^"\s]{4,}"')),
        ("github_token", re.compile(rf"\b(?:{ghp_prefix}[A-Za-z0-9]{{20,}}|{gh_pat_prefix}[A-Za-z0-9_]{{20,}})\b")),
        ("google_api_key", re.compile(rf"\b{google_prefix}[0-9A-Za-z_-]{{30,}}\b")),
        ("private_key_block", re.compile(rf"{priv_begin}(?:RSA |EC |DSA |OPENSSH |ENCRYPTED )?{priv_end}")),
    ]


def is_forbidden_name(rel_posix: str) -> bool:
    low = rel_posix.lower()
    name = low.rsplit("/", 1)[-1]
    if name == "config.toml.example":
        return False
    if name == "config.toml" or name == ".env" or name.startswith(".env.") or name.endswith(".key"):
        return True
    parts = low.split("/")
    if "secrets" in parts:
        return True
    return False


def check_git_tracked(root: pathlib.Path, forbidden: list[str]) -> None:
    if not (root / ".git").exists():
        return
    res = subprocess.run(
        ["git", "ls-files"],
        cwd=str(root),
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )
    if res.returncode != 0:
        return
    for line in res.stdout.splitlines():
        rel = line.strip().replace("\\", "/")
        if rel and is_forbidden_name(rel):
            forbidden.append(f"git:{rel}")


def scan_directory(
    base: pathlib.Path,
    label: str,
    patterns: list[tuple[str, re.Pattern[str]]],
    forbidden: list[str],
    hits: list[str],
    exclude_top_dirs: set[str],
) -> int:
    if not base.exists():
        raise FileNotFoundError(f"Scan directory does not exist: {base}")
    scanned = 0
    for path in sorted(base.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(base)
        rel_parts = rel.parts
        if set(rel_parts) & SKIP_DIRS:
            continue
        if rel_parts and rel_parts[0] in exclude_top_dirs:
            continue
        rel_posix = rel.as_posix()
        if is_forbidden_name(rel_posix):
            forbidden.append(f"{label}:{rel_posix}")
        if path.suffix.lower() not in TEXT_EXTS:
            continue
        scanned += 1
        text = path.read_text(encoding="utf-8", errors="ignore")
        for pat_name, rx in patterns:
            for m in rx.finditer(text):
                snippet = m.group(0)
                masked = snippet[:6] + "..." if len(snippet) > 8 else "***"
                hits.append(f"{label}:{rel_posix} [{pat_name}]: {masked}")
    return scanned


def main() -> int:
    parser = argparse.ArgumentParser(description="SwitchKit zero-secret gate scanner")
    parser.add_argument(
        "--root",
        default=str(pathlib.Path(__file__).resolve().parent.parent),
        help="Repository root directory",
    )
    parser.add_argument(
        "--check-dir",
        action="append",
        default=[],
        help="Extra staging/release directory to audit strictly (no top-level exclusions)",
    )
    args = parser.parse_args()

    root = pathlib.Path(args.root).resolve()
    patterns = build_patterns()
    forbidden: list[str] = []
    hits: list[str] = []

    check_git_tracked(root, forbidden)
    scanned = scan_directory(root, "repo", patterns, forbidden, hits, DEFAULT_EXCLUDED_TOP_DIRS)

    for extra in args.check_dir:
        extra_path = pathlib.Path(extra).resolve()
        scanned += scan_directory(extra_path, f"dir({extra_path.name})", patterns, forbidden, hits, set())

    print(f"SCANNED_TEXT_FILES={scanned}")
    print(f"FORBIDDEN_CONFIG_FILES={len(forbidden)}")
    for item in forbidden:
        print(f"  FORBIDDEN: {item}")
    print(f"SECRET_HITS={len(hits)}")
    for item in hits:
        print(f"  HIT: {item}")

    if forbidden or hits:
        print("SECRET_GATE=FAILED", file=sys.stderr)
        return 1
    print("SECRET_GATE=PASSED")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
