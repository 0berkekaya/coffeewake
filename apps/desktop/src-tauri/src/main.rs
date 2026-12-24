#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod diagnostics;
use coffeewake_core::{Action, State};
use diagnostics::request;
use tauri::{
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
mod cli_setup;
mod keys;
mod releases;
#[tauri::command]
fn startup(app: AppHandle, enabled: Option<bool>) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    if let Some(enable) = enabled {
        (if enable {
            launcher.enable()
        } else {
            launcher.disable()
        })
        .map_err(|e| e.to_string())?;
    }
    launcher.is_enabled().map_err(|e| e.to_string())
}
fn is_turkish(locale: &str) -> bool {
    locale
        .split(['-', '_'])
        .next()
        .is_some_and(|s| s.eq_ignore_ascii_case("tr"))
}
#[tauri::command]
fn system_language() -> bool {
    is_turkish(&sys_locale::get_locale().unwrap_or_default())
}

type Wake = std::sync::mpsc::SyncSender<()>;
fn refresh(app: &AppHandle) {
    if let Some(tx) = app.try_state::<Wake>() {
        let _ = tx.try_send(());
    }
    for w in app.webview_windows().values() {
        let _ = w.eval("window.dispatchEvent(new Event('refresh'))");
    }
}
fn font_families() -> Result<Vec<String>, String> {
    let mut fonts = font_kit::source::SystemSource::new()
        .all_families()
        .map_err(|e| e.to_string())?;
    fonts.retain(|name| {
        !name.trim().is_empty()
            && !name.starts_with(['.', '@'])
            && name.len() <= 512
            && !name.chars().any(char::is_control)
    });
    fonts.sort_by_cached_key(|name| name.to_lowercase());
    fonts.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    Ok(fonts)
}
#[tauri::command]
async fn installed_fonts() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(font_families)
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn applications() -> Result<Vec<(String, u32)>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        coffeewake_core::applications()
            .into_iter()
            .map(|(path, id, _)| (path, id))
            .collect()
    })
    .await
    .map_err(|e| e.to_string())
}
fn icon(index: usize) -> tauri::Result<tauri::image::Image<'static>> {
    #[cfg(target_os = "macos")]
    let icons: [&[u8]; 5] = [
        include_bytes!("../icons/mac0.png"),
        include_bytes!("../icons/mac1.png"),
        include_bytes!("../icons/mac2.png"),
        include_bytes!("../icons/mac3.png"),
        include_bytes!("../icons/mac4.png"),
    ];
    #[cfg(not(target_os = "macos"))]
    let icons: [&[u8]; 5] = [
        include_bytes!("../icons/win0.png"),
        include_bytes!("../icons/win1.png"),
        include_bytes!("../icons/win2.png"),
        include_bytes!("../icons/win3.png"),
        include_bytes!("../icons/win4.png"),
    ];
    tauri::image::Image::from_bytes(icons[index])
}
#[cfg(any(target_os = "macos", test))]
fn tray_seconds(s: &State) -> Option<u64> {
    if !s.active || !s.prefs.tray_time || !s.prefs.tray_visible {
        return None;
    }
    let timer = s.remaining.or(s.waiting.filter(|_| !s.manual));
    match (timer, s.limit_remaining) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}
fn indicator(s: &State) -> usize {
    if s.warning.is_some() || s.extra.is_some() {
        4
    } else if s.remaining.is_some() {
        2
    } else if !s.watched.is_empty() {
        3
    } else {
        usize::from(s.active)
    }
}
#[tauri::command]
async fn engine(app: AppHandle, cmd: Action) -> Result<State, String> {
    let changed = !matches!(cmd, Action::Status);
    let result = tauri::async_runtime::spawn_blocking(move || request(cmd))
        .await
        .map_err(|e| e.to_string())?;
    if changed && result.is_ok() {
        refresh(&app)
    }
    result
}
#[cfg(target_os = "macos")]
fn present(w: tauri::WebviewWindow, mode: i32) {
    extern "C" {
        fn cw_present(window: *mut std::ffi::c_void, mode: i32) -> f64;
    }
    let handle = w.clone();
    let _ = w.run_on_main_thread(move || {
        if let Ok(ptr) = handle.ns_window() {
            // SAFETY: the handle owns the window during this AppKit main-thread call.
            let presented = unsafe { cw_present(ptr, mode) };
            if presented >= 0.0 {
                let _ = handle.eval("window.dispatchEvent(new Event('panel-open'))");
            }
        }
    });
}
fn show(app: &AppHandle, label: &str) {
    diagnostics::opening(label);
    if let Some(w) = app.get_webview_window(label) {
        #[cfg(target_os = "macos")]
        present(w, if label == "main" { 2 } else { 3 });
        #[cfg(not(target_os = "macos"))]
        {
            let _ = w.unminimize();
            if w.show().is_err() {
                diagnostics::record(6001);
                return;
            }
            let _ = w.set_focus();
            let _ = w.eval("window.dispatchEvent(new Event('panel-open'))");
        }
    }
}
fn dismiss(w: tauri::WebviewWindow) {
    #[cfg(target_os = "macos")]
    present(w, 0);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = w.eval("window.dispatchEvent(new Event('panel-hide'))");
        let _ = w.hide();
    }
}
#[cfg(windows)]
struct BackdropWindows(Vec<String>);

