use super::*;
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const LIMIT: usize = 5_000_000;
const WEEK: u64 = 7 * 86400;
const CODES: &[u16] = &[
    1001, 1002, 1003, 1004, 1005, 2001, 3001, 4001, 5001, 6001, 7001, 8001, 9001,
];
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| d.join("Coffeewake").join("diagnostics.log"))
}
fn warning(code: u16) -> bool {
    matches!(code, 1004 | 1005 | 5001)
}
// Only numeric timestamps and allowlisted codes may cross the log boundary.
fn parse(text: &str, at: u64) -> Vec<(u64, u16)> {
    text.lines()
        .filter_map(|row| {
            let (ts, code) = row.split_once(' ')?;
            let ts = ts.parse::<u64>().ok()?;
            let code = code.parse().ok()?;
            (ts <= at && at - ts < WEEK && CODES.contains(&code)).then_some((ts, code))
        })
        .collect()
}
#[derive(Default)]
struct Log {
    entries: Vec<(u64, u16)>,
    loaded: bool,
}
impl Log {
    fn load(&mut self) -> Result<(), String> {
        if !self.loaded {
            let p = path().ok_or("storage")?;
            match fs::metadata(&p) {
                Ok(m) if m.len() <= LIMIT as u64 => {
                    self.entries = parse(&fs::read_to_string(&p).map_err(|_| "storage")?, now())
                }
                Ok(_) => self.entries.clear(),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                Err(_) => return Err("storage".into()),
            }
            self.loaded = true;
        }
        Ok(())
    }
    fn trim(&mut self, at: u64) {
        self.entries.retain(|(ts, _)| *ts <= at && at - *ts < WEEK);
        // A u64 timestamp, space, code and newline fit in 26 bytes.
        self.entries
            .drain(..self.entries.len().saturating_sub(LIMIT / 26));
    }
    fn save(&mut self) -> Result<(), String> {
        let p = path().ok_or("storage")?;
        let parent = p.parent().ok_or("storage")?;
        fs::create_dir_all(parent).map_err(|_| "storage")?;
        self.trim(now());
        let mut file = tempfile::NamedTempFile::new_in(parent).map_err(|_| "storage")?;
        let data: String = self
            .entries
            .iter()
            .map(|(ts, c)| format!("{ts} {c}\n"))
            .collect();
        file.write_all(data.as_bytes()).map_err(|_| "storage")?;
        file.persist(p).map_err(|_| "storage")?;
        Ok(())
    }
}
fn log() -> std::sync::MutexGuard<'static, Log> {
    static LOG: OnceLock<Mutex<Log>> = OnceLock::new();
    LOG.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
pub fn prune() {
    let mut l = log();
    if l.load().is_ok() && path().is_some_and(|p| p.exists()) {
        let _ = l.save();
    }
}
pub fn record(code: u16) {
    if !CODES.contains(&code) {
        return;
    }
    let mut l = log();
    if l.load().is_err() {
        return;
    }
    let ts = now();
    if l.entries
        .iter()
        .rev()
        .take_while(|(t, _)| ts.saturating_sub(*t) < 10)
        .any(|(_, c)| *c == code)
    {
        return;
    }
    l.entries.push((ts, code));
    let _ = l.save();
}
pub fn code(raw: &str) -> u16 {
    if raw.starts_with("Cannot start Coffeewake engine") {
        1001
    } else if raw.contains("Cannot reach Coffeewake engine")
        || raw.to_lowercase().contains("timed out")
    {
        1002
    } else if raw.contains("engine busy") {
        1004
    } else if raw.starts_with("IOKit") || raw.starts_with("Windows refused") {
        2001
    } else if raw.contains("settings")
        || raw.contains("preferences")
        || raw.contains("config directory")
    {
        3001
    } else if raw == "conflict" || raw.contains("shortcut") {
        5001
    } else if raw == "notification" {
        4001
    } else if raw.contains("Incomplete Coffeewake")
        || raw.contains("pipe")
        || raw.contains("connection")
    {
        1003
    } else {
        9001
    }
}

#[derive(Default)]
struct Metrics {
    pid: u32,
    recording: bool,
    starts: u64,
    errors: u64,
    ipc: u64,
    total: u64,
    count: u64,
    peak: u64,
    launch: Option<u64>,
    windows: [Option<Instant>; 2],
    shown: [Option<u64>; 2],
}
fn metrics() -> std::sync::MutexGuard<'static, Metrics> {
    static DATA: OnceLock<Mutex<Metrics>> = OnceLock::new();
    DATA.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
