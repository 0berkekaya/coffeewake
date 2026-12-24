mod auto;
use coffeewake_core::{request, serve, Action::*};
use std::{
    env,
    process::{self, Command},
    thread,
    time::Duration,
};
const HELP: &str = "Coffeewake • keep your computer awake
  cw [start] [2h | 1h30m | 45s | --forever] [--foreground]
  cw status | list [--json]
  cw stop [--all] | toggle | extend 15m
  cw display on|off
  cw battery-extra   (during a low battery warning)
  cw watch --pid PID | unwatch --pid PID
  cw run [--foreground] -- COMMAND [ARGS ...]
  cw auto status | list | on | off | delay 5m
  cw auto add | remove | pause | resume NAME_OR_PATH
  cw version | help

Starting again replaces the manual timer. stop leaves PID watches active.
Use --foreground to release this timer or run watch when the CLI exits.";
fn duration(text: &str) -> Result<u64, String> {
    let mut n = 0u64;
    let mut total = 0u64;
    for b in text.bytes() {
        if b.is_ascii_digit() {
            n = n
                .checked_mul(10)
                .and_then(|x| x.checked_add((b - b'0') as u64))
                .ok_or("Duration overflow")?;
            continue;
        }
        let unit = match b {
            b'h' => 3600,
            b'm' => 60,
            b's' => 1,
            _ => return Err("Use a duration such as 2h, 30m or 45s".into()),
        };
        if n == 0 {
            return Err("Use a positive duration".into());
        }
        total = n
            .checked_mul(unit)
            .and_then(|s| total.checked_add(s))
            .ok_or("Duration overflow")?;
        n = 0
    }
    if n != 0 || total == 0 || !text.ends_with(['h', 'm', 's']) {
        return Err("Use a duration such as 2h, 30m or 45s".into());
    }
    Ok(total)
}
// Windows can pass the original inherited pipes to the detached engine
// even when its own standard streams point at NUL. A caller capturing
// cw --json would then wait for the entire session before seeing EOF.
#[cfg(windows)]
fn isolate_cli_streams() {
    use std::os::windows::io::{AsRawHandle, RawHandle};
    #[link(name = "kernel32")]
    extern "system" {
        fn SetHandleInformation(handle: RawHandle, mask: u32, flags: u32) -> i32;
    }
    const HANDLE_FLAG_INHERIT: u32 = 1;
    for handle in [
        std::io::stdin().as_raw_handle(),
        std::io::stdout().as_raw_handle(),
        std::io::stderr().as_raw_handle(),
    ] {
        // SAFETY: only clear the inheritance bit on this process's borrowed
        // handles. Missing streams are allowed and the OS rejects invalid handles.
        unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT, 0) };
    }
}

pub fn run() {
    #[cfg(windows)]
    isolate_cli_streams();
    if let Err(e) = execute() {
        eprintln!("Coffeewake: {e}");
        process::exit(1)
    }
}
fn execute() -> Result<(), String> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    if args.first().is_some_and(|x| x == "run") {
        let (fg, command) = match args.as_slice() {
            [_, separator, command @ ..] if separator == "--" && !command.is_empty() => {
                (false, command)
            }
            [_, flag, separator, command @ ..]
                if flag == "--foreground" && separator == "--" && !command.is_empty() =>
            {
                (true, command)
            }
            _ => return Err("Usage: cw run [--foreground] -- COMMAND [ARGS ...]".into()),
        };
        if fg {
            ctrlc::set_handler(|| process::exit(130)).map_err(|e| e.to_string())?;
        }
        let mut child = Command::new(&command[0])
            .args(&command[1..])
            .spawn()
            .map_err(|e| e.to_string())?;
        let pid = child.id();
        let tracked = request(if fg {
            WatchForeground {
                pid,
                owner: process::id(),
            }
        } else {
            Watch { pid }
        });
        if let Err(reason) = &tracked {
            if child.try_wait().map_err(|e| e.to_string())?.is_none() {
                eprintln!("Warning: unable to track process {pid}: {reason}")
            }
        }
        let code = child.wait().map_err(|e| e.to_string())?.code().unwrap_or(1);
        // Let the engine expire the exact process instance. Unwatch by PID
        // could also suppress an independent automatic rule.
        if tracked.is_ok() {
            let _ = request(Status);
        }
        process::exit(code)
    }
    let mut flag = |k: &str| {
        let has = args.iter().any(|x| x == k);
        args.retain(|x| x != k);
        has
    };
    let json = flag("--json");
    let fg = flag("--foreground");
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    let start = |seconds| Start {
        seconds,
        owner: fg.then_some(process::id()),
    };
    let action = match words.as_slice() {
        ["--engine"] => return serve(),
        ["auto", rest @ ..] if !fg => return auto::run(rest, json),
        [] | ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            return Ok(());
        }
        ["version" | "--version"] => {
            println!("Coffeewake {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        ["status" | "list"] => Status,
        ["start"] => start(None),
        ["start", "--forever"] => start(None),
        ["battery-extra"] => BatteryExtra,
        ["stop"] => Stop,
        ["stop", "--all"] => StopAll,
        ["toggle"] => Toggle,
        ["extend", d] => Extend {
            seconds: duration(d)?,
        },
        ["display", x @ ("on" | "off")] => Display {
            enabled: *x == "on",
        },
        [op @ ("watch" | "unwatch"), "--pid", p] => {
            let pid = p.parse().map_err(|_| "Expected PID")?;
            if *op == "watch" {
                Watch { pid }
            } else {
                Unwatch { pid }
            }
        }
        ["start", d] | [d] => start(Some(duration(d)?)),
        _ => return Err(HELP.into()),
    };
    if fg && !matches!(action, Start { .. }) {
        return Err("--foreground needs a timer".into());
    }
    if fg {
        ctrlc::set_handler(|| process::exit(130)).map_err(|e| e.to_string())?
    }
    let state = request(action)?;
    if json {
        println!("{}", serde_json::to_string(&state).unwrap())
    } else {
        println!(
            "Coffeewake  {}\nTimer       {}\nDisplay     {}\nWatched     {:?}",
            if state.active { "Active" } else { "Idle" },
            state
                .remaining
                .map(|n| format!("{n}s"))
                .unwrap_or_else(|| if state.manual {
                    "Indefinite".into()
                } else {
                    "Off".into()
                }),
            if state.prefs.display {
                "Keep on while active"
            } else {
                "Allow sleep"
            },
            state.watched
        )
    }
    if !json {
        if let Some(n) = state.limit_remaining {
            if state.timer_limited {
                println!("Timer capped by session limit: {n}s remaining")
            } else {
                println!("Session limit: {n}s remaining")
            }
        }
        if let Some(n) = state.warning {
            println!("Low battery: releasing all requests in {n}s. Run cw battery-extra for 10 more minutes.")
        }
        if let Some(n) = state.extra {
            println!("Battery extension: {n}s")
        }
    }
    if fg {
        loop {
            thread::sleep(Duration::from_millis(650));
            if request(Status)?.owner != Some(process::id()) {
                break;
            }
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_duration() {
        assert_eq!(duration("1h30m5s"), Ok(5405))
    }
    #[test]
    fn rejects_bad_input() {
        for d in [
            "",
            "1",
            "0m",
            "h",
            "-3m",
            "4d",
            "1m0",
            "99999999999999999999h",
        ] {
            assert!(duration(d).is_err(), "{d}")
        }
    }
}
