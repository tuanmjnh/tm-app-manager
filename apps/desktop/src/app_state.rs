//! Shell state: what the UI shows and the user's navigation choice. Core data is
//! loaded through the bridge and cached here; the frames only render this state.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusColor {
    Grey,
    Success,
    Warning,
    Error,
}

impl StatusColor {
    /// CSS modifier for the bottom status text.
    pub fn as_class(self) -> &'static str {
        match self {
            StatusColor::Grey => "grey",
            StatusColor::Success => "ok",
            StatusColor::Warning => "warn",
            StatusColor::Error => "error",
        }
    }
}

use tm_core::discovery::{DiscoveryReport, StackSuggestion};
use tm_core::doctor::DoctorReport;
use tm_core::paths::PathIssue;
use tm_core::registry::AppRegistry;
use tm_core::settings::GlobalSettings;
use tm_domain::{AppPathOverrides, AppRecord, EffectivePaths, PathKey};
use tm_platform::{PathDialogResult, Platform};

use crate::command_bridge::{Bridge, Command, Outcome};
use crate::navigation::Screen;

/// Which field a native folder dialog answers for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickTarget {
    Scan,
    Workspace(PathKey),
    Global(GlobalField),
}

/// The six roots in `settings.json` (spec §3.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalField {
    Production,
    Data,
    Config,
    Logs,
    Cache,
    Backups,
}

impl GlobalField {
    pub const ALL: [GlobalField; 6] = [
        GlobalField::Production,
        GlobalField::Data,
        GlobalField::Config,
        GlobalField::Logs,
        GlobalField::Cache,
        GlobalField::Backups,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GlobalField::Production => "Production",
            GlobalField::Data => "Data",
            GlobalField::Config => "Config",
            GlobalField::Logs => "Logs",
            GlobalField::Cache => "Cache",
            GlobalField::Backups => "Backups",
        }
    }
}

fn global_slot(settings: &mut GlobalSettings, field: GlobalField) -> &mut std::path::PathBuf {
    match field {
        GlobalField::Production => &mut settings.paths.production_root,
        GlobalField::Data => &mut settings.paths.data_root,
        GlobalField::Config => &mut settings.paths.config_root,
        GlobalField::Logs => &mut settings.paths.logs_root,
        GlobalField::Cache => &mut settings.paths.cache_root,
        GlobalField::Backups => &mut settings.paths.backups_root,
    }
}

fn global_value(settings: &GlobalSettings, field: GlobalField) -> &std::path::PathBuf {
    match field {
        GlobalField::Production => &settings.paths.production_root,
        GlobalField::Data => &settings.paths.data_root,
        GlobalField::Config => &settings.paths.config_root,
        GlobalField::Logs => &settings.paths.logs_root,
        GlobalField::Cache => &settings.paths.cache_root,
        GlobalField::Backups => &settings.paths.backups_root,
    }
}

/// The three environments the Port Manager ranges are written for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortEnv {
    Dev,
    Staging,
    Prod,
}

impl PortEnv {
    pub const ALL: [PortEnv; 3] = [PortEnv::Dev, PortEnv::Staging, PortEnv::Prod];

    pub fn label(self) -> &'static str {
        match self {
            PortEnv::Dev => "Dev",
            PortEnv::Staging => "Staging",
            PortEnv::Prod => "Prod",
        }
    }
}

fn range_text<T: std::fmt::Display>(limits: &std::ops::RangeInclusive<T>) -> String {
    format!("{}–{}", limits.start(), limits.end())
}

/// The three Runtime numbers the Settings screen edits (spec §4.10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeField {
    ScanInterval,
    MaxConcurrentBuilds,
    LogTailLines,
}

