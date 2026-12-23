# CLI Reference: `attack-shark-x3-cli`

Complete command reference for the headless **Attack Shark X3** Linux CLI (`attack-shark-x3-cli`).

All commands read and persist settings in `~/.config/attack-shark-x3/config.json` (shared with the desktop app) and apply changes immediately to the connected mouse.

---

## Global Options

| Flag | Values | Description |
| :--- | :--- | :--- |
| `--mode <MODE>` | `wired`, `usb`, `wireless`, `2.4g`, `dongle` | Force a specific transport instead of auto-detecting (by default Wired USB is preferred when both are connected). |
| `-h`, `--help` | None | Print help for the CLI or a specific subcommand. |
| `-V`, `--version` | None | Print the installed version. |

```bash
attack-shark-x3-cli --mode wireless battery --raw
```

---

## Commands

### `status`
Shows all detected Attack Shark X3 devices (VID/PID and monitor interface availability) plus a full summary of the active saved profile.

```bash
attack-shark-x3-cli status
```

---

### `battery`
Reads the live 2.4 GHz wireless battery percentage (`10%–100%`) and awake/sleeping state. When connected over Wired USB-C, prints `100` (with `--raw`) or charging status.

| Flag | Default | Description |
| :--- | :--- | :--- |
| `--timeout <SECONDS>` | `6` | Maximum seconds to wait for a wireless battery heartbeat. |
| `--raw` | `false` | Print only the numeric percentage (e.g. `90`), ideal for status bars. |

```bash
attack-shark-x3-cli battery
attack-shark-x3-cli battery --raw --timeout 4
```

---

### `dpi`
Configures one of the 8 DPI stages (`50–26,000 DPI` in `50 DPI` increments) and optionally switches the mouse to that stage immediately.

| Flag | Required | Values | Description |
| :--- | :---: | :--- | :--- |
| `--stage <N>` | Yes | `1..=8` | 1-based DPI stage index to configure. |
| `--value <DPI>` | No | `50..=26000` | DPI value (snapped to nearest 50 DPI step; automatically enables the stage). |
| `--color <#RRGGBB>` | No | `#RRGGBB` | Stage DPI indicator LED color in hex. |
| `--enabled <BOOL>` | No | `true` / `false` | Include or exclude this stage from the DPI cycle. |
| `--activate` | No | Flag | Switch the mouse to this DPI stage immediately. |

```bash
attack-shark-x3-cli dpi --stage 1 --value 800 --activate
attack-shark-x3-cli dpi --stage 2 --value 1600 --color "#00FF00"
attack-shark-x3-cli dpi --stage 7 --enabled false
```

---

### `polling`
Sets the USB / 2.4 GHz report rate.

| Argument | Values |
| :--- | :--- |
| `<HZ>` | `125`, `250`, `500`, `1000` |

```bash
attack-shark-x3-cli polling 1000
attack-shark-x3-cli polling 125
```

---

### `sensor`
Configures optical sensor features on the active profile. Any omitted flag keeps its current value.

| Flag | Values | Description |
| :--- | :--- | :--- |
| `--lod <MM>` | `1`, `2` | Lift-off distance in millimeters. |
| `--motion-sync <BOOL>` | `true` / `false` | Enable or disable Motion Sync. |
| `--ripple <BOOL>` | `true` / `false` | Enable or disable Ripple Control. |
| `--angle-snap <BOOL>` | `true` / `false` | Enable or disable Angle Snapping. |

```bash
attack-shark-x3-cli sensor --lod 1 --motion-sync true --ripple false --angle-snap false
```

---

### `debounce`
Sets button key debounce time in milliseconds (`4–50 ms`, snapped to `2 ms` increments).

| Argument | Values |
| :--- | :--- |
| `<MS>` | `4..=50` |

```bash
attack-shark-x3-cli debounce 4
attack-shark-x3-cli debounce 8
```

---

### `sleep`
Configures wireless idle sleep and deep sleep timers.

| Flag | Values | Description |
| :--- | :--- | :--- |
| `--sleep-min <MINUTES>` | `0.5..=30.0` (0.5 steps) | Light sleep timeout in minutes. |
| `--deep-sleep-min <MINUTES>` | `1..=60` | Deep sleep timeout in minutes. |

```bash
attack-shark-x3-cli sleep --sleep-min 1.5 --deep-sleep-min 15
```

---

### `button`
Remaps a physical button or scroll wheel direction on the active profile and uploads any linked macro if applicable.

```bash
attack-shark-x3-cli button <BUTTON> <ACTION>
```

#### Supported `<BUTTON>` names
| Button | Accepted Names |
| :--- | :--- |
| Left Click | `left`, `lmb`, `1` |
| Right Click | `right`, `rmb`, `2` |
| Middle Click | `middle`, `mmb`, `3` |
| DPI Button (Bottom) | `dpi`, `4` |
| Side Forward | `forward`, `x2`, `7` |
| Side Backward | `back`, `backward`, `x1`, `8` |
| Scroll Down | `scroll-down`, `scrolldown`, `17` |
| Scroll Up | `scroll-up`, `scrollup`, `18` |

#### Supported `<ACTION>` values
| Category | Tokens |
| :--- | :--- |
| Mouse clicks | `left` (`click`), `right` (`menu`), `middle`, `forward` (`x2`), `back` (`backward`, `x1`), `double-click` (`doubleclick`), `fire` |
| Scroll & Tilt | `scroll-up`, `scroll-down`, `tilt-left`, `tilt-right` |
| DPI & Aim | `dpi-cycle` (`dpi`), `dpi-up`, `dpi-down`, `easy-aim` (`sniper`) |
| Media | `play-pause`, `next-track`, `prev-track`, `media-stop`, `mute`, `volume-up` (`vol-up`), `volume-down` (`vol-down`) |
| Disable | `disabled`, `off`, `none` |
| Keyboard shortcut | `shortcut:<mods>+<key>` (e.g. `shortcut:ctrl+c`, `shortcut:ctrl+shift+t`, `shortcut:alt+f4`) |
| Saved macro | `macro:<MacroName>` (uploads the macro stored in `config.json`) |

```bash
attack-shark-x3-cli button forward play-pause
attack-shark-x3-cli button back shortcut:ctrl+c
attack-shark-x3-cli button dpi dpi-cycle
attack-shark-x3-cli button forward macro:RapidFire
attack-shark-x3-cli button middle disabled
```

---

### `apply`
Pushes the entire active saved profile (DPI, sensor, timers, debounce, polling rate, buttons, and enabled macros) to the mouse.

| Flag | Description |
| :--- | :--- |
| `--full` | Send the `Report 0x0C` sync preamble before writing all packets. |

```bash
attack-shark-x3-cli apply --full
```

---

### `reset`
Resets the active profile to Attack Shark X3 factory defaults, applies it to the mouse, and saves it to `config.json`.

```bash
attack-shark-x3-cli reset
```

---

## Status Bar & Scripting Examples

### Waybar Module
```json
"custom/mouse-battery": {
  "exec": "attack-shark-x3-cli battery --raw --timeout 4 2>/dev/null || echo '--'",
  "format": "󰍽 {}%",
  "interval": 60
}
```

### AppImage CLI Wrapper
If you are using the portable AppImage, pass `--cli` before any subcommand:

```bash
./AttackSharkX3-0.2.0-x86_64.AppImage --cli status
./AttackSharkX3-0.2.0-x86_64.AppImage --cli battery --raw
```
