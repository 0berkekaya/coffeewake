mod battery;
mod power;
mod transport;
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use sysinfo::{Pid, ProcessesToUpdate, System};
pub use transport::{request, request_timed, serve, serve_desktop};
type Result<T> = std::result::Result<T, String>;
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Preferences {
    pub ac_only: bool,
    pub stop_unplugged: bool,
    pub max_minutes: u32,
    pub tray_visible: bool,
    pub check_updates: bool,
    pub notifications: bool,
    pub notification_sound: bool,
    pub notices: [bool; 7],
    pub confirm_exit: bool,
    pub click_toggle: bool,
    pub tray_time: bool,
    pub paused: Vec<String>,
    pub delay: u32,
    pub default_minutes: u32,
    pub shortcuts: [String; 4],
    pub apps: Vec<String>,
    pub automatic: bool,
    pub protect: bool,
    pub threshold: u8,
    pub transparency: u8,
    pub sync_transparency: bool,
    pub display: bool,
    pub presets: [u32; 4],
    /// Empty selects the platform UI font.
    pub font_family: String,
    pub theme: String,
    pub language: String,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            ac_only: false,
            stop_unplugged: false,
            max_minutes: 0,
            tray_visible: true,
            check_updates: true,
            notifications: true,
            notification_sound: true,
            notices: [false, true, false, false, true, true, true],
            confirm_exit: true,
            click_toggle: false,
            tray_time: false,
            paused: vec![],
            delay: 0,
            default_minutes: 0,
            shortcuts: [
                "Alt+Shift+A".into(),
                "Alt+Shift+S".into(),
                String::new(),
                String::new(),
            ],
            apps: vec![],
            automatic: true,
            protect: true,
            threshold: 20,
            transparency: 50,
            sync_transparency: false,
            display: false,
            presets: [15, 30, 60, 180],
            font_family: String::new(),
            theme: "system".into(),
            language: "system".into(),
        }
    }
}
impl Preferences {
    pub fn scan_enabled(&self) -> bool {
        self.automatic && self.apps.iter().any(|app| !self.paused.contains(app))
    }
    fn patched(&self, patch: serde_json::Value) -> Result<Self> {
        let mut value = serde_json::to_value(self).map_err(err)?;
        for (k, v) in patch.as_object().ok_or("Expected settings object")? {
            *value.get_mut(k).ok_or("Unknown preference")? = v.clone();
        }
        serde_json::from_value(value).map_err(err)
    }
}
fn root() -> Result<PathBuf> {
    let path = std::env::var_os("COFFEEWAKE_HOME")
        .map(PathBuf::from)
        .or_else(|| dirs::config_dir().map(|d| d.join("Coffeewake")))
        .ok_or("Missing config directory")?;
    std::fs::create_dir_all(&path).map_err(err)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if std::env::var_os("COFFEEWAKE_HOME").is_none()
            && std::fs::metadata(&path).map_err(err)?.permissions().mode() & 0o777 != 0o700
        {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).map_err(err)?;
        }
    }
    Ok(path)
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn decode(bytes: &[u8]) -> Result<Preferences> {
    serde_json::from_slice(bytes).map_err(|e| format!("Invalid settings.json: {e}"))
}
fn recover(dir: &std::path::Path) -> Result<PathBuf> {
    let path = dir.join("settings.json");
    let lock = std::fs::File::create(dir.join("engine.lock")).map_err(err)?;
    fs2::FileExt::try_lock_exclusive(&lock).map_err(err)?;
    let bytes = std::fs::read(&path).map_err(err)?;
    if decode(&bytes).is_ok() {
        return Err("Settings are valid".into());
    }
    let mut backup = tempfile::Builder::new()
        .prefix("settings-invalid-")
        .suffix(".json")
        .tempfile_in(dir)
        .map_err(err)?;
    std::io::Write::write_all(&mut backup, &bytes).map_err(err)?;
    backup.as_file().sync_all().map_err(err)?;
    let (_, saved) = backup.keep().map_err(err)?;
    if std::fs::read(&path).map_err(err)? != bytes {
        return Err("Settings changed".into());
    }
    std::fs::remove_file(path).map_err(err)?;
    Ok(saved)
}
pub fn recover_settings() -> Result<PathBuf> {
    recover(&root()?)
}
fn load() -> Result<Preferences> {
    match std::fs::read(root()?.join("settings.json")) {
        Ok(bytes) => decode(&bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Preferences::default()),
        Err(e) => Err(err(e)),
    }
}
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub enum RuleOp {
    Add,
    Remove,
    Pause,
    Resume,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum Action {
    Status,
    Scan,
    Start {
        seconds: Option<u64>,
        owner: Option<u32>,
    },
    Stop,
    StopAll,
    BatteryExtra,
    Toggle,
    ToggleDisplay,
    ToggleAutomatic,
    Preset {
        index: usize,
    },
    Shortcut {
        index: usize,
        value: String,
    },
    Extend {
        seconds: u64,
    },
    Watch {
        pid: u32,
    },
    WatchForeground {
        pid: u32,
        owner: u32,
    },
    Rule {
        op: RuleOp,
        path: String,
    },
    Unwatch {
        pid: u32,
    },
    Display {
        enabled: bool,
    },
    Patch {
        changes: serde_json::Value,
    },
    Settings {
        prefs: Box<Preferences>,
    },
}
#[derive(Default, Serialize, Deserialize, Debug)]
pub struct State {
    #[serde(default)]
    pub limit_remaining: Option<u64>,
    #[serde(default)]
    pub timer_limited: bool,
    #[serde(default)]
    pub automatic_start: bool,
    #[serde(default)]
    pub events: [u32; 6],
    #[serde(default)]
    pub engine_pid: u32,
    #[serde(default)]
    pub waiting: Option<u64>,
    pub battery: Option<battery::Battery>,
    pub warning: Option<u64>,
    pub extra: Option<u64>,
    pub owner: Option<u32>,
    pub active: bool,
    pub manual: bool,
    #[serde(default)]
    pub remaining_ms: Option<u64>,
    pub remaining: Option<u64>,
    #[serde(default)]
    pub rule_pids: Vec<(usize, u32)>,
    pub watched: Vec<u32>,
    pub prefs: Preferences,
}
struct Timer {
    until: Option<Instant>,
    owner: Option<(u32, u64)>,
}
struct ForegroundWatch {
    target: (u32, u64),
    owner: (u32, u64),
}
#[derive(Default)]
struct Engine {
    started: Option<Instant>,
    on_battery: Option<bool>,
    events: [u32; 6],
    waiting: Option<Instant>,
    five_minutes: bool,
    automatic_start: bool,
    timer: Option<Timer>,
    watched: Vec<(u32, u64)>,
    foreground: Vec<ForegroundWatch>,
    automatic: Vec<(u32, u64)>,
    rule_pids: Vec<(usize, u32)>,
    suppressed: Vec<(u32, u64)>,
    last_scan: Option<Instant>,
    prefs: Preferences,
    power: power::Power,
    guard: battery::Guard,
}
fn process(pid: u32) -> Result<u64> {
    if pid == 0 {
        return Err("Invalid PID".into());
    }
    let mut sys = System::new();
    let id = Pid::from_u32(pid);
    sys.refresh_processes(ProcessesToUpdate::Some(&[id]), true);
    sys.process(id)
        .map(|p| p.start_time())
        .ok_or_else(|| format!("Process {pid} not found"))
}

fn running(rules: Option<&[String]>) -> Vec<(String, u32, u64)> {
    let this = std::env::current_exe().ok();
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing()
            .without_tasks()
            .with_exe(sysinfo::UpdateKind::Always),
    );
    sys.processes()
        .iter()
        .filter_map(|(id, p)| {
            let path = p.exe()?.to_str()?;
            if path.is_empty() || p.exe() == this.as_deref() || id.as_u32() == std::process::id() {
                return None;
            }
            #[cfg(target_os = "macos")]
            if rules.is_none() && !path.contains(".app/Contents/MacOS/") {
                return None;
            }
            if rules.is_some_and(|list| !list.iter().any(|rule| rule == path)) {
                return None;
            }
            Some((path.to_owned(), id.as_u32(), p.start_time()))
        })
        .collect()
}
pub fn applications() -> Vec<(String, u32, u64)> {
    let mut apps = running(None);
    apps.sort_by_cached_key(|(path, _, _)| {
        std::path::Path::new(path)
            .file_name()
            .unwrap_or_default()
            .to_ascii_lowercase()
    });
    apps
}
impl Engine {
    fn change_rule(&self, op: RuleOp, path: String) -> Result<serde_json::Value> {
        let mut apps = self.prefs.apps.clone();
        let mut paused = self.prefs.paused.clone();
        if path.is_empty()
            || !std::path::Path::new(&path).is_absolute()
            || path.chars().any(char::is_control)
        {
            return Err("Expected an absolute executable path".into());
        }
        if !matches!(op, RuleOp::Add) && !apps.contains(&path) {
            return Err("Rule not found".into());
        }
        match op {
            RuleOp::Add => {
                if !apps.contains(&path) {
                    apps.push(path)
                }
            }
            RuleOp::Remove => {
                apps.retain(|p| p != &path);
                paused.retain(|p| p != &path);
            }
            RuleOp::Pause => {
                if !paused.contains(&path) {
                    paused.push(path)
                }
            }
            RuleOp::Resume => paused.retain(|p| p != &path),
        }
        Ok(serde_json::json!({"apps":apps,"paused":paused}))
    }
    fn match_apps(&mut self, apps: Vec<(String, u32, u64)>) {
        let mut matches = vec![];
        self.rule_pids.clear();
        for (path, pid, start) in apps {
            if let Some(index) = self.prefs.apps.iter().position(|p| *p == path) {
                if self.prefs.paused.contains(&path) {
                    continue;
                }
                if !self.suppressed.contains(&(pid, start)) {
                    self.rule_pids.push((index, pid));
                }
                matches.push((pid, start))
            }
        }
        self.suppressed.retain(|id| matches.contains(id));
        matches.retain(|id| !self.suppressed.contains(id));
        self.automatic = matches;
    }
    fn scan(&mut self) {
        if self.prefs.scan_enabled() {
            self.match_apps(running(Some(&self.prefs.apps)));
            self.last_scan = Some(Instant::now());
        } else {
            self.automatic.clear();
            self.suppressed.clear();
        }
    }
    fn tracking(&self) -> bool {
        !self.watched.is_empty() || !self.foreground.is_empty() || !self.automatic.is_empty()
    }
    fn task_transition(&mut self, was: bool, natural: bool) {
        if self.tracking() {
            self.waiting = None;
            if !was {
                // Preserve the origin even when the process exits before the UI polls.
                self.automatic_start = !self.automatic.is_empty();
                self.events[3] += 1
            }
        } else if was && natural {
            self.events[4] += 1;
            if self.prefs.delay > 0 {
                self.waiting = Some(Instant::now() + Duration::from_secs(self.prefs.delay.into()))
            }
        }
    }
    fn restricted(&self) -> bool {
        self.prefs.ac_only && self.on_battery == Some(true)
    }
    fn policy(&mut self, now: Instant, battery: Option<battery::Battery>) -> Option<u64> {
        let old = self.on_battery;
        if let Some(b) = battery {
            self.on_battery = Some(b.on_battery);
        }
        if self.restricted() {
            // Only persistent rules may resume on reconnect.
            self.automatic.clear();
            self.stop_all();
        } else if self.prefs.stop_unplugged && old == Some(false) && self.on_battery == Some(true) {
            self.stop_all()
        }
        if !self.active() {
            self.started = None;
            return None;
        }
        let start = *self.started.get_or_insert(now);
        if self.prefs.max_minutes == 0 {
            return None;
        }
        let cap = Duration::from_secs(u64::from(self.prefs.max_minutes) * 60);
        let left = cap.saturating_sub(now.saturating_duration_since(start));
        if left.is_zero() {
            self.stop_all();
            None
        } else {
            Some(left.as_millis().div_ceil(1000) as u64)
        }
    }
    fn stop_all(&mut self) {
        self.started = None;
        self.waiting = None;
        self.timer = None;
        self.watched.clear();
        self.foreground.clear();
        self.suppressed.append(&mut self.automatic);
    }
    fn active(&self) -> bool {
        self.timer.is_some() || self.waiting.is_some() || self.tracking()
    }

