//! Off-UI-thread bridge to Core. The UI frame never performs disk I/O; a worker
//! thread answers commands and posts results back through a channel.
//!
//! Outcomes travel on a futures channel so a task on the UI thread can await them:
//! a send from the worker wakes the parked task, whose waker is tao's event loop, so
//! the app repaints on data instead of on a timer.

use std::path::PathBuf;

use crossbeam_channel::{Receiver, Sender, unbounded};
use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender};
use tm_core::discovery::DiscoveryReport;
use tm_core::doctor::DoctorReport;
use tm_core::paths::PathIssue;
use tm_core::registry::AppRegistry;
use tm_core::settings::GlobalSettings;
use tm_domain::{EffectivePaths, TmError};
use tm_platform::{PathDialogResult, Platform};

/// One unit of work, sent to the worker.
pub enum Command {
    Doctor,
    Discovery(PathBuf),
    Registry,
    Settings,
    PickFolder,
    /// Writable probe does disk I/O, so validation runs on the worker, not in a frame.
    ValidatePaths {
        paths: EffectivePaths,
        source_root: PathBuf,
    },
    SaveRegistry(AppRegistry),
    SaveSettings(GlobalSettings),
}

/// Result of a finished [`Command`], delivered back to the shell.
pub enum Outcome {
    Doctor(Result<DoctorReport, TmError>),
    Discovery(Result<DiscoveryReport, TmError>),
    Registry(Result<AppRegistry, TmError>),
    /// Boxed: the settings schema outgrew the other variants once Runtime/Ports/Network landed.
    Settings(Box<Result<GlobalSettings, TmError>>),
    PickFolder(PathDialogResult),
    ValidatedPaths(Vec<PathIssue>),
    SavedRegistry(Result<(), TmError>),
    SavedSettings(Result<(), TmError>),
}

/// Half-open, unidirectional data flow: commands go out over crossbeam, outcomes
/// come back over a futures channel so a UI-thread task can await them.
pub struct Bridge {
    tx: Sender<Command>,
    rx: Option<UnboundedReceiver<Outcome>>,
}

impl Bridge {
    /// Start the worker; it exits once this handle is dropped.
    pub fn spawn() -> Self {
        let (cmd_tx, cmd_rx) = unbounded::<Command>();
        let (out_tx, out_rx) = futures_channel::mpsc::unbounded::<Outcome>();

        std::thread::Builder::new()
            .name("tm-core".into())
            .spawn(move || worker_loop(cmd_rx, out_tx))
            .expect("spawn core worker thread");
        Self {
            tx: cmd_tx,
            rx: Some(out_rx),
        }
    }

    pub fn request(&self, cmd: Command) {
        let _ = self.tx.send(cmd);
    }

    /// The outcome queue, handed to the UI-thread task that awaits it. Takes it so
    /// nothing else can steal a message the pump is parked on.
    pub fn take_receiver(&mut self) -> Option<UnboundedReceiver<Outcome>> {
        self.rx.take()
    }

    /// Request a folder picker. The result comes back as `Outcome::PickFolder`.
    pub fn request_pick_folder(&self) {
        let _ = self.tx.send(Command::PickFolder);
    }
}

impl Default for Bridge {
    fn default() -> Self {
        Self::spawn()
    }
}

fn worker_loop(rx: Receiver<Command>, tx: UnboundedSender<Outcome>) {
    let platform = tm_platform::NativePlatform;
    let settings_path = match platform.config_dir() {
        Ok(dir) => dir.join("settings.json"),
        Err(err) => {
            let _ = tx.unbounded_send(Outcome::Settings(Box::new(Err(err))));
            return;
        }
    };

    // rfd's dialog is created on the calling thread, so it belongs here, not in the shell.
    let path_dialog = tm_platform::default_path_dialog();

    while let Ok(cmd) = rx.recv() {
        let outcome = match cmd {
            Command::Doctor => {
                Outcome::Doctor(Ok(tm_core::doctor::run_doctor(&platform, &settings_path)))
            }
            Command::Discovery(root) => Outcome::Discovery(tm_core::discovery::discover(&root)),
            Command::Registry => {
                let path = tm_core::registry::registry_path(&platform);
                Outcome::Registry(path.and_then(|p| tm_core::registry::load_registry(&p)))
            }
            Command::Settings => Outcome::Settings(Box::new(tm_core::settings::load_settings(
                &settings_path,
            ))),
            Command::PickFolder => {
                let (cb_tx, cb_rx) = crossbeam_channel::bounded(1);
                path_dialog.pick_folder(Box::new(move |result| {
                    let _ = cb_tx.send(result);
                }));
                match cb_rx.recv() {
                    Ok(result) => Outcome::PickFolder(result),
                    Err(_) => Outcome::PickFolder(PathDialogResult::Cancelled),
                }
            }
            Command::ValidatePaths {
                paths,
                source_root,
            } => Outcome::ValidatedPaths(tm_core::paths::validate_paths(&paths, &source_root)),
            Command::SaveRegistry(registry) => {
                let result = tm_core::registry::registry_path(&platform)
                    .and_then(|path| tm_core::registry::save_registry(&path, &registry));
                Outcome::SavedRegistry(result)
            }
            Command::SaveSettings(settings) => {
                Outcome::SavedSettings(tm_core::settings::save_settings(&settings_path, &settings))
            }
        };
        if tx.unbounded_send(outcome).is_err() {
            break;
        }
    }
}