impl RuntimeField {
    pub const ALL: [RuntimeField; 3] = [
        RuntimeField::ScanInterval,
        RuntimeField::MaxConcurrentBuilds,
        RuntimeField::LogTailLines,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RuntimeField::ScanInterval => "Chu kỳ quét tiến trình (giây)",
            RuntimeField::MaxConcurrentBuilds => "Build chạy song song tối đa",
            RuntimeField::LogTailLines => "Số dòng log giữ lại",
        }
    }

    pub fn limits(self) -> String {
        let limits = &tm_core::settings::RUNTIME_LIMITS;
        match self {
            RuntimeField::ScanInterval => range_text(&limits.process_scan_interval_secs),
            RuntimeField::MaxConcurrentBuilds => range_text(&limits.max_concurrent_builds),
            RuntimeField::LogTailLines => range_text(&limits.log_tail_lines),
        }
    }

    fn index(self) -> usize {
        match self {
            RuntimeField::ScanInterval => 0,
            RuntimeField::MaxConcurrentBuilds => 1,
            RuntimeField::LogTailLines => 2,
        }
    }
}

/// Which edge of a port range is being edited.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortEdge {
    Start,
    End,
}

impl PortEdge {
    pub fn label(self) -> &'static str {
        match self {
            PortEdge::Start => "start",
            PortEdge::End => "end",
        }
    }
}

fn port_index(env: PortEnv, edge: PortEdge) -> usize {
    let env_index = match env {
        PortEnv::Dev => 0,
        PortEnv::Staging => 1,
        PortEnv::Prod => 2,
    };
    env_index * 2 + match edge {
        PortEdge::Start => 0,
        PortEdge::End => 1,
    }
}

fn port_slot(settings: &mut GlobalSettings, env: PortEnv) -> &mut tm_core::settings::PortRange {
    match env {
        PortEnv::Dev => &mut settings.ports.dev,
        PortEnv::Staging => &mut settings.ports.staging,
        PortEnv::Prod => &mut settings.ports.prod,
    }
}

fn port_value(settings: &GlobalSettings, env: PortEnv) -> tm_core::settings::PortRange {
    match env {
        PortEnv::Dev => settings.ports.dev,
        PortEnv::Staging => settings.ports.staging,
        PortEnv::Prod => settings.ports.prod,
    }
}

fn override_value(overrides: &AppPathOverrides, key: PathKey) -> Option<&std::path::PathBuf> {
    match key {
        PathKey::Manager => overrides.manager_root.as_ref(),
        PathKey::Staging => overrides.staging_root.as_ref(),
        PathKey::Releases => overrides.releases_root.as_ref(),
        PathKey::Data => overrides.data_root.as_ref(),
        PathKey::Config => overrides.config_root.as_ref(),
        PathKey::Logs => overrides.logs_root.as_ref(),
        PathKey::Cache => overrides.cache_root.as_ref(),
        PathKey::Backups => overrides.backups_root.as_ref(),
    }
}

/// Models a single app row in the Applications screen.
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub source_root: std::path::PathBuf,
    pub stack_kind: String,
    pub package_manager: String,
}

/// The whole mutable view-model, one field per cached core report.
pub struct ShellState {
    pub navigation: NavigationState,
    pub platform_name: String,

    pub doctor: Option<Result<DoctorReport, String>>,
    pub discovery: Option<Result<DiscoveryReport, String>>,
    pub registry: Option<Result<AppRegistry, String>>,
    pub settings: Option<Result<GlobalSettings, String>>,

    /// The folder the user asked discovery to scan; empty = use home dir.
    pub discovery_root: std::path::PathBuf,

    /// Text in the Applications scan field — kept in state so it survives re-paints.
    pub scan_input: String,

    /// Text in the topbar search field; filters the app lists.
    pub search_query: String,

    /// Set when Ctrl+F is pressed so the topbar takes focus on its next frame.
    pub focus_search: bool,

    /// Last path chosen through the native folder picker, for the status line.
    pub last_picked: Option<std::path::PathBuf>,

    /// True while a native folder dialog is open on the core thread.
    pub picking_folder: bool,

    /// Pending scan root from UI (Applications screen) — triggers a new discovery when set.
    pending_scan_root: Option<std::path::PathBuf>,

