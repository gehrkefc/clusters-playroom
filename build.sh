#!/usr/bin/env bash
set -euo pipefail

wasm-pack build --target web --out-dir web/pkg
echo "Build complete -> web/pkg"
