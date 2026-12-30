# Xiaohu

**Play your own copy of the game on your Windows PC, with ray tracing, DLSS or FSR, and frame generation.**

- **For normal PCs.** DLSS, FSR, XeSS and frame generation, on NVIDIA and AMD cards. Cards with 8 GB and PCs with 16 GB of RAM have profiles of their own.
- **Controls that keep up.** With frame generation on, the game reads your controls later, closer to the picture you see. It is part of PLAY on NVIDIA and AMD cards, and a small neural network helps to time it (experimental).
- **Make your own clips.** Record what you play, fly a free camera through it, and save it as a video (experimental, story mode).

### What to expect

| Card | Real frames in the city, ray tracing on |
| --- | --- |
| RTX 4070 with a fast processor | about 45 to 50 |
| RTX 3070, RTX 5060, RX 9060 XT | about 20 to 33 |

From our own runs and from players' reports, with DLSS or FSR. Frame generation shows up to twice as many. The first start takes some minutes, because your PC prepares the shaders once.

**This repository contains no game files, code, assets, or proprietary SDK DLLs.**
You must supply your own unpacked copy of the game. This project is not
affiliated with or endorsed by the game's developer or publisher.

Free and open source under the GPL v3, a fork of VIctory. Everyone whose code
and ideas it builds on is named in CREDITS.md. Your
`%LOCALAPPDATA%\victory\data` saves, `victory-settings.txt` and `VICTORY_*` /
`XIAOHU_*` switches go on working.

---

## Install

[View all releases](../../releases)

| Platform | Download | Run |
|----------|----------|-----|
| **Windows x64** | [Xiaohu-x64.7z](../../releases) | Run installer → launch Xiaohu |
| **Linux x64** | [Xiaohu-Linux-x64.run](../../releases) | `chmod +x` → run installer |
| **macOS Apple Silicon** | [Xiaohu-macOS-arm64.dmg](../../releases) | Open DMG → drag to Applications |

---

## Quick Start

### 1. Recommended: `Xiaohu-Launcher.cmd` (GUI Launcher)

Double-click **`Xiaohu-Launcher.cmd`**, open **This PC → Game Folder → Browse**, and select `game_scarlett_master.exe` in your unpacked game folder.

- **Play (Mode 3 Recommended):** Pick a preset card and click **PLAY**.
  **Mode 3 (`Series S + DLSS/FSR Quality + frame gen`)** is preselected and
  recommended across all PCs for the best smoothness and FPS. Mode 1 (Series X
  1440p), Mode 7 (`LOW SPEC`, 8 GB VRAM), and Mode 16 (`PLAY_16GB.cmd`, 16 GB
  RAM) are all one click away. Your last choice is saved in `launcher.ini`.
- **Preload Shaders (`translate --validate`):** Click **Preload Shaders** in
  the **Shader Cache** card (or run `PLAY_FRAMEGEN.cmd preload`) to translate
  and validate shaders before launching the game.
- **This PC Readiness:** Automatically detects your discrete GPU and VRAM
  (handling hybrid iGPU + dGPU laptops cleanly), physical RAM and commit
  headroom, Hardware-Accelerated GPU Scheduling (HAGS), CPU AVX2 / x86-64-v3
  support (`scripts\cpu-check.ps1`), game folder (`game_dir.txt`), DLSS/FSR
  SDKs, and the built Xiaohu engine (`victory.exe`).
- **Mods:** Open the **Mods** tab to install `.dll`, `.asi`, or `.zip` mods,
  switch individual mods or all mods off (`XIAOHU_NO_MODS=1`), move unused mods
  out of the way, and see plain-English load errors from the last run.
- **Camera suite (experimental):** One switch on the **Mods** tab. Films what you
  play as a real scene to play back, fly through with a free camera and save as a
  video; `F2` opens it in the game, `F4` records. Story mode only, off until you
  switch it on (help). It lies in the
  folder `camera-suite` with its own licence (GPL-3.0) and source.
- **Settings Editor (`victory-settings.txt`):** Safely edit `VICTORY_*` and
  `XIAOHU_*` switches without ever creating a stray `victory-settings.txt.txt`.
  Enabling `VICTORY_MNK=1` automatically wires `%LOCALAPPDATA%\victory\bindings.ini`
  (`VICTORY_MNK_BINDINGS` and `XIAOHU_CONTROLS_INI`) and `XIAOHU_CONTROLS=mnk`;
  you can pick the **Default** or **Suggested** keyboard-and-mouse preset in the
  launcher, `F1 -> Controls`, or with `XIAOHU_MNK_PRESET=suggested`.
- **Report:** Runs **`REPORT.cmd`** (`scripts\report.ps1`) to generate a
  privacy-safe diagnostic summary (`victory-report.txt`, also copied to the
  clipboard) with no usernames, computer names, or local paths.

