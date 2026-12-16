use crate::{
    client::{GoogleClient, Resources},
    engine::{self, ReportResult, Selection},
};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
};
pub enum Command {
    Connect {
        dir: PathBuf,
        remember: bool,
        reuse_python: bool,
        fresh: bool,
    },
    Fetch(Box<Selection>),
    Disconnect,
}
pub enum Event {
    Connected(Resources),
    Report(ReportResult),
    Finished {
        complete: bool,
        warnings: Vec<String>,
    },
    Failed(String),
    Disconnected,
}
pub struct Worker {
    pub commands: Sender<Command>,
    pub events: Receiver<Event>,
    cancel: Arc<AtomicBool>,
}
impl Worker {
    pub fn start() -> Self {
        let (commands, rx) = mpsc::channel();
        let (tx, events) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::clone(&cancel);
        thread::spawn(move || {
            let mut client = None;
            for cmd in rx {
                match cmd {
                    Command::Connect {
                        dir,
                        remember,
                        reuse_python,
                        fresh,
                    } => {
                        client = None;
                        let old = dir.join("token.json");
                        let control = crate::request_control::Control::new(cancelled.clone());
                        let result = GoogleClient::connect(
                            &dir.join("client_secret.json"),
                            reuse_python.then_some(old.as_path()),
                            remember,
                            fresh,
                            control,
                        )
                        .and_then(|(mut c, warnings)| {
                            let mut resources = c.resources()?;
                            resources.warnings.extend(warnings);
                            client = Some(c);
                            Ok(resources)
                        });
                        if tx
                            .send(match result {
                                Ok(r) => Event::Connected(r),
                                Err(e) => Event::Failed(e),
                            })
                            .is_err()
                        {
                            break;
                        }
                    }
                    Command::Fetch(selection) => {
                        if let Some(c) = client.as_mut() {
                            let complete = engine::fetch(
                                c,
                                &selection,
                                || cancelled.load(Ordering::Acquire),
                                |r| {
                                    let _ = tx.send(Event::Report(r));
                                },
                            );
                            if tx
                                .send(Event::Finished {
                                    complete,
                                    warnings: c.take_session_warnings(),
                                })
                                .is_err()
                            {
                                break;
                            }
                        } else if tx
                            .send(Event::Failed("Önce Google hesabına bağlanın".into()))
                            .is_err()
                        {
                            break;
                        }
                    }
                    Command::Disconnect => {
                        client = None;
                        if tx.send(Event::Disconnected).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        Self {
            commands,
            events,
            cancel,
        }
    }
    pub fn reset_cancel(&self) {
        self.cancel.store(false, Ordering::Release);
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.cancel();
    }
}
