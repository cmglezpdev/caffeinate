# Caffeinate

Caffeinate keeps your computer awake while a build, a download, or any other long task runs. It works on macOS, Windows, and Linux.

While a session is on, the computer does not go to sleep when you are away from it. You choose how long the session lasts: until you turn it off, for a duration, until a time of day, or while a command runs. The screen can still turn off, unless you keep it on too.

You can use it in two ways:

- The Caffeinate app adds a cup icon to the menu bar or system tray.
- `caff` is a command-line tool. It does not need the app.

## Install

The install scripts download the [latest release](https://github.com/cmglezpdev/caffeinate/releases/latest). To update, quit Caffeinate and run the same command again.

### macOS

Run this in Terminal:

```
curl -fsSL https://raw.githubusercontent.com/cmglezpdev/caffeinate/main/install.sh | sh
```

It copies Caffeinate to **Applications**. It works on Macs with Apple silicon and Intel.

Apple has not notarized the app, so macOS blocks a copy that you download with a browser. The script avoids that block because `curl` does not mark the download as quarantined.

You can also install it by hand:

1. Download the `.dmg` file from the [latest release](https://github.com/cmglezpdev/caffeinate/releases/latest). Choose `aarch64.dmg` for Apple silicon or `x64.dmg` for Intel.
2. Open it and drag Caffeinate to **Applications**.
3. Open Caffeinate. macOS shows a warning. Select **Done**.
4. Open **System Settings > Privacy & Security**. Under **Security**, select **Open Anyway** next to the Caffeinate message, then confirm.

You do steps 3 and 4 once for each copy you download. Instead of them, you can run `xattr -dr com.apple.quarantine /Applications/Caffeinate.app`.

### Windows

Run this in PowerShell:

```
irm https://raw.githubusercontent.com/cmglezpdev/caffeinate/main/install.ps1 | iex
```

You can also download the `.msi` file from the [latest release](https://github.com/cmglezpdev/caffeinate/releases/latest) and open it. If SmartScreen warns you, select **More info > Run anyway**.

The installer does not add `caff` to your `PATH`. It is in `C:\Program Files\Caffeinate`.

### Linux

Run this in a terminal:

```
curl -fsSL https://raw.githubusercontent.com/cmglezpdev/caffeinate/main/install.sh | sh
```

On Debian, Ubuntu, and other systems with `apt`, it installs the `.deb` package, which includes `caff`. It asks for your password. On other systems, it puts `Caffeinate.AppImage` in `~/.local/bin`.

You can also download the `.deb` or `.AppImage` file from the [latest release](https://github.com/cmglezpdev/caffeinate/releases/latest). Releases support x86_64 only. On ARM, [build from source](#build-from-source).

### Only the command-line tool

Download the `caff-<target>` archive for your computer from the [latest release](https://github.com/cmglezpdev/caffeinate/releases/latest) and put `caff` in a directory on your `PATH`. On a Mac, use `curl` or `cargo`, because macOS blocks a copy from the browser.

With [Rust](https://rustup.rs), run this on any system:

```
cargo install --git https://github.com/cmglezpdev/caffeinate --locked caff
```

## Use the app

1. Click the cup icon.
2. Select **Turn On** to stay awake until you turn it off, or select a duration under **For** or a time under **Until**.

**For > Custom…** opens a window for a duration such as `1h30m` or a time such as `6:30 PM`. You can also add or remove the durations shown under **For**. Durations in the menu use whole minutes, up to 24 hours. A single custom session can be longer.

The cup is full while the computer is kept awake. To stop, select **Turn Off**.

**When Time Ends** lets you choose **Sleep**, **Restart**, or **Shut Down** when the time runs out, not when you select **Turn Off**. The choice resets to **Do Nothing** after the timed session ends, when you select **Turn Off**, or when you install an update.

**Also Keep Display On** keeps the screen on during a session. **Settings > Launch at Login** opens the app when you log in.

### Update the app

1. Select **Settings > Check for Updates**.
2. If there is a new version, select **Download**.
3. Select **Install and Restart**. Your session ends, and the new version opens.

If you select **Later**, the item in **Settings** downloads or installs the version when you want it. The app does not check for updates on its own.

On a Mac, move Caffeinate to Applications before you update. For the `.deb`, Linux asks for an administrator password.

## Use the command line

```
caff on                  # until you press Ctrl-C
caff for 40m             # also 1h or 2h30m
caff until 18:00         # also 6pm; tomorrow if the time has passed
caff run -- make         # while the command runs
```

Add `--display` to also keep the screen on. `caff run` exits with the exit code of the command.

On macOS and in the AppImage, **Settings > Install Command Line Tool** installs the `caff` that comes with the app. It uses `/usr/local/bin` if you can write to it, or `~/.local/bin`. If your shell does not find `caff`, add that directory to your `PATH`.

## Build from source

Install [Rust](https://rustup.rs), the [Tauri prerequisites](https://tauri.app/start/prerequisites/) and Node.js. Node.js runs the Tauri packager. The custom time window uses plain HTML, CSS, and JavaScript. Then clone this repository and run the command for your computer:

| Computer | Command |
| --- | --- |
| Mac with Apple silicon | `scripts/bundle.sh aarch64-apple-darwin app,dmg` |
| Mac with Intel | `scripts/bundle.sh x86_64-apple-darwin app,dmg` |
| Windows, in Git Bash | `scripts/bundle.sh x86_64-pc-windows-msvc msi` |
| Linux | `scripts/bundle.sh x86_64-unknown-linux-gnu deb,appimage` |

The installers are in `target/<target>/release/bundle`.

## Test a branch before you merge it

Quit any open Caffeinate first, because only one copy runs at a time.

To test the app from a checkout of the branch, with no installer, run:

```
cargo run -p caffeinate-desktop
```

To test the installers, download the ones that GitHub Actions built for the branch. This needs the [GitHub CLI](https://cli.github.com). The target is `aarch64-apple-darwin` if you leave it out.

```
scripts/download-build.sh BRANCH TARGET
```

A pull request builds installers only when it changes how they are made. For any other branch, start a build first. It publishes nothing.

```
gh workflow run release.yml --ref BRANCH
```

To test the install script of the branch, run it from a checkout. It installs the latest release, not the branch. On a Mac, `CAFFEINATE_DIR` keeps the copy in `/Applications` as it is.

```
CAFFEINATE_DIR=~/Desktop ./install.sh
```

## Make a release

Use `feat:` commits to raise the minor version and `fix:` commits to raise the patch version. `chore:`, `docs:`, or `ci:` commits alone make no release.

Merge the release PR opened by release-please. If CI waits, select **Approve workflows to run** on the release PR. GitHub Actions then builds the installers and publishes the release when all of them succeed.

The build signs the update files with the `TAURI_SIGNING_PRIVATE_KEY` repository secret. Keep a copy of that key. Installed apps accept only updates that it signed.

If a build fails, rerun it for the same tag:

```
gh workflow run release.yml --ref vX.Y.Z
```

## Limits

- A MacBook sleeps when you close the lid, unless it has power and an external display.
- GNOME shows the cup icon only with the AppIndicator extension. `caff` works without it.
- On Linux, Caffeinate needs `systemd-logind`. Some desktops may not follow its idle lock.
- The app is not notarized or signed with a paid certificate, so macOS and Windows warn you when you open a copy from the browser.
- Versions 0.2.0 and earlier, the separate `caff` download, and an app that you run with `cargo run` cannot update themselves.