    /// When the folder picker answers, which field it should fill (defaults to the scan flow).
    pick_target: PickTarget,

    /// The app being edited on the Workspace screen.
    pub workspace_edit: Option<AppRecord>,

    /// Editing state for the Workspace screen; saved together with `workspace_edit`.
    pub workspace_overrides: AppPathOverrides,

    /// Text for the per-app root fields on the Workspace screen.
    pub workspace_override_text: [String; 8],

    /// Result of the last path validation, or `None` before the first run.
    pub workspace_issues: Option<Vec<PathIssue>>,

    /// True while the workspace save runs on the worker.
    pub workspace_saving: bool,

    /// True while waiting for user confirmation before saving workspace.
    pub workspace_confirm: bool,

    /// Text for the Runtime fields; kept here so half-typed values survive re-paints.
    pub settings_runtime_text: [String; 3],

    /// Text for dev/staging/prod start/end, indexed by `port_index`.
    pub settings_port_text: [String; 6],

    /// True while the settings save runs on the worker.
    pub settings_saving: bool,

    /// Last save result, shown as a status line on the screen that triggered it.
    pub save_status: Option<Result<(), String>>,

    /// settings.json as it was when last loaded or saved; `settings_changed()` compares against it.
    saved_settings: Option<GlobalSettings>,

    /// Opens the shortcut reference window (F1).
    pub show_shortcuts: bool,

    pub bridge: Bridge,
}

pub struct NavigationState {
    pub selected: Screen,
}

impl ShellState {
    pub fn new(platform: impl Platform + 'static) -> Self {
        let mut state = Self {
            navigation: NavigationState {
                selected: Screen::Overview,
            },
            platform_name: platform.name().to_string(),
            doctor: None,
            discovery: None,
            registry: None,
            settings: None,
            discovery_root: std::path::PathBuf::new(),
            scan_input: String::new(),
            search_query: String::new(),
            focus_search: false,
            last_picked: None,
            picking_folder: false,
            pending_scan_root: None,
            pick_target: PickTarget::Scan,
            workspace_edit: None,
            workspace_overrides: AppPathOverrides::default(),
            workspace_override_text: Default::default(),
            workspace_issues: None,
            workspace_saving: false,
            workspace_confirm: false,
            settings_runtime_text: Default::default(),
            settings_port_text: Default::default(),
            settings_saving: false,
            save_status: None,
            saved_settings: None,
            show_shortcuts: false,
            bridge: Bridge::spawn(),
        };
        // One-time bootstrap: request all core data
        state.bridge.request(Command::Doctor);
        state.bridge.request(Command::Settings);
        state.bridge.request(Command::Registry);
        state.request_discovery();
        state
    }

    /// Reload every cached core report (topbar ⟳ and Ctrl+R).
    pub fn refresh(&mut self) {
        self.bridge.request(Command::Doctor);
        self.bridge.request(Command::Settings);
        self.bridge.request(Command::Registry);
        self.request_discovery();
    }

    pub fn request_discovery(&mut self) {
        let root = if self.discovery_root.as_os_str().is_empty() {
            tm_platform::NativePlatform.home_dir().unwrap_or_default()
        } else {
            self.discovery_root.clone()
        };
        self.bridge.request(Command::Discovery(root));
    }

