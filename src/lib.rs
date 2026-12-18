pub mod audio;
pub mod canvas;
pub mod dsp;
pub mod lcd;
pub mod spec;
pub mod ui_menus;

use std::ffi::CStr;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicBool, Ordering};

use arma_rs::{arma, Extension};
use once_cell::sync::Lazy;
use parking_lot::Mutex;

use canvas::Canvas2D;
use spec::{DisplayTheme, DutModel, Emitter, FaultPoint, InstrumentState, Modulation, LCD_H, LCD_W};
use ui_menus::HardKey;

pub struct Emulator {
    pub state: InstrumentState,
    pub canvas: Canvas2D,
    pub audio: audio::AudioEngine,
}

impl Emulator {
    pub fn new() -> Self {
        let mut emu = Self {
            state: InstrumentState::default(),
            canvas: Canvas2D::new(LCD_W, LCD_H),
            audio: audio::AudioEngine::new(),
        };
        dsp::update_dsp(&mut emu.state);
        lcd::render_lcd(&mut emu.canvas, &emu.state);
        emu
    }

    pub fn tick(&mut self, dt_s: f64) {
        let dt = dt_s.clamp(0.0, 0.25);
        self.state.sim_time_s += dt;
        if self.state.power_on && self.state.boot_elapsed_s < 5.0 {
            self.state.boot_elapsed_s += dt;
        }
        if self.state.toast_timer_s > 0.0 {
            self.state.toast_timer_s = (self.state.toast_timer_s - dt).max(0.0);
        }
        if self.state.sa_align_tooltip_s > 0.0 {
            self.state.sa_align_tooltip_s = (self.state.sa_align_tooltip_s - dt).max(0.0);
        }
        if let Some(target_mode) = self.state.pending_mode {
            self.state.pending_mode_timer_s -= dt;
            if self.state.pending_mode_timer_s <= 0.0 {
                self.state.mode = target_mode;
                self.state.menu = self.state.pending_mode_menu;
                self.state.pending_mode = None;
                self.state.pending_mode_timer_s = 0.0;
                self.state.entry_active = false;
                self.state.entry_buffer.clear();
                self.state.entry_softkey_idx = None;
                if target_mode == spec::Mode::Sa {
                    self.state.sa_align_tooltip_s = 1.0;
                }
            }
        }
        dsp::update_dsp(&mut self.state);
        self.audio.update_from_state(&self.state);
        lcd::render_lcd(&mut self.canvas, &self.state);
        if self.state.pending_save_png {
            self.state.pending_save_png = false;
            self.save_lcd_png();
        }
        if self.state.pending_save_csv {
            self.state.pending_save_csv = false;
            self.save_trace_csv();
        }
    }

    fn save_lcd_png(&mut self) {
        let _ = std::fs::create_dir_all("captures");
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let path = format!("captures/fieldfox_{}.png", ts);
        if let Ok(file) = std::fs::File::create(&path) {
            let buf = std::io::BufWriter::new(file);
            let mut encoder = png::Encoder::new(buf, LCD_W, LCD_H);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            if let Ok(mut writer) = encoder.write_header() {
                if writer.write_image_data(self.canvas.rgba_bytes()).is_ok() {
                    self.state.toast(&format!("Saved {}", path));
                    return;
                }
            }
        }
        self.state.toast("PNG Save Failed");
    }

    fn save_trace_csv(&mut self) {
        let _ = std::fs::create_dir_all("captures");
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let path = format!("captures/trace_{}.csv", ts);
        let mut csv = if !self.state.gps_grid.is_empty() {
            format!("# GRID {}\nPoint,Value\n", self.state.gps_grid)
        } else {
            String::from("Point,Value\n")
        };
        let trace: &[f64] = match self.state.mode {
            spec::Mode::Cat => &self.state.trace_cat,
            spec::Mode::Na => &self.state.trace_na_scalar,
            spec::Mode::Sa => &self.state.trace_sa[self.state.sa_active_trace.min(3)],
            spec::Mode::Pulse => &self.state.pulse_trace,
            spec::Mode::PulseGen => &[],
            spec::Mode::Pm | spec::Mode::Vvm => &[],
        };
        if trace.is_empty() {
            match self.state.mode {
                spec::Mode::Pm => csv.push_str(&format!("0,{:.3}\n", self.state.pm_last_dbm)),
                spec::Mode::Vvm => {
                    csv.push_str(&format!(
                        "0,{:.3}\n1,{:.3}\n",
                        self.state.vvm_mag_db, self.state.vvm_phase_deg
                    ));
                }
                _ => {}
            }
        } else {
            for (i, v) in trace.iter().enumerate() {
                csv.push_str(&format!("{},{:.4}\n", i, v));
            }
        }
        if std::fs::write(&path, csv).is_ok() {
            self.state.toast(&format!("Saved {}", path));
        } else {
            self.state.toast("CSV Save Failed");
        }
    }

