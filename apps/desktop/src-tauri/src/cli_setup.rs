//! Install the bundled console programs without executing anything found on PATH.
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
#[cfg(cli_bundled)]
const PROGRAMS: [(&str, &[u8]); 2] = [
    ("coffeewake", include_bytes!(env!("CW_LONG"))),
    ("cw", include_bytes!(env!("CW_SHORT"))),
];
#[cfg(not(cli_bundled))]
const PROGRAMS: [(&str, &[u8]); 2] = [("coffeewake", &[]), ("cw", &[])];

fn matches_file(path: &Path, bytes: &[u8]) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o111 == 0 {
            return false;
        }
    }
    !bytes.is_empty()
        && meta.is_file()
        && meta.len() == bytes.len() as u64
        && fs::read(path).is_ok_and(|data| data == bytes)
}
fn occupied(p: &Path) -> bool {
    !matches!(fs::symlink_metadata(p),Err(e) if e.kind()==io::ErrorKind::NotFound)
}
fn digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    let mut hex = String::with_capacity(64);
    for b in Sha256::digest(bytes) {
        write!(hex, "{b:02x}").unwrap();
    }
    hex
}
fn receipt(dest: &Path) -> PathBuf {
    dest.with_extension("coffeewake-sha256")
}
fn owned(dest: &Path) -> bool {
    if !fs::symlink_metadata(dest).is_ok_and(|m| m.is_file() && m.len() < 128 * 1024 * 1024) {
        return false;
    }
    let Ok(data) = fs::read(dest) else {
        return false;
    };
    let actual = digest(&data);
    // First local 0.1.0 bundles predate install receipts.
    let legacy = match (env::consts::OS, dest.file_stem().and_then(|s| s.to_str())) {
        ("macos", Some("cw")) => "ff1da8387df15b3abda344d3bf74541bff1d1a0d09c2542c6e723f533965959c",
        ("macos", Some("coffeewake")) => {
            "8e1768a92950e3fdd722ee0e83b600417b3fba99d387a226e1c2dcaeacf26832"
        }
        ("windows", Some("cw")) => {
            "fa48714373ed5e2c296b09c3a11bb18b3072224dfb3964e4ae25ff99ee40d37e"
        }
        ("windows", Some("coffeewake")) => {
            "3852ae073f422c64812ebbb0f3b7ffb76e3efdb2bba38295a463a11ba038762c"
        }
        _ => "",
    };
    actual == legacy || fs::read_to_string(receipt(dest)).is_ok_and(|s| s == actual)
}
fn install_file(dest: &Path, bytes: &[u8]) -> io::Result<()> {
    write_program(dest, bytes, false)
}
fn write_program(dest: &Path, bytes: &[u8], update: bool) -> io::Result<()> {
    let dir = dest.parent().unwrap();
    fs::create_dir_all(dir)?;
    let mut f = tempfile::NamedTempFile::new_in(dir)?;
    f.write_all(bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        f.as_file()
            .set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    f.as_file().sync_all()?;
    if update {
        if !owned(dest) {
            return Err(io::Error::other("CLI changed during update"));
        }
        f.persist(dest).map_err(|e| e.error)?;
    } else {
        f.persist_noclobber(dest).map_err(|e| e.error)?;
    }
    let mut record = tempfile::NamedTempFile::new_in(dir)?;
    record.write_all(digest(bytes).as_bytes())?;
    record.persist(receipt(dest)).map_err(|e| e.error)?;
    Ok(())
}
fn inspect(
    dir: &Path,
    paths: &[PathBuf],
    name: &str,
    bytes: &[u8],
    install: bool,
) -> io::Result<Value> {
    let dest = dir.join(format!("{name}{}", env::consts::EXE_SUFFIX));
    let candidates = if cfg!(windows) {
        vec![".exe", ".com", ".bat", ".cmd", ".ps1"]
    } else {
        vec![""]
    };
    let found = paths
        .iter()
        .flat_map(|p| {
            candidates
                .iter()
                .map(move |ext| p.join(format!("{name}{ext}")))
        })
        .find(|p| occupied(p));
    // Finder may omit package-manager directories from its PATH. A name there
    // is reserved, but never report it as reachable from the current PATH.
    #[cfg(unix)]
    let reserved = [
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ]
    .into_iter()
    .map(|p| p.join(name))
    .find(|p| occupied(p));
    #[cfg(windows)]
    let reserved: Option<PathBuf> = None;
    let local = occupied(&dest);
    if local
        && !bytes.is_empty()
        && found.as_ref().is_none_or(|p| p == &dest)
        && !matches_file(&dest, bytes)
        && owned(&dest)
    {
        return Ok(json!({"name":name,"state":"update","path":dest.to_string_lossy()}));
    }
    let (state, location) = if let Some(path) = found {
        (
            if matches_file(&path, bytes) {
                "ready"
            } else {
                "conflict"
            },
            path,
        )
    } else if local {
        (
            if matches_file(&dest, bytes) {
                "installed"
            } else {
                "conflict"
            },
            dest,
        )
    } else if let Some(path) = reserved {
        ("conflict", path)
    } else if bytes.is_empty() {
        ("unavailable", dest)
    } else if install {
        install_file(&dest, bytes)?;
        return inspect(dir, paths, name, bytes, false);
    } else {
        ("missing", dest)
    };
    Ok(json!({"name":name,"state":state,"path":location.to_string_lossy()}))
}

#[cfg(unix)]
fn profile(home: &Path, shell: &str) -> Option<PathBuf> {
    match Path::new(shell).file_name()?.to_str()? {
        "zsh" => Some(home.join(".zshrc")),
        "bash" => [".bash_profile", ".bash_login", ".profile"]
            .into_iter()
            .map(|name| home.join(name))
            .find(|path| path.exists())
            .or_else(|| Some(home.join(".bash_profile"))),
        _ => None,
    }
}
#[cfg(unix)]
fn configure(profile: &Path, dir: &Path, write: bool) -> io::Result<bool> {
    use std::os::unix::fs::OpenOptionsExt;
    if occupied(profile) && !fs::symlink_metadata(profile)?.is_file() {
        return Err(io::Error::other("Not a regular shell profile"));
    }
    let raw = dir
        .to_str()
        .ok_or_else(|| io::Error::other("Invalid PATH"))?;
    if raw.contains([':', '\n', '\r']) {
        return Err(io::Error::other("Invalid PATH"));
    }
    let quoted = raw.replace(char::from(39), r#"'\''"#);
    let line = format!("export PATH=\"$PATH\":'{quoted}' # Coffeewake CLI");
    let old = match fs::read_to_string(profile) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    if old.lines().any(|s| s == line) {
        return Ok(true);
    }
    if !write {
        return Ok(false);
    }
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(profile)?;
    file.write_all(format!("\n{line}\n").as_bytes())?;
    Ok(true)
}

#[cfg(windows)]
fn user_path(dir: &Path, write: bool) -> io::Result<bool> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
    };
    use winreg::{
        enums::*,
        types::{FromRegValue, ToRegValue},
        RegKey,
    };
    let key = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(
        "Environment",
        if write {
            KEY_READ | KEY_SET_VALUE
        } else {
            KEY_READ
        },
    )?;
    let (old, kind) = match key.get_raw_value("Path") {
        Ok(v) if matches!(v.vtype, REG_SZ | REG_EXPAND_SZ) => {
            (String::from_reg_value(&v)?, v.vtype)
        }
        Ok(_) => return Err(io::Error::other("Unexpected PATH type")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => (String::new(), REG_EXPAND_SZ),
        Err(e) => return Err(e),
    };
    let path = dir.to_string_lossy();
    if path.contains(';') {
        return Err(io::Error::other("Invalid PATH"));
    }
    if old.split(';').any(|p| p.eq_ignore_ascii_case(&path)) {
        return Ok(true);
    }
    if !write {
        return Ok(false);
    }
    let sep = if old.is_empty() || old.ends_with(';') {
        ""
    } else {
        ";"
    };
    let updated = format!("{old}{sep}{path}");
    let mut value = updated.to_reg_value();
    value.vtype = kind;
    key.set_raw_value("Path", &value)?;
    let label: Vec<u16> = "Environment".encode_utf16().chain([0]).collect();
    // SAFETY: the nul-terminated string lives through the synchronous broadcast.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            label.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            1000,
            std::ptr::null_mut(),
        );
    }
    Ok(true)
}

