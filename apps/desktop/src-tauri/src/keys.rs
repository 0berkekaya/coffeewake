use super::*;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
static RECORDING: AtomicBool = AtomicBool::new(false);
#[tauri::command]
pub fn recording(enabled: bool) {
    RECORDING.store(enabled, Ordering::Relaxed);
}
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Default)]
pub struct Keys(Mutex<[Option<Shortcut>; 4]>);
fn parse(s: &str) -> Result<Option<Shortcut>, String> {
    if s.is_empty() {
        return Ok(None);
    }
    let key = s.parse::<Shortcut>().map_err(|_| "invalid shortcut")?;
    if key.mods.is_empty() {
        return Err("missing modifier".into());
    }
    Ok(Some(key))
}
pub fn install(app: &AppHandle, prefs: &coffeewake_core::Preferences) {
    let keys = app.state::<Keys>();
    let mut slots = keys.0.lock().unwrap();
    for (i, s) in prefs.shortcuts.iter().enumerate() {
        if let Ok(Some(key)) = parse(s) {
            if !slots.contains(&Some(key)) && app.global_shortcut().register(key).is_ok() {
                slots[i] = Some(key)
            } else {
                diagnostics::record(5001);
            }
        }
    }
}
#[tauri::command]
pub fn registered(app: AppHandle) -> [bool; 4] {
    app.state::<Keys>()
        .0
        .try_lock()
        .map(|slots| slots.map(|k| k.is_some()))
        .unwrap_or_default()
}
#[tauri::command]
pub async fn bind(app: AppHandle, index: usize, value: String) -> Result<State, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let key = parse(&value)?;
        let keys = app.state::<Keys>();
        let mut slots = keys.0.lock().unwrap();
        let old = *slots.get(index).ok_or("invalid action")?;

        if old != key {
            if let Some(k) = key {
                if slots.contains(&Some(k)) {
                    return Err("conflict".into());
                }
                app.global_shortcut().register(k).map_err(|_| "conflict")?;
            }
        }
        let result = request(Action::Shortcut { index, value });
        if old != key {
            if let Some(k) = if result.is_ok() { old } else { key } {
                let _ = app.global_shortcut().unregister(k);
            }
        }
        if result.is_ok() {
            slots[index] = key
        }
        result
    })
    .await
    .map_err(|e| e.to_string())?
}
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app: &AppHandle, key, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            if RECORDING.load(Ordering::Relaxed) {
                if let Some(w) = app.get_webview_window("settings") {
                    if w.is_focused().unwrap_or(false) {
                        let _ = w.eval("window.dispatchEvent(new Event('shortcut-conflict'))");
                        return;
                    }
                }
            }
            let keys = app.state::<Keys>();
            let Ok(slots) = keys.0.try_lock() else { return };
            let Some(index) = slots.iter().position(|v| *v == Some(*key)) else {
                return;
            };
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || {
                if index == 1 {
                    show(&app, "main");
                    return;
                }
                let action = match index {
                    0 => Action::Toggle,
                    2 => Action::ToggleDisplay,
                    _ => Action::Preset { index: 0 },
                };
                report_result(&app, request(action));
                refresh(&app);
            });
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcut_formats() {
        let prefs = coffeewake_core::Preferences::default();
        for value in prefs.shortcuts {
            assert!(parse(&value).is_ok())
        }
        assert!(parse("A").is_err());
        assert!(parse("Ctrl+Alt+4").is_ok());
        assert!(parse("Super+Shift+F12").is_ok());
        assert_eq!(parse("Shift+Alt+A"), parse("Alt+Shift+A"));
    }
}