// Bit flags: 1 = reduced transparency, 2 = reduced motion, 4 = no backdrop.
#[tauri::command]
fn accessibility(window: tauri::WebviewWindow, theme: String) -> i32 {
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn cw_accessibility(ptr: *mut std::ffi::c_void, theme: i32) -> i32;
        }
        let mode = match theme.as_str() {
            "light" => 1,
            "dark" => 2,
            _ => 0,
        };
        if let Ok(ptr) = window.ns_window() {
            // SAFETY: synchronous command on the UI thread with a live NSWindow.
            return unsafe { cw_accessibility(ptr, mode) };
        }
    }
    #[cfg(windows)]
    {
        use windows::UI::ViewManagement::UISettings;
        let _ = theme;
        if !window
            .state::<BackdropWindows>()
            .0
            .iter()
            .any(|name| name == window.label())
        {
            return 4;
        }
        if !UISettings::new()
            .and_then(|settings| settings.AdvancedEffectsEnabled())
            .unwrap_or(false)
        {
            return 1;
        }
    }
    0
}
#[tauri::command]
fn settings(app: AppHandle, tab: u8) {
    show(&app, "settings");
    hide(app.clone());
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.eval(if tab == 7 {
            "window.dispatchEvent(new Event('diagnose'))"
        } else if tab == 2 {
            "window.dispatchEvent(new Event('tracking'))"
        } else {
            "window.dispatchEvent(new Event('general'))"
        });
    }
}
#[tauri::command]
fn hide(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        dismiss(w);
    }
}
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0)
}
#[cfg(not(target_os = "macos"))]
fn place_panel(app: &AppHandle, rect: tauri::Rect) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    let scale = w.scale_factor().unwrap_or(1.0);
    let pos = rect.position.to_physical::<f64>(scale);
    let size = rect.size.to_physical::<f64>(scale);
    let cx = pos.x + size.width / 2.;
    let cy = pos.y + size.height / 2.;
    if let Ok(Some(m)) = app.monitor_from_point(cx, cy) {
        let area = m.work_area();
        let origin = area.position;
        let sz = area.size;
        if let Ok(ws) = w.outer_size() {
            let x = (cx as i32 - ws.width as i32 / 2).clamp(
                origin.x,
                origin.x + sz.width.saturating_sub(ws.width) as i32,
            );
            let y = if cy < (origin.y + sz.height as i32 / 2) as f64 {
                origin.y + 2
            } else {
                origin.y + sz.height.saturating_sub(ws.height) as i32 - 6
            };
            let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
        }
    }
}
fn turkish(prefs: &coffeewake_core::Preferences) -> bool {
    let system_tr = system_language();
    prefs.language == "tr" || (prefs.language == "system" && system_tr)
}
#[cfg(target_os = "macos")]
extern "C" {
    fn cw_install_notices();
    fn cw_notice(body: *const std::ffi::c_char, sound: i32) -> i32;
}

#[cfg(target_os = "macos")]
fn mac_notice(body: Option<&str>, sound: bool) -> Result<&'static str, String> {
    let text = body
        .map(std::ffi::CString::new)
        .transpose()
        .map_err(|e| e.to_string())?;
    // SAFETY: the native bridge copies the optional C string before returning.
    let code = unsafe {
        cw_notice(
            text.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            sound.into(),
        )
    };
    match code {
        0 => Ok("ready"),
        1 => Ok("undecided"),
        2 => Ok("denied"),
        3 => Ok("quiet"),
        5 => Ok("silent"),
        _ => Err("notification".into()),
    }
}