    pub fn press_key(&mut self, key: HardKey) {
        let effective = if self.state.entry_active {
            match key {
                HardKey::Measure => HardKey::Digit('1'),
                HardKey::Bw => HardKey::Digit('2'),
                HardKey::Sweep => HardKey::Digit('3'),
                HardKey::MeasSetup => HardKey::Digit('4'),
                HardKey::Cal => HardKey::Digit('5'),
                HardKey::Trace => HardKey::Digit('6'),
                HardKey::System => HardKey::Digit('7'),
                HardKey::Limit => HardKey::Digit('8'),
                HardKey::SaveRecall => HardKey::Digit('9'),
                HardKey::Preset => HardKey::Digit('.'),
                HardKey::RunHold => HardKey::Digit('-'),
                other => other,
            }
        } else {
            key
        };
        self.audio.trigger_click();
        ui_menus::handle_key(&mut self.state, effective);
        dsp::update_dsp(&mut self.state);
        self.audio.update_from_state(&self.state);
        lcd::render_lcd(&mut self.canvas, &self.state);
    }

    pub fn turn_knob(&mut self, steps: i32) {
        ui_menus::handle_knob(&mut self.state, steps);
        dsp::update_dsp(&mut self.state);
        self.audio.update_from_state(&self.state);
        lcd::render_lcd(&mut self.canvas, &self.state);
    }

    pub fn lcd_rgba(&self) -> &[u8] {
        self.canvas.rgba_bytes()
    }
}

static EMU: Lazy<Mutex<Emulator>> = Lazy::new(|| Mutex::new(Emulator::new()));
static DIRTY: AtomicBool = AtomicBool::new(true);

fn map_button(name: &str) -> Option<HardKey> {
    match name {
        "F1" => Some(HardKey::Softkey(0)),
        "F2" => Some(HardKey::Softkey(1)),
        "F3" => Some(HardKey::Softkey(2)),
        "F4" => Some(HardKey::Softkey(3)),
        "F5" => Some(HardKey::Softkey(4)),
        "F6" => Some(HardKey::Softkey(5)),
        "MODE" => Some(HardKey::Mode),
        "FREQ_DIST" => Some(HardKey::FreqDist),
        "SCALE_AMPTD" => Some(HardKey::ScaleAmptd),
        "MARKER" => Some(HardKey::Marker),
        "MKR_TOOLS" => Some(HardKey::MkrTools),
        "POWER" => Some(HardKey::Power),
        "MEASURE" => Some(HardKey::Measure),
        "BW" => Some(HardKey::Bw),
        "SWEEP" => Some(HardKey::Sweep),
        "MEAS_SETUP" => Some(HardKey::MeasSetup),
        "CAL" => Some(HardKey::Cal),
        "TRACE" => Some(HardKey::Trace),
        "SYSTEM" => Some(HardKey::System),
        "LIMIT" => Some(HardKey::Limit),
        "SAVE_RECALL" => Some(HardKey::SaveRecall),
        "PRESET" => Some(HardKey::Preset),
        "RUN_HOLD" => Some(HardKey::RunHold),
        "UP" => Some(HardKey::Up),
        "DOWN" => Some(HardKey::Down),
        "ENTER" => Some(HardKey::Enter),
        "BACK" => Some(HardKey::Back),
        "ESC" => Some(HardKey::Esc),
        "KP_0" => Some(HardKey::Digit('0')),
        "KP_1" => Some(HardKey::Digit('1')),
        "KP_2" => Some(HardKey::Digit('2')),
        "KP_3" => Some(HardKey::Digit('3')),
        "KP_4" => Some(HardKey::Digit('4')),
        "KP_5" => Some(HardKey::Digit('5')),
        "KP_6" => Some(HardKey::Digit('6')),
        "KP_7" => Some(HardKey::Digit('7')),
        "KP_8" => Some(HardKey::Digit('8')),
        "KP_9" => Some(HardKey::Digit('9')),
        "KP_DOT" => Some(HardKey::Digit('.')),
        "KP_SIGN" => Some(HardKey::Digit('-')),
        _ => None,
    }
}

