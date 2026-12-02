#!/bin/sh
# Install the latest Caffeinate release on macOS or Linux.
# curl does not quarantine what it downloads, so macOS opens the app without a warning.
set -eu

repo=https://github.com/cmglezpdev/caffeinate

fail() {
	echo "install.sh: $1" >&2
	exit 1
}

# Sets $file to the downloaded asset.
download() {
	file=$tmp/Caffeinate_${version}_$1
	echo "Downloading Caffeinate $version"
	curl -fL --progress-bar -o "$file" "$repo/releases/download/v$version/Caffeinate_${version}_$1"
}

install_macos() {
	# uname reports x86_64 in a shell that runs under Rosetta.
	if [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then arch=aarch64; else arch=x64; fi

	if [ -n "${CAFFEINATE_DIR:-}" ]; then
		apps=$CAFFEINATE_DIR
	elif [ -w /Applications ]; then
		apps=/Applications
	else
		apps=$HOME/Applications
	fi
	mkdir -p "$apps"
	apps=$(cd "$apps" && pwd -P)
	app=$apps/Caffeinate.app
	# pgrep would read the path as a regular expression.
	# shellcheck disable=SC2009
	if ps -axo comm= | grep -Fqx "$app/Contents/MacOS/caffeinate-desktop"; then
		fail "quit Caffeinate, then run this again"
	fi

	download "$arch.dmg"
	mount=$tmp/mount
	hdiutil attach -quiet -nobrowse -readonly -mountpoint "$mount" "$file"
	# On the same volume as the app, so that replacing it is only a rename.
	stage=$(mktemp -d "$apps/.caffeinate.XXXXXX")
	ditto "$mount/Caffeinate.app" "$stage/new.app"
	hdiutil detach -quiet "$mount"
	codesign --verify --deep --strict "$stage/new.app"

	# Stopping between the renames would delete the only copy left.
	trap "" HUP INT TERM
	if [ -e "$app" ]; then mv "$app" "$stage/old.app"; fi
	if ! mv "$stage/new.app" "$app"; then
		if [ -e "$stage/old.app" ]; then mv "$stage/old.app" "$app"; fi
		fail "could not write $app"
	fi
	echo "Installed $app"
	echo "Open it with: open \"$app\""
}

install_linux() {
	[ "$(uname -m)" = x86_64 ] || fail "releases only support x86_64 on Linux. Build from source: $repo#build-from-source"

	if command -v apt-get >/dev/null; then
		download amd64.deb
		# apt reads the package as the _apt user.
		chmod 755 "$tmp"
		sudo=
		[ "$(id -u)" = 0 ] || sudo=sudo
		$sudo apt-get install -y "$file"
		echo "Installed Caffeinate and caff. Open Caffeinate from your applications."
	else
		download amd64.AppImage
		bin=$HOME/.local/bin
		mkdir -p "$bin"
		chmod +x "$file"
		mv "$file" "$bin/Caffeinate.AppImage"
		echo "Installed $bin/Caffeinate.AppImage. Run that file to open the app."
	fi
}

main() {
	case $(uname -s) in
	Darwin) os=macos ;;
	Linux) os=linux ;;
	*) fail "this script supports macOS and Linux. On Windows, use install.ps1" ;;
	esac
	command -v curl >/dev/null || fail "curl is not installed"

	tmp=$(mktemp -d)
	mount=
	stage=
	trap '[ -z "$mount" ] || hdiutil detach -quiet "$mount" 2>/dev/null || true; rm -rf "$tmp" ${stage:+"$stage"}' EXIT
	trap 'exit 1' HUP INT TERM

	url=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$repo/releases/latest")
	version=${url##*/v}
	case $version in
	[0-9]*) ;;
	*) fail "could not find the latest release at $repo/releases" ;;
	esac

	"install_$os"
}

main
