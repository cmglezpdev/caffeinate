# Caffeinate

Caffeinate keeps your computer awake while your processes run. It works on macOS, Windows, and Linux.

You can use it in two ways:

- The Caffeinate app adds a cup icon to the menu bar or system tray.
- `caff` is a command-line tool. It does not need the app.

There is no release yet. Build from source for now.

## Use the app

1. Click the cup icon.
2. Select **Turn On** to stay awake until you turn it off, or select a duration under **For** or a time under **Until**.

**For > Custom…** opens a window for a duration such as `1h30m` or a time such as `6:30 PM`. You can also add or remove the durations shown under **For**. Durations in the menu use whole minutes, up to 24 hours. A single custom session can be longer.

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

To build the app, install the [Tauri prerequisites](https://tauri.app/start/prerequisites/) and Node.js. Node.js runs the Tauri packager. The custom time window uses plain HTML, CSS, and JavaScript. Then clone this repository and run the command for your computer:

| Computer | Command |
| --- | --- |
| Mac with Apple silicon | `scripts/bundle.sh aarch64-apple-darwin app,dmg` |
| Mac with Intel | `scripts/bundle.sh x86_64-apple-darwin app,dmg` |
| Windows, in Git Bash | `scripts/bundle.sh x86_64-pc-windows-msvc msi` |
| Linux | `scripts/bundle.sh x86_64-unknown-linux-gnu deb,appimage` |

The installers are in `target/<target>/release/bundle`.

## Limits

- A MacBook sleeps when you close the lid, unless it has power and an external display.
- GNOME shows the cup icon only with the AppIndicator extension. `caff` works without it.
- On Linux, Caffeinate needs `systemd-logind`. Some desktops may not follow its idle lock.
- The app is not notarized or signed with a paid certificate, so macOS and Windows warn you when you open a downloaded copy.
- On Windows, the installer does not add `caff` to your `PATH`.