fn cmd_btn(name: String) -> &'static str {
    let mut emu = EMU.lock();
    match name.as_str() {
        "KNOB_CW" => emu.turn_knob(1),
        "KNOB_CCW" => emu.turn_knob(-1),
        other => {
            if let Some(key) = map_button(other) {
                emu.press_key(key);
            }
        }
    }
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn classify_modulation(label: &str) -> Modulation {
    let upper = label.to_ascii_uppercase();
    if upper.contains("RADAR") || upper.contains("PULSE") {
        Modulation::PulsedRadar
    } else if upper.contains("FHSS") || upper.contains("HOP") {
        Modulation::Fhss
    } else if upper.contains("OFDM")
        || upper.contains("LTE")
        || upper.contains("5G")
        || upper.contains("WIFI")
        || upper.contains("JAM")
    {
        Modulation::WidebandOfdm
    } else if upper.contains("TFAR") || upper.contains("ACRE") || upper.contains("FM") {
        Modulation::Fm
    } else {
        Modulation::Cw
    }
}

fn cmd_update_rf(payload: String) -> &'static str {
    let mut emitters = Vec::new();
    for entry in payload.split(';').filter(|s| !s.trim().is_empty()) {
        let mut parts = entry.split(',');
        let freq_mhz: f64 = match parts.next().and_then(|v| v.trim().parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        let power_dbm: f64 = match parts.next().and_then(|v| v.trim().parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        let bw_mhz: f64 = parts
            .next()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0.025_f64)
            .max(0.001);
        let label = parts.next().map(|s| s.trim()).unwrap_or("RF");
        let modulation = classify_modulation(label);
        emitters.push(Emitter {
            name: label.to_string(),
            freq_hz: freq_mhz * 1.0e6,
            bw_hz: bw_mhz * 1.0e6,
            power_dbm,
            modulation,
            hop_span_hz: if matches!(modulation, Modulation::Fhss) {
                (bw_mhz * 4.0e6).max(1.0e6)
            } else {
                0.0
            },
            active: true,
        });
    }

    let mut emu = EMU.lock();
    emu.state.emitters = emitters;
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn cmd_set_env(clock: String, battery: f64, noise_floor: f64) -> &'static str {
    let mut emu = EMU.lock();
    let pct = (battery.round() as i32).clamp(0, 100) as u8;
    emu.state.battery_pct = pct;
    if pct == 0 && emu.state.power_on {
        emu.state.power_on = false;
        emu.audio.set_active(false);
    }
    if !clock.is_empty() {
        emu.state.clock_override = clock;
    }
    emu.state.ext_noise_offset_db = (noise_floor + 103.5).clamp(-10.0, 45.0);
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn cmd_set_dut(
    name: String,
    loss_db_m: f64,
    vf: f64,
    base_rl_db: f64,
    res_freq_mhz: f64,
    res_depth_db: f64,
    faults_str: String,
) -> &'static str {
    let mut faults = Vec::new();
    for entry in faults_str.split(';').filter(|s| !s.trim().is_empty()) {
        let mut parts = entry.split(',');
        let distance_m: f64 = match parts.next().and_then(|v| v.trim().parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        let reflection_db: f64 = match parts.next().and_then(|v| v.trim().parse().ok()) {
            Some(v) => v,
            None => continue,
        };
        let label = parts.next().map(|s| s.trim()).unwrap_or("Fault");
        faults.push(FaultPoint {
            distance_m: distance_m.max(0.0),
            reflection_db: reflection_db.clamp(-60.0, 0.0),
            label: label.to_string(),
        });
    }

    let mut guard = EMU.lock();
    let emu = &mut *guard;
    emu.state.dut = DutModel {
        name,
        cable_loss_db_per_m: loss_db_m.clamp(0.01, 2.0),
        velocity_factor: vf.clamp(0.3, 0.99),
        base_rl_db: base_rl_db.clamp(-50.0, 0.0),
        resonant_freq_hz: (res_freq_mhz * 1.0e6).max(1.0e6),
        resonant_depth_db: res_depth_db.clamp(-50.0, 0.0),
        faults,
    };
    dsp::update_dsp(&mut emu.state);
    lcd::render_lcd(&mut emu.canvas, &emu.state);
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn cmd_set_gps(grid: String) -> &'static str {
    let mut emu = EMU.lock();
    emu.state.gps_grid = grid.trim().to_string();
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn cmd_tick(dt_s: f64) -> &'static str {
    let mut emu = EMU.lock();
    emu.tick(dt_s.clamp(0.001, 0.1));
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn cmd_set_power(on: bool) -> &'static str {
    let mut guard = EMU.lock();
    let emu = &mut *guard;
    let was_on = emu.state.power_on;
    emu.state.power_on = on && emu.state.battery_pct > 0;
    if emu.state.power_on && !was_on {
        emu.state.boot_elapsed_s = 0.0;
        emu.state.mode = spec::Mode::Cat;
        emu.state.menu = spec::MenuId::CatMeasure;
    }
    emu.audio.set_active(emu.state.power_on);
    lcd::render_lcd(&mut emu.canvas, &emu.state);
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn cmd_set_config(theme_idx: i32, volume: f64) -> &'static str {
    let mut guard = EMU.lock();
    let emu = &mut *guard;
    emu.state.theme = match theme_idx {
        1 => DisplayTheme::OutdoorDusk,
        2 => DisplayTheme::OutdoorClouds,
        3 => DisplayTheme::OutdoorSun,
        4 => DisplayTheme::NightVision,
        _ => DisplayTheme::Indoor,
    };
    emu.state.audio_vol = (volume.round() as i32).clamp(0, 100) as u8;
    emu.audio.update_from_state(&emu.state);
    lcd::render_lcd(&mut emu.canvas, &emu.state);
    DIRTY.store(true, Ordering::Release);
    "OK"
}

fn cmd_set_active(active: bool) -> &'static str {
    let emu = EMU.lock();
    emu.audio.set_active(active);
    "OK"
}

