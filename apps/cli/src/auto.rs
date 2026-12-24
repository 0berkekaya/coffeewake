use coffeewake_core::{applications, request, Action, RuleOp};
use std::{collections::BTreeSet, path::Path};

const HELP: &str = "cw auto status | list | on | off
cw auto add | remove | pause | resume NAME_OR_PATH
cw auto delay 0 | 30s | 5m | 1h
Use --json for machine-readable state. Persistent rules run while the desktop app is open.
Use the full executable path for ambiguous names.";

fn name_matches(path: &str, name: &str) -> bool {
    let path = Path::new(path);
    let same = |p: &Path| {
        p.file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.eq_ignore_ascii_case(name))
    };
    if same(path) {
        return true;
    }
    #[cfg(windows)]
    if path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
        && path
            .file_stem()
            .is_some_and(|s| s.eq_ignore_ascii_case(name))
    {
        return true;
    }
    #[cfg(target_os = "macos")]
    if let Some(bundle) = path
        .ancestors()
        .find(|p| p.extension().is_some_and(|s| s == "app"))
    {
        return same(bundle)
            || bundle
                .file_stem()
                .is_some_and(|s| s.eq_ignore_ascii_case(name));
    }
    false
}

fn executable(path: &Path) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    let bundle;
    #[cfg(target_os = "macos")]
    let path = if path.is_dir() && path.extension().is_some_and(|s| s == "app") {
        let info =
            plist::Value::from_file(path.join("Contents/Info.plist")).map_err(|e| e.to_string())?;
        let exe = info
            .as_dictionary()
            .and_then(|d| d.get("CFBundleExecutable"))
            .and_then(|v| v.as_string())
            .ok_or("Missing bundle executable")?;
        if Path::new(exe).file_name() != Some(exe.as_ref()) {
            return Err("Invalid bundle executable".into());
        }
        bundle = path.join("Contents/MacOS").join(exe);
        bundle.as_path()
    } else {
        path
    };
    if !path.is_file() {
        return Err("Executable not found. Use a running app name or an executable path.".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path
            .metadata()
            .map_err(|e| e.to_string())?
            .permissions()
            .mode()
            & 0o111
            == 0
        {
            return Err("File is not executable".into());
        }
    }
    #[cfg(windows)]
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("exe"))
    {
        return Err("Expected an .exe file".into());
    }
    dunce::canonicalize(path)
        .map_err(|e| e.to_string())?
        .into_os_string()
        .into_string()
        .map_err(|_| "Expected a Unicode path".into())
}

fn resolve(name: &str, add: bool, saved: &[String]) -> Result<String, String> {
    if name.trim().is_empty() {
        return Err("Missing application name".into());
    }
    let path = Path::new(name);
    if path.components().count() > 1 || path.is_absolute() {
        if !add && saved.iter().any(|s| s == name) {
            return Ok(name.to_owned());
        }
        return executable(path);
    }
    let mut paths: BTreeSet<_> = saved
        .iter()
        .filter(|s| name_matches(s, name))
        .cloned()
        .collect();
    if add {
        for (path, _, _) in applications() {
            if name_matches(&path, name) {
                paths.insert(path);
            }
        }
        #[cfg(target_os = "macos")]
        for dir in [
            "/Applications",
            "/System/Applications",
            "/System/Applications/Utilities",
        ] {
            let file = Path::new(dir).join(format!("{}.app", name.trim_end_matches(".app")));
            if file.is_dir() {
                paths.insert(executable(&file)?);
            }
        }
    }
    match paths.len() {
        0 => Err("No matching application. Use a running app name or full path.".into()),
        1 => Ok(paths.pop_first().unwrap()),
        _ => Err(format!(
            "Ambiguous name. Specify a full path:\n{}",
            paths.into_iter().collect::<Vec<_>>().join("\n")
        )),
    }
}
pub(super) fn run(words: &[&str], json: bool) -> Result<(), String> {
    let action = match words {
        [] | ["list" | "status"] => Action::Status,
        ["help" | "--help" | "-h"] => {
            println!("{HELP}");
            return Ok(());
        }
        [mode @ ("on" | "off")] => Action::Patch {
            changes: serde_json::json!({"automatic":*mode=="on"}),
        },
        ["delay", d] => {
            let seconds = if matches!(*d, "0" | "0s" | "0m") {
                0
            } else {
                super::duration(d)?
            };
            if seconds > 3600 {
                return Err("Delay cannot exceed 1h".into());
            }
            Action::Patch {
                changes: serde_json::json!({"delay":seconds}),
            }
        }
        [operation @ ("add" | "remove" | "pause" | "resume"), name] => {
            let path = resolve(
                name,
                *operation == "add",
                &request(Action::Status)?.prefs.apps,
            )?;
            let op = match *operation {
                "add" => RuleOp::Add,
                "remove" => RuleOp::Remove,
                "pause" => RuleOp::Pause,
                _ => RuleOp::Resume,
            };
            Action::Rule { op, path }
        }
        _ => return Err(HELP.into()),
    };
    let s = request(action)?;
    if json {
        println!("{}", serde_json::to_string(&s).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let p = &s.prefs;
    println!(
        "Auto mode: {} | Delay: {}s | Rules: {}",
        if p.automatic { "on" } else { "off" },
        p.delay,
        p.apps.len()
    );
    for (index, path) in p.apps.iter().enumerate() {
        let ids: Vec<_> = s
            .rule_pids
            .iter()
            .filter(|(i, _)| *i == index)
            .map(|(_, pid)| pid.to_string())
            .collect();
        let status = if p.paused.contains(path) {
            "paused"
        } else if !p.automatic {
            "disabled"
        } else if ids.is_empty() {
            "enabled"
        } else {
            "tracking"
        };
        let suffix = if ids.is_empty() {
            String::new()
        } else {
            format!(" (PID {})", ids.join(", "))
        };
        println!("{status:8} {path}{suffix}");
    }
    if p.scan_enabled() {
        println!("Keep the desktop app open for automatic tracking.");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ambiguity_and_missing_files() {
        let paths = vec!["/a/test".to_owned(), "/b/test".to_owned()];
        assert!(resolve("test", false, &paths)
            .unwrap_err()
            .contains("Ambiguous"));
        assert_eq!(resolve("/a/test", false, &paths).unwrap(), paths[0]);
        assert!(resolve("missing", false, &paths).is_err());
    }
}
