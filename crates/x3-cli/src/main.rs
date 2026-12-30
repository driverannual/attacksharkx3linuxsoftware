use std::process::ExitCode;
use std::time::Duration;

use clap::{Parser, Subcommand};
use x3_core::{
    discover_devices, AppConfig, ButtonAction, ConnectionMode, DpiStage, LiftOffDistance,
    MouseProfile, PhysicalButton, PollingRate, Rgb, X3Device,
};

#[derive(Parser)]
#[command(
    name = "attack-shark-x3-cli",
    version,
    about = "Linux CLI driver for the Attack Shark X3 mouse"
)]
struct Cli {
    #[arg(long, global = true, help = "Force a specific transport (wired or wireless)")]
    mode: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Show detected Attack Shark X3 devices and current saved profile settings")]
    Status,

    #[command(about = "Read live wireless battery percentage")]
    Battery {
        #[arg(long, default_value_t = 6, help = "Seconds to wait for a 2.4 GHz battery heartbeat")]
        timeout: u64,
        #[arg(long, help = "Print only the numeric percentage")]
        raw: bool,
    },

    #[command(about = "Configure DPI stages or switch the active DPI stage")]
    Dpi {
        #[arg(long, help = "1-based DPI stage index (1..=8)")]
        stage: usize,
        #[arg(long, help = "Set DPI value in 50-DPI steps (50..=26000)")]
        value: Option<u16>,
        #[arg(long, help = "Set stage LED indicator color as #RRGGBB")]
        color: Option<String>,
        #[arg(long, help = "Enable or disable this DPI stage (true/false)")]
        enabled: Option<bool>,
        #[arg(long, help = "Switch the mouse to this stage immediately")]
        activate: bool,
    },

    #[command(about = "Set USB / 2.4 GHz polling rate (125, 250, 500, or 1000 Hz)")]
    Polling {
        hz: u16,
    },

    #[command(about = "Configure sensor features (LOD, Motion Sync, Ripple Control, Angle Snapping)")]
    Sensor {
        #[arg(long, help = "Lift-off distance in mm (1 or 2)")]
        lod: Option<u8>,
        #[arg(long, help = "Motion Sync (true or false)")]
        motion_sync: Option<bool>,
        #[arg(long, help = "Ripple Control (true or false)")]
        ripple: Option<bool>,
        #[arg(long, help = "Angle Snapping (true or false)")]
        angle_snap: Option<bool>,
    },

    #[command(about = "Set button key debounce time in milliseconds (4..=50 ms, 2 ms steps)")]
    Debounce {
        ms: u8,
    },

    #[command(about = "Set wireless sleep and deep sleep timers")]
    Sleep {
        #[arg(long, help = "Light sleep timeout in minutes (0.5..=30.0, 0.5-min steps)")]
        sleep_min: Option<f32>,
        #[arg(long, help = "Deep sleep timeout in minutes (1..=60)")]
        deep_sleep_min: Option<u8>,
    },

    #[command(about = "Remap a physical mouse button")]
    Button {
        #[arg(help = "Button name: left, right, middle, forward, back, dpi, scroll-up, scroll-down")]
        button: String,
        #[arg(help = "Action: left, right, middle, forward, back, double-click, fire, dpi-cycle, dpi-up, dpi-down, play-pause, mute, volume-up, volume-down, disabled, shortcut:ctrl+c, macro:MyMacro")]
        action: String,
    },

    #[command(about = "Push the active saved profile to the mouse")]
    Apply {
        #[arg(long, help = "Send Report 0x0C sync preamble before applying all packets")]
        full: bool,
    },

    #[command(about = "Reset active profile to Attack Shark X3 factory defaults and apply to mouse")]
    Reset,
}