### 2. Console Launchers

Every action in the GUI also works directly from the `.cmd` entrypoints:

| Script | What It Does |
| --- | --- |
| **`Xiaohu-Launcher.cmd`** | Opens the **Xiaohu Launcher** GUI (`Xiaohu-Launcher.cmd selftest` runs headless verification). |
| **`PLAY_FRAMEGEN.cmd`** | Interactive console launcher (`1`..`8`, `8` = 16 GB RAM profile, default `3` Recommended, `check`, `preload`, `report`). |
| **`PLAY_16GB.cmd`** | 16 GB RAM profile (Series S, frame generation off, lower `--stream-budget` / worker caps; ignores stale `VICTORY_MENU_FRAMEGEN`). |
| **`PLAY-FASTER.cmd`** | Experimental: opens the launcher with switches for faster and more even frames with frame generation 2x. Measured on one RTX 4070 only; the controls answer about 3 ms later. For that start only: it saves nothing, and what you have set yourself stays (`PLAY-FASTER.cmd check` only says what it would set). |
| **`REPORT.cmd`** | Generates a privacy-safe diagnostic summary of the latest run. |
| **`TEST-FOR-US.cmd`** | Helps us test on cards, processors and monitors we do not have: starts the game twice, asks three short questions after each start, and makes one zip for you to send. |

### 3. NVIDIA GPUs: One-Time Shader Heap Setup

By default, NVIDIA's D3D12 driver caps the shader heap at 512 MiB, which can
cause `0x887A0005` (`exit -2005270523`) Device Removed crashes after the
loading screen. Run once from an **Administrator PowerShell** (using
`victory.exe` or `victory.exe`):

```powershell
# 12 GB+ VRAM cards:
& ".\target\release\victory.exe" nv-profile --mb 2048

# 8-10 GB VRAM cards:
& ".\target\release\victory.exe" nv-profile --mb 1024
```

*(Inspect anytime without administrator rights using `nv-profile` with no flags.)*

---

## Upscaling & Frame Generation Matrix

| GPU Family | Upscaler | Frame Generation |
| --- | --- | --- |
| **NVIDIA GeForce RTX 40 / 50** | **NVIDIA DLSS** | **DLSS Frame Generation** (2x on RTX 40; up to 4x/6x on 12 GB+ RTX 50; 8 GB cards capped at 2x) |
| **NVIDIA GeForce RTX 20 / 30** | **NVIDIA DLSS** | **AMD FSR 3 FG (2x)** or optional **MFG Unlocker** (`VICTORY_MFG_UNLOCKER=1` / `XIAOHU_MFG_UNLOCKER=1`) |
| **AMD Radeon RDNA 4** (RX 9060 XT / 9070 / 9070 XT) | **AMD FidelityFX FSR 4 / 3.1** | **FSR 4 / FSR 3 FG (2x max)** |
| **AMD Radeon RDNA 2 / 3 / 3.5** (RX 6000 / 7000, 8060S / 890M) | **AMD FidelityFX FSR 3.1** | **FSR 3 FG (2x max)** |
| **Intel Arc** (A-series / B-series) | **AMD FidelityFX FSR 3.1** (Series S) | **AMD FSR 3 FG (2x max)** or MVFG (DLSS and Reflex off) |
| **Other GPUs (GTX)** | Title Series S upscaler | Off |

### Low Latency (NVIDIA Reflex & AMD Radeon Anti-Lag 2)

- **Quicker controls, with a neural network** (every NVIDIA and AMD card, on by default): with frame generation the game reads your controls later, closer to the picture they appear in. A small neural network forecasts when your card will be done with a frame, learns while you play, and is used only while it is nearer than our simple rule. The network is young and its own share small so far. Off in `F1` or the launcher (`XIAOHU_BRAIN=0`, `XIAOHU_BRAIN_NEURAL=0`); more.
- **NVIDIA Reflex** is enabled by default on NVIDIA GPUs (configurable in the `F1` menu or via `XIAOHU_REFLEX` / `VICTORY_REFLEX`: `off`, `on`, `boost`).
- **AMD Radeon Anti-Lag 2** (DirectX 12, Adrenalin 24.7.1+ on RDNA 1 and newer) is available opt-in (off by default) via the **Radeon Anti-Lag 2** toggle in the `F1` menu / Launcher Settings, `antilag2 = on` in `settings.ini`, or `XIAOHU_ANTILAG2=1` (`VICTORY_ANTILAG2=1`). It paces the game tick right before input polling so queued work stays short. On non-AMD GPUs it performs no library probes and stays inactive.

---

## 8 GB VRAM & 16 GB RAM Profiles