#[tauri::command]
async fn notification_status() -> Result<&'static str, String> {
    #[cfg(target_os = "macos")]
    return tauri::async_runtime::spawn_blocking(|| mac_notice(None, false))
        .await
        .map_err(|e| e.to_string())?;
    #[cfg(not(target_os = "macos"))]
    Ok("unknown")
}

#[cfg(not(target_os = "macos"))]
fn notify(app: &AppHandle, body: &str, _sound: bool) -> Result<&'static str, String> {
    use tauri_plugin_notification::NotificationExt;
    app.notification()
        .builder()
        .title("Coffeewake")
        .body(body)
        .show()
        .map_err(|e| e.to_string())?;
    Ok("submitted")
}
#[cfg(target_os = "macos")]
fn notify(_app: &AppHandle, body: &str, sound: bool) -> Result<&'static str, String> {
    mac_notice(Some(body), sound)
}
#[tauri::command]
async fn test_notice(app: AppHandle, tr: bool, sound: bool) -> Result<&'static str, String> {
    tauri::async_runtime::spawn_blocking(move || {
        notify(
            &app,
            if tr {
                "Bildirimler çalışıyor."
            } else {
                "Notifications are working."
            },
            sound,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}
fn messages(state: &State, last: [u32; 6]) -> Vec<&'static str> {
    let p = &state.prefs;
    if !p.notifications {
        return vec![];
    }
    let bodies = if turkish(p) {
        [
            "Coffeewake etkinleştirildi.",
            "Zamanlayıcı tamamlandı.",
            "Zamanlayıcının bitmesine 5 dakika kaldı.",
            if state.automatic_start {
                "Otomatik takip başladı."
            } else {
                "Tek seferlik takip başladı."
            },
            "Takip edilen tüm işlemler tamamlandı.",
            "Düşük pil nedeniyle Coffeewake durduruldu.",
        ]
    } else {
        [
            "Coffeewake enabled.",
            "Timer finished.",
            "Five minutes left on the timer.",
            if state.automatic_start {
                "Automatic tracking started."
            } else {
                "One-time tracking started."
            },
            "All tracked processes finished.",
            "Coffeewake stopped due to low battery.",
        ]
    };
    bodies
        .into_iter()
        .enumerate()
        .filter_map(|(i, msg)| (p.notices[i] && state.events[i] > last[i]).then_some(msg))
        .collect()
}
fn build_menu(app: &AppHandle, state: &State) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{CheckMenuItem, SubmenuBuilder};
    let prefs = &state.prefs;
    let tr = turkish(prefs);
    let t = |a: &'static str, b: &'static str| if tr { a } else { b };
    let status = if state.active {
        t("Sistem uyanık", "System awake")
    } else {
        t("Uyku serbest", "Sleep allowed")
    };
    let count = state.watched.len();
    let mut menu = MenuBuilder::new(app)
        .text(
            "status",
            format!(
                "{status} · {count} {}",
                t(
                    "aktif işlem",
                    if count == 1 {
                        "active process"
                    } else {
                        "active processes"
                    }
                )
            ),
        )
        .separator();
    for (id, label, value) in [
        (
            "toggle",
            t("Sistemi uyanık tut", "Keep system awake"),
            state.active,
        ),
        (
            "display",
            t("Ekranı açık tut", "Keep display awake"),
            prefs.display,
        ),
        (
            "automatic",
            t("Kalıcı uygulama takibi", "Persistent app tracking"),
            prefs.automatic,
        ),
    ] {
        if id == "display" && !state.active {
            continue;
        }
        menu = menu.item(&CheckMenuItem::with_id(
            app,
            id,
            label,
            true,
            value,
            None::<&str>,
        )?);
    }
    menu = menu.separator();
    for (i, m) in prefs.presets.iter().enumerate() {
        let label = if m % 60 == 0 {
            format!("{} {}", m / 60, if tr { "sa" } else { "h" })
        } else {
            format!("{} {}", m, if tr { "dk" } else { "min" })
        };
        menu = menu.text(format!("preset{i}"), label);
    }
    let mut tasks = SubmenuBuilder::new(
        app,
        format!("{} ({count})", t("Aktif işlemler", "Active processes")),
    );
    if count > 0 {
        let apps = coffeewake_core::applications();
        for pid in &state.watched {
            let name = apps
                .iter()
                .find(|(_, id, _)| id == pid)
                .and_then(|(path, _, _)| std::path::Path::new(path).file_name()?.to_str())
                .unwrap_or("PID")
                .replace('&', "&&");
            tasks = tasks.text(
                format!("unwatch{pid}"),
                format!("{name} · {pid} — {}", t("Takibi bırak", "Unwatch")),
            );
        }
        tasks = tasks.separator();
    }
    tasks = tasks.text("tracking", t("Takibi yönet…", "Manage tracking…"));
    menu.text("custom", t("Özel süre…", "Custom time…"))
        .separator()
        .item(&tasks.build()?)
        .separator()
        .text("settings", if tr { "Ayarlar…" } else { "Settings…" })
        .separator()
        .text("quit", if tr { "Çıkış…" } else { "Quit…" })
        .build()
}
#[tauri::command]
fn dependency_notices() -> &'static str {
    include_str!(concat!(env!("OUT_DIR"), "/notices.json"))
}
#[tauri::command]
fn recover_settings(app: AppHandle) -> Result<(), String> {
    coffeewake_core::recover_settings()?;
    refresh(&app);
    Ok(())
}
fn report_result(app: &AppHandle, result: Result<State, String>) {
    if let Err(message) = result {
        show(app, "main");
        if let Some(w) = app.get_webview_window("main") {
            let msg = serde_json::Value::String(message);
            let _ = w.eval(format!(
                "window.dispatchEvent(new CustomEvent('engine-error',{{detail:{msg}}}))"
            ));
        }
    }
}
fn tray_action(app: &AppHandle, action: Action, reveal: bool) {
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let result = request(action);
        if reveal && result.is_ok() {
            show(&handle, "main");
        }
        report_result(&handle, result);
        refresh(&handle);
    });
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--engine") {
        if let Err(e) = coffeewake_core::serve_desktop() {
            eprintln!("{e}")
        }
        return;
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            show(app, "main")
        }))
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .manage(keys::Keys::default())
        .plugin(keys::plugin())
        .invoke_handler(tauri::generate_handler![
            engine,
            diagnostics::diagnostics,
            diagnostics::painted,
            recover_settings,
            test_notice,
            notification_status,
            startup,
            system_language,
            releases::check_release,
            releases::project_link,
            dependency_notices,
            applications,
            installed_fonts,
            cli_setup::cli_setup,
            keys::recording,
            keys::bind,
            keys::registered,
            settings,
            hide,
            quit,
            accessibility
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                // SAFETY: Tauri setup runs on the AppKit main thread.
                unsafe { cw_install_notices() };
            }
            #[cfg(windows)]
            {
                let mut supported = Vec::new();
                for (label, window) in app.webview_windows() {
                    let effect = if label == "settings" {
                        window_vibrancy::apply_mica(&window, None)
                            .or_else(|_| window_vibrancy::apply_acrylic(&window, None))
                    } else {
                        window_vibrancy::apply_acrylic(&window, None)
                    };
                    match effect {
                        Ok(()) => supported.push(label),
                        Err(e) => eprintln!("Backdrop unavailable for {label}: {e}"),
                    }
                }
                app.manage(BackdropWindows(supported));
            }
            std::thread::spawn(|| loop {
                diagnostics::prune();
                std::thread::sleep(std::time::Duration::from_secs(3600));
            });
            let initial = request(Action::Status).unwrap_or_default();
            let menu = build_menu(app.handle(), &initial)?;
            let mut events = initial.events;
            let mut engine_pid = initial.engine_pid;
            let mut snapshot = (initial.active, initial.watched);
            let prefs = initial.prefs;
            let toggle_click =
                std::sync::Arc::new(std::sync::atomic::AtomicBool::new(prefs.click_toggle));
            let click = toggle_click.clone();
            keys::install(app.handle(), &prefs);
            let (tx, rx) = std::sync::mpsc::sync_channel::<()>(1);
            app.manage(tx);
            let image = icon(0)?;
            let tray = (if cfg!(target_os = "macos") {
                TrayIconBuilder::new().icon_templated(image)
            } else {
                TrayIconBuilder::new().icon(image)
            })
            .tooltip("Coffeewake")
            .menu(&menu)
            .show_menu_on_left_click(false)
            .on_menu_event(|app, e| {
                match e.id().as_ref() {
                    "status" => show(app, "main"),
                    "tracking" => settings(app.clone(), 2),
                    "custom" => {
                        show(app, "main");
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.eval("window.dispatchEvent(new Event('custom-time'))");
                        }
                    }
                    "automatic" => return tray_action(app, Action::ToggleAutomatic, false),
                    id if id.starts_with("unwatch") => {
                        if let Ok(pid) = id[7..].parse() {
                            return tray_action(app, Action::Unwatch { pid }, false);
                        }
                    }
                    "settings" => settings(app.clone(), 0),
                    "display" => return tray_action(app, Action::ToggleDisplay, true),
                    id if id.starts_with("preset") => {
                        if let Ok(index) = id[6..].parse() {
                            return tray_action(app, Action::Preset { index }, true);
                        }
                    }
                    "toggle" => return tray_action(app, Action::Toggle, true),
                    "quit" => {
                        show(app, "main");
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.eval("window.dispatchEvent(new Event('quit-request'))");
                        }
                    }
                    _ => (),
                }
                refresh(app);
            })
            .on_tray_icon_event(move |tray, e| {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    rect,
                    ..
                } = e
                {
                    let app = tray.app_handle();
                    if click.load(std::sync::atomic::Ordering::Relaxed) {
                        tray_action(app, Action::Toggle, false);
                        return;
                    }
                    if let Some(w) = app.get_webview_window("main") {
                        #[cfg(target_os = "macos")]
                        {
                            let _ = rect;
                            diagnostics::opening("main");
                            present(w, 1);
                        }
                        #[cfg(not(target_os = "macos"))]
                        {
                            if w.is_visible().unwrap_or(false) {
                                hide(app.clone());
                                return;
                            }
                            place_panel(app, rect);
                            show(app, "main");
                        }
                    }
                }
            })
            .build(app)?;
            if !prefs.tray_visible {
                tray.set_visible(false)?;
            }
            let mut visible = prefs.tray_visible;
            releases::monitor(app.handle().clone());
            let menu_tray = tray.clone();
            // Only raise the warning once per low-battery episode, even with both views hidden.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut warning = false;
                let mut current = prefs;
                let mut shown = 0;
                #[cfg(target_os = "macos")]
                let mut last_title = None;
                loop {
                    let scan = current.scan_enabled();
                    if let Ok(state) = request(if scan { Action::Scan } else { Action::Status }) {
                        if visible != state.prefs.tray_visible
                            && menu_tray.set_visible(state.prefs.tray_visible).is_ok()
                        {
                            visible = state.prefs.tray_visible;
                        }
                        let next = indicator(&state);
                        if next != shown {
                            if let Ok(img) = icon(next) {
                                #[cfg(target_os = "macos")]
                                let updated = menu_tray.set_icon_templated(Some(img));
                                #[cfg(not(target_os = "macos"))]
                                let updated = menu_tray.set_icon(Some(img));
                                if updated.is_ok() {
                                    shown = next
                                }
                            }
                        }
                        if state.engine_pid != engine_pid {
                            events = [0; 6];
                            engine_pid = state.engine_pid;
                        }
                        for body in messages(&state, events) {
                            let app = handle.clone();
                            let sound = state.prefs.notification_sound;
                            tauri::async_runtime::spawn_blocking(move || {
                                if let Err(err) = notify(&app, body, sound) {
                                    diagnostics::record(4001);
                                    eprintln!("Notification failed: {err}")
                                }
                            });
                        }
                        events = state.events;
                        toggle_click.store(
                            state.prefs.click_toggle,
                            std::sync::atomic::Ordering::Relaxed,
                        );
                        #[cfg(target_os = "macos")]
                        {
                            let title =
                                tray_seconds(&state).map(|s| format!("{}:{:02}", s / 60, s % 60));
                            if title != last_title {
                                let _ = menu_tray.set_title(title.as_deref());
                                last_title = title
                            }
                        }
                        if snapshot.0 != state.active
                            || snapshot.1 != state.watched
                            || current.display != state.prefs.display
                            || current.automatic != state.prefs.automatic
                            || current.language != state.prefs.language
                            || current.presets != state.prefs.presets
                        {
                            if let Ok(menu) = build_menu(&handle, &state) {
                                if menu_tray.set_menu(Some(menu)).is_ok() {
                                    snapshot = (state.active, state.watched.clone())
                                }
                            }
                        }
                        if state.warning.is_some() && !warning {
                            show(&handle, "main");
                        }
                        warning = state.warning.is_some();
                        current = state.prefs;
                    }
                    let _ = rx.recv_timeout(std::time::Duration::from_millis(950));
                }
            });
            // Give the status item time to receive its final menu bar position.
            tauri::async_runtime::spawn_blocking(move || {
                std::thread::sleep(std::time::Duration::from_millis(200));
                #[cfg(not(target_os = "macos"))]
                if let Ok(Some(rect)) = tray.rect() {
                    place_panel(tray.app_handle(), rect);
                }
                show(tray.app_handle(), "main");
            });
            Ok(())
        })
        .on_window_event(|w, e| {
            #[cfg(not(target_os = "macos"))]
            if w.label() == "main" && matches!(e, tauri::WindowEvent::Focused(false)) {
                if let Some(view) = w.get_webview_window("main") {
                    dismiss(view);
                }
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                if let Some(view) = w.get_webview_window(w.label()) {
                    dismiss(view);
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("Coffeewake failed to start")
        .run(|_app, _event| {
            #[cfg(target_os = "macos")]
            if matches!(_event, tauri::RunEvent::Reopen { .. }) {
                show(_app, "main");
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tray_uses_the_earliest_limit_and_respects_visibility() {
        let mut s = State {
            active: true,
            manual: true,
            remaining: Some(10800),
            limit_remaining: Some(3600),
            ..Default::default()
        };
        s.prefs.tray_time = true;
        assert_eq!(tray_seconds(&s), Some(3600));
        s.remaining = Some(900);
        assert_eq!(tray_seconds(&s), Some(900));
        s.prefs.tray_visible = false;
        assert_eq!(tray_seconds(&s), None);
    }

    #[test]
    fn tracking_notification_uses_start_origin() {
        let mut state = State::default();
        state.prefs.language = "en".into();
        state.prefs.notices[3] = true;
        state.events[3] = 1;
        assert_eq!(messages(&state, [0; 6]), ["One-time tracking started."]);
        state.automatic_start = true;
        assert_eq!(messages(&state, [0; 6]), ["Automatic tracking started."]);
    }

    #[test]
    fn notifications_respect_preferences_and_do_not_repeat() {
        let mut state: State = serde_json::from_str(
            r#"{"active":false,"manual":false,"watched":[],"prefs":{"language":"en"}}"#,
        )
        .unwrap();
        state.events = [1; 6];
        assert_eq!(
            messages(&state, [0; 6]),
            [
                "Timer finished.",
                "All tracked processes finished.",
                "Coffeewake stopped due to low battery."
            ]
        );
        assert!(messages(&state, state.events).is_empty());
        state.prefs.notifications = false;
        assert!(messages(&state, [0; 6]).is_empty());
        state.prefs.notifications = true;
        state.prefs.language = "tr".into();
        state.prefs.notices = [true; 7];
        assert_eq!(messages(&state, [0; 6]).len(), 6);
    }
    #[test]
    #[ignore = "requires desktop fonts"]
    fn local_font_inventory() {
        let names = font_families().unwrap();
        assert!(!names.is_empty());
        println!("{} visible families", names.len());
        assert!(names
            .windows(2)
            .all(|pair| pair[0].to_lowercase() <= pair[1].to_lowercase()));
    }
    #[test]
    fn locales() {
        assert!(is_turkish("tr-TR") && is_turkish("TR_tr"));
        assert!(!is_turkish("en-US") && !is_turkish("fr"));
    }
    #[test]
    fn tray_states() {
        let mut s: State =
            serde_json::from_str(r#"{"active":false,"manual":false,"watched":[],"prefs":{}}"#)
                .unwrap();
        assert_eq!(indicator(&s), 0);
        s.active = true;
        s.manual = true;
        assert_eq!(indicator(&s), 1);
        s.watched.push(123);
        assert_eq!(indicator(&s), 3);
        s.remaining = Some(10);
        assert_eq!(indicator(&s), 2);
        s.warning = Some(45);
        assert_eq!(indicator(&s), 4);
        for i in 1..5 {
            assert_ne!(icon(i).unwrap().rgba(), icon(i - 1).unwrap().rgba())
        }
    }
}
