# Caffeinate

Caffeinate keeps your computer awake while your processes run. It works on macOS, Windows, and Linux.

You can use it in two ways:

- The Caffeinate app adds a cup icon to the menu bar or system tray.
- `caff` is a command-line tool. It does not need the app.

Download installers from the [latest release](https://github.com/cmglezpdev/caffeinate/releases/latest).

| Computer | Asset |
| --- | --- |
| Mac with Apple silicon | The `aarch64.dmg` file |
| Mac with Intel | The `x64.dmg` file |
| Windows | The `.msi` file |
| Linux | The `.deb` or `.AppImage` file |
| Only the command-line tool | The `caff-<target>` archive |

### Open the app on a Mac for the first time

The app is not notarized by Apple, so macOS blocks it the first time you open it.

1. Drag Caffeinate to **Applications** and open it. macOS shows a warning. Select **Done**.
2. Open **System Settings > Privacy & Security**.
3. Under **Security**, select **Open Anyway** next to the Caffeinate message, then confirm.

You do this once. Or run this command instead:

```
xattr -dr com.apple.quarantine /Applications/Caffeinate.app
```

## Use the app

1. Click the cup icon.
2. Select **Turn On** to stay awake until you turn it off, or select a duration under **For** or a time under **Until**.

The cup is full while the computer is kept awake. To stop, select **Turn Off**.

**Also Keep Display On** keeps the screen on during a session. **Settings > Launch at Login** opens the app when you log in.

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

Install [Rust](https://rustup.rs). To install only `caff`, run:

```
cargo install --git https://github.com/cmglezpdev/caffeinate --locked caff
```

To build the app, install the [Tauri prerequisites](https://tauri.app/start/prerequisites/) and Node.js. Node.js runs the Tauri packager. The app contains no JavaScript. Then clone this repository and run the command for your computer:

| Computer | Command |
| --- | --- |
| Mac with Apple silicon | `scripts/bundle.sh aarch64-apple-darwin app,dmg` |
| Mac with Intel | `scripts/bundle.sh x86_64-apple-darwin app,dmg` |
| Windows, in Git Bash | `scripts/bundle.sh x86_64-pc-windows-msvc msi` |
| Linux | `scripts/bundle.sh x86_64-unknown-linux-gnu deb,appimage` |

The installers are in `target/<target>/release/bundle`.

## Make a release

Use `feat:` commits to raise the minor version and `fix:` commits to raise the patch version. `chore:`, `docs:`, or `ci:` commits alone make no release.

Merge the release PR opened by release-please. If CI waits, select **Approve workflows to run** on the release PR. GitHub Actions then builds the installers and publishes the release when all of them succeed.

If a build fails, rerun it for the same tag:

```
gh workflow run release.yml --ref vX.Y.Z
```

## Limits

- A MacBook sleeps when you close the lid, unless it has power and an external display.
- GNOME shows the cup icon only with the AppIndicator extension. `caff` works without it.
- On Linux, Caffeinate needs `systemd-logind`. Some desktops may not follow its idle lock.
- The app is not notarized or signed with a paid certificate, so macOS and Windows warn you when you open a downloaded copy.
- On Windows, the installer does not add `caff` to your `PATH`.
