use super::*;
use semver::Version;
use serde_json::{json, Value};
use std::{
    io::Read,
    time::{Duration, SystemTime},
};

const REPO: &str = "https://github.com/0berkekaya/coffeewake";
const LATEST: &str = "https://api.github.com/repos/0berkekaya/coffeewake/releases/latest";
#[tauri::command]
pub fn project_link(page: String) -> Result<(), String> {
    let suffix = match page.as_str() {
        "home" => "",
        "bug" => "/issues/new?template=bug.yml",
        "feature" => "/issues/new?template=feature.yml",
        "contributors" => "/graphs/contributors",
        "release" => "/releases/latest",
        _ => return Err("Unknown page".into()),
    };
    open::that_detached(format!("{REPO}{suffix}")).map_err(|e| e.to_string())
}

fn evaluate(status: u16, body: &[u8], installed: &str) -> Result<Value, String> {
    if status == 404 {
        return Ok(json!({"state":"empty"}));
    }
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }
    let data: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    if data["prerelease"] == true || data["draft"] == true {
        return Ok(json!({"state":"empty"}));
    }
    let tag = data["tag_name"]
        .as_str()
        .ok_or("Missing version")?
        .trim_start_matches('v');
    let version = Version::parse(tag).map_err(|e| e.to_string())?;
    let current = Version::parse(installed).map_err(|e| e.to_string())?;
    let newer = version.pre.is_empty() && version.cmp_precedence(&current).is_gt();
    Ok(json!({"state":if newer{"new"}else{"current"},"version":version.to_string()}))
}
fn retry_delay(failures: u64) -> u64 {
    match failures {
        1 => 900,
        2 => 3600,
        _ => 86400,
    }
}
fn fetch() -> Result<Value, String> {
    let response = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(concat!("Coffeewake/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| e.to_string())?
        .get(LATEST)
        .send()
        .map_err(|e| e.to_string())?;
    let status = response.status().as_u16();
    let mut body = vec![];
    response
        .take(1024 * 1024)
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    evaluate(status, &body, env!("CARGO_PKG_VERSION"))
}
#[tauri::command]
pub async fn check_release() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(fetch)
        .await
        .map_err(|e| e.to_string())?
}
pub fn monitor(app: AppHandle) {
    std::thread::spawn(move || {
        let Ok(dir) = app.path().app_local_data_dir() else {
            return;
        };
        let cache = dir.join("release-check.json");
        let mut history: Value = std::fs::read(&cache)
            .ok()
            .and_then(|s| serde_json::from_slice::<Value>(&s).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}));
        // Avoid contacting GitHub during startup or local integration tests.
        std::thread::sleep(Duration::from_secs(30));
        loop {
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let last = history["time"].as_u64().unwrap_or(0);
            let failures = history["failures"].as_u64().unwrap_or(0);
            if (now < last || now - last >= retry_delay(failures))
                && request(Action::Status).is_ok_and(|s| s.prefs.check_updates)
            {
                history["time"] = json!(now);
                history["failures"] = json!(failures.saturating_add(1));
                if let Ok(result) = fetch() {
                    history["failures"] = json!(0);
                    if result["state"] == "new" && result["version"] != history["notified"] {
                        if let Ok(s) = request(Action::Status) {
                            let p = &s.prefs;
                            if p.check_updates && p.notifications && p.notices[6] {
                                let version = result["version"].as_str().unwrap_or_default();
                                let msg = if turkish(p) {
                                    format!("Coffeewake {version} çıktı. Hakkında bölümünden sürümü inceleyebilirsin.")
                                } else {
                                    format!(
                                        "Coffeewake {version} is available. See About for details."
                                    )
                                };
                                if matches!(
                                    notify(&app, &msg, p.notification_sound),
                                    Ok("ready" | "quiet" | "silent" | "submitted")
                                ) {
                                    history["notified"] = result["version"].clone()
                                }
                            }
                        }
                    }
                } else {
                    diagnostics::record(8001);
                }
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(&cache, history.to_string());
            }
            std::thread::sleep(Duration::from_secs(60));
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_is_bounded() {
        assert_eq!(
            [0, 1, 2, 3, 4].map(retry_delay),
            [86400, 900, 3600, 86400, 86400]
        );
    }
    #[test]
    fn stable_tags_only() {
        for (tag, state) in [
            ("v0.10.0", "new"),
            ("v0.2.0", "current"),
            ("0.1.0", "current"),
            ("v1.0.0-rc.1", "current"),
        ] {
            let data = json!({"tag_name":tag}).to_string();
            assert_eq!(
                evaluate(200, data.as_bytes(), "0.2.0").unwrap()["state"],
                state
            );
        }
        assert_eq!(evaluate(404, b"", "0.2.0").unwrap()["state"], "empty");
        assert!(evaluate(403, b"", "0.2.0").is_err());
        assert!(evaluate(200, b"invalid", "0.2.0").is_err());
    }
}
