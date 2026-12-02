#!/usr/bin/env bash
# Build caff and the app that contains it.
# Usage: scripts/bundle.sh TARGET BUNDLES, for example aarch64-apple-darwin app,dmg
# Set TAURI_SIGNING_PRIVATE_KEY to also make the signed files that the app updates from.
set -euo pipefail
cd "$(dirname "$0")/.."
target=$1
bundles=$2
artifacts=false
if [ -n "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then artifacts=true; fi
exe=
case $target in *windows*) exe=.exe ;; esac

cargo build -p caff --release --locked --target "$target"
mkdir -p crates/desktop/binaries
cp "target/$target/release/caff$exe" "crates/desktop/binaries/caff-$target$exe"
cd crates/desktop
# In CI, Tauri skips the Finder step that lays out the disk image window.
export TAURI_BUNDLER_DMG_IGNORE_CI=true
npx --yes @tauri-apps/cli@2.13.0 build --ci --target "$target" --bundles "$bundles" \
	--config tauri.release.conf.json \
	--config "{\"bundle\":{\"createUpdaterArtifacts\":$artifacts}}" -- --locked
