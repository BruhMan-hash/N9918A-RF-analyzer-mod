use crate::spec::{DemodMode, InstrumentState, Mode, Modulation};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::Arc;

struct AudioShared {
    demod_mode: AtomicU8,      // 0=Off, 1=AM, 2=FM
    vol_pct: AtomicU8,         // 0..100
    snr_q8: AtomicU32,         // SNR above noise floor in dB * 256
    squelch_open: AtomicBool,  // true when signal > squelch
    mod_kind: AtomicU8,        // 0=Cw, 1=Fm, 2=PulsedRadar, 3=Fhss, 4=WidebandOfdm, 5=Noise
    detune_hz: AtomicU32,      // audible beat frequency for CW/AM detune
    click_samples: AtomicU32,  // remaining keypress click samples
    beep_samples: AtomicU32,   // remaining limit/alert beep samples
    audio_active: AtomicBool,  // true when device UI/HUD is open in-game
    sample_rate: AtomicU32,    // actual output stream sample rate
}

pub struct AudioEngine {
    shared: Arc<AudioShared>,
    last_limit_beep_s: f64,
}

impl AudioEngine {
    pub fn new() -> Self {
        let shared = Arc::new(AudioShared {
            demod_mode: AtomicU8::new(0),
            vol_pct: AtomicU8::new(65),
            snr_q8: AtomicU32::new(0),
            squelch_open: AtomicBool::new(false),
            mod_kind: AtomicU8::new(5),
            detune_hz: AtomicU32::new(0),
            click_samples: AtomicU32::new(0),
            beep_samples: AtomicU32::new(0),
            audio_active: AtomicBool::new(true),
            sample_rate: AtomicU32::new(44_100),
        });

        let thread_shared = Arc::clone(&shared);
        let _ = std::thread::Builder::new()
            .name("fieldfox-audio".into())
            .spawn(move || {
                let mut sr = 44_100_u32;
                let _stream = Self::init_stream(Arc::clone(&thread_shared), &mut sr);
                thread_shared.sample_rate.store(sr, Ordering::Relaxed);
                if _stream.is_some() {
                    loop {
                        std::thread::sleep(std::time::Duration::from_secs(3600));
                    }
                }
            });

        Self {
            shared,
            last_limit_beep_s: -10.0,
        }
    }

