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
                enable_shutdown_privilege()?;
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
        // Without a TTY, systemctl ignores inhibitor locks unless told otherwise.
        run_command(
            "systemctl",
            &[
                "--check-inhibitors=yes",
                match self {
                    Self::Sleep => "suspend",
                    Self::Restart => "reboot",
                    Self::ShutDown => "poweroff",
                },
            ],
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

/// SetSuspendState fails unless the process enables the shutdown privilege that its token holds.
#[cfg(target_os = "windows")]
fn enable_shutdown_privilege() -> io::Result<()> {
    use std::ffi::c_void;
    #[repr(C)]
    struct Luid {
        low: u32,
        high: i32,
    }
    #[repr(C)]
    struct TokenPrivileges {
        count: u32,
        luid: Luid,
        attributes: u32,
    }
    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn OpenProcessToken(process: *mut c_void, access: u32, token: *mut *mut c_void) -> i32;
        fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: *mut Luid) -> i32;
        fn AdjustTokenPrivileges(
            token: *mut c_void,
            disable_all: i32,
            state: *const TokenPrivileges,
            length: u32,
            previous: *mut TokenPrivileges,
            returned: *mut u32,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }
    const TOKEN_ADJUST_PRIVILEGES: u32 = 0x20;
    const SE_PRIVILEGE_ENABLED: u32 = 2;
    const ERROR_NOT_ALL_ASSIGNED: i32 = 1300;
    let name: Vec<u16> = "SeShutdownPrivilege".encode_utf16().chain([0]).collect();
    let mut privileges = TokenPrivileges {
        count: 1,
        luid: Luid { low: 0, high: 0 },
        attributes: SE_PRIVILEGE_ENABLED,
    };
    let mut token = std::ptr::null_mut();
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES, &mut token) == 0 {
            return Err(io::Error::last_os_error());
        }
        let adjusted = LookupPrivilegeValueW(std::ptr::null(), name.as_ptr(), &mut privileges.luid)
            != 0
            && AdjustTokenPrivileges(
                token,
                0,
                &privileges,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            ) != 0;
        let error = io::Error::last_os_error();
        CloseHandle(token);
        if !adjusted || error.raw_os_error() == Some(ERROR_NOT_ALL_ASSIGNED) {
            return Err(error);
        }
    }
    Ok(())
}
