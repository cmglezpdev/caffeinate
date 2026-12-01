#!/usr/bin/env bash
# Download the installers that the Release workflow built for a branch.
# Usage: scripts/download-build.sh BRANCH [TARGET], for example my-branch x86_64-pc-windows-msvc
set -euo pipefail
branch=$1
target=${2:-aarch64-apple-darwin}
out=$(cd "$(dirname "$0")/.." && pwd)/target/builds/$branch/$target

run=$(gh run list --workflow release.yml --branch "$branch" --status success --limit 1 --json databaseId,headSha --jq '.[] | "\(.databaseId) \(.headSha)"')
if [ -z "$run" ]; then
	echo "No finished build for $branch. Start one with: gh workflow run release.yml --ref $branch" >&2
	exit 1
fi
rm -rf "$out"
gh run download "${run% *}" --name "$target" --dir "$out"
echo "Installers from commit ${run#* } are in $out"
ls "$out"