    fn init_stream(shared: Arc<AudioShared>, out_sr: &mut u32) -> Option<cpal::Stream> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let config = device.default_output_config().ok()?;
        let sr = config.sample_rate().0.max(8000);
        *out_sr = sr;
        let channels = config.channels().max(1) as usize;
        let stream_cfg: cpal::StreamConfig = config.clone().into();

        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => {
                Self::build_typed::<f32>(&device, &stream_cfg, channels, sr, shared)
            }
            cpal::SampleFormat::I16 => {
                Self::build_typed::<i16>(&device, &stream_cfg, channels, sr, shared)
            }
            cpal::SampleFormat::U16 => {
                Self::build_typed::<u16>(&device, &stream_cfg, channels, sr, shared)
            }
            _ => None,
        }?;

        stream.play().ok()?;
        Some(stream)
    }

    fn build_typed<T>(
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        channels: usize,
        sr: u32,
        shared: Arc<AudioShared>,
    ) -> Option<cpal::Stream>
    where
        T: cpal::SizedSample + cpal::FromSample<f32>,
    {
        let mut phase_tone: f32 = 0.0;
        let mut phase_sub: f32 = 0.0;
        let mut phase_beep: f32 = 0.0;
        let mut phase_lfo1: f32 = 0.0;
        let mut phase_lfo2: f32 = 0.0;
        let mut phase_prf: f32 = 0.0;
        let mut hop_counter: u32 = 0;
        let mut hop_freq: f32 = 900.0;
        let mut rng_state: u32 = 0x1357_2468;
        let mut lp_noise: f32 = 0.0;
        let sr_f = sr as f32;

        device
            .build_output_stream(
                config,
                move |data: &mut [T], _| {
                    let active = shared.audio_active.load(Ordering::Relaxed);
                    let vol = if active { (shared.vol_pct.load(Ordering::Relaxed) as f32 / 100.0).clamp(0.0, 1.0) } else { 0.0 };
                    let demod = shared.demod_mode.load(Ordering::Relaxed);
                    let sq_open = shared.squelch_open.load(Ordering::Relaxed);
                    let snr_db = (shared.snr_q8.load(Ordering::Relaxed) as f32) / 256.0;
                    let mod_kind = shared.mod_kind.load(Ordering::Relaxed);
                    let detune_hz = shared.detune_hz.load(Ordering::Relaxed) as f32;

                    for frame in data.chunks_mut(channels) {
                        let mut mix: f32 = 0.0;

                        // 1. Keypress tactile click
                        let clk = shared.click_samples.load(Ordering::Relaxed);
                        if clk > 0 {
                            shared.click_samples.store(clk - 1, Ordering::Relaxed);
                            let env = (clk as f32 / (sr_f * 0.012)).clamp(0.0, 1.0);
                            phase_beep = (phase_beep + 1450.0 / sr_f) % 1.0;
                            let s = (phase_beep * std::f32::consts::TAU).sin();
                            mix += s * env * 0.14;
                        }

                        // 2. Limit fail / alert beep
                        let bp = shared.beep_samples.load(Ordering::Relaxed);
                        if bp > 0 {
                            shared.beep_samples.store(bp - 1, Ordering::Relaxed);
                            let env = (bp as f32 / (sr_f * 0.085)).clamp(0.0, 1.0);
                            phase_beep = (phase_beep + 2100.0 / sr_f) % 1.0;
                            let s = (phase_beep * std::f32::consts::TAU).sin();
                            mix += s * env * 0.22;
                        }

                        // 3. SA Tune & Listen (AM / FM demodulation)
                        if demod != 0 && sq_open {
                            rng_state ^= rng_state << 13;
                            rng_state ^= rng_state >> 17;
                            rng_state ^= rng_state << 5;
                            let white = (rng_state as i32) as f32 / i32::MAX as f32;
                            lp_noise = lp_noise * 0.72 + white * 0.28;

                            let quieting = (snr_db / 35.0).clamp(0.05, 1.0);
                            let hiss = white * (1.0 - quieting * 0.90) * 0.14;

                            phase_lfo1 = (phase_lfo1 + 3.7 / sr_f) % 1.0;
                            phase_lfo2 = (phase_lfo2 + 0.55 / sr_f) % 1.0;
                            let lfo1 = (phase_lfo1 * std::f32::consts::TAU).sin();
                            let lfo2 = (phase_lfo2 * std::f32::consts::TAU).sin();

                            let sig = match mod_kind {
                                // 0: CW carrier
                                0 => {
                                    if demod == 1 {
                                        // AM heterodyne beat note from tuning offset (zero-beat when centered)
                                        if detune_hz >= 45.0 {
                                            phase_tone = (phase_tone + detune_hz / sr_f) % 1.0;
                                            (phase_tone * std::f32::consts::TAU).sin() * quieting * 0.22
                                        } else {
                                            0.0
                                        }
                                    } else {
                                        // FM dead-carrier quieting
                                        phase_tone = (phase_tone + 60.0 / sr_f) % 1.0;
                                        (phase_tone * std::f32::consts::TAU).sin() * 0.02
                                    }
                                }
                                // 1: FM voice/beacon modulation
                                1 => {
                                    let f_mod = 540.0 + 180.0 * lfo1 + 90.0 * lfo2;
                                    phase_tone = (phase_tone + f_mod / sr_f) % 1.0;
                                    phase_sub = (phase_sub + (f_mod * 0.5) / sr_f) % 1.0;
                                    let s = (phase_tone * std::f32::consts::TAU).sin() * 0.65
                                        + (phase_sub * std::f32::consts::TAU).sin() * 0.35;
                                    s * quieting * 0.22
                                }
                                // 2: Pulsed Radar (PRF buzz + antenna scan swell)
                                2 => {
                                    phase_prf = (phase_prf + 165.0 / sr_f) % 1.0;
                                    let scan = (0.35 + 0.65 * (0.5 + 0.5 * lfo2)).powi(2);
                                    let pulse_env = if phase_prf < 0.14 { 1.0 } else { 0.0 };
                                    phase_tone = (phase_tone + 1150.0 / sr_f) % 1.0;
                                    let burst = (phase_tone * std::f32::consts::TAU).sin() * 0.6 + white * 0.4;
                                    burst * pulse_env * scan * quieting * 0.32
                                }
                                // 3: FHSS (rapid frequency-hopped digital bursts)
                                3 => {
                                    hop_counter += 1;
                                    let hop_len = (sr / 22).max(1);
                                    if hop_counter >= hop_len {
                                        hop_counter = 0;
                                        hop_freq = 420.0 + ((rng_state & 0x3FF) as f32 / 1023.0) * 1450.0;
                                    }
                                    let gate = if hop_counter < (hop_len * 4) / 5 { 1.0 } else { 0.0 };
                                    phase_tone = (phase_tone + hop_freq / sr_f) % 1.0;
                                    (phase_tone * std::f32::consts::TAU).sin() * gate * quieting * 0.24
                                }
                                // 4: Wideband OFDM / Jammer (broadband rush + 100 Hz frame buzz)
                                4 => {
                                    phase_prf = (phase_prf + 100.0 / sr_f) % 1.0;
                                    let buzz = (phase_prf * std::f32::consts::TAU).sin() * 0.25 + 0.75;
                                    lp_noise * buzz * quieting * 0.38
                                }
                                // 5: Band noise floor only
                                _ => white * 0.14,
                            };

                            mix += sig + hiss;
                        }

                        let out = (mix * vol).clamp(-0.9, 0.9);
                        let sample = T::from_sample(out);
                        for slot in frame.iter_mut() {
                            *slot = sample;
                        }
                    }
                },
                |_err| {},
                None,
            )
            .ok()
    }

    pub fn set_active(&self, active: bool) {
        self.shared.audio_active.store(active, Ordering::Relaxed);
    }

    pub fn trigger_click(&self) {
        if self.shared.audio_active.load(Ordering::Relaxed)
            && self.shared.vol_pct.load(Ordering::Relaxed) > 0
        {
            let sr = self.shared.sample_rate.load(Ordering::Relaxed).max(8000);
            let n = (sr as f32 * 0.012) as u32;
            self.shared.click_samples.store(n, Ordering::Relaxed);
        }
    }

    pub fn trigger_beep(&self) {
        if self.shared.audio_active.load(Ordering::Relaxed)
            && self.shared.vol_pct.load(Ordering::Relaxed) > 0
        {
            let sr = self.shared.sample_rate.load(Ordering::Relaxed).max(8000);
            let n = (sr as f32 * 0.085) as u32;
            self.shared.beep_samples.store(n, Ordering::Relaxed);
        }
    }

    pub fn update_from_state(&mut self, st: &InstrumentState) {
        self.shared.vol_pct.store(st.audio_vol.min(100), Ordering::Relaxed);

        let demod_code = if st.mode == Mode::Sa && st.power_on && st.boot_elapsed_s >= 2.2 {
            match st.sa_demod {
                DemodMode::Off => 0,
                DemodMode::Am => 1,
                DemodMode::Fm => 2,
            }
        } else {
            0
        };
        self.shared.demod_mode.store(demod_code, Ordering::Relaxed);

        if demod_code != 0 {
            let tr = &st.trace_sa[st.sa_active_trace.min(3)];
            let peak_dbm = if tr.is_empty() {
                -100.0
            } else {
                let mid = tr.len() / 2;
                let lo = mid.saturating_sub(8);
                let hi = (mid + 8).min(tr.len() - 1);
                tr[lo..=hi].iter().copied().fold(-120.0_f64, f64::max)
            };
            let sq_open = peak_dbm >= st.sa_squelch_dbm;
            self.shared.squelch_open.store(sq_open, Ordering::Relaxed);

            let snr = (peak_dbm - (-92.0)).clamp(0.0, 60.0);
            self.shared.snr_q8.store((snr * 256.0) as u32, Ordering::Relaxed);

            // Find strongest active emitter near sa_center_hz
            let nearest = st
                .emitters
                .iter()
                .filter(|e| e.active)
                .min_by(|a, b| {
                    (a.freq_hz - st.sa_center_hz)
                        .abs()
                        .partial_cmp(&(b.freq_hz - st.sa_center_hz).abs())
                        .unwrap_or(std::cmp::Ordering::Equal)
                });

            if let Some(em) = nearest {
                let df = (em.freq_hz - st.sa_center_hz).abs();
                let pass_bw = (em.bw_hz * 0.5 + st.sa_rbw_hz() * 2.0 + st.sa_span_hz * 0.05).max(5_000.0);
                if df <= pass_bw {
                    let kind = match em.modulation {
                        Modulation::Cw => 0,
                        Modulation::Fm => 1,
                        Modulation::PulsedRadar => 2,
                        Modulation::Fhss => 3,
                        Modulation::WidebandOfdm => 4,
                    };
                    self.shared.mod_kind.store(kind, Ordering::Relaxed);
                    // Map tuning offset to audible heterodyne beat (0..2600 Hz)
                    let beat_hz = (df / (pass_bw * 0.15).max(1.0) * 1800.0).clamp(0.0, 2600.0) as u32;
                    self.shared.detune_hz.store(beat_hz, Ordering::Relaxed);
                } else {
                    self.shared.mod_kind.store(5, Ordering::Relaxed);
                    self.shared.detune_hz.store(0, Ordering::Relaxed);
                }
            } else {
                self.shared.mod_kind.store(5, Ordering::Relaxed);
                self.shared.detune_hz.store(0, Ordering::Relaxed);
            }
        } else {
            self.shared.squelch_open.store(false, Ordering::Relaxed);
        }

        // Limit line failure beep (rate-limited to every 0.9s)
        if st.limit_beep && st.power_on && st.boot_elapsed_s >= 2.2 {
            let failed = match st.mode {
                Mode::Cat if st.cat_limit_on => {
                    st.trace_cat.iter().copied().fold(-200.0_f64, f64::max) > st.cat_limit_db
                }
                Mode::Na if st.na_limit_on => {
                    st.trace_na_scalar.iter().copied().fold(-200.0_f64, f64::max) > st.na_limit_db
                }
                _ => false,
            };
            if failed && (st.sim_time_s - self.last_limit_beep_s) >= 0.9 {
                self.last_limit_beep_s = st.sim_time_s;
                self.trigger_beep();
            }
        }

        // RF overload warning beep (rate-limited to every 1.2s)
        if st.sa_adc_over_range && st.mode == Mode::Sa && st.power_on && st.boot_elapsed_s >= 2.2 {
            if (st.sim_time_s - self.last_limit_beep_s) >= 1.2 {
                self.last_limit_beep_s = st.sim_time_s;
                self.trigger_beep();
            }
        }
    }
}
