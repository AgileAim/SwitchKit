#!/usr/bin/env python3
"""Generate or verify THIRD_PARTY_LICENSES.txt from `cargo metadata --locked`."""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys


def render_manifest(root: pathlib.Path) -> tuple[str, int]:
    res = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked"],
        cwd=str(root),
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    meta = json.loads(res.stdout)
    workspace_ids = set(meta.get("workspace_members", []))
    packages = [
        pkg
        for pkg in meta.get("packages", [])
        if pkg.get("id") not in workspace_ids
    ]
    packages.sort(key=lambda p: (str(p.get("name", "")).lower(), str(p.get("version", ""))))

    lines = [
        "SwitchKit Third-Party Rust Dependencies License Manifest",
        "Copyright (c) 2027 AgileAim (SwitchKit itself is licensed under the MIT License)",
        f"Total third-party crates in resolved dependency graph: {len(packages)}",
        "==============================================================================",
        "",
    ]
    for pkg in packages:
        name = pkg.get("name", "")
        version = pkg.get("version", "")
        lic = pkg.get("license") or pkg.get("license_file") or "Unspecified"
        repo = pkg.get("repository") or pkg.get("homepage") or ""
        lines.append(f"- {name} v{version}")
        lines.append(f"  License: {lic}")
        if repo:
            lines.append(f"  Repository: {repo}")
    lines.append("")
    return "\n".join(lines), len(packages)


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate THIRD_PARTY_LICENSES.txt")
    parser.add_argument(
        "--root",
        default=str(pathlib.Path(__file__).resolve().parent.parent),
        help="Repository root directory",
    )
    parser.add_argument(
        "--output",
        default="THIRD_PARTY_LICENSES.txt",
        help="Output path relative to --root",
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="Only verify existing file matches current Cargo.lock graph",
    )
    args = parser.parse_args()

    root = pathlib.Path(args.root).resolve()
    out_path = root / args.output
    content, count = render_manifest(root)

    if args.check:
        if not out_path.is_file():
            print(f"MISSING: {out_path}", file=sys.stderr)
            return 1
        existing = out_path.read_text(encoding="utf-8")
        if existing.replace("\r\n", "\n") != content:
            print(f"OUT_OF_DATE: {out_path} (expected {count} crates)", file=sys.stderr)
            return 1
        print(f"THIRD_PARTY_LICENSES=UP_TO_DATE ({count} crates)")
        return 0

    out_path.write_text(content, encoding="utf-8", newline="\n")
    print(f"THIRD_PARTY_LICENSES=GENERATED ({count} crates -> {out_path})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
