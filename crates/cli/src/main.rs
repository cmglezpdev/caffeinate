use std::{
    ffi::OsString,
    process::{Command as Process, ExitStatus},
    sync::mpsc,
    time::Duration,
};

use caffeinate_core::{
    Command, Engine, Inhibitor, ParseError, Session, State, Until, clock_format, format_deadline,
    parse_clock, parse_duration,
};
use chrono::Local;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about = "Keep your computer awake")]
struct Args {
    /// Keep the display on as well as the computer
    #[arg(long, global = true)]
    display: bool,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Keep awake until Ctrl-C
    On,
    /// Keep awake for a duration such as 40m or 2h30m
    For { duration: String },
    /// Keep awake until a local time such as 18:00 or "6:30 PM"
    Until { time: String },
    /// Keep awake while a command runs
    Run {
        #[arg(required = true, last = true, num_args = 1..)]
        command: Vec<OsString>,
    },
}

fn main() {
    match execute(Args::parse()) {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("caff: {error}");
            std::process::exit(1)
        }
    }
}

fn execute(args: Args) -> Result<i32, Box<dyn std::error::Error>> {
    let now = Local::now();
    let until = match &args.command {
        Action::For { duration } => Until::At(
            now.checked_add_signed(parse_duration(duration)?)
                .ok_or(ParseError::Overflow)?,
        ),
        Action::Until { time } => Until::At(parse_clock(time, now)?),
        Action::On | Action::Run { .. } => Until::Indefinite,
    };
    let (interrupted, signals) = mpsc::sync_channel(1);
    ctrlc::set_handler(move || {
        let _ = interrupted.try_send(());
    })?;
    let mut engine = Engine::new(Inhibitor);
    engine.apply(
        Command::Start(Session {
            until: until.clone(),
            keep_display_on: args.display,
        }),
        now,
    )?;
    match &until {
        Until::At(at) => eprintln!(
            "Keeping awake until {}. Press Ctrl-C to stop.",
            format_deadline(at, &now, clock_format())
        ),
        Until::Indefinite if matches!(args.command, Action::Run { .. }) => {
            eprintln!("Keeping awake while the command runs.")
        }
        Until::Indefinite => eprintln!("Keeping awake. Press Ctrl-C to stop."),
    }
    if let Action::Run { command } = args.command {
        // The child inherits the terminal's process group and receives Ctrl-C itself.
        // Our handler keeps caff alive until wait reports the child's actual result.
        let status = Process::new(&command[0]).args(&command[1..]).spawn();
        return match status {
            Ok(mut child) => Ok(exit_code(child.wait()?)),
            Err(error) => {
                eprintln!("caff: cannot run {}: {error}", command[0].to_string_lossy());
                Ok(if error.kind() == std::io::ErrorKind::NotFound {
                    127
                } else {
                    126
                })
            }
        };
    }
    loop {
        if engine.apply(Command::Tick, Local::now())? == State::Idle {
            return Ok(0);
        }
        // Recheck wall time after resume, even on platforms whose timers pause in sleep.
        match signals.recv_timeout(Duration::from_secs(1)) {
            Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                engine.apply(Command::Stop, Local::now())?;
                return Ok(0);
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
    }
}

fn exit_code(status: ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        128 + status.signal().unwrap_or(0)
    }
    #[cfg(not(unix))]
    {
        1
    }
}