- **8 GB VRAM GPUs (`< 10 GB` detected) / Mode 7 (`LOW SPEC`):**
  Automatically passes `--stream-budget 2500` on cards under 10 GB and a
  hardware-matched `--card-budget` to the Xiaohu engine, caps Frame Gen at
  2x on 8 GB cards, and keeps safe VRAM headroom.
- **10 GB VRAM GPUs (RTX 3080):** nothing to set. The engine keeps its own use
  about 270 MB under what Windows allows the game. If Frame Gen stutters with
  the card full, `XIAOHU_FG_HEADROOM_IN_TARGET=1` keeps 512 MB more free for it.
- **16 GB RAM PCs (`< 20 GiB` detected) / `PLAY_16GB.cmd`:**
  Runs Series S with Frame Generation off, passes `--ram-16gb`, prepares
  shaders with 4 threads, sets `XIAOHU_DSTORAGE_STAGING_MB=32`, and ignores
  stale `VICTORY_MENU_FRAMEGEN` entries in `victory-settings.txt` on a
  fresh `PLAY_16GB.cmd` launch. Keep a **24-32 GB Windows page file on an SSD**
  and close heavy background browsers before starting.

---

## Mods

Native `.dll` and `.asi` mods are supported. Mods are other people's programs
that run inside the game; install only what you trust, use them in story mode,
offline, and if something breaks, switch mods off first and try again.

- **Folder:** Put mods in the `mods\` folder beside `PLAY_FRAMEGEN.cmd`
  (or click **Open mods folder** on the **Mods** tab in `Xiaohu-Launcher.cmd`).
  At start the loader also checks `<exe parent>\mods`, `<exe folder>\mods`,
  `%LOCALAPPDATA%\victory\mods`, and `%LOCALAPPDATA%\xiaohu\mods` (top-level
  `.dll` / `.asi` files; first filename wins).
- **Add:** Open `Xiaohu-Launcher.cmd` -> **Mods** -> **Add a mod...** and pick
  a `.dll`, `.asi`, or `.zip` file. Replaced files are kept in
  `mods\replaced-<date>\`.
- **Switch off or remove:** Click **Switch off** on any mod row (renames it to
  `.off` so the loader skips it) or toggle **Load mods** off to disable all mods
  (`XIAOHU_NO_MODS=1` in `victory-settings.txt`). **Remove** moves the file into
  `mods\removed-<date>\` rather than deleting it.
- **Native engine:** It has a mods folder of its own and leaves mods off until you
  switch them on in the game, under **F1 > Mods**
  (Mods in Native). **Load mods** switched off in the
  launcher counts there too.

---

## Documentation Hub

| Guide | What It Covers |
| --- | --- |
| **Help & Quick Fixes** | One-page plain-English fixes for stutters, low FPS, slow first start, card resets, startup issues, picture/sound/controller problems, saves, updates, and `REPORT.cmd` |
| **Setup, Quick Start & Save Migration** | Game folder layout, `nv-profile`, VRAM presets, laptop iGPU fix, migrating saves across VIctory / Darner / Xiaohu |
| **Troubleshooting, Exit Codes & Crash Offsets** | Fixes for `-2005270523`, `-1073741819`, `-1073740791`, `-2147483645`, and missing files |
| **Controls, Mouse & Keyboard, DualSense & Mods** | Raw Input mouse capture, `bindings.ini` / `controls.ini`, native DualSense HID & adaptive triggers, `mods\` loader |
| **Did you know?** | Ten things players ask for that are already there: render scale, 60 fps, frame generation on any card, saves in both engines |
| **Community FAQ** | UMA memory behavior, shader precompilation, display modes, and common questions |
| **Linux and Steam Deck** | What to install and set under Proton, step by step (not tested by us) |
| **CLI & Environment Variables Reference** | Complete list of CLI subcommands and `XIAOHU_*` / `VICTORY_*` environment switches |

---

## Save & Settings Compatibility

- **Saves:** Stored in `%LOCALAPPDATA%\victory\data\7952987A\` (`XIAOHU_DATA_DIR`
  is auto-wired there by the Xiaohu launcher so existing saves carry over
  seamlessly). Automatic verified backups are saved before launch unless
  `-NoBackup` is passed.
- **Settings:** `victory-settings.txt` in the repository folder accepts both
  `VICTORY_*` and `XIAOHU_*` lines.
- **Logs:** Written per run to `%LOCALAPPDATA%\victory\logs\victory-nvidia-<date>-<time>-<pid>.log`
  (falling back automatically to `%TEMP%\victory-logs` if Controlled Folder
  Access blocks `%LOCALAPPDATA%`). You can also bundle logs via
  `victory.exe zip-logs` or `REPORT.cmd` (your name, your
  PC's name, e-mail addresses, serial numbers and what lies below your user
  folder are taken out; look through it before sharing all the same).

---

## License

Licensed under **GPL-3.0-or-later**. See LICENSE.
