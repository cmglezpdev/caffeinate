#!/usr/bin/env bash
# Render the app icon and the status dots from their SVG files.
set -euo pipefail
cd "$(dirname "$0")/../crates/desktop/icons"
out=$(mktemp -d)
trap 'rm -r "$out"' EXIT
tauri() { npx --yes @tauri-apps/cli@2.13.0 icon "$@" >/dev/null; }

tauri icon.svg -o "$out"
cp "$out/icon.icns" "$out/icon.ico" "$out/icon.png" .
for dot in dot-active dot-idle; do
	tauri "$dot.svg" -o "$out" --png 36
	cp "$out/36x36.png" "$dot.png"
done