    /// Fold one finished outcome into the view-model, re-requesting anything the
    /// action that produced it still needs.
    pub fn apply_outcome(&mut self, outcome: Outcome) {
        match outcome {
                Outcome::Doctor(result) => {
                    self.doctor = Some(result.map_err(|e| e.to_string()));
                }
                Outcome::Discovery(result) => {
                    self.discovery = Some(result.map_err(|e| e.to_string()));
                }
                Outcome::Registry(result) => {
                    self.registry = Some(result.map_err(|e| e.to_string()));
                }
                Outcome::Settings(result) => {
                    let result = *result;
                    self.saved_settings = result.as_ref().ok().cloned();
                    self.settings = Some(result.map_err(|e| e.to_string()));
                    if self.settings.as_ref().is_some_and(|r| r.is_ok()) {
                        self.sync_settings_text();
                    }
                }
                Outcome::PickFolder(result) => {
                    self.picking_folder = false;
                    if let PathDialogResult::Selected(path) = result {
                        self.last_picked = Some(path.clone());
                        match self.pick_target {
                            PickTarget::Scan => {
                                self.scan_input = path.to_string_lossy().into_owned();
                                self.pending_scan_root = Some(path);
                            }
                            PickTarget::Workspace(key) => {
                                if let Some(slot) = self.override_slot(key) {
                                    *slot = path.to_string_lossy().into_owned();
                                }
                                self.workspace_overrides.set(key, path);
                                self.workspace_issues = None;
                            }
                            PickTarget::Global(field) => {
                                if let Some(Ok(settings)) = self.settings.as_mut() {
                                    *global_slot(settings, field) = path;
                                }
                            }
                        }
                    }
                }
                Outcome::ValidatedPaths(issues) => {
                    self.workspace_issues = Some(issues);
                }
                Outcome::SavedRegistry(result) => {
                    self.workspace_saving = false;
                    self.save_status = Some(result.map_err(|e| e.to_string()));
                    if self.workspace_edit.is_some() {
                        self.bridge.request(Command::Registry);
                    }
                }
                Outcome::SavedSettings(result) => {
                    self.settings_saving = false;
                    self.save_status = Some(result.map_err(|e| e.to_string()));
                    self.bridge.request(Command::Settings);
                }
        }
    }

    /// Pick up work a screen queued (a scan root) that is not an outcome.
    pub fn tick(&mut self) {
        if let Some(root) = self.pending_scan_root.take() {
            self.bridge.request(Command::Discovery(root.clone()));
            self.discovery_root = root;
            self.discovery = None;
        }
    }

    /// Request a discovery scan for the given root (called from Applications screen).
    /// Screens have no pump of their own, so this issues the command directly;
    /// `pending_scan_root` stays reserved for roots that arrive with a folder dialog.
    pub fn scan(&mut self, root: std::path::PathBuf) {
        self.discovery_root = root.clone();
        self.discovery = None;
        self.bridge.request(Command::Discovery(root));
    }

