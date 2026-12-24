use super::*;
use interprocess::local_socket::{prelude::*, ListenerOptions, Name, Stream};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
    thread,
};
#[cfg(unix)]
fn address() -> Result<Name<'static>> {
    use interprocess::local_socket::GenericFilePath;
    root()?
        .join("cw.sock")
        .to_fs_name::<GenericFilePath>()
        .map_err(err)
}
#[cfg(windows)]
fn address() -> Result<Name<'static>> {
    use interprocess::local_socket::GenericNamespaced;
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    root()?.hash(&mut h);
    format!("coffeewake-{:x}", h.finish())
        .to_ns_name::<GenericNamespaced>()
        .map_err(err)
}
pub(super) const MAX_PREFS: usize = 1024 * 1024;
const MAX_REQUEST: usize = 2 * MAX_PREFS;
const MAX_RESPONSE: usize = 8 * MAX_PREFS;
fn line(c: impl Read, limit: usize) -> Result<String> {
    let mut s = String::new();
    BufReader::new(c.take(limit as u64 + 1))
        .read_line(&mut s)
        .map_err(err)?;
    if s.len() > limit {
        return Err("Coffeewake message too large".into());
    }
    if !s.ends_with('\n') {
        return Err("Incomplete Coffeewake message".into());
    }
    Ok(s)
}
fn launch() -> Result<()> {
    let mut cmd = Command::new(std::env::current_exe().map_err(err)?);
    cmd.arg("--engine")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setsid is async-signal-safe and detaches the child before exec.
        unsafe {
            cmd.pre_exec(|| {
                if libc::setsid() < 0 {
                    Err(std::io::Error::last_os_error())
                } else {
                    Ok(())
                }
            });
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x00000008 | 0x00000200);
    }
    let mut child = cmd.spawn().map_err(err)?;
    thread::spawn(move || child.wait());
    Ok(())
}
fn connect(name: Name<'_>) -> Result<Option<Stream>> {
    #[cfg(windows)]
    {
        use interprocess::{local_socket::ConnectOptions, ConnectWaitMode};
        let result = ConnectOptions::new()
            .name(name)
            .wait_mode(ConnectWaitMode::Timeout(Duration::from_millis(500)))
            .connect_sync();
        match result {
            Ok(stream) => Ok(Some(stream)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) =>
            {
                Err("Coffeewake engine busy".into())
            }
            Err(e) => Err(err(e)),
        }
    }
    #[cfg(unix)]
    {
        Ok(Stream::connect(name).ok())
    }
}

pub fn request(action: Action) -> Result<State> {
    request_timed(action, false).map(|(state, _)| state)
}

// Only the explicit connection test wakes an idle engine for a status read.
pub fn request_timed(action: Action, probe: bool) -> Result<(State, Option<u64>)> {
    let mut startup = None;
    let mut message = serde_json::to_string(&action).map_err(err)?;
    if message.len() >= MAX_REQUEST {
        return Err("Coffeewake request too large".into());
    }
    let name = address()?;
    message.push('\n');
    let started = Instant::now();
    let startup_limit = Duration::from_millis(if cfg!(windows) { 8000 } else { 3200 });
    let mut first = true;
    loop {
        if let Some(mut c) = connect(name.borrow())? {
            if !first {
                startup = Some(started.elapsed().as_millis() as u64);
            }
            let _ = c.set_recv_timeout(Some(Duration::from_secs(4)));
            c.write_all(message.as_bytes()).map_err(err)?;
            let result: Result<State> =
                serde_json::from_str(&line(&c, MAX_RESPONSE)?).map_err(err)?;
            return result.map(|state| (state, startup));
        }
        if first {
            first = false;
            if !probe && matches!(action, Action::Status) {
                return Ok((
                    State {
                        limit_remaining: None,
                        timer_limited: false,
                        automatic_start: false,
                        events: [0; 6],
                        engine_pid: 0,
                        waiting: None,
                        battery: battery::read(),
                        warning: None,
                        extra: None,
                        owner: None,
                        active: false,
                        manual: false,
                        remaining: None,
                        remaining_ms: None,
                        rule_pids: vec![],
                        watched: vec![],
                        prefs: load()?,
                    },
                    None,
                ));
            }
            load()?;
            launch().map_err(|e| format!("Cannot start Coffeewake engine: {e}"))?;
        }
        if started.elapsed() >= startup_limit {
            return Err("Cannot reach Coffeewake engine".into());
        }
        thread::sleep(Duration::from_millis(
            if started.elapsed().as_millis() < 100 {
                10
            } else {
                40
            },
        ));
    }
}
pub fn serve() -> Result<()> {
    serve_with_idle_timeout(Duration::from_secs(4))
}

pub fn serve_desktop() -> Result<()> {
    // Amortize Windows process startup across a sequence of settings edits.
    serve_with_idle_timeout(Duration::from_secs(if cfg!(windows) { 30 } else { 4 }))
}

fn serve_with_idle_timeout(idle_timeout: Duration) -> Result<()> {
    let guard = std::fs::File::create(root()?.join("engine.lock")).map_err(err)?;
    fs2::FileExt::try_lock_exclusive(&guard).map_err(err)?;
    let mut engine = Engine {
        prefs: load()?,
        ..Default::default()
    };
    let listener = ListenerOptions::new()
        .name(address()?)
        .try_overwrite(true)
        .create_sync()
        .map_err(err)?;
    let (tx, rx) = std::sync::mpsc::sync_channel(8);
    thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            if tx.send(conn).is_err() {
                break;
            }
        }
    });
    let mut last = Instant::now();
    loop {
        let conn = rx.recv_timeout(Duration::from_millis(500)).ok();
        engine.expire();
        let state = engine.apply(Action::Status)?;
        let mut active = state.active;
        if active {
            last = Instant::now()
        }
        if let Some(mut c) = conn {
            let _ = c.set_recv_timeout(Some(Duration::from_secs(2)));
            let input =
                line(&c, MAX_REQUEST).and_then(|s| serde_json::from_str::<Action>(&s).map_err(err));
            if !matches!(input, Ok(Action::Status)) {
                last = Instant::now()
            }
            let response = match input {
                Ok(Action::Status) => Ok(state),
                Ok(action) => engine.apply(action),
                Err(e) => Err(e),
            };
            active = engine.active();
            let mut frame = serde_json::to_vec(&response).map_err(err)?;
            frame.push(b'\n');
            let _ = c.write_all(&frame);
        }
        if !active && last.elapsed() > idle_timeout {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_frames_are_not_truncated() {
        let large = format!("{}\n", "a".repeat(70000));
        assert_eq!(line(large.as_bytes(), MAX_RESPONSE).unwrap(), large);
        assert!(line(large.as_bytes(), 65536)
            .unwrap_err()
            .contains("too large"));
        assert!(line("{}".as_bytes(), MAX_REQUEST)
            .unwrap_err()
            .contains("Incomplete"));
    }
}
