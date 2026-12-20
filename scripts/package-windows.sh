#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(python3 scripts/version.py)
makensis -V3 -WX "-DVERSION=$version" packaging/acalc.nsi
