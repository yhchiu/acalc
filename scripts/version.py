#!/usr/bin/env python3
"""Print the stable package version and optionally verify a release tag."""
import re
import sys
import tomllib
from pathlib import Path

manifest = Path(__file__).resolve().parents[1] / "Cargo.toml"
version = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]["version"]
if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version) or any(
    int(part) > 65535 for part in version.split(".")
):
    sys.exit("Expected a stable Cargo version that fits Windows VERSIONINFO")
if sys.argv[1:] and sys.argv[1:] != [f"v{version}"]:
    sys.exit(f"Expected tag v{version} to match Cargo.toml")
print(version)
