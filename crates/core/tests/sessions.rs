use std::{cell::RefCell, rc::Rc};

use caffeinate_core::{Acquire, Command, Engine, Session, State, Until};
use chrono::{Local, TimeDelta, TimeZone};

#[derive(Default)]
struct Observed {
    events: Vec<&'static str>,
    fail: bool,
}
struct Fake(Rc<RefCell<Observed>>);
struct Hold(Rc<RefCell<Observed>>);
impl Drop for Hold {
    fn drop(&mut self) {
        self.0.borrow_mut().events.push("release");
    }
}
impl Acquire for Fake {
    type Hold = Hold;
    type Error = &'static str;
    fn acquire(&mut self, display: bool) -> Result<Hold, Self::Error> {
        let mut observed = self.0.borrow_mut();
        if observed.fail {
            return Err("denied");
        }
        observed
            .events
            .push(if display { "display" } else { "system" });
        Ok(Hold(self.0.clone()))
    }
}
fn now() -> chrono::DateTime<Local> {
    Local.with_ymd_and_hms(2026, 11, 29, 12, 0, 0).unwrap()
}
fn session(until: Until, keep_display_on: bool) -> Session {
    Session {
        until,
        keep_display_on,
    }
}

#[test]
fn indefinite_session_stops_and_releases_once() {
    let seen = Rc::new(RefCell::new(Observed::default()));
    let mut engine = Engine::new(Fake(seen.clone()));
    assert_eq!(engine.state(), State::Idle);
    let s = session(Until::Indefinite, false);
    assert_eq!(
        engine.apply(Command::Start(s.clone()), now()).unwrap(),
        State::Active(s.clone())
    );
    assert_eq!(
        engine
            .apply(Command::Tick, now() + TimeDelta::days(2))
            .unwrap(),
        State::Active(s)
    );
    assert_eq!(engine.apply(Command::Stop, now()).unwrap(), State::Idle);
    engine.apply(Command::Stop, now()).unwrap();
    drop(engine);
    assert_eq!(seen.borrow().events, ["system", "release"]);
}

#[test]
fn deadline_expires_at_boundary_and_after_sleep() {
    for elapsed in [10, 3600] {
        let seen = Rc::new(RefCell::new(Observed::default()));
        let mut engine = Engine::new(Fake(seen.clone()));
        let s = session(Until::At(now() + TimeDelta::seconds(10)), false);
        engine.apply(Command::Start(s.clone()), now()).unwrap();
        assert_eq!(
            engine
                .apply(Command::Tick, now() + TimeDelta::seconds(9))
                .unwrap(),
            State::Active(s)
        );
        assert_eq!(
            engine
                .apply(Command::Tick, now() + TimeDelta::seconds(elapsed))
                .unwrap(),
            State::Idle
        );
        assert_eq!(seen.borrow().events, ["system", "release"]);
    }
}

#[test]
fn replacement_acquires_before_release_and_failure_preserves_old_hold() {
    let seen = Rc::new(RefCell::new(Observed::default()));
    let mut engine = Engine::new(Fake(seen.clone()));
    let first = session(Until::Indefinite, false);
    let second = session(Until::At(now() + TimeDelta::hours(1)), true);
    engine.apply(Command::Start(first.clone()), now()).unwrap();
    seen.borrow_mut().fail = true;
    assert_eq!(
        engine
            .apply(Command::Start(second.clone()), now())
            .unwrap_err()
            .0,
        "denied"
    );
    assert_eq!(engine.state(), State::Active(first));
    assert_eq!(seen.borrow().events, ["system"]);
    seen.borrow_mut().fail = false;
    assert_eq!(
        engine.apply(Command::Start(second.clone()), now()).unwrap(),
        State::Active(second)
    );
    assert_eq!(seen.borrow().events, ["system", "display", "release"]);
    drop(engine);
    assert_eq!(
        seen.borrow().events,
        ["system", "display", "release", "release"]
    );
}

#[test]
fn expired_start_does_not_acquire_and_ends_previous_session() {
    let seen = Rc::new(RefCell::new(Observed::default()));
    let mut engine = Engine::new(Fake(seen.clone()));
    for offset in [0, -1] {
        assert_eq!(
            engine
                .apply(
                    Command::Start(session(Until::At(now() + TimeDelta::seconds(offset)), true)),
                    now()
                )
                .unwrap(),
            State::Idle
        );
    }
    assert!(seen.borrow().events.is_empty());
    engine
        .apply(Command::Start(session(Until::Indefinite, false)), now())
        .unwrap();
    assert_eq!(
        engine
            .apply(Command::Start(session(Until::At(now()), true)), now())
            .unwrap(),
        State::Idle
    );
    assert_eq!(seen.borrow().events, ["system", "release"]);
}

#[test]
fn production_engine_can_be_managed_by_tauri() {
    fn assert_send<T: Send>() {}
    assert_send::<Engine<caffeinate_core::Inhibitor>>();
}
