//! Wall-clock sleep sessions shared by the CLI and desktop app.
mod clock;
mod inhibitor;
mod parse;
mod power;

pub use clock::{ClockFormat, clock_format, format_deadline};
pub use inhibitor::{InhibitError, Inhibitor, SleepHold};
pub use parse::{ParseError, parse_clock, parse_duration};
pub use power::PowerAction;

use chrono::{DateTime, Local};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Until {
    Indefinite,
    At(DateTime<Local>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub until: Until,
    pub keep_display_on: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Active(Session),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Start(Session),
    Stop,
    Tick,
}

/// A hold releases its inhibition when dropped. Acquisition must leave existing holds intact.
pub trait Acquire {
    type Hold;
    type Error;
    fn acquire(&mut self, keep_display_on: bool) -> Result<Self::Hold, Self::Error>;
}

#[derive(Debug, thiserror::Error)]
#[error("could not prevent sleep: {0}")]
pub struct StartError<E>(#[source] pub E);

/// The active session and its hold have one owner. Dropping the engine releases the hold.
pub struct Engine<A: Acquire> {
    inhibitor: A,
    active: Option<(Session, A::Hold)>,
}

impl<A: Acquire> Engine<A> {
    pub fn new(inhibitor: A) -> Self {
        Self {
            inhibitor,
            active: None,
        }
    }

    pub fn state(&self) -> State {
        self.active
            .as_ref()
            .map_or(State::Idle, |(s, _)| State::Active(s.clone()))
    }

    pub fn apply(
        &mut self,
        command: Command,
        now: DateTime<Local>,
    ) -> Result<State, StartError<A::Error>> {
        match command {
            Command::Start(session) => {
                if matches!(session.until, Until::At(at) if at <= now) {
                    self.active = None;
                } else {
                    let hold = self
                        .inhibitor
                        .acquire(session.keep_display_on)
                        .map_err(StartError)?;
                    self.active = Some((session, hold));
                }
            }
            Command::Stop => self.active = None,
            Command::Tick => {
                if self
                    .active
                    .as_ref()
                    .is_some_and(|(s, _)| matches!(s.until, Until::At(at) if at <= now))
                {
                    self.active = None;
                }
            }
        }
        Ok(self.state())
    }
}
