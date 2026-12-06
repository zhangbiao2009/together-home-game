#!/usr/bin/env bash
# Builds the browser version of the game into dist/.
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release --target wasm32-unknown-unknown

rm -rf dist
mkdir -p dist
cp target/wasm32-unknown-unknown/release/together-home.wasm dist/
cp web/index.html web/gl.js web/audio.js dist/
cp -r levels dist/levels

echo "Serve with: python3 -m http.server 8000 -d dist"