fn setup(operation: &str) -> io::Result<Value> {
    let dir = dirs::data_local_dir()
        .ok_or_else(|| io::Error::other("No local data directory"))?
        .join("Coffeewake")
        .join("bin");
    let paths: Vec<_> = env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .collect();
    let commands = PROGRAMS
        .into_iter()
        .map(|(name, bytes)| {
            let result = inspect(&dir, &paths, name, bytes, operation == "install")?;
            if operation == "update" && result["state"] == "update" {
                write_program(
                    &dir.join(format!("{name}{}", env::consts::EXE_SUFFIX)),
                    bytes,
                    true,
                )?;
                return inspect(&dir, &paths, name, bytes, false);
            }
            Ok(result)
        })
        .collect::<io::Result<Vec<_>>>()?;
    let link = operation == "path" && commands.iter().any(|c| c["state"] == "installed");
    #[cfg(unix)]
    let (target, configured) = {
        let home = dirs::home_dir().ok_or_else(|| io::Error::other("No home directory"))?;
        let shell = env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
        let file = if shell.ends_with("/zsh") {
            let dotdir = env::var_os("ZDOTDIR")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .unwrap_or(home);
            profile(&dotdir, &shell)
        } else {
            profile(&home, &shell)
        };
        match file {
            Some(f) => match configure(&f, &dir, link) {
                Ok(done) => (Some(f.to_string_lossy().into_owned()), done),
                Err(e) if link => return Err(e),
                Err(_) => (None, false),
            },
            None => (None, false),
        }
    };
    #[cfg(windows)]
    let (target, configured) = (Some("HKCU\\Environment\\Path"), user_path(&dir, link)?);
    Ok(
        json!({"dir":dir.to_string_lossy(),"commands":commands,"target":target,"configured":configured}),
    )
}

