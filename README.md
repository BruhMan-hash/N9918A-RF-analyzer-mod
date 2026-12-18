# Keysight N9918A FieldFox for Arma 3

A handheld microwave and spectrum analyzer mod for Arma 3, powered by a native 64-bit Rust DSP extension (`fieldfox_x64.dll`).

## Features
- **Multi-mode analyzer:** Spectrum Analyzer (`SA`), Real-Time Spectrum Analyzer (`RTSA` Density & Spectrogram), Cable & Antenna Tester (`CAT`), Network Analyzer (`NA` with Smith Chart), Channel Power Meter (`PM`), Vector Voltmeter (`VVM`), and Pulse / Pulse Generator views.
- **Interactive chassis UI:** Full softkey menus, dockable HUD mode, rotating rotary knob, and hover tooltips on all controls.
- **RF Emitter & Jammer modules:** Place or attach `FieldFox EW / RF Emitter` and `FieldFox RF Jammer` modules in Eden or Zeus—supporting built-in presets (Bluetooth, WiFi 2.4/5 GHz, LTE) or custom frequency, bandwidth, power, and modulation (`CW`, `FM`, `FHSS`, `RADAR`, `WIFI`, `LTE`, `EW_JAMMER`).
- **Radio jamming integration:** Optional attenuation/jamming support for **TFAR** and **ACRE2**.
- **Field logistics & DF:** Spare Li-Ion battery swaps, Omni/Directional DF toggle via ACE self-interaction, vehicle RF diagnostics, and custom dropped 3D model.

## Dependencies
**Required:**
- [CBA_A3](https://steamcommunity.com/sharedfiles/filedetails/?id=450814997)
- [ACE3](https://steamcommunity.com/sharedfiles/filedetails/?id=463939057)

**Optional integrations:**
- TFAR / ACRE2 (for radio jamming effects)

## Repository Structure
- `src/` — Rust DSP, audio, and LCD rendering extension (`fieldfox_x64.dll`).
- `addons/fieldfox/` — Arma 3 addon config (`config.cpp`, `dialogs.hpp`), SQF scripts (`functions/`), and textures/models (`data/`).

## Building from Source

### 1. Build the Rust Extension (Windows x64)
Requires the Rust toolchain with the `x86_64-pc-windows-msvc` target installed:
```bat
cargo build --release --target x86_64-pc-windows-msvc
```
Copy `target\x86_64-pc-windows-msvc\release\fieldfox.dll` into your mod root and rename it to **`fieldfox_x64.dll`**.

### 2. Pack the PBO
Using **Addon Builder** (Arma 3 Tools):
1. Set **Addon source directory** to `addons\fieldfox`.
2. Set **Destination directory** to `@Fieldfox N9918A\addons`.
3. Check **Binarize** and click **Pack**.

### 3. Sign for Multiplayer (Optional)
Using **DSUtils** / **DSSignFile** from Arma 3 Tools:
```bat
DSCreateKey.exe fieldfox
DSSignFile.exe fieldfox.biprivatekey "@Fieldfox N9918A\addons\fieldfox.pbo"
```
Place `fieldfox.bikey` in `@Fieldfox N9918A\keys\`. Keep `fieldfox.biprivatekey` private and **never commit it**.

## License
Licensed under the [MIT License](BruhMan-hash).
