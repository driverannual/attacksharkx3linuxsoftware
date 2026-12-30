use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use x3_core::{AppConfig, AppTheme, X3Device};

use crate::i18n::Lang;
use crate::state::DeviceSnapshot;
use crate::tray::{TrayCommand, TrayController};

enum IpcMsg {
    Sync(Option<bool>),
    Quit,
}

fn socket_path() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(std::env::temp_dir);
    base.join("attack-shark-x3-tray.sock")
}

fn self_executable() -> PathBuf {
    std::env::var("APPIMAGE")
        .ok()
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .unwrap_or_else(|| PathBuf::from("attack-shark-x3-gui"))
}

pub fn is_running() -> bool {
    UnixStream::connect(socket_path()).is_ok()
}

fn send_ipc(line: &str) -> bool {
    let Ok(mut stream) = UnixStream::connect(socket_path()) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
    stream.write_all(line.as_bytes()).is_ok()
}

pub fn notify_sync(system_is_dark: Option<bool>) {
    let msg = match system_is_dark {
        Some(true) => "SYNC dark\n",
        Some(false) => "SYNC light\n",
        None => "SYNC\n",
    };
    let _ = send_ipc(msg);
}

pub fn request_quit() {
    let _ = send_ipc("QUIT\n");
}

pub fn ensure_running(system_is_dark: Option<bool>) {
    if is_running() {
        notify_sync(system_is_dark);
        return;
    }
    let mut cmd = Command::new(self_executable());
    cmd.arg("--tray")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(dark) = system_is_dark {
        cmd.env("X3_SYSTEM_DARK", if dark { "1" } else { "0" });
    }
    let _ = cmd.spawn();
}

fn detect_system_dark() -> bool {
    if let Ok(val) = std::env::var("X3_SYSTEM_DARK") {
        return val != "0";
    }
    if let Ok(theme) = std::env::var("GTK_THEME") {
        let lower = theme.to_ascii_lowercase();
        if lower.contains("light") {
            return false;
        }
        if lower.contains("dark") {
            return true;
        }
    }
    let cfg_dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    if let Some(cfg_dir) = cfg_dir {
        if let Ok(raw) = fs::read_to_string(cfg_dir.join("kdeglobals")) {
            for line in raw.lines() {
                if let Some(val) = line.strip_prefix("ColorScheme=") {
                    let lower = val.to_ascii_lowercase();
                    if lower.contains("light") {
                        return false;
                    }
                    if lower.contains("dark") {
                        return true;
                    }
                }
            }
        }
    }
    true
}

fn resolve_use_dark_icon(theme: AppTheme, system_is_dark: bool) -> bool {
    let dark_panel = match theme {
        AppTheme::Dark => true,
        AppTheme::Light => false,
        AppTheme::System => system_is_dark,
    };
    !dark_panel
}

fn device_snapshot(dev: &Arc<Mutex<Option<X3Device>>>, fallback: &DeviceSnapshot) -> DeviceSnapshot {
    let Ok(mut guard) = dev.try_lock() else {
        return fallback.clone();
    };
    match guard.as_ref() {
        Some(d) => {
            let live = d.live_state();
            if live.disconnected {
                *guard = None;
                return DeviceSnapshot::default();
            }
            DeviceSnapshot {
                connected: true,
                mode: Some(d.mode()),
                battery_percent: live.battery_percent,
                awake: live.awake && !live.is_heartbeat_stale(),
                charging: live.charging,
            }
        }
        None => DeviceSnapshot::default(),
    }
}

fn spawn_gui_window(token: Option<String>, is_charging: bool, child_slot: &mut Option<Child>) {
    if let Some(ref mut ch) = child_slot {
        if let Ok(Some(_)) = ch.try_wait() {
            *child_slot = None;
        }
    }

    let mut cmd = Command::new(self_executable());
    cmd.arg("--window")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if is_charging {
        cmd.env("X3_INITIAL_CHARGING", "1");
    }
    if let Some(tok) = token.filter(|t| !t.is_empty()) {
        cmd.env("XDG_ACTIVATION_TOKEN", &tok);
        cmd.env("DESKTOP_STARTUP_ID", &tok);
    }
    if let Ok(mut ch) = cmd.spawn() {
        if child_slot.is_none() {
            *child_slot = Some(ch);
        } else {
            thread::spawn(move || {
                let _ = ch.wait();
            });
        }
    }
}

