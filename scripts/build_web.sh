#!/usr/bin/env bash
# Build the web (wasm32) version into docs/ for GitHub Pages.
#   docs/index.html, docs/main.wasm, docs/mq_js_bundle.js, docs/icon.png, docs/.nojekyll
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$ROOT"
# JS-provided imports (audio_*, ink_storage_*) are only resolved at run time, so let the
# linker emit them as wasm imports instead of failing on undefined symbols.
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=--import-undefined"

echo "== [1/3] wasm build"
cargo build --release --lib --target wasm32-unknown-unknown --features audio 2>&1 | grep -E "^(error|warning: unused)" -A 6 || true
WASM="target/wasm32-unknown-unknown/release/inkfront.wasm"
test -f "$WASM" || { echo "wasm build failed"; exit 1; }

echo "== [2/3] assemble docs/"
mkdir -p docs
cp web/index.html docs/index.html
# macroquad web loader (MIT OR Apache-2.0) vendored in web/mq_js_bundle.js
MQ_DIR=$(ls -d "$HOME/.cargo/registry/src"/*/macroquad-0.4.16 | head -1)
cp web/mq_js_bundle.js docs/mq_js_bundle.js
cp "$WASM" docs/main.wasm
cp android/res/mipmap-xxxhdpi/ic_launcher.png docs/icon.png
: > docs/.nojekyll

echo "== [3/3] summary"
ls -la docs/
echo "WEB OK"