#[arma]
fn init() -> Extension {
    Extension::build()
        .command("btn", cmd_btn)
        .command("update_rf", cmd_update_rf)
        .command("set_env", cmd_set_env)
        .command("set_config", cmd_set_config)
        .command("set_active", cmd_set_active)
        .command("set_dut", cmd_set_dut)
        .command("set_power", cmd_set_power)
        .command("set_gps", cmd_set_gps)
        .command("tick", cmd_tick)
        .finish()
}

fn is_fieldfox_lcd(unique_name: *const c_char) -> bool {
    if unique_name.is_null() {
        return false;
    }
    unsafe { CStr::from_ptr(unique_name) }
        .to_str()
        .map(|s| s == "fieldfox_lcd")
        .unwrap_or(false)
}

#[no_mangle]
pub extern "system" fn RVExtensionHasTextureSourceUpdate(unique_name: *const c_char) -> bool {
    is_fieldfox_lcd(unique_name) && DIRTY.load(Ordering::Acquire)
}

#[no_mangle]
pub extern "system" fn RVExtensionFillTextureSource(
    unique_name: *const c_char,
    width: u16,
    height: u16,
    pitch: u16,
    _mip_level: u8,
    _format: u32,
    buffer: *mut u8,
) -> bool {
    if !is_fieldfox_lcd(unique_name) || buffer.is_null() || width == 0 || height == 0 {
        return false;
    }

    DIRTY.store(false, Ordering::Release);

    let emu = EMU.lock();
    let src = emu.lcd_rgba();
    let src_w = LCD_W as usize;
    let src_h = LCD_H as usize;
    if src.len() < src_w * src_h * 4 {
        return false;
    }

    let dst_w = width as usize;
    let dst_h = height as usize;
    let pitch_usize = (pitch as usize).max(dst_w * 4);
    let dst = unsafe { std::slice::from_raw_parts_mut(buffer, pitch_usize * dst_h) };

    let x_scale = (src_w as f32) / (dst_w as f32);
    let y_scale = (src_h as f32) / (dst_h as f32);

    for dy in 0..dst_h {
        let sy_f = ((dy as f32 + 0.5) * y_scale - 0.5).clamp(0.0, (src_h - 1) as f32);
        let y0 = sy_f.floor() as usize;
        let y1 = (y0 + 1).min(src_h - 1);
        let fy = sy_f - (y0 as f32);
        let wy0 = 1.0 - fy;
        let wy1 = fy;

        let row0 = y0 * src_w * 4;
        let row1 = y1 * src_w * 4;
        let dst_row = dy * pitch_usize;

        for dx in 0..dst_w {
            let sx_f = ((dx as f32 + 0.5) * x_scale - 0.5).clamp(0.0, (src_w - 1) as f32);
            let x0 = sx_f.floor() as usize;
            let x1 = (x0 + 1).min(src_w - 1);
            let fx = sx_f - (x0 as f32);
            let wx0 = 1.0 - fx;
            let wx1 = fx;

            let i00 = row0 + x0 * 4;
            let i10 = row0 + x1 * 4;
            let i01 = row1 + x0 * 4;
            let i11 = row1 + x1 * 4;

            let w00 = wx0 * wy0;
            let w10 = wx1 * wy0;
            let w01 = wx0 * wy1;
            let w11 = wx1 * wy1;

            let di = dst_row + dx * 4;
            for c in 0..3 {
                let v = (src[i00 + c] as f32) * w00
                    + (src[i10 + c] as f32) * w10
                    + (src[i01 + c] as f32) * w01
                    + (src[i11 + c] as f32) * w11;
                dst[di + c] = v.round().clamp(0.0, 255.0) as u8;
            }
            dst[di + 3] = 255;
        }
    }

    true
}
