//! EN: Run with an isolated working directory. TR: İzole dizinde çalıştırılır.
use serde_json::Value;
use std::{
    process::{Command, Stdio},
    thread::sleep,
    time::Duration,
};
fn cli(home: &std::path::Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_cw"));
    c.env("COFFEEWAKE_HOME", home);
    c
}
fn call(home: &std::path::Path, args: &[&str]) -> Value {
    let out = cli(home).args(args).arg("--json").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
#[test]
fn overlapping_sessions() {
    let d = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let h = d.path();
    assert_eq!(call(h, &["status"])["active"], false);
    let mut target = cli(h)
        .args(["start", "30s", "--foreground"])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    for _ in 0..50 {
        if call(h, &["status"])["manual"] == true {
            break;
        }
        sleep(Duration::from_millis(75));
    }
    assert_eq!(call(h, &["status"])["owner"], target.id());
    let mut proc = cli(h);
    let id = std::process::id().to_string();
    assert_eq!(
        call(h, &["watch", "--pid", &id])["watched"][0],
        std::process::id()
    );
    target.kill().unwrap();
    target.wait().unwrap();
    sleep(Duration::from_millis(800));
    let state = call(h, &["status"]);
    assert_eq!(state["manual"], false);
    assert_eq!(state["active"], true);
    assert_eq!(call(h, &["2s"])["manual"], true);
    assert!(call(h, &["extend", "1m"])["remaining"].as_u64().unwrap() >= 60);
    assert_eq!(call(h, &["stop"])["active"], true);
    assert_eq!(call(h, &["unwatch", "--pid", &id])["active"], false);
    assert_eq!(call(h, &["1s"])["active"], true);
    sleep(Duration::from_millis(1300));
    assert_eq!(call(h, &["status"])["active"], false);
    assert!(!proc.arg("0m").output().unwrap().status.success());
}

#[test]
fn large_status_and_idle_shutdown_under_polling() {
    let d = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let h = d.path();
    let rules: Vec<_> = (0..450)
        .map(|i| {
            format!(
                "/Applications/{}{i}.app/Contents/MacOS/example",
                "x".repeat(115)
            )
        })
        .collect();
    std::fs::write(
        h.join("settings.json"),
        serde_json::json!({"apps":rules}).to_string(),
    )
    .unwrap();
    let s = call(h, &["display", "on"]);
    assert_eq!(s["prefs"]["apps"][449], rules[449]);
    let pid = s["engine_pid"].as_u64().unwrap();
    assert!(pid > 0);
    assert!(!cli(h)
        .args(["watch", "--pid", &pid.to_string()])
        .output()
        .unwrap()
        .status
        .success());
    for _ in 0..30 {
        sleep(Duration::from_millis(200));
        let s = call(h, &["status"]);
        assert_eq!(s["prefs"]["display"], true);
        if s["engine_pid"] == 0 {
            return;
        }
    }
    panic!("Status polling kept idle engine alive");
}

#[test]
fn automatic_rule_lifecycle() {
    let d = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let h = d.path();
    let exe = env!("CARGO_BIN_EXE_coffeewake");
    let auto = |args: &[&str]| {
        let mut cmd = vec!["auto"];
        cmd.extend(args);
        call(h, &cmd)
    };
    assert_eq!(auto(&["off"])["prefs"]["automatic"], false);
    let s = auto(&["add", exe]);
    let path = s["prefs"]["apps"][0].as_str().unwrap();
    assert_eq!(
        auto(&["add", exe])["prefs"]["apps"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(auto(&["pause", "coffeewake"])["prefs"]["paused"][0], path);
    assert_eq!(auto(&["on"])["prefs"]["automatic"], true);
    assert_eq!(auto(&["delay", "1m30s"])["prefs"]["delay"], 90);
    assert!(!cli(h)
        .args(["auto", "delay", "61m"])
        .output()
        .unwrap()
        .status
        .success());
    assert_eq!(auto(&["status"])["prefs"]["delay"], 90);
    assert_eq!(
        auto(&["resume", path])["prefs"]["paused"],
        serde_json::json!([])
    );
    assert_eq!(auto(&["delay", "0"])["prefs"]["delay"], 0);
    assert_eq!(auto(&["list"])["prefs"]["apps"][0], path);
    auto(&["pause", path]);
    let s = auto(&["remove", path]);
    assert_eq!(s["prefs"]["paused"], serde_json::json!([]));
    assert_eq!(s["prefs"]["apps"], serde_json::json!([]));
    assert!(!cli(h)
        .args(["auto", "remove", path])
        .output()
        .unwrap()
        .status
        .success());
}

#[cfg(unix)]
#[test]
fn run_owner_exits_without_cancelling_independent_holds() {
    for (fg, other) in [(true, true), (true, false), (false, false)] {
        let d = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
        let h = d.path();
        call(h, &["30s"]);
        let mut cmd = cli(h);
        cmd.arg("run");
        if fg {
            cmd.arg("--foreground");
        }
        let mut wrapper = cmd.args(["--", "/bin/sleep", "8"]).spawn().unwrap();
        let mut pid = None;
        for _ in 0..40 {
            let s = call(h, &["status"]);
            if let Some(id) = s["watched"][0].as_u64() {
                pid = Some(id.to_string());
                break;
            }
            sleep(Duration::from_millis(50));
        }
        let pid = pid.expect("missing child watch");
        if other {
            call(h, &["watch", "--pid", &pid]);
        }
        wrapper.kill().unwrap();
        wrapper.wait().unwrap();
        sleep(Duration::from_millis(150));
        let s = call(h, &["status"]);
        let alive = Command::new("/bin/kill")
            .args(["-0", &pid])
            .status()
            .unwrap()
            .success();
        if alive {
            Command::new("/bin/kill")
                .args(["-TERM", &pid])
                .status()
                .unwrap();
        }
        call(h, &["stop", "--all"]);
        assert!(alive);
        assert_eq!(s["manual"], true);
        assert_eq!(s["watched"][0].is_number(), !fg || other);
    }
}
#[cfg(unix)]
#[test]
fn run_passes_through_arguments_and_exit_code() {
    let d = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let result = cli(d.path())
        .args([
            "run",
            "--foreground",
            "--",
            "/bin/sh",
            "-c",
            "echo \"$1 $2\"; exit 7",
            "child",
            "--json",
            "--foreground",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(7));
    assert_eq!(result.stdout, b"--json --foreground\n");
}

#[test]
fn requested_timer_and_extension_respect_shared_limit() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let h = dir.path();
    std::fs::write(
        h.join("settings.json"),
        r#"{"max_minutes":60,"protect":false}"#,
    )
    .unwrap();
    for state in [call(h, &["3h"]), call(h, &["extend", "1h"])] {
        assert_eq!(state["timer_limited"], true);
        assert!(state["remaining_ms"].as_u64().unwrap() <= 3_600_000);
        assert_eq!(state["remaining"], state["limit_remaining"]);
    }
    let short = call(h, &["15m"]);
    assert_eq!(short["timer_limited"], false);
    assert!(short["remaining"].as_u64().unwrap() <= 900);
    call(h, &["stop", "--all"]);
}

#[test]
fn one_time_delay_survives_unrelated_preference_changes() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let h = dir.path();
    std::fs::write(
        h.join("settings.json"),
        r#"{"automatic":false,"delay":60,"protect":false}"#,
    )
    .unwrap();
    let mut child = cli(h)
        .args(["start", "30s", "--foreground"])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let watched = call(h, &["watch", "--pid", &child.id().to_string()]);
    assert_eq!(watched["automatic_start"], false);
    child.kill().unwrap();
    child.wait().unwrap();
    let waiting = call(h, &["status"]);
    assert!(waiting["waiting"].as_u64().unwrap() > 0);
    let changed = call(h, &["display", "off"]);
    assert!(changed["waiting"].as_u64().unwrap() > 0);
    assert_eq!(changed["active"], true);
    assert_eq!(call(h, &["stop", "--all"])["active"], false);
}

#[cfg(windows)]
#[test]
fn run_forwards_redirected_streams_and_exit_code() {
    let dir = tempfile::tempdir_in(std::env::current_dir().unwrap()).unwrap();
    let result = cli(dir.path())
        .args([
            "run",
            "--foreground",
            "--",
            "cmd.exe",
            "/D",
            "/C",
            "echo captured & exit /b 7",
        ])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(7));
    assert_eq!(String::from_utf8_lossy(&result.stdout).trim(), "captured");
}