pub fn opening(label: &str) {
    metrics().windows[usize::from(label == "settings")] = Some(Instant::now());
}
#[tauri::command]
pub fn painted(window: tauri::WebviewWindow) {
    let mut m = metrics();
    let i = usize::from(window.label() == "settings");
    if let Some(t) = m.windows[i].take() {
        m.shown[i] = Some(t.elapsed().as_millis() as u64)
    }
}
pub fn request(action: Action) -> Result<State, String> {
    run_request(action, false)
}
fn run_request(action: Action, probe: bool) -> Result<State, String> {
    let begin = Instant::now();
    let patch = matches!(action, Action::Patch { .. } | Action::Settings { .. });
    let result = coffeewake_core::request_timed(action, probe);
    let ms = begin.elapsed().as_millis() as u64;
    let mut m = metrics();
    match &result {
        Ok((s, startup)) => {
            if s.engine_pid != 0 {
                if m.recording && s.engine_pid != m.pid {
                    m.starts += 1
                }
                m.ipc = ms;
                if m.recording {
                    m.total += ms;
                    m.peak = m.peak.max(ms);
                    m.count += 1;
                }
            }
            m.pid = s.engine_pid;
            if let Some(&t) = startup.as_ref() {
                m.launch = Some(t)
            }
            drop(m);
            if ms >= 750 {
                record(1005)
            }
        }
        Err(e) => {
            if m.recording {
                m.errors += 1;
            }
            drop(m);
            let c = code(e);
            record(if patch && c == 9001 { 3001 } else { c });
        }
    }
    result.map(|(state, _)| state).map_err(|e| {
        if patch && code(&e) == 9001 {
            format!("Cannot save settings: {e}")
        } else {
            e
        }
    })
}
#[derive(Default)]
struct Recorder {
    sys: Option<System>,
    last: Option<Instant>,
    cpu: Option<f32>,
    memory: u64,
    start: Option<Instant>,
    seconds: u64,
    base: [u64; 4],
    cpu_sum: f64,
    samples: u64,
    ram_peak: u64,
    result: Option<Value>,
}
impl Recorder {
    fn sample(&mut self) {
        if self
            .last
            .is_some_and(|t| t.elapsed() < Duration::from_millis(700))
        {
            return;
        }
        let pid = metrics().pid;
        let mut ids = vec![Pid::from_u32(std::process::id())];
        if pid != 0 {
            ids.push(Pid::from_u32(pid))
        }
        let sys = self.sys.get_or_insert_with(System::new);
        sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&ids),
            true,
            ProcessRefreshKind::nothing()
                .without_tasks()
                .with_cpu()
                .with_memory(),
        );
        let procs = ids.iter().filter_map(|id| sys.process(*id));
        self.memory = procs.clone().map(|p| p.memory()).sum::<u64>() / 1048576;
        self.cpu = self
            .last
            .filter(|t| t.elapsed() < Duration::from_secs(4))
            .map(|_| procs.map(|p| p.cpu_usage()).sum::<f32>());
        self.last = Some(Instant::now());
        if self.start.is_some() {
            self.ram_peak = self.ram_peak.max(self.memory);
            if let Some(c) = self.cpu {
                self.cpu_sum += c as f64;
                self.samples += 1;
            }
        }
    }
    fn finish(&mut self) {
        let mut m = metrics();
        let [a, b, c, d] = self.base;
        let count = m.count - b;
        let cpu = if self.samples == 0 {
            None
        } else {
            Some(self.cpu_sum / self.samples as f64)
        };
        self.result = Some(json!({
            "seconds": self.seconds,
            "starts": m.starts - c,
            "errors": m.errors - d,
            "calls": count,
            "avg": (m.total - a).checked_div(count),
            "peak": (count > 0).then_some(m.peak),
            "cpu": cpu,
            "memory": self.ram_peak,
            "startup": m.launch,
            "panel": m.shown[0],
            "settings": m.shown[1]
        }));
        m.peak = 0;
        m.recording = false;
        self.start = None;
    }
}
fn recorder() -> std::sync::MutexGuard<'static, Recorder> {
    static R: OnceLock<Mutex<Recorder>> = OnceLock::new();
    R.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn start(seconds: u64) -> Result<(), String> {
    if !matches!(seconds, 30 | 60 | 120) {
        return Err("duration".into());
    }
    let mut r = recorder();
    if r.start.is_some() {
        return Err("busy".into());
    }
    let mut m = metrics();
    let time = Instant::now();
    *r = Recorder {
        start: Some(time),
        seconds,
        base: [m.total, m.count, m.starts, m.errors],
        ..Default::default()
    };
    m.peak = 0;
    m.recording = true;
    drop(m);
    r.sample();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(1));
        let mut r = recorder();
        if r.start != Some(time) {
            break;
        }
        r.sample();
        if time.elapsed() >= Duration::from_secs(seconds) {
            r.finish();
            break;
        }
    });
    Ok(())
}
fn platform() -> &'static Value {
    static INFO: OnceLock<Value> = OnceLock::new();
    INFO.get_or_init(|| {
        json!({
            "version": concat!(env!("CARGO_PKG_VERSION")," Preview 2"),
            "os": System::long_os_version(),
            "arch": std::env::consts::ARCH,
            "webview": tauri::webview_version().ok()
        })
    })
}
fn read_data() -> Result<Value, String> {
    let info = platform();
    let mut r = recorder();
    r.sample();
    let m = metrics();
    Ok(json!({
        "system": info,
        "cpu": r.cpu,
        "memory": r.memory,
        "duration": r.seconds,
        "elapsed": r.start.map(|t|t.elapsed().as_secs().min(r.seconds)),
        "result": r.result,
        "ipc": (m.pid!=0).then_some(m.ipc),
        "startup": m.launch,
        "panel": m.shown[0],
        "settings": m.shown[1]
    }))
}
fn events(all: bool) -> Result<Value, String> {
    let mut l = log();
    l.load()?;
    let ts = now();
    Ok(Value::Array(
        l.entries
            .iter()
            .rev()
            .filter(|(time, _)| ts.saturating_sub(*time) < WEEK)
            .take(if all { usize::MAX } else { 30 })
            .map(|(time, n)| json!({"time":time,"code":n,"warning":warning(*n)}))
            .collect(),
    ))
}
#[tauri::command]
pub async fn diagnostics(
    op: String,
    number: Option<u64>,
    text: Option<String>,
) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        match op.as_str() {
            "probe" => {
                let begin = Instant::now();
                return Ok(match run_request(Action::Status, true) {
                    Ok(_) => json!({"ms":begin.elapsed().as_millis()}),
                    Err(raw) => json!({"error":code(&raw)}),
                });
            }
            "read" => return read_data(),
            "events" => return events(false),
            "start" => start(number.ok_or("duration")?)?,
            "cancel" => {
                let mut r = recorder();
                metrics().recording = false;
                *r = Recorder::default();
            }
            "record" => record(number.and_then(|v| u16::try_from(v).ok()).ok_or("code")?),
            "clear" => {
                let mut l = log();
                l.entries.clear();
                l.loaded = true;
                l.save()?;
            }
            "export" => {
                let dir = dirs::download_dir().ok_or("downloads")?;
                let mut file = tempfile::Builder::new()
                    .prefix("Coffeewake-")
                    .suffix(".txt")
                    .tempfile_in(dir)
                    .map_err(|_| "write")?;
                let body = text.ok_or("report")?;
                if body.len() > 32000 {
                    return Err("large".into());
                }
                writeln!(file, "{body}\n\nLocal events (UTC Unix seconds / code)")
                    .map_err(|_| "write")?;
                for e in events(true)?.as_array().ok_or("events")? {
                    writeln!(file, "{} CW-{}", e["time"], e["code"]).map_err(|_| "write")?;
                }
                let (_, p) = file.keep().map_err(|_| "write")?;
                return Ok(json!(p
                    .file_name()
                    .and_then(|v| v.to_str())
                    .ok_or("name")?));
            }
            "issue" => {
                let mut url =
                    reqwest::Url::parse("https://github.com/0berkekaya/coffeewake/issues/new")
                        .map_err(|_| "url")?;
                url.query_pairs_mut()
                    .append_pair("title", "[Bug] Coffeewake")
                    .append_pair("body", &text.ok_or("report")?);
                if url.as_str().len() > 2000 {
                    return Err("large".into());
                }
                open::that_detached(url.as_str()).map_err(|_| "browser")?;
            }
            "private" => open::that_detached(
                "https://github.com/0berkekaya/coffeewake/security/advisories/new",
            )
            .map_err(|_| "browser")?,
            _ => return Err("invalid".into()),
        }
        Ok(Value::Null)
    })
    .await
    .map_err(|_| "worker".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retention_keeps_newest_and_discards_expired() {
        let mut store = Log {
            entries: vec![(10, 1001); LIMIT / 26 + 20],
            loaded: true,
        };
        store.entries.push((11, 5001));
        store.trim(12);
        assert!(store.entries.len() * 26 <= LIMIT);
        store.trim(WEEK + 10);
        assert_eq!(store.entries, [(11, 5001)]);
    }
    #[test]
    fn sample_and_finish_without_engine() {
        let mut r = Recorder {
            seconds: 30,
            start: Some(Instant::now()),
            ..Default::default()
        };
        r.sample();
        r.finish();
        let v = r.result.unwrap();
        assert!(v["avg"].is_null());
        assert!(v["cpu"].is_null());
        assert_eq!(v["seconds"], 30);
        assert!(!v.to_string().contains("pid"));
    }
    #[test]
    fn log_only_accepts_recent_known_codes() {
        let at = WEEK + 1;
        let input = format!(
            "1 1001\n2 1002\n3 9001 secret\n4 8888\n{} 2001\n/path 1234\n",
            at + 1
        );
        assert_eq!(parse(&input, at), vec![(2, 1002)]);
    }
    #[test]
    fn intervals_are_whitelisted() {
        for value in [0, 1, 29, 31, 90, 121, u64::MAX] {
            assert!(start(value).is_err());
        }
    }
    #[test]
    fn unknown_details_are_not_stored() {
        assert_eq!(code("Cannot start Coffeewake engine: private path"), 1001);
        assert_eq!(code("other /private/file"), 9001);
        assert!(start(31).is_err());
    }
}