    fn limit_deadline(&self) -> Option<Instant> {
        let minutes = self.prefs.max_minutes;
        if minutes == 0 {
            return None;
        }
        self.started?
            .checked_add(Duration::from_secs(u64::from(minutes) * 60))
    }

    // Keep the original timer deadline so changing the shared limit does
    // not destroy the requested duration or reset the start of the session.
    fn timer_deadline(&self) -> Option<Instant> {
        let end = self.timer.as_ref()?.until?;
        Some(self.limit_deadline().map_or(end, |limit| limit.min(end)))
    }

    fn expire(&mut self) {
        let now = Instant::now();
        if self.waiting.is_some_and(|d| d <= now) {
            self.waiting = None
        }
        if let Some(end) = self.timer_deadline() {
            if end <= now {
                self.events[1] += 1
            } else if self.five_minutes && end.duration_since(now) <= Duration::from_secs(300) {
                self.five_minutes = false;
                self.events[2] += 1;
            }
        }
        let tracked = self.tracking();
        let mut ids: Vec<_> = self
            .watched
            .iter()
            .copied()
            .chain(self.foreground.iter().flat_map(|w| [w.target, w.owner]))
            .chain(self.timer.as_ref().and_then(|t| t.owner))
            .map(|(pid, _)| Pid::from_u32(pid))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        let mut system = None;
        if !ids.is_empty() {
            let mut sys = System::new();
            sys.refresh_processes_specifics(
                ProcessesToUpdate::Some(&ids),
                true,
                sysinfo::ProcessRefreshKind::nothing().without_tasks(),
            );
            system = Some(sys);
        }
        let alive = |(pid, start): (u32, u64)| {
            system
                .as_ref()
                .and_then(|sys| sys.process(Pid::from_u32(pid)))
                .is_some_and(|p| p.start_time() == start)
        };
        if self.timer.as_ref().is_some_and(|t| {
            t.until.is_some_and(|u| u <= Instant::now()) || t.owner.is_some_and(|o| !alive(o))
        }) {
            self.timer = None
        }
        self.watched.retain(|w| alive(*w));
        // A lost CLI owner releases only its own hold, without a completion delay.
        let mut cancelled = false;
        self.foreground.retain(|watch| {
            let running = alive(watch.target);
            let attached = alive(watch.owner);
            cancelled |= running && !attached;
            running && attached
        });
        self.task_transition(tracked, !cancelled);
        // Rules are armed by the desktop. Release stale holds if it crashes.
        if self
            .last_scan
            .is_some_and(|s| s.elapsed() > Duration::from_secs(8))
        {
            self.automatic.clear()
        }
    }
    fn apply(&mut self, action: Action) -> Result<State> {
        let now = Instant::now();
        let deadline = |start: Instant, n: u64| {
            if n == 0 {
                Err("Duration must be positive")
            } else {
                start
                    .checked_add(Duration::from_secs(n))
                    .ok_or("Duration too long")
            }
        };
        let battery = battery::read();
        if self.restricted()
            && matches!(
                action,
                Action::Watch { .. } | Action::WatchForeground { .. } | Action::Start { .. }
            )
        {
            return Err("Connect power or disable plugged-in-only mode".into());
        }
        let natural = matches!(action, Action::Scan);
        let timer_changed = matches!(action, Action::Start { .. } | Action::Extend { .. });
        let tracked = self.tracking();
        let was = self.active();
        match action {
            Action::Status => (),
            Action::Scan => {
                if !self.restricted() {
                    self.scan()
                }
            }
            Action::BatteryExtra => self.guard.allow_extra(now)?,
            Action::Start { seconds, owner } => {
                self.timer = Some(Timer {
                    until: seconds.map(|n| deadline(now, n)).transpose()?,
                    owner: if let Some(pid) = owner {
                        Some((pid, process(pid)?))
                    } else {
                        None
                    },
                });
            }
            Action::Stop => self.timer = None,
            Action::StopAll => self.stop_all(),
            Action::Toggle => {
                if self.active() {
                    return self.apply(Action::StopAll);
                } else {
                    return self.apply(Action::Start {
                        seconds: (self.prefs.default_minutes > 0)
                            .then_some(self.prefs.default_minutes as u64 * 60),
                        owner: None,
                    });
                }
            }
            Action::Extend { seconds } => {
                let until = self
                    .timer
                    .as_mut()
                    .and_then(|t| t.until.as_mut())
                    .ok_or("No timed session")?;
                *until = deadline(*until, seconds)?;
            }
            Action::Watch { pid } => {
                if pid == std::process::id() {
                    return Err("Cannot watch the Coffeewake engine".into());
                }
                let start = process(pid)?;
                if !self.watched.contains(&(pid, start)) {
                    self.watched.push((pid, start))
                }
            }
            Action::WatchForeground { pid, owner } => {
                if pid == std::process::id() || owner == std::process::id() || pid == owner {
                    return Err("Invalid foreground watch".into());
                }
                self.foreground.push(ForegroundWatch {
                    target: (pid, process(pid)?),
                    owner: (owner, process(owner)?),
                });
            }
            Action::Rule { op, path } => {
                return self.apply(Action::Patch {
                    changes: self.change_rule(op, path)?,
                })
            }
            Action::Unwatch { pid } => {
                self.foreground.retain(|w| w.target.0 != pid);
                self.watched.retain(|w| w.0 != pid);
                if let Some(i) = self.automatic.iter().position(|w| w.0 == pid) {
                    self.suppressed.push(self.automatic.remove(i))
                }
            }
            Action::Preset { index } => {
                return self.apply(Action::Start {
                    seconds: Some(
                        u64::from(*self.prefs.presets.get(index).ok_or("Invalid preset")?) * 60,
                    ),
                    owner: None,
                })
            }
            // The tray and global shortcut act on a running session. The
            // explicit Display command still sets a preference for later.
            Action::ToggleDisplay if !self.active() => (),
            Action::ToggleDisplay => {
                return self.apply(Action::Display {
                    enabled: !self.prefs.display,
                })
            }
            Action::ToggleAutomatic => {
                return self.apply(Action::Patch {
                    changes: serde_json::json!({"automatic":!self.prefs.automatic}),
                })
            }
            Action::Shortcut { index, value } => {
                let mut shortcuts = self.prefs.shortcuts.clone();
                *shortcuts.get_mut(index).ok_or("Invalid shortcut index")? = value;
                return self.apply(Action::Patch {
                    changes: serde_json::json!({"shortcuts":shortcuts}),
                });
            }
            Action::Display { enabled } => {
                return self.apply(Action::Patch {
                    changes: serde_json::json!({"display":enabled}),
                })
            }
            Action::Settings { prefs } => {
                return self.apply(Action::Patch {
                    changes: serde_json::to_value(*prefs).map_err(err)?,
                })
            }
            Action::Patch { changes } => {
                let prefs = self.prefs.patched(changes)?;
                if !(5..=90).contains(&prefs.threshold)
                    || prefs.max_minutes > 1440
                    || prefs.delay > 3600
                    || prefs.default_minutes > 9999
                    || prefs.font_family.len() > 512
                    || prefs.font_family.chars().any(char::is_control)
                    || prefs.transparency > 100
                    || !matches!(prefs.language.as_str(), "system" | "tr" | "en")
                    || !matches!(prefs.theme.as_str(), "system" | "light" | "dark")
                    || prefs.presets.iter().any(|m| !(1..=9999).contains(m))
                {
                    return Err("Invalid preferences".into());
                }
                if serde_json::to_vec(&prefs).map_err(err)?.len() > transport::MAX_PREFS {
                    return Err("Settings too large".into());
                }
                let path = root()?;
                let mut file = tempfile::NamedTempFile::new_in(&path).map_err(err)?;
                let bytes = serde_json::to_vec_pretty(&prefs).map_err(err)?;
                std::io::Write::write_all(&mut file, &bytes).map_err(err)?;
                file.persist(path.join("settings.json")).map_err(err)?;
                let changed = prefs.apps != self.prefs.apps
                    || prefs.paused != self.prefs.paused
                    || prefs.automatic != self.prefs.automatic;
                if prefs.delay != self.prefs.delay {
                    self.waiting = None
                }
                self.prefs = prefs;
                // CLI edits persist while the desktop is closed. Only a recent
                // desktop scan may arm a rule, never a standalone settings write.
                if changed
                    && (self
                        .last_scan
                        .is_some_and(|s| s.elapsed() <= Duration::from_secs(8))
                        || !self.prefs.scan_enabled())
                {
                    self.scan()
                }
            }
        }
        let limit_remaining = self.policy(now, battery);
        self.task_transition(tracked, natural);
        if !was && self.active() {
            self.events[0] += 1
        }
        if self.guard.tick(now, self.active(), &self.prefs, battery) {
            self.events[5] += 1;
            self.stop_all();
        }
        let (warning, extra) = self.guard.remaining(now);
        let manual = self.timer.is_some();
        let active = self.active();
        self.power.apply(active, self.prefs.display)?;
        let deadline = self.timer_deadline();
        let timer_limited = deadline != self.timer.as_ref().and_then(|t| t.until);
        let remaining_ms =
            deadline.map(|end| end.saturating_duration_since(now).as_millis() as u64);
        if timer_changed {
            self.five_minutes = remaining_ms.is_some_and(|ms| ms > 300_000);
        }
        let remaining = remaining_ms.map(|ms| ms.div_ceil(1000));
        let mut watched: Vec<_> = self
            .watched
            .iter()
            .chain(&self.automatic)
            .map(|w| w.0)
            .chain(self.foreground.iter().map(|w| w.target.0))
            .collect();
        watched.sort_unstable();
        watched.dedup();
        Ok(State {
            limit_remaining: if active { limit_remaining } else { None },
            timer_limited,
            automatic_start: self.automatic_start,
            events: self.events,
            engine_pid: std::process::id(),
            waiting: self.waiting.map(|end| {
                self.limit_deadline()
                    .map_or(end, |limit| limit.min(end))
                    .saturating_duration_since(now)
                    .as_millis()
                    .div_ceil(1000) as u64
            }),
            battery,
            warning,
            extra,
            owner: self.timer.as_ref().and_then(|t| t.owner.map(|o| o.0)),
            active,
            manual,
            remaining,
            rule_pids: self
                .rule_pids
                .iter()
                .copied()
                .filter(|(_, pid)| self.automatic.iter().any(|(id, _)| pid == id))
                .collect(),
            watched,
            remaining_ms,
            prefs: self.prefs.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transparency_defaults_and_saved_manual_level() {
        let defaults = decode(b"{}").unwrap();
        assert_eq!(defaults.transparency, 50);
        assert!(!defaults.sync_transparency);
        let saved = decode(br#"{"transparency":73,"sync_transparency":true}"#).unwrap();
        assert!(saved.sync_transparency);
        let manual = saved
            .patched(serde_json::json!({"sync_transparency":false}))
            .unwrap();
        assert_eq!(manual.transparency, 73);
        assert!(!manual.sync_transparency);
    }

    #[test]
    fn separate_writes_preserve_changes() {
        let prefs = Preferences::default()
            .patched(serde_json::json!({"display":true}))
            .unwrap();
        let prefs = prefs.patched(serde_json::json!({"theme":"dark"})).unwrap();
        assert!(prefs.display);
        assert_eq!(prefs.theme, "dark");
        assert!(prefs.patched(serde_json::json!({"display":45})).is_err());
        assert!(prefs.patched(serde_json::json!({"typo":true})).is_err());
    }
    #[test]
    fn recover_preserves_original_and_refuses_valid_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        std::fs::write(&path, b"not JSON").unwrap();
        let copy = recover(dir.path()).unwrap();
        assert_eq!(std::fs::read(copy).unwrap(), b"not JSON");
        assert!(!path.exists());
        std::fs::write(&path, b"{}").unwrap();
        assert!(recover(dir.path()).is_err());
        assert_eq!(std::fs::read(path).unwrap(), b"{}");
    }
    #[test]
    fn cannot_watch_engine() {
        let mut engine = Engine::default();
        assert!(engine
            .apply(Action::Watch {
                pid: std::process::id()
            })
            .is_err());
        assert!(!engine.active())
    }
    #[test]
    fn no_scan_when_all_paused() {
        let mut p = Preferences::default();
        assert!(!p.scan_enabled());
        p.apps.push("a".into());
        assert!(p.scan_enabled());
        p.paused = p.apps.clone();
        assert!(!p.scan_enabled());
    }
    #[test]
    fn rules_follow_new_instances_and_respect_stop() {
        let mut e = Engine::default();
        e.prefs.apps.push("/a/tool".into());
        let scan = |start| vec![("/a/tool".into(), 11, start), ("/b/tool".into(), 12, 0)];
        e.match_apps(scan(3));
        assert_eq!(e.automatic, [(11, 3)]);
        assert_eq!(e.rule_pids, [(0, 11)]);
        e.stop_all();
        e.match_apps(scan(3));
        assert!(!e.active());
        e.match_apps(scan(4));
        assert!(e.active());
        e.prefs.automatic = false;
        e.scan();
        assert!(!e.active());
        assert_eq!(e.prefs.apps.len(), 1)
    }
    #[test]
    fn idle_shortcut_preserves_display_preference() {
        let mut e = Engine::default();
        for display in [true, false] {
            e.prefs.display = display;
            let state = e.apply(Action::ToggleDisplay).unwrap();
            assert!(!state.active);
            assert_eq!(state.prefs.display, display);
        }
    }

    #[test]
    fn countdown_events_are_one_shot() {
        let mut e = Engine {
            timer: Some(Timer {
                until: Some(Instant::now() + Duration::from_secs(299)),
                owner: None,
            }),
            five_minutes: true,
            ..Default::default()
        };
        e.expire();
        e.expire();
        assert_eq!(e.events, [0, 0, 1, 0, 0, 0]);
        e.timer.as_mut().unwrap().until = Some(Instant::now());
        e.expire();
        e.expire();
        assert_eq!(e.events, [0, 1, 1, 0, 0, 0]);
        assert!(!e.active());
    }
    #[test]
    fn last_process_delay_and_pause() {
        let mut e = Engine::default();
        e.prefs.delay = 60;
        e.prefs.apps.push("a".into());
        e.prefs.paused.push("a".into());
        e.match_apps(vec![("a".into(), 1, 4)]);
        assert!(!e.active());
        e.prefs.paused.clear();
        e.match_apps(vec![("a".into(), 1, 4)]);
        e.task_transition(false, true);
        e.match_apps(vec![]);
        e.task_transition(true, true);
        assert_eq!(e.events[3..5], [1, 1]);
        assert!(e.automatic_start);
        assert!(e.waiting.is_some() && e.active());
        e.stop_all();
        assert!(!e.active());
        e.task_transition(true, false);
        assert!(!e.active());
        assert_eq!(e.events[4], 1);
    }
    #[test]
    fn power_source_rules() {
        let mut e = Engine::default();
        let now = Instant::now();
        let source = |on_battery| {
            Some(battery::Battery {
                percent: 80,
                on_battery,
            })
        };
        e.prefs.stop_unplugged = true;
        e.watched.push((1, 1));
        e.automatic.push((2, 2));
        e.policy(now, source(false));
        e.policy(now, None);
        e.policy(now, source(true));
        assert!(!e.active());
        assert_eq!(e.suppressed, [(2, 2)]);
        e.watched.push((3, 3));
        e.policy(now, source(true));
        assert!(e.active());
        e.prefs.ac_only = true;
        e.policy(now, source(true));
        assert!(!e.active() && e.restricted());
        e.policy(now, source(false));
        assert!(!e.restricted());
    }
    #[test]
    fn limit_covers_overlapping_holds() {
        let mut e = Engine::default();
        e.prefs.max_minutes = 1;
        let now = Instant::now();
        e.timer = Some(Timer {
            until: None,
            owner: None,
        });
        assert_eq!(e.policy(now, None), Some(60));
        e.automatic.push((8, 9));
        e.watched.push((11, 22));
        assert_eq!(e.policy(now + Duration::from_secs(59), None), Some(1));
        e.policy(now + Duration::from_secs(60), None);
        assert!(!e.active());
        assert_eq!(e.suppressed, [(8, 9)]);
    }
    #[test]
    fn migrate_preferences() {
        let p: Preferences = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
        assert!(p.font_family.is_empty());
        assert_eq!(p.theme, "dark");
        assert_eq!(p.shortcuts[1], "Alt+Shift+S");
        assert!(p.apps.is_empty());
    }
}