    /// The app rows the Applications screen renders, derived from the registry.
    pub fn apps(&self) -> Vec<AppEntry> {
        self.registry
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|registry| {
                registry
                    .apps
                    .iter()
                    .map(|app| AppEntry {
                        id: app.id.as_str().to_string(),
                        name: app.name.clone(),
                        source_root: app.source_root.clone(),
                        stack_kind: stack_label(app.stack.kind),
                        package_manager: app
                            .stack
                            .package_manager
                            .map(|pm| pm.as_str().to_string())
                            .unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Stack names a freshly-discovered folder could be registered as.
    pub fn suggested_stacks(&self) -> &[StackSuggestion] {
        self.discovery
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|report| report.stacks.as_slice())
            .unwrap_or(&[])
    }

    /// Open the folder picker for `target`; the answer arrives as an outcome.
    pub fn pick_folder(&mut self, target: PickTarget) {
        if self.picking_folder {
            return;
        }
        self.pick_target = target;
        self.picking_folder = true;
        self.bridge.request_pick_folder();
    }

    /// Index of `key` in [`PathKey::ALL`], used to index the override text array.
    fn override_slot(&mut self, key: PathKey) -> Option<&mut String> {
        PathKey::ALL.iter().position(|k| *k == key).map(|i| &mut self.workspace_override_text[i])
    }

    /// Registry rows the Workspace screen lists.
    pub fn registry_apps(&self) -> Vec<AppRecord> {
        self.registry
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|registry| registry.apps.clone())
            .unwrap_or_default()
    }

    /// Load `app` into the Workspace editor, snapshotting its stored overrides.
    pub fn open_workspace(&mut self, app: AppRecord) {
        self.workspace_override_text = Self::snapshot_text(&app.paths);
        self.workspace_overrides = app.paths.clone();
        self.workspace_edit = Some(app);
        self.workspace_issues = None;
        self.save_status = None;
    }

    pub fn workspace_draft(&self) -> Option<AppRecord> {
        self.workspace_edit.clone()
    }

    /// `true` when the draft pins `key` to a path of its own instead of the default.
    pub fn workspace_has_override(&self, key: PathKey) -> bool {
        override_value(&self.workspace_overrides, key).is_some()
    }

    /// Roots for the edited app with the draft overrides applied.
    pub fn workspace_effective(&self) -> Option<EffectivePaths> {
        let app = self.workspace_edit.as_ref()?;
        let template = self.settings.as_ref()?.as_ref().ok()?.template();
        let mut draft = app.clone();
        draft.paths = self.workspace_overrides.clone();
        Some(EffectivePaths::resolve(&draft, &template))
    }

    /// Typed text for one override field; blank clears the override.
    pub fn set_workspace_override(&mut self, key: PathKey, text: &str) {
        {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                self.workspace_overrides.reset(key);
            } else {
                self.workspace_overrides.set(key, std::path::PathBuf::from(trimmed));
            }
        }
        if let Some(slot) = self.override_slot(key) {
            *slot = text.to_string();
        }
        self.workspace_issues = None;
    }

    /// Drop one override so the field follows the global default again.
    pub fn reset_workspace_field(&mut self, key: PathKey) {
        self.workspace_overrides.reset(key);
        if let Some(slot) = self.override_slot(key) {
            slot.clear();
        }
        self.workspace_issues = None;
    }

    pub fn request_workspace_validate(&mut self) {
        let Some(draft) = self.workspace_edit.clone() else {
            return;
        };
        let Some(paths) = self.workspace_effective() else {
            return;
        };
        self.bridge.request(Command::ValidatePaths {
            paths,
            source_root: draft.source_root,
        });
    }

    /// Write the draft overrides back into the registry.
    pub fn request_workspace_save(&mut self) {
        let Some(mut draft) = self.workspace_edit.clone() else {
            return;
        };
        draft.paths = self.workspace_overrides.clone();
        let Some(Ok(mut registry)) = self.registry.clone() else {
            return;
        };
        match registry.apps.iter_mut().find(|app| app.id == draft.id) {
            Some(existing) => existing.paths = draft.paths,
            None => registry.apps.push(draft),
        }
        self.workspace_saving = true;
        self.save_status = None;
        self.bridge.request(Command::SaveRegistry(registry));
    }

    pub fn global_root_text(&self, field: GlobalField) -> String {
        self.settings
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|settings| global_value(settings, field).to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn set_global_root(&mut self, field: GlobalField, text: &str) {
        if let Some(Ok(settings)) = self.settings.as_mut() {
            *global_slot(settings, field) = std::path::PathBuf::from(text.trim());
        }
    }

    /// Out-of-range settings as core reports them — the same list the CLI doctor prints.
    pub fn settings_violations(&self) -> Vec<String> {
        self.settings
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|settings| settings.violations())
            .unwrap_or_default()
    }

    /// Re-reads the number fields from settings, so an outside edit never shows stale text.
    fn sync_settings_text(&mut self) {
        let Some(Ok(settings)) = self.settings.as_ref() else {
            return;
        };
        for field in RuntimeField::ALL {
            self.settings_runtime_text[field.index()] = self.runtime_value(settings, field).to_string();
        }
        for env in PortEnv::ALL {
            let range = port_value(settings, env);
            self.settings_port_text[port_index(env, PortEdge::Start)] = range.start.to_string();
            self.settings_port_text[port_index(env, PortEdge::End)] = range.end.to_string();
        }
    }

    fn runtime_value(&self, settings: &GlobalSettings, field: RuntimeField) -> u32 {
        let runtime = &settings.runtime;
        match field {
            RuntimeField::ScanInterval => runtime.process_scan_interval_secs,
            RuntimeField::MaxConcurrentBuilds => runtime.max_concurrent_builds as u32,
            RuntimeField::LogTailLines => runtime.log_tail_lines,
        }
    }

    pub fn runtime_text(&self, field: RuntimeField) -> &str {
        &self.settings_runtime_text[field.index()]
    }

    /// Keeps the typed text either way; only a value that parses reaches settings.
    pub fn set_runtime_text(&mut self, field: RuntimeField, text: &str) {
        self.settings_runtime_text[field.index()] = text.to_string();
        let Some(Ok(settings)) = self.settings.as_mut() else {
            return;
        };
        let Ok(value) = text.trim().parse::<u32>() else {
            return;
        };
        match field {
            RuntimeField::ScanInterval => settings.runtime.process_scan_interval_secs = value,
            RuntimeField::MaxConcurrentBuilds => {
                settings.runtime.max_concurrent_builds = value.clamp(1, u8::MAX as u32) as u8;
            }
            RuntimeField::LogTailLines => settings.runtime.log_tail_lines = value,
        }
    }

    pub fn port_text(&self, env: PortEnv, edge: PortEdge) -> &str {
        &self.settings_port_text[port_index(env, edge)]
    }

    pub fn set_port_text(&mut self, env: PortEnv, edge: PortEdge, text: &str) {
        let index = port_index(env, edge);
        self.settings_port_text[index] = text.to_string();
        let Some(Ok(settings)) = self.settings.as_mut() else {
            return;
        };
        let Ok(value) = text.trim().parse::<u16>() else {
            return;
        };
        let range = port_slot(settings, env);
        match edge {
            PortEdge::Start => range.start = value,
            PortEdge::End => range.end = value,
        }
    }

    pub fn port_conflict(&self) -> Option<tm_core::settings::PortConflict> {
        self.settings
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|settings| settings.ports.conflict_behavior)
    }