fn open_device(mode: Option<&str>) -> x3_core::Result<X3Device> {
    match mode.map(|m| m.to_ascii_lowercase()).as_deref() {
        Some("wired") | Some("usb") => X3Device::open_mode(ConnectionMode::Wired),
        Some("wireless") | Some("2.4g") | Some("dongle") => {
            X3Device::open_mode(ConnectionMode::Wireless24G)
        }
        _ => X3Device::open(),
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let mut cfg = AppConfig::load_default()?;

    match cli.command {
        Command::Status => {
            let devices = discover_devices()?;
            if devices.is_empty() {
                println!("Connected devices: none detected");
            } else {
                println!("Connected devices:");
                for d in &devices {
                    println!(
                        "  - {} ({:04X}:{:04X}) monitor={}",
                        d.mode.label(),
                        d.mode.vid_pid().0,
                        d.mode.vid_pid().1,
                        if d.monitor_path.is_some() { "yes" } else { "no" }
                    );
                }
            }

            let p = cfg.active_profile();
            println!("\nActive Profile: {}", p.name);
            println!("  Polling Rate : {} Hz", p.polling_rate.hz());
            println!("  LOD          : {} mm", p.lod.mm());
            println!("  Debounce     : {} ms", p.debounce_ms);
            println!(
                "  Sensor Opts  : MotionSync={} Ripple={} AngleSnap={}",
                p.motion_sync, p.ripple_control, p.angle_snap
            );
            println!(
                "  Sleep Timers : Sleep={:.1} min | DeepSleep={} min",
                f32::from(p.sleep_time_half_min) * 0.5,
                p.deep_sleep_min
            );
            println!("  DPI Stages   :");
            for (i, st) in p.dpi_stages.iter().enumerate() {
                let mark = if i == p.active_dpi_index { "*" } else { " " };
                let state = if st.enabled { "ON " } else { "OFF" };
                println!(
                    "   {mark} Stage {}: [{state}] {:5} DPI  LED {}",
                    i + 1,
                    st.dpi,
                    st.color.to_hex()
                );
            }
        }

        Command::Battery { timeout, raw } => {
            let dev = open_device(cli.mode.as_deref())?;
            if dev.mode() == ConnectionMode::Wired {
                if raw {
                    println!("100");
                } else {
                    println!("Wired USB (charging / powered)");
                }
                return Ok(());
            }
            match dev.wait_for_battery(Duration::from_secs(timeout)) {
                Some(pct) => {
                    if raw {
                        println!("{pct}");
                    } else {
                        let st = dev.live_state();
                        let state = if st.awake { "awake" } else { "sleeping" };
                        println!("Battery: {pct}% ({state})");
                    }
                }
                None => {
                    if dev.live_state().charging {
                        if raw {
                            println!("100");
                        } else {
                            println!("2.4 GHz Wireless (charging via external USB)");
                        }
                        return Ok(());
                    }
                    return Err(format!(
                        "no battery report received within {timeout}s (move the mouse to wake it)"
                    )
                    .into());
                }
            }
        }

        Command::Dpi {
            stage,
            value,
            color,
            enabled,
            activate,
        } => {
            if !(1..=8).contains(&stage) {
                return Err("stage must be between 1 and 8".into());
            }
            let idx = stage - 1;
            {
                let p = cfg.active_profile_mut();
                if let Some(dpi) = value {
                    p.dpi_stages[idx].dpi = DpiStage::clamp_dpi(dpi);
                    p.dpi_stages[idx].enabled = true;
                }
                if let Some(hex) = color {
                    p.dpi_stages[idx].color =
                        Rgb::from_hex(&hex).ok_or("invalid color; expected #RRGGBB")?;
                }
                if let Some(en) = enabled {
                    p.dpi_stages[idx].enabled = en;
                }
                if activate {
                    p.active_dpi_index = idx;
                }
            }
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_dpi_and_sensor(cfg.active_profile())?;
            cfg.save_default()?;
            let st = cfg.active_profile().dpi_stages[idx];
            println!(
                "Applied Stage {stage}: {} DPI (enabled={}, color={})",
                st.dpi,
                st.enabled,
                st.color.to_hex()
            );
        }

        Command::Polling { hz } => {
            let rate = PollingRate::from_hz(hz)
                .ok_or("invalid polling rate; supported values are 125, 250, 500, 1000")?;
            cfg.active_profile_mut().polling_rate = rate;
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_polling_rate(rate)?;
            cfg.save_default()?;
            println!("Polling rate set to {} Hz", rate.hz());
        }

        Command::Sensor {
            lod,
            motion_sync,
            ripple,
            angle_snap,
        } => {
            {
                let p = cfg.active_profile_mut();
                if let Some(mm) = lod {
                    p.lod = match mm {
                        1 => LiftOffDistance::Mm1,
                        2 => LiftOffDistance::Mm2,
                        _ => return Err("LOD must be 1 or 2 mm".into()),
                    };
                }
                if let Some(v) = motion_sync {
                    p.motion_sync = v;
                }
                if let Some(v) = ripple {
                    p.ripple_control = v;
                }
                if let Some(v) = angle_snap {
                    p.angle_snap = v;
                }
            }
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_dpi_and_sensor(cfg.active_profile())?;
            cfg.save_default()?;
            println!("Sensor settings applied.");
        }

        Command::Debounce { ms } => {
            if !(4..=50).contains(&ms) {
                return Err("debounce must be between 4 and 50 ms".into());
            }
            let snapped = (ms / 2) * 2;
            cfg.active_profile_mut().debounce_ms = snapped;
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_light_power_debounce(cfg.active_profile())?;
            cfg.save_default()?;
            println!("Key debounce set to {snapped} ms");
        }

        Command::Sleep {
            sleep_min,
            deep_sleep_min,
        } => {
            {
                let p = cfg.active_profile_mut();
                if let Some(sm) = sleep_min {
                    let steps = (sm * 2.0).round() as i32;
                    if !(1..=60).contains(&steps) {
                        return Err("sleep-min must be between 0.5 and 30.0 minutes".into());
                    }
                    p.sleep_time_half_min = steps as u8;
                }
                if let Some(dsm) = deep_sleep_min {
                    if !(1..=60).contains(&dsm) {
                        return Err("deep-sleep-min must be between 1 and 60 minutes".into());
                    }
                    p.deep_sleep_min = dsm;
                }
            }
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_light_power_debounce(cfg.active_profile())?;
            cfg.save_default()?;
            println!("Sleep timers applied.");
        }

        Command::Button { button, action } => {
            let btn = PhysicalButton::from_cli_name(&button)
                .ok_or("unknown button (use: left, right, middle, forward, back, dpi, scroll-up, scroll-down)")?;
            let act = ButtonAction::from_cli_str(&action)
                .ok_or("unknown button action (e.g. left, dpi-cycle, mute, disabled, shortcut:ctrl+c)")?;

            cfg.active_profile_mut().set_button(btn, act.clone());
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_button_mappings(cfg.active_profile())?;
            if let ButtonAction::Macro { ref macro_name } = act {
                if let Some(m) = cfg.find_macro(macro_name) {
                    dev.upload_macro(btn.slot_id_1based(), m)?;
                }
            }
            cfg.save_default()?;
            println!("Mapped {} -> {}", btn.label(), act.display_label());
        }

        Command::Apply { full } => {
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_profile(cfg.active_profile(), &cfg.macros, full)?;
            println!("Applied profile '{}' via {}", cfg.active_profile().name, dev.mode().label());
        }

        Command::Reset => {
            let name = cfg.active_profile().name.clone();
            let mut reset = MouseProfile::default();
            reset.name = name;
            *cfg.active_profile_mut() = reset;
            let dev = open_device(cli.mode.as_deref())?;
            dev.apply_profile(cfg.active_profile(), &cfg.macros, true)?;
            cfg.save_default()?;
            println!("Profile reset to factory defaults and applied.");
        }
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
