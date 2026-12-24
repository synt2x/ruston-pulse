<div align="center">
  <img src="assets/banner.svg" alt="Ruston Pulse - a calm focus timer that breathes with you" width="100%" />
</div>

<p align="center">
  <strong>English</strong> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Inter&weight=600&size=19&pause=1400&color=FFA476&center=true&vCenter=true&width=760&lines=A+calm+focus+timer+that+breathes+with+you.;Drag+the+ring.+Scroll+to+nudge.+Press+Space.;Rust%2C+egui%2C+one+small+native+binary.;Focus%2C+visible." alt="Typing SVG" />
</p>

<p align="center">
  <a href="https://github.com/synt2x/ruston-pulse/releases/latest"><img src="https://img.shields.io/badge/release-v0.1.0-252335?style=for-the-badge&logo=github&logoColor=FFA476" alt="Latest release" /></a>
  <img src="https://img.shields.io/badge/platform-Windows_%7C_macOS_%7C_Linux-252335?style=for-the-badge&logo=rust&logoColor=72D9FF" alt="Windows | macOS | Linux" />
  <img src="https://img.shields.io/badge/Rust-1.85+-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust 1.85+" />
  <img src="https://img.shields.io/badge/GUI-eframe_%2F_egui-252335?style=for-the-badge&logoColor=FFD27D" alt="eframe / egui" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-252335?style=for-the-badge&logo=opensourceinitiative&logoColor=D7A1FF" alt="MIT License" /></a>
</p>

## { About }

