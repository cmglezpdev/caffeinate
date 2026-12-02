use std::{io, process::Command};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerAction {
    Sleep,
    Restart,
    ShutDown,
}

impl PowerAction {
    pub const ALL: [Self; 3] = [Self::Sleep, Self::Restart, Self::ShutDown];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sleep => "Sleep",
            Self::Restart => "Restart",
            Self::ShutDown => "Shut Down",
        }
    }

    #[cfg(target_os = "macos")]
    pub fn run(self) -> io::Result<()> {
        match self {
            Self::Sleep => run_command("pmset", &["sleepnow"]),
            Self::Restart => run_command(
                "osascript",
                &["-e", "tell application \"loginwindow\" to «event aevtrest»"],
            ),
            Self::ShutDown => run_command(
                "osascript",
                &["-e", "tell application \"loginwindow\" to «event aevtshut»"],
            ),
        }
    }

    #[cfg(target_os = "windows")]
    pub fn run(self) -> io::Result<()> {
        match self {
            Self::Sleep => {
                #[link(name = "powrprof")]
                unsafe extern "system" {
                    fn SetSuspendState(hibernate: u8, force: u8, disable_wake: u8) -> u8;
                }
                if unsafe { SetSuspendState(0, 0, 0) } == 0 {
                    Err(io::Error::last_os_error())
                } else {
                    Ok(())
                }
            }
            Self::Restart => run_command("shutdown", &["/r", "/t", "0"]),
            Self::ShutDown => run_command("shutdown", &["/s", "/t", "0"]),
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn run(self) -> io::Result<()> {
        run_command(
            "systemctl",
            &[match self {
                Self::Sleep => "suspend",
                Self::Restart => "reboot",
                Self::ShutDown => "poweroff",
            }],
        )
    }
}

fn run_command(program: &str, args: &[&str]) -> io::Result<()> {
    let mut command = Command::new(program);
    command.args(args);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("{program} failed: {status}")))
    }
}