pub fn run() {
    let sock = socket_path();
    if UnixStream::connect(&sock).is_ok() {
        return;
    }
    let _ = fs::remove_file(&sock);
    let listener = match UnixListener::bind(&sock) {
        Ok(l) => l,
        Err(_) => return,
    };

    let (ipc_tx, ipc_rx) = mpsc::channel::<IpcMsg>();
    thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let mut reader = BufReader::new(conn);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() {
                let trimmed = line.trim();
                if trimmed == "QUIT" {
                    let _ = ipc_tx.send(IpcMsg::Quit);
                    break;
                } else if trimmed == "SYNC dark" {
                    let _ = ipc_tx.send(IpcMsg::Sync(Some(true)));
                } else if trimmed == "SYNC light" {
                    let _ = ipc_tx.send(IpcMsg::Sync(Some(false)));
                } else if trimmed.starts_with("SYNC") {
                    let _ = ipc_tx.send(IpcMsg::Sync(None));
                }
            }
        }
    });

    let mut cfg = AppConfig::load_default().unwrap_or_default();
    let mut system_is_dark = detect_system_dark();
    let mut lang = Lang::resolve(cfg.app_settings.language);
    let device: Arc<Mutex<Option<X3Device>>> = Arc::new(Mutex::new(X3Device::open().ok()));
    let mut last_snap = device_snapshot(&device, &DeviceSnapshot::default());

    let (tray_tx, tray_rx) = mpsc::channel::<TrayCommand>();
    let profile_names: Vec<String> = cfg.profiles.iter().map(|p| p.name.clone()).collect();
    let mut tray = TrayController::spawn(
        tray_tx,
        &last_snap,
        resolve_use_dark_icon(cfg.app_settings.theme, system_is_dark),
        lang,
        profile_names,
        cfg.active_profile_index,
    );

    let mut gui_child: Option<Child> = None;
    let mut last_poll = Instant::now();
    let mut reconnect_ticks = 0u8;

    loop {
        while let Ok(msg) = ipc_rx.try_recv() {
            match msg {
                IpcMsg::Sync(dark_override) => {
                    if let Some(d) = dark_override {
                        system_is_dark = d;
                    }
                    if let Ok(reloaded) = AppConfig::load_default() {
                        cfg = reloaded;
                        lang = Lang::resolve(cfg.app_settings.language);
                        let names: Vec<String> =
                            cfg.profiles.iter().map(|p| p.name.clone()).collect();
                        tray.update_profiles(names, cfg.active_profile_index, lang);
                        tray.set_use_dark_icon(resolve_use_dark_icon(
                            cfg.app_settings.theme,
                            system_is_dark,
                        ));
                        last_snap = device_snapshot(&device, &last_snap);
                        tray.update_telemetry(&last_snap, lang);
                    }
                }
                IpcMsg::Quit => {
                    tray.shutdown();
                    let _ = fs::remove_file(&sock);
                    return;
                }
            }
        }

        while let Ok(cmd) = tray_rx.try_recv() {
            match cmd {
                TrayCommand::ShowWindow(token) => {
                    spawn_gui_window(token, last_snap.charging, &mut gui_child);
                }
                TrayCommand::SelectProfile(idx) => {
                    if let Ok(reloaded) = AppConfig::load_default() {
                        cfg = reloaded;
                    }
                    if cfg.select_profile(idx) {
                        let _ = cfg.save_default();
                        let names: Vec<String> =
                            cfg.profiles.iter().map(|p| p.name.clone()).collect();
                        tray.update_profiles(names, cfg.active_profile_index, lang);

                        let profile = cfg.active_profile().clone();
                        let macros_vec = cfg.macros.clone();
                        let dev_arc = Arc::clone(&device);
                        thread::spawn(move || {
                            let guard = dev_arc.lock().unwrap();
                            if let Some(dev) = guard.as_ref() {
                                let _ = dev.apply_profile(&profile, &macros_vec, true);
                            }
                        });
                    }
                }
                TrayCommand::Quit => {
                    if let Some(mut ch) = gui_child.take() {
                        let _ = ch.kill();
                        let _ = ch.wait();
                    }
                    tray.shutdown();
                    let _ = fs::remove_file(&sock);
                    return;
                }
            }
        }

        if let Some(ref mut ch) = gui_child {
            if let Ok(Some(_)) = ch.try_wait() {
                gui_child = None;
            }
        }

        if last_poll.elapsed() >= Duration::from_secs(1) {
            last_poll = Instant::now();
            let mut snap = device_snapshot(&device, &last_snap);
            if !snap.connected {
                reconnect_ticks = reconnect_ticks.wrapping_add(1);
                if reconnect_ticks >= 3 {
                    reconnect_ticks = 0;
                    if let Ok(dev) = X3Device::open() {
                        if let Ok(mut guard) = device.try_lock() {
                            *guard = Some(dev);
                        }
                        snap = device_snapshot(&device, &snap);
                    }
                }
            } else {
                reconnect_ticks = 0;
            }
            last_snap = snap;
            tray.update_telemetry(&last_snap, lang);
        }

        thread::sleep(Duration::from_millis(80));
    }
}