**Ruston Pulse** is a calm focus timer for desktop from [Mentetiq](https://github.com/Mentetiq) / [synt2x](https://github.com/synt2x): one window, one breathing ring, zero noise. It is a small native Rust app built with [eframe/egui](https://github.com/emilk/egui) — no Electron, no browser, just a single executable.

- **One ring, one job** - set a focus duration, start the timer, and watch the ring breathe as time flows. The interface stays quiet so your attention doesn't have to.
- **Direct gestures** - drag the ring handle to set minutes (1–90), scroll to nudge, click or press Space to start/pause. The time responds immediately, right where your hand is.
- **Interruptible by design** - pause, resume, reset or change the duration at any moment. Nothing locks you out, nothing makes you wait for an animation to finish.
- **Built to feel alive** - a soft breathing glow, smooth progress, crisp state transitions and a gentle finish pulse. Motion is there to communicate, not to decorate.
- **RustonOS look** - dark glass surface, coral accent, cyan handle, lilac pause state. Familiar RustonOS palette, native desktop feel.

## { Preview }

<p align="center">
  <img src="assets/screenshot.svg" alt="Ruston Pulse - focus timer with breathing ring" width="100%" />
</p>

## { Features }

| Area | What it does |
| :--- | :--- |
| **Focus timer** | Set 1–90 minutes, start/pause/resume/reset. Remaining time stays readable at a glance with a large monospaced-style display. |
| **Breathing ring** | Animated progress ring with a soft ambient glow that breathes while the app is idle or in focus. A gentle pulse marks the finish. |
| **Drag to set** | Grab the cyan handle on the ring and drag it around the circle — the duration follows your pointer 1:1. |
| **Scroll to nudge** | Hover the ring and scroll to adjust the duration by one minute at a time. |
| **Presets** | Quick picks for 5 / 15 / 25 / 45 minutes. |
| **Keyboard** | `Space` start/pause, `R` reset, `↑/↓` nudge minutes (when not running). |
| **Native & small** | Pure Rust, single executable, release build stripped and LTO-optimized. Runs on Windows, macOS and Linux. |

## { Install }

### Download a ready build

Grab the latest binary for your platform from **[Releases](https://github.com/synt2x/ruston-pulse/releases/latest)**:

| Platform | File | Notes |
| :--- | :--- | :--- |
| **Windows** | `ruston-pulse-windows-x86_64.exe` | Download and run. Windows SmartScreen may ask to confirm the first launch. |
| **macOS** | `ruston-pulse-macos-x86_64` / `ruston-pulse-macos-aarch64` | Make executable: `chmod +x ./ruston-pulse-macos-*`, then run. |
| **Linux** | `ruston-pulse-linux-x86_64` | Make executable: `chmod +x ./ruston-pulse-linux-x86_64`, then run. |

### Build from source

You need **Rust 1.85+** (edition 2024). Install it via [rustup](https://rustup.rs/).

```bash
git clone https://github.com/synt2x/ruston-pulse.git
cd ruston-pulse
cargo run --release
```

The compiled binary will be at:

- Windows: `target/release/ruston-pulse.exe`
- macOS / Linux: `target/release/ruston-pulse`

#### Linux system packages

On Linux, eframe/egui (glow + winit) needs common system libraries. Install them before building:

**Debian / Ubuntu**
```bash
sudo apt-get update
sudo apt-get install -y libclang-dev libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev
```

**Fedora**
```bash
sudo dnf install clang clang-devel clang-tools-extra libxkbcommon-devel pkg-config openssl-devel libxcb-devel gtk3-devel
```

**Arch**
```bash
sudo pacman -S clang gtk3 libxcb libxkbcommon
```

### Run

```bash
# from source
cargo run --release

# or run the built binary directly
./target/release/ruston-pulse        # macOS / Linux
.\target\release\ruston-pulse.exe    # Windows
```

## { Controls }

| Action | How |
| :--- | :--- |
| Start / pause / resume | `Space` or click **Start / Pause / Resume** |
| Reset | `R` or click **Reset** |
| Set duration by gesture | Drag the cyan handle around the ring |
| Nudge duration | Mouse wheel over the ring, or `↑` / `↓` |
| Quick presets | Click `5m` / `15m` / `25m` / `45m` |
| Toggle breathing glow | Click the hint line at the bottom |

## { Build & checks }

```bash
# format
cargo fmt

# lint (warnings are errors)
cargo clippy --all-targets --all-features -- -D warnings

# tests
cargo test

# release build (small, stripped, LTO)
cargo build --release
```

## { Stack }

<p align="center">
  <img src="https://img.shields.io/badge/Rust-252335?style=for-the-badge&logo=rust&logoColor=FFA476" alt="Rust" />
  <img src="https://img.shields.io/badge/eframe-252335?style=for-the-badge&logoColor=72D9FF" alt="eframe" />
  <img src="https://img.shields.io/badge/egui-252335?style=for-the-badge&logoColor=FFD27D" alt="egui" />
  <img src="https://img.shields.io/badge/glow-252335?style=for-the-badge&logoColor=D7A1FF" alt="glow" />
</p>

<details>
<summary><b>Repository layout</b></summary>

```
src/
  main.rs     entry point, window/viewport setup
  app.rs      timer state, gestures, rendering and animation
  theme.rs    RustonOS color palette
assets/       banner and preview
.github/
  workflows/  CI and cross-platform release builds
Cargo.toml    package + release profile (LTO, strip, opt-level=z)
```

</details>

The app keeps the logic small and local: a plain state machine (`Idle → Running → Paused → Done`), a monotonic tick, and a painter-drawn ring. No network, no async runtime, no heavy dependencies.

## { Design notes }

- **Responds on input, not after.** Dragging the handle updates the duration 1:1 with the pointer; scroll and keyboard act immediately.
- **Interruptible.** You can pause, reset or change presets at any moment — no blocking transitions.
- **Motion with purpose.** The breathing glow is calm ambient feedback; the progress arc and finish pulse communicate state. It can be toggled off by clicking the footer hint.
- **RustonOS palette.** Deep `#1A1A29` / `#252335` surfaces, coral `#FFA476` accent, cyan `#72D9FF` interaction, lilac `#D7A1FF` pause state — the same family as other RustonOS projects.

## { Notes & limits }

- **No network, no telemetry, no secrets.** The app is fully local and makes no network requests.
- **Timer is in-app.** The focus timer runs while the app is open. There is no OS-level background daemon or system notification yet.
- **One window, one purpose.** Ruston Pulse is intentionally small — a calm timer, not a task manager.

## { Links }

- **Author** - [Yaroslav (synt2x)](https://github.com/synt2x)
- **Organization** - [@Mentetiq](https://github.com/Mentetiq)
- **Releases** - [synt2x/ruston-pulse/releases](https://github.com/synt2x/ruston-pulse/releases)
- **Русская версия** - [README.ru.md](README.ru.md)
- **License** - [MIT](LICENSE)

---

<p align="center">
  <sub>{ Ruston Pulse — a calm focus timer for the RustonOS family — small tools, visible results. }</sub>
</p>
