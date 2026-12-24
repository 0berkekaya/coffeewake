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
pub fn request(action: Action) -> Result<State> {
    let message = serde_json::to_string(&action).map_err(err)?;
    if message.len() >= MAX_REQUEST {
        return Err("Coffeewake request too large".into());
    }
    let name = address()?;
    for i in 0..80 {
        if let Ok(mut c) = Stream::connect(name.borrow()) {
            let _ = c.set_recv_timeout(Some(Duration::from_secs(4)));
            writeln!(c, "{message}").map_err(err)?;
            return serde_json::from_str(&line(&c, MAX_RESPONSE)?).map_err(err)?;
        }
        if i == 0 {
            if matches!(action, Action::Status) {
                return Ok(State {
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
                });
            }
            load()?;
            launch()?
        }
        thread::sleep(Duration::from_millis(40))
    }
    Err("Cannot reach Coffeewake engine".into())
}
pub fn serve() -> Result<()> {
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
            let _ = writeln!(c, "{}", serde_json::to_string(&response).map_err(err)?);
        }
        if !active && last.elapsed() > Duration::from_secs(4) {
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
