#!/usr/bin/env bash
# Print the manifest that the app reads to find updates.
# Usage: scripts/update-manifest.sh DIRECTORY VERSION OWNER/REPOSITORY
# DIRECTORY holds the installers and their .sig files.
set -euo pipefail
dir=$1
version=$2
repository=$3

platforms='{}'
add() {
	local file="Caffeinate_${version}_$2"
	ls "$dir/$file" >/dev/null
	platforms=$(jq --arg key "$1" --rawfile signature "$dir/$file.sig" \
		--arg url "https://github.com/$repository/releases/download/v$version/$file" \
		'.[$key] = {$url, signature: ($signature | rtrimstr("\n"))}' <<<"$platforms")
}
add darwin-aarch64 aarch64.app.tar.gz
add darwin-x86_64 x64.app.tar.gz
add windows-x86_64-msi x64_en-US.msi
add linux-x86_64-appimage amd64.AppImage
add linux-x86_64-deb amd64.deb
jq --arg version "$version" '{$version, platforms: .}' <<<"$platforms"