#[tauri::command]
pub async fn cli_setup(window: tauri::WebviewWindow, operation: String) -> Result<Value, String> {
    if window.label() != "settings"
        || !matches!(operation.as_str(), "status" | "install" | "update" | "path")
    {
        return Err("Invalid request".into());
    }
    tauri::async_runtime::spawn_blocking(move || setup(&operation).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_only_unchanged_managed_files() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path();
        let dest = dir.join(format!("cw{}", env::consts::EXE_SUFFIX));
        install_file(&dest, b"old").unwrap();
        assert_eq!(
            inspect(dir, &[], "cw", b"new", false).unwrap()["state"],
            "update"
        );
        write_program(&dest, b"new", true).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"new");
        fs::write(&dest, b"foreign").unwrap();
        assert!(write_program(&dest, b"another", true).is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"foreign");
    }
    #[test]
    fn conflict_does_not_touch_other_commands() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("bin");
        let file = tmp.path().join(format!("cw{}", env::consts::EXE_SUFFIX));
        fs::write(&file, b"other program").unwrap();
        let paths = [tmp.path().to_owned()];
        assert_eq!(
            inspect(&dir, &paths, "cw", b"app", true).unwrap()["state"],
            "conflict"
        );
        assert_eq!(fs::read(&file).unwrap(), b"other program");
        assert!(!dir.exists());
        assert!(install_file(&file, b"new").is_err());
        assert_eq!(fs::read(&file).unwrap(), b"other program");
        assert_eq!(
            inspect(&dir, &paths, "coffeewake", b"app", true).unwrap()["state"],
            "installed"
        );
    }

    #[cfg(cli_bundled)]
    #[test]
    fn packaged_cli_runs_independently() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Test user's files/bin");
        for (name, bytes) in PROGRAMS {
            assert_eq!(
                inspect(&dir, &[], name, bytes, false).unwrap()["state"],
                "missing"
            );
            assert!(!dir
                .join(format!("{name}{}", env::consts::EXE_SUFFIX))
                .exists());
            let status = inspect(&dir, &[], name, bytes, true).unwrap();
            assert_eq!(status["state"], "installed");
            assert_eq!(
                inspect(&dir, std::slice::from_ref(&dir), name, bytes, true).unwrap()["state"],
                "ready"
            );
            let out = std::process::Command::new(status["path"].as_str().unwrap())
                .arg("version")
                .output()
                .unwrap();
            assert!(out.status.success());
            assert_eq!(
                String::from_utf8(out.stdout).unwrap().trim(),
                concat!("Coffeewake ", env!("CARGO_PKG_VERSION"))
            );
        }
    }
    #[cfg(unix)]
    #[test]
    fn shell_entry_is_append_only_quoted_and_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let profile = profile(tmp.path(), "/bin/zsh").unwrap();
        let dir = tmp
            .path()
            .join("User's Library/Application Support/Coffeewake/bin");
        fs::write(&profile, "# existing").unwrap();
        assert!(!configure(&profile, &dir, false).unwrap());
        assert_eq!(fs::read_to_string(&profile).unwrap(), "# existing");
        assert!(configure(&profile, &dir, true).unwrap());
        assert!(configure(&profile, &dir, true).unwrap());
        let text = fs::read_to_string(&profile).unwrap();
        assert!(text.starts_with("# existing\n"));
        assert_eq!(text.matches("# Coffeewake CLI").count(), 1);
        let out = std::process::Command::new("/bin/sh")
            .env("PATH", "/usr/bin")
            .args(["-c", r#". "$1"; printf '%s' "$PATH""#, "sh"])
            .arg(&profile)
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8(out.stdout).unwrap(),
            format!("/usr/bin:{}", dir.display())
        );
    }
}
