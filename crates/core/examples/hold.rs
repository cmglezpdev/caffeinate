use caffeinate_core::{Command, Engine, Inhibitor, Session, State, Until};
use chrono::{Local, TimeDelta};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = Engine::new(Inhibitor);
    let until = Until::At(Local::now() + TimeDelta::seconds(30));
    engine.apply(
        Command::Start(Session {
            until,
            keep_display_on: false,
        }),
        Local::now(),
    )?;
    eprintln!("Keeping awake for 30 seconds.");
    while engine.apply(Command::Tick, Local::now())? != State::Idle {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    Ok(())
}
