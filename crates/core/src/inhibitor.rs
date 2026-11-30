use std::{sync::mpsc, thread};

use crate::Acquire;

#[derive(Debug, thiserror::Error)]
pub enum InhibitError {
    #[error("cannot start sleep inhibitor thread: {0}")]
    Thread(#[from] std::io::Error),
    #[error("OS sleep inhibition failed: {0}")]
    System(#[from] keepawake::Error),
    #[error("sleep inhibitor thread stopped during acquisition")]
    WorkerStopped,
}

#[derive(Default)]
pub struct Inhibitor;

/// A Send hold suitable for Tauri managed state. The OS guard is created and dropped on
/// its own thread, because Windows execution state belongs to a thread, not a handle.
/// Separate threads also prevent replacing a hold from restoring stale Windows flags.
pub struct SleepHold {
    release: Option<mpsc::Sender<()>>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Acquire for Inhibitor {
    type Hold = SleepHold;
    type Error = InhibitError;

    fn acquire(&mut self, keep_display_on: bool) -> Result<SleepHold, InhibitError> {
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let (release, released) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("sleep-inhibitor".into())
            .spawn(move || {
                match keepawake::Builder::default()
                    .idle(true)
                    .display(keep_display_on)
                    .sleep(false)
                    .app_name("Caffeinate")
                    .app_reverse_domain("io.github.cmglezpdev.caffeinate")
                    .reason("Caffeinate active session")
                    .create()
                {
                    Ok(hold) => {
                        if ready_tx.send(Ok(())).is_ok() {
                            let _ = released.recv();
                        }
                        drop(hold);
                    }
                    Err(error) => {
                        let _ = ready_tx.send(Err(error));
                    }
                }
            })?;
        let hold = SleepHold {
            release: Some(release),
            worker: Some(worker),
        };
        ready_rx.recv().map_err(|_| InhibitError::WorkerStopped)??;
        Ok(hold)
    }
}

impl Drop for SleepHold {
    fn drop(&mut self) {
        self.release.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
