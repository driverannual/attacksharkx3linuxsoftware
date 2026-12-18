use std::fs;
use std::path::PathBuf;

const APP_ID: &str = "io.github.driverannual.attacksharkx3linuxsoftware";

fn autostart_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("autostart").join(format!("{APP_ID}.desktop")))
}

fn exec_command() -> String {
    let bin = std::env::var("APPIMAGE")
        .ok()
        .filter(|p| !p.is_empty())
        .or_else(|| {
            std::env::current_exe()
                .ok()
                .map(|p| p.to_string_lossy().into_owned())
        })
        .unwrap_or_else(|| "attack-shark-x3-gui".to_string());
    format!("\"{}\" --hidden", bin.replace('"', "\\\""))
}

pub fn is_enabled() -> bool {
    autostart_path().is_some_and(|p| p.is_file())
}

pub fn set_enabled(enabled: bool) -> std::io::Result<()> {
    let Some(path) = autostart_path() else {
        return Ok(());
    };
    if !enabled {
        return match fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=Attack Shark X3\nComment=Attack Shark X3 mouse configuration and battery tray\nExec={}\nIcon={APP_ID}\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
        exec_command()
    );
    fs::write(path, entry)
}