    pub fn set_port_conflict(&mut self, behavior: tm_core::settings::PortConflict) {
        if let Some(Ok(settings)) = self.settings.as_mut() {
            settings.ports.conflict_behavior = behavior;
        }
    }

    pub fn bind_host(&self) -> String {
        self.settings
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|settings| settings.network.bind_host.clone())
            .unwrap_or_default()
    }

    pub fn set_bind_host(&mut self, host: &str) {
        if let Some(Ok(settings)) = self.settings.as_mut() {
            settings.network.bind_host = host.to_string();
        }
    }

    pub fn public_access(&self) -> bool {
        self.settings
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .is_some_and(|settings| settings.network.public_access)
    }

    pub fn set_public_access(&mut self, enabled: bool) {
        if let Some(Ok(settings)) = self.settings.as_mut() {
            settings.network.public_access = enabled;
        }
    }

    pub fn schema_version(&self) -> Option<u32> {
        self.settings
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|settings| settings.schema_version)
    }

    pub fn request_settings_save(&mut self) {
        let Some(Ok(settings)) = self.settings.clone() else {
            return;
        };
        self.settings_saving = true;
        self.save_status = None;
        self.bridge.request(Command::SaveSettings(settings));
    }

    /// `true` when the in-memory settings differ from what settings.json holds.
    pub fn settings_changed(&self) -> bool {
        let current = self.settings.as_ref().and_then(|r| r.as_ref().ok());
        match (current, self.saved_settings.as_ref()) {
            (Some(current), Some(saved)) => current != saved,
            (Some(_), None) => true,
            (None, _) => false,
        }
    }

    /// Appearance preference; `"system"` when settings has not loaded yet.
    pub fn theme(&self) -> String {
        self.settings
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map(|settings| settings.ui.theme.clone())
            .unwrap_or_else(|| "system".to_string())
    }

    /// Update the theme preference in memory; the user saves it like any other setting.
    pub fn set_theme(&mut self, theme: &str) {
        if let Some(Ok(settings)) = self.settings.as_mut() {
            settings.ui.theme = theme.to_string();
        }
    }

    /// Move to the next theme in `THEME_CHOICES`; needs a settings save to persist.
    pub fn cycle_theme(&mut self) {
        let current = self.theme();
        let next = tm_core::settings::THEME_CHOICES
            .iter()
            .position(|choice| *choice == current)
            .map(|index| tm_core::settings::THEME_CHOICES[(index + 1) % tm_core::settings::THEME_CHOICES.len()]);
        if let Some(next) = next {
            self.set_theme(next);
        }
    }

    /// `true` when the last validation found no blocking problem.
    pub fn workspace_blocked(&self) -> bool {
        self.workspace_issues.as_ref().is_some_and(|issues| {
            issues.iter().any(|issue| issue.severity == tm_core::paths::Severity::Fail)
        })
    }

    fn snapshot_text(overrides: &AppPathOverrides) -> [String; 8] {
        std::array::from_fn(|i| {
            override_value(overrides, PathKey::ALL[i])
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
    }

    /// Text for the bottom operation strip, derived from the cached reports.
    pub fn status_line(&self) -> (String, StatusColor) {
        let grey = StatusColor::Grey;
        if self.picking_folder {
            return ("Đang mở hộp thoại chọn thư mục…".into(), grey);
        }
        if let Some(status) = &self.save_status {
            return match status {
                Ok(()) => ("Đã lưu.".into(), StatusColor::Success),
                Err(message) => (format!("Lỗi lưu: {message}"), StatusColor::Error),
            };
        }
        if self.settings_saving || self.workspace_saving {
            return ("Đang lưu…".into(), grey);
        }
        if self.settings_changed() {
            return (
                "Cài đặt chưa lưu — mở Cài đặt để lưu".into(),
                StatusColor::Warning,
            );
        }
        match self.doctor_healthy() {
            None => ("Đang kiểm tra hệ thống…".into(), grey),
            Some(true) => {
                let apps = self.registry_apps().len();
                let warns = self
                    .doctor
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .map(|report| {
                        report
                            .checks
                            .iter()
                            .filter(|c| c.status == tm_core::doctor::CheckStatus::Warn)
                            .count()
                    })
                    .unwrap_or(0);
                let warns = if warns == 0 {
                    String::new()
                } else {
                    format!(" · {warns} cảnh báo")
                };
                (
                    format!("Sẵn sàng · {apps} ứng dụng{warns} · Ctrl+1..4 chuyển màn hình, Ctrl+F tìm, Ctrl+R làm mới"),
                    grey,
                )
            }
            Some(false) => {
                let fails = self
                    .doctor
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .map(|report| {
                        report
                            .checks
                            .iter()
                            .filter(|c| c.status == tm_core::doctor::CheckStatus::Fail)
                            .count()
                    })
                    .unwrap_or(0);
                (format!("Health check có {fails} lỗi — mở Tổng quan"), StatusColor::Error)
            }
        }
    }

    /// `true` when the search field filters app lists out of everything.
    pub fn search_active(&self) -> bool {
        !self.search_query.trim().is_empty()
    }

    /// Case-insensitive name/id match for the topbar search.
    pub fn matches_query(&self, name: &str, id: &str) -> bool {
        let query = self.search_query.trim().to_lowercase();
        query.is_empty()
            || name.to_lowercase().contains(&query)
            || id.to_lowercase().contains(&query)
    }

    /// Helper for the overview cards.
    pub fn doctor_healthy(&self) -> Option<bool> {
        self.doctor.as_ref().map(|r| {
            r.as_ref()
                .map(|report| report.is_healthy())
                .unwrap_or(false)
        })
    }
}

fn stack_label(kind: tm_domain::StackKind) -> String {
    match kind {
        tm_domain::StackKind::Node => "Node.js".into(),
        tm_domain::StackKind::Nuxt => "Nuxt".into(),
        tm_domain::StackKind::Next => "Next.js".into(),
        tm_domain::StackKind::Vite => "Vite".into(),
        tm_domain::StackKind::Rust => "Rust".into(),
        tm_domain::StackKind::Generic => "Khác".into(),
    }
}
