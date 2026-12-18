use crate::spec::{
    CatMeas, DtfWindow, InstrumentState, Mode, Modulation, NaParamConv, NaTdStimulus, SaDetector,
    SaTraceMode, TraceMathOp, VnaFormat, VnaMeas, C_LIGHT, DENSITY_H, DENSITY_W, N9918A_DANL_1HZ_DBM, N9918A_MAX_SAFE_DBM,
    N9918A_PREAMP_GAIN_DB,
};

fn hash_noise(seed: u64) -> f64 {
    let mut x = seed ^ 0x9E37_79B9_7F4A_7C15;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    ((x >> 11) as f64) / ((1u64 << 53) as f64)
}

fn gaussian_noise(seed: u64) -> f64 {
    let u1 = hash_noise(seed).max(1e-9);
    let u2 = hash_noise(seed.wrapping_add(1));
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}

pub fn update_dsp(st: &mut InstrumentState) {
    if st.hold && !st.single_sweep_pending {
        return;
    }
    st.single_sweep_pending = false;

    update_cat_traces(st);
    update_na_traces(st);
    update_sa_traces(st);
    update_pm_vvm(st);
    update_pulse_trace(st);
    apply_trace_math(st);
    update_markers(st);
}

fn update_cat_traces(st: &mut InstrumentState) {
    let pts = st.cat_points();
    let mut dtf_trace = Vec::with_capacity(pts);
    let mut rl_trace = Vec::with_capacity(pts);

    let d_start = st.cat_start_m;
    let d_stop = st.cat_stop_m.max(d_start + 0.05);
    let f_start = st.cat_f_start_hz;
    let f_stop = st.cat_f_stop_hz.max(f_start + 1e6);
    let win_scale = match st.cat_dtf_window {
        DtfWindow::Min => 0.82,
        DtfWindow::Medium => 1.15,
        DtfWindow::Max => 1.55,
    };
    let res = st.cat_resolution_m().clamp(0.01, 0.35);
    let pwr_noise = if st.cat_power_mode == 1 {
        1.8
    } else if st.cat_power_mode == 2 {
        (0.4 + (-st.cat_power_dbm - 10.0).max(0.0) * 0.04).clamp(0.4, 2.5)
    } else {
        0.9
    };
    let interf_jit = if st.cat_interf_rej { 0.45 } else { 1.0 };
    let tick = (st.sim_time_s * 12.0) as u64;

    for i in 0..pts {
        let u = i as f64 / (pts.saturating_sub(1).max(1)) as f64;
        let dist_m = d_start + u * (d_stop - d_start);
        let freq_hz = f_start + u * (f_stop - f_start);

        let cable_atten = 2.0 * st.cat_cable_loss_db_m * dist_m;
        let floor_db = match st.cat_dtf_window {
            DtfWindow::Min => -52.0,
            DtfWindow::Medium => -58.0,
            DtfWindow::Max => -66.0,
        };
        let mut linear_refl = 10.0_f64.powf((floor_db - cable_atten * 0.4) / 20.0);

        for fault in &st.dut.faults {
            let delta_d = (dist_m - fault.distance_m) / (res * win_scale);
            let lobe = (-delta_d * delta_d * 2.2).exp();
            let amp = 10.0_f64.powf((fault.reflection_db - cable_atten * 0.15) / 20.0);
            linear_refl += amp * lobe;
        }

        let n_jit = gaussian_noise(tick.wrapping_mul(131) + i as u64) * 1.4 * pwr_noise * interf_jit;
        let dtf_db = (20.0 * linear_refl.log10() + n_jit * 0.25).clamp(-85.0, 0.0);

        let dtf_val = match st.cat_meas {
            CatMeas::DtfVswr => {
                let rho = 10.0_f64.powf(dtf_db / 20.0).clamp(0.0, 0.99);
                (1.0 + rho) / (1.0 - rho)
            }
            CatMeas::DtfLin => 10.0_f64.powf(dtf_db / 20.0).clamp(0.0, 1.0),
            _ => dtf_db,
        };
        dtf_trace.push(dtf_val);

        let ripple = (freq_hz / 4.2e8).sin() * 2.4 + (freq_hz / 1.15e9).cos() * 1.6;
        let res_delta = (freq_hz - st.dut.resonant_freq_hz) / 1.8e8;
        let notch = st.dut.resonant_depth_db * (-res_delta * res_delta).exp();
        let rl_db = match st.cat_meas {
            CatMeas::CableLoss1Port => -st.cat_cable_loss_db_m * 3.0 * (1.0 + freq_hz / 20e9) + n_jit * 0.1,
            CatMeas::InsertionLoss2Port => {
                -st.cat_cable_loss_db_m * 3.0 * (1.0 + freq_hz / 18e9)
                    + (notch * 0.2).min(0.0)
                    + n_jit * 0.1
            }
            _ => (st.dut.base_rl_db + ripple + notch * 0.4 + n_jit * 0.35).clamp(-60.0, -0.2),
        };
        let rl_val = if st.cat_meas == CatMeas::Vswr {
            let rho = 10.0_f64.powf(rl_db / 20.0).clamp(0.0, 0.98);
            (1.0 + rho) / (1.0 - rho)
        } else {
            rl_db
        };
        rl_trace.push(rl_val);
    }

    let raw_main = if matches!(
        st.cat_meas,
        CatMeas::DtfDb | CatMeas::DtfVswr | CatMeas::DtfLin | CatMeas::RlAndDtf
    ) {
        dtf_trace
    } else {
        rl_trace.clone()
    };

    if st.cat_avg_count > 1 && st.trace_cat.len() == raw_main.len() {
        let alpha = 1.0 / (st.cat_avg_current.max(1) as f64);
        for (dst, src_v) in st.trace_cat.iter_mut().zip(raw_main.iter()) {
            *dst = *dst * (1.0 - alpha) + *src_v * alpha;
        }
        if st.cat_avg_current < st.cat_avg_count {
            st.cat_avg_current += 1;
        }
    } else {
        st.trace_cat = raw_main;
        st.cat_avg_current = 1;
    }
    st.trace_cat_rl = rl_trace;
}

fn update_na_traces(st: &mut InstrumentState) {
    let pts = st.na_points();
    let f_start = st.na_start_hz;
    let f_stop = st.na_stop_hz.max(f_start + 1e3);
    let ifbw_noise = (10.0 * st.na_ifbw_hz().log10() - 40.0) * 0.05;
    let pwr_noise = if st.na_power_mode == 1 {
        0.55
    } else if st.na_power_mode == 2 {
        ((-st.na_power_dbm - 15.0).max(0.0) * 0.015).clamp(0.0, 0.7)
    } else {
        0.0
    };
    let tick = (st.sim_time_s * 10.0) as u64;
    let trace_count = st.na_layout.count().max(if st.na_dual_trace { 2 } else { 1 });

    for tr_idx in 0..trace_count.min(4) {
        let cfg = st.na_traces[tr_idx];
        let mut complex_pts = Vec::with_capacity(pts);
        let mut scalar_pts = Vec::with_capacity(pts);

        let port_ext_ns = if st.na_port_ext_on {
            match cfg.meas {
                VnaMeas::S11 => 2.0 * st.na_port1_ext_ns,
                VnaMeas::S22 => 2.0 * st.na_port2_ext_ns,
                VnaMeas::S21 | VnaMeas::S12 => st.na_port1_ext_ns + st.na_port2_ext_ns,
            }
        } else {
            0.0
        };
        let total_delay_s = (cfg.elec_delay_ns + port_ext_ns) * 1.0e-9;

        if st.na_td_on {
            // Option 010 Time Domain transform view
            let td_start = st.na_td_start_ns;
            let td_stop = st.na_td_stop_ns.max(td_start + 0.5);
            let win_w = match st.na_td_window {
                DtfWindow::Min => 0.35,
                DtfWindow::Medium => 0.52,
                DtfWindow::Max => 0.75,
            };
            for i in 0..pts {
                let u = i as f64 / (pts.saturating_sub(1).max(1)) as f64;
                let t_ns = td_start + u * (td_stop - td_start);
                let mut amp = 10.0_f64.powf((-56.0) / 20.0);

                for fault in &st.dut.faults {
                    let fault_t_ns = (2.0 * fault.distance_m) / (st.na_vf.max(0.1) * C_LIGHT) * 1.0e9;
                    let gated_out = if st.na_gate_on {
                        let inside = t_ns >= st.na_gate_start_ns && t_ns <= st.na_gate_stop_ns;
                        if st.na_gate_notch { inside } else { !inside }
                    } else {
                        false
                    };
                    if !gated_out {
                        let dt = (t_ns - fault_t_ns) / win_w;
                        let lobe = match st.na_td_stimulus {
                            NaTdStimulus::LowpassImpulse | NaTdStimulus::Bandpass => (-dt * dt * 2.0).exp(),
                            NaTdStimulus::LowpassStep => 1.0 / (1.0 + (-dt * 3.0).exp()),
                        };
                        amp += 10.0_f64.powf(fault.reflection_db / 20.0) * lobe;
                    }
                }
                let jit = gaussian_noise(tick + i as u64 + tr_idx as u64 * 97) * 0.25;
                let val_db = (20.0 * amp.log10() + jit).clamp(-85.0, 0.0);
                let val = match cfg.format {
                    VnaFormat::LinMag => 10.0_f64.powf(val_db / 20.0).clamp(0.0, 1.0),
                    VnaFormat::Vswr => {
                        let r = 10.0_f64.powf(val_db / 20.0).clamp(0.0, 0.98);
                        (1.0 + r) / (1.0 - r)
                    }
                    _ => val_db,
                };
                complex_pts.push((amp.clamp(0.0, 1.0), 0.0));
                scalar_pts.push(val);
            }
        } else {
            let mut prev_ph_deg = 0.0_f64;
            for i in 0..pts {
                let u = i as f64 / (pts.saturating_sub(1).max(1)) as f64;
                let f = f_start + u * (f_stop - f_start);

                let res_delta = (f - st.dut.resonant_freq_hz) / 1.4e8;
                let res_lobe = (-res_delta * res_delta).exp();
                let mut phase_rad = -(f / 1.0e9) * 2.15 + res_delta * 1.1;
                phase_rad += std::f64::consts::TAU * f * total_delay_s;
                phase_rad += cfg.phase_offset_deg.to_radians();

                let gate_att = if st.na_gate_on {
                    if st.na_gate_notch { 0.25 } else { 0.55 }
                } else {
                    1.0
                };

                let s21_db = (-1.2 - st.dut.cable_loss_db_per_m * 1.5 * (f / 5e9)
                    + 18.0 * (res_lobe - 1.0).max(-1.0) * 0.35
                    + gaussian_noise(tick + i as u64 + tr_idx as u64 * 41) * (0.18 + pwr_noise * 0.4))
                    .clamp(-80.0, 0.0);

                let (mag_db, ph) = match cfg.meas {
                    VnaMeas::S11 | VnaMeas::S22 => {
                        let db = (st.dut.base_rl_db * 0.55
                            + st.dut.resonant_depth_db * 0.65 * res_lobe * gate_att
                            + (f / 3.5e8).sin() * 2.2 * gate_att
                            + gaussian_noise(tick + i as u64 + tr_idx as u64 * 41)
                                * (0.25 + ifbw_noise.max(0.0) + pwr_noise))
                        .clamp(-65.0, -0.2);
                        (db, phase_rad)
                    }
                    VnaMeas::S21 | VnaMeas::S12 => (s21_db, phase_rad * 1.35),
                };

                let mag_lin = 10.0_f64.powf(mag_db / 20.0).clamp(0.0, 1.0);
                let re = mag_lin * ph.cos();
                let im = mag_lin * ph.sin();
                complex_pts.push((re, im));

                let mut scalar = match cfg.format {
                    VnaFormat::LogMag | VnaFormat::Smith | VnaFormat::Polar => mag_db,
                    VnaFormat::LinMag => mag_lin,
                    VnaFormat::Vswr => (1.0 + mag_lin) / (1.0 - mag_lin).max(0.02),
                    VnaFormat::Phase => {
                        let deg = ph.to_degrees().rem_euclid(360.0);
                        if deg > 180.0 { deg - 360.0 } else { deg }
                    }
                    VnaFormat::UnwrapPhase => {
                        let deg = ph.to_degrees();
                        if i == 0 {
                            prev_ph_deg = deg;
                            deg
                        } else {
                            let mut d = deg - prev_ph_deg;
                            while d > 180.0 { d -= 360.0; }
                            while d < -180.0 { d += 360.0; }
                            prev_ph_deg += d;
                            prev_ph_deg
                        }
                    }
                    VnaFormat::GroupDelay => 1.8 + 4.2 * res_lobe + cfg.elec_delay_ns,
                };

                match st.na_param_conv {
                    NaParamConv::Off => {}
                    NaParamConv::ZAuto => {
                        // |Z| approx Z0 * |(1+S)/(1-S)|
                        let z_mag = st.na_z0_ohm * ((1.0 + mag_lin) / (1.0 - mag_lin).max(0.05));
                        scalar = z_mag.clamp(0.0, 500.0);
                    }
                    NaParamConv::YAuto => {
                        let y_mag = (1.0 / st.na_z0_ohm) * ((1.0 - mag_lin) / (1.0 + mag_lin).max(0.05));
                        scalar = (y_mag * 1000.0).clamp(0.0, 200.0); // mS
                    }
                    NaParamConv::InvS => {
                        scalar = if cfg.format == VnaFormat::LogMag { -mag_db } else { 1.0 / mag_lin.max(0.01) };
                    }
                }
                scalar_pts.push(scalar);
            }
        }

        if st.na_smooth_on && scalar_pts.len() >= 5 {
            let win = ((st.na_smooth_pct / 100.0) * scalar_pts.len() as f64)
                .round()
                .clamp(3.0, 41.0) as usize;
            let half = win / 2;
            let orig = scalar_pts.clone();
            for i in 0..orig.len() {
                let lo = i.saturating_sub(half);
                let hi = (i + half + 1).min(orig.len());
                let sum: f64 = orig[lo..hi].iter().sum();
                scalar_pts[i] = sum / (hi - lo) as f64;
            }
        }

        if st.na_avg_count > 1 && st.na_trace_buffers[tr_idx].len() == scalar_pts.len() {
            let alpha = 1.0 / (st.na_avg_current.max(1) as f64);
            for (dst, src_v) in st.na_trace_buffers[tr_idx].iter_mut().zip(scalar_pts.iter()) {
                *dst = *dst * (1.0 - alpha) + *src_v * alpha;
            }
        } else {
            st.na_trace_buffers[tr_idx] = scalar_pts;
        }
        st.na_trace_complex_bufs[tr_idx] = complex_pts;
    }

    if st.na_avg_count > 1 && st.na_avg_current < st.na_avg_count {
        st.na_avg_current += 1;
    } else if st.na_avg_count <= 1 {
        st.na_avg_current = 1;
    }

    let act = st.na_active_trace.min(3);
    st.trace_na_complex = st.na_trace_complex_bufs[act].clone();
    st.trace_na_scalar = st.na_trace_buffers[act].clone();
    if st.mode == Mode::Na && (st.na_dual_trace || st.na_layout.count() > 1) {
        st.trace_cat_rl = st.na_trace_buffers[1].clone();
    }
}

fn update_sa_traces(st: &mut InstrumentState) {
    let pts = st.sa_points();
    let zero_span = st.sa_span_hz <= 0.0;
    let f_start = st.sa_start_hz();
    let f_stop = st.sa_stop_hz().max(f_start + 100.0);
    let rbw = st.sa_rbw_hz();
    let vbw = st.sa_vbw_hz();
    let tick = (st.sim_time_s * 18.0) as u64;

    let preamp_gain = if st.sa_preamp {
        N9918A_PREAMP_GAIN_DB
    } else {
        0.0
    };
    let atten = if st.sa_atten_auto {
        (st.sa_ref_level + 20.0).clamp(5.0, 30.0)
    } else {
        st.sa_atten_db
    };
    let noise_floor = (N9918A_DANL_1HZ_DBM + 26.0) + 10.0 * rbw.log10() + atten - preamp_gain * 0.72 + st.ext_noise_offset_db;
    let vbw_smooth = (vbw / rbw).clamp(0.08, 1.0).sqrt();

    let mut overload = false;
    for em in &st.emitters {
        if em.active && em.power_dbm > N9918A_MAX_SAFE_DBM {
            overload = true;
        }
    }
    st.sa_adc_over_range = overload;
    if overload && st.sa_atten_auto && st.sa_atten_db < 20.0 {
        st.sa_atten_db = 20.0;
        st.toast("RF Overload: Auto Atten 20 dB");
    }

    let mut raw_trace = Vec::with_capacity(pts);
    let mut prev_val = noise_floor + st.sa_ext_gain_db;

    for i in 0..pts {
        let u = i as f64 / (pts.saturating_sub(1).max(1)) as f64;
        let f = if zero_span {
            st.sa_center_hz
        } else {
            f_start + u * (f_stop - f_start)
        };
        let t_ms = u * st.sa_zero_span_ms;

        let mut p_mw = 10.0_f64.powf(noise_floor / 10.0);

        for (e_idx, em) in st.emitters.iter().enumerate() {
            if !em.active {
                continue;
            }
            let center_f = match em.modulation {
                Modulation::Fhss => {
                    let hop_step = ((st.sim_time_s * 0.45) as u64 + e_idx as u64) % 3;
                    let hop_off = match hop_step {
                        0 => -0.375 * em.hop_span_hz,
                        1 => 0.0,
                        _ => 0.375 * em.hop_span_hz,
                    };
                    em.freq_hz + hop_off
                }
                Modulation::Fm => em.freq_hz + (st.sim_time_s * 6.0).sin() * em.bw_hz * 0.25,
                _ => em.freq_hz,
            };

            let pulse_gain = match em.modulation {
                Modulation::PulsedRadar => {
                    if zero_span {
                        let phase = ((t_ms * 0.75) + st.sim_time_s * 1.2) % 1.0;
                        if phase < 0.30 { 1.0 } else { 0.002 }
                    } else {
                        let phase = (st.sim_time_s * 4.2 + i as f64 * 0.03) % 1.0;
                        if phase < 0.72 { 1.0 } else { 0.08 }
                    }
                }
                Modulation::WidebandOfdm if zero_span => {
                    0.55 + 0.45 * (t_ms * 4.5 + st.sim_time_s * 5.0).sin().abs()
                }
                _ => 1.0,
            };

            let bin_hz = if zero_span {
                0.0
            } else {
                (f_stop - f_start).abs() / (pts.saturating_sub(1).max(1)) as f64
            };
            let eff_bw = (em.bw_hz * em.bw_hz + rbw * rbw).sqrt();
            let df_raw = (f - center_f).abs();
            // Peak/Normal detector captures narrowband signals that fall between display bins
            let df = if matches!(st.sa_detector, SaDetector::Peak | SaDetector::Normal) {
                (df_raw - bin_hz * 0.55).max(0.0)
            } else {
                df_raw
            };
            if df < eff_bw * 12.0 {
                let shape = match em.modulation {
                    Modulation::WidebandOfdm => {
                        let x = df / (em.bw_hz * 0.5).max(rbw);
                        if x <= 1.0 {
                            1.0
                        } else {
                            (-((x - 1.0) * 3.0).powi(2)).exp()
                        }
                    }
                    _ => {
                        let x = df / (eff_bw * 0.45);
                        (-x * x * 1.38).exp()
                    }
                };
                let em_mw = 10.0_f64.powf(em.power_dbm / 10.0) * shape * pulse_gain;
                p_mw += em_mw;
            }
        }

        if st.sa_source_on {
            let src_f = st.sa_center_hz;
            let df = (f - src_f) / (rbw * 0.8).max(1.0);
            p_mw += 10.0_f64.powf(st.sa_source_dbm / 10.0) * (-df * df * 1.4).exp();
        }

        let det_bias = match st.sa_detector {
            SaDetector::Peak => 2.2,
            SaDetector::NegPeak => -2.4,
            SaDetector::Normal => 0.4,
            SaDetector::Sample => 0.0,
            SaDetector::Rms => -0.8,
        };
        let n = gaussian_noise(tick.wrapping_mul(257) + i as u64) * 2.1 * vbw_smooth;
        let dbm = (10.0 * p_mw.max(1e-18).log10() + det_bias + n + st.sa_ext_gain_db)
            .clamp(-155.0, 45.0);
        let smoothed = prev_val + (dbm - prev_val) * vbw_smooth.clamp(0.18, 1.0);
        prev_val = smoothed;
        raw_trace.push(smoothed);
    }

    st.sa_avg_frames = st.sa_avg_frames.saturating_add(1);
    for t_idx in 0..4 {
        let mode = st.sa_traces[t_idx];
        if mode == SaTraceMode::Blank {
            continue;
        }
        if st.trace_sa[t_idx].len() != pts {
            st.trace_sa[t_idx] = raw_trace.clone();
            continue;
        }
        match mode {
            SaTraceMode::ClrWr => {
                st.trace_sa[t_idx] = raw_trace.clone();
            }
            SaTraceMode::MaxHold => {
                for (dst, &src) in st.trace_sa[t_idx].iter_mut().zip(raw_trace.iter()) {
                    if src > *dst {
                        *dst = src;
                    }
                }
            }
            SaTraceMode::MinHold => {
                for (dst, &src) in st.trace_sa[t_idx].iter_mut().zip(raw_trace.iter()) {
                    if src < *dst {
                        *dst = src;
                    }
                }
            }
            SaTraceMode::Average => {
                let n = (st.sa_avg_frames.min(16)) as f64;
                for (dst, &src) in st.trace_sa[t_idx].iter_mut().zip(raw_trace.iter()) {
                    *dst = (*dst * (n - 1.0) + src) / n;
                }
            }
            SaTraceMode::View | SaTraceMode::Blank => {}
        }
    }

    // Push spectrogram row every 2nd frame for smooth, readable waterfall scroll
    if st.sa_avg_frames % 2 == 0 {
        let wf_bins = 240;
        let mut row = Vec::with_capacity(wf_bins);
        for b in 0..wf_bins {
            let idx = (b * (pts - 1)) / (wf_bins - 1);
            row.push(raw_trace[idx]);
        }
        if st.spectrogram_rows.len() >= 72 {
            st.spectrogram_rows.pop_back();
        }
        st.spectrogram_rows.push_front(row);
    }

    // RTSA Option 350 Density Spectrum: true probability-of-occurrence 2D histogram
    // Color reflects how frequently a signal/noise hit occurs in each (freq, amplitude) bin over time.
    {
        let expected_len = DENSITY_W * DENSITY_H;
        let dens_key = (
            st.sa_center_hz.round() as i64,
            st.sa_span_hz.round() as i64,
            (st.sa_ref_level * 10.0).round() as i64,
            (st.sa_scale * 10.0).round() as i64,
        );
        if st.density_grid.len() != expected_len {
            st.density_grid = vec![0.0; expected_len];
            st.last_density_key = dens_key;
        } else if st.last_density_key != dens_key {
            // Auto-clear stale persistence when user tunes/scrolls Center, Span, Ref, or Scale
            st.density_grid.fill(0.0);
            st.last_density_key = dens_key;
        }
        let decay: f32 = if st.rtsa_persistence_s == 0.0 {
            0.0
        } else if st.rtsa_persistence_s < 0.0 {
            1.0
        } else if st.rtsa_persistence_s <= 0.3 {
            0.78
        } else if st.rtsa_persistence_s <= 0.6 {
            0.90
        } else if st.rtsa_persistence_s <= 2.5 {
            0.96
        } else {
            0.985
        };
        if decay == 0.0 {
            st.density_grid.fill(0.0);
        } else if decay < 1.0 {
            for cell in st.density_grid.iter_mut() {
                *cell = (*cell * decay).max(0.0);
                if *cell < 0.002 {
                    *cell = 0.0;
                }
            }
        }
        let top_dbm = st.sa_ref_level + (st.sa_ref_pos as f64) * st.sa_scale;
        let bot_dbm = top_dbm - 8.0 * st.sa_scale;
        let span_db = (top_dbm - bot_dbm).max(1.0);
        let tr_len = raw_trace.len().max(1);

        // DPX/Persistence 2D histogram (Fast Weighted-Trace STFT emulation):
        //  1) Noise floor (OFF state, weight 1 - duty): highest hit density -> yellow/orange core + green/cyan/blue tail
        //  2) Pulse-ON envelope (weight duty): medium hit density -> emerald green / yellow-green cap at signal top
        //  3) Overlapped STFT transition ripples (low weight): vertically connected cyan/blue contours inside hollow lobe
        let mut sorted_tr = raw_trace.clone();
        sorted_tr.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let floor_dbm = sorted_tr[sorted_tr.len() / 5];
        let floor_norm = ((top_dbm - floor_dbm) / span_db).clamp(0.0, 1.0);
        let floor_row = (floor_norm * (DENSITY_H - 1) as f64).round() as isize;

        let mut sig_rows = Vec::with_capacity(DENSITY_W);
        for col in 0..DENSITY_W {
            let idx_f = (col as f64 / (DENSITY_W - 1) as f64) * (tr_len - 1) as f64;
            let idx = (idx_f.round() as usize).min(tr_len - 1);
            let sig_dbm = raw_trace[idx];
            let sig_norm = ((top_dbm - sig_dbm) / span_db).clamp(0.0, 1.0);
            let r = (sig_norm * (DENSITY_H - 1) as f64).round() as isize;
            sig_rows.push(r.clamp(0, DENSITY_H as isize - 1));
        }

        let accum_scale = if decay == 0.0 { 1.0_f32 } else { 0.35_f32 };
        let ribbon_h = (DENSITY_H as f32 * 0.28).round() as isize;

        // Layer 1: Noise-floor (OFF state, present ~100% of frame) -> smooth symmetric halo:
        // green/cyan top entry -> bright yellow-gold core (subtle #eb6b34 at peak) -> green -> cyan -> blue tail
        let halo_up = (ribbon_h as f32 * 0.22).round().max(3.0) as isize;
        for col in 0..DENSITY_W {
            let sig_row = sig_rows[col];
            let mut h = (col as u64).wrapping_mul(2654435761) ^ tick.wrapping_mul(1103515245);
            h = h.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let r_tail = ((h >> 16) & 0xFF) as f32 / 255.0;
            let r_jit = ((h >> 24) & 0xFF) as f32 / 255.0;
            let r_core = ((h >> 8) & 0xFF) as f32 / 255.0;

            let f_jit = ((r_jit - 0.5) * 4.5).round() as isize;
            let f_row = (floor_row + f_jit).max(sig_row).clamp(0, DENSITY_H as isize - 1);
            let tail_len = (ribbon_h as f32 * (0.72 + 0.36 * r_tail)) as isize;
            let peak_p = 0.26 + (r_jit - 0.5) * 0.04;
            let peak_val = 0.86 + 0.12 * r_core;

            for dr in (-halo_up)..=tail_len {
                let rr = f_row + dr;
                if rr < sig_row || rr < 0 || (rr as usize) >= DENSITY_H {
                    continue;
                }
                let p = dr as f32 / ribbon_h.max(1) as f32;
                let off_hit: f32 = if p < 0.0 {
                    // Gentle green/cyan upper halo easing into the noise floor
                    let t_up = (1.0 + p / 0.22).clamp(0.0, 1.0);
                    0.04 + 0.24 * t_up * t_up
                } else if p < peak_p {
                    // Smooth S-curve ramp from green-cyan into yellow-gold core
                    let u = (p / peak_p).clamp(0.0, 1.0);
                    let s = u * u * (3.0 - 2.0 * u);
                    0.28 + (peak_val - 0.28) * s
                } else if p < 0.58 {
                    // Core yellow-gold gently descending into emerald green
                    let u = ((p - peak_p) / (0.58 - peak_p)).clamp(0.0, 1.0);
                    let s = u * u * (3.0 - 2.0 * u);
                    peak_val - (peak_val - 0.38) * s
                } else if p < 0.82 {
                    // Green -> cyan
                    let u = ((p - 0.58) / 0.24).clamp(0.0, 1.0);
                    0.38 - 0.24 * u
                } else {
                    // Soft tapering blue tail
                    let t_tail = ((p - 0.82) / 0.34).clamp(0.0, 1.0);
                    (0.14 * (1.0 - t_tail * 0.88)).max(0.02)
                };
                let gi = (rr as usize) * DENSITY_W + col;
                st.density_grid[gi] = if decay == 0.0 {
                    st.density_grid[gi].max(off_hit)
                } else {
                    (st.density_grid[gi] + off_hit * accum_scale).min(1.0)
                };
            }
        }

        // Layer 2: Pulse-ON signal top envelope (softly feathered; suppressed when clipped at top edge so blue STFT ribbons show cleanly)
        let mut prev_top: Option<isize> = None;
        for col in 0..DENSITY_W {
            let sig_row = sig_rows[col];
            let f_row = floor_row.max(sig_row);
            let exc = f_row - sig_row;
            if exc > 2 && sig_row > 2 {
                let mut h2 = (col as u64).wrapping_mul(1597334677) ^ tick.wrapping_mul(2246822519);
                h2 = h2.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let r_cap = ((h2 >> 16) & 0xFF) as f32 / 255.0;
                let cap_depth = ((exc as f32 * (0.10 + 0.12 * r_cap)).clamp(2.0, 14.0)) as isize;
                let r_lo = prev_top.unwrap_or(sig_row).min(sig_row);
                let r_hi = prev_top.unwrap_or(sig_row).max(sig_row);
                // Connect vertically along steep pulse edges, fading smoothly into blue/cyan below
                for rr in r_lo..=(r_hi + cap_depth).min(f_row) {
                    if rr < 0 || (rr as usize) >= DENSITY_H {
                        continue;
                    }
                    let d = ((rr - sig_row).max(0) as f32 / cap_depth.max(1) as f32).clamp(0.0, 1.0);
                    let fall = (1.0 - d) * (1.0 - d);
                    let on_hit = 0.03 + 0.23 * fall;
                    let gi = (rr as usize) * DENSITY_W + col;
                    st.density_grid[gi] = if decay == 0.0 {
                        st.density_grid[gi].max(on_hit)
                    } else {
                        (st.density_grid[gi] + on_hit * accum_scale * 0.50).min(1.0)
                    };
                }
                prev_top = Some(sig_row);
            } else {
                prev_top = None;
            }
        }

        // Layer 3: STFT window-straddle transition ripples (14 fine, organically jittered low-weight contours)
        let num_slices = 14_usize;
        for s in 0..num_slices {
            let mut sh = (s as u64).wrapping_mul(2246822519) ^ tick.wrapping_mul(3266489917);
            sh = sh.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let s_rand = ((sh >> 16) & 0xFF) as f32 / 255.0;
            let s_rand2 = ((sh >> 24) & 0xFF) as f32 / 255.0;
            let base_alpha = 0.08 + (s as f32 / (num_slices - 1) as f32) * 0.78;
            let alpha = (base_alpha + (s_rand - 0.5) * 0.065).clamp(0.05, 0.90);
            let phase = (tick as f32) * (0.09 + 0.06 * s_rand2) + (s as f32) * 1.93;
            let freq_a = 32.0 + (s as f32 * 7.3) % 29.0;
            let freq_b = 14.0 + (s as f32 * 5.1) % 19.0;
            let slice_w = (0.022 + 0.042 * alpha) * (0.65 + 0.7 * s_rand) * accum_scale;
            let mut prev_r: Option<isize> = None;
            for col in 0..DENSITY_W {
                let sig_row = sig_rows[col];
                let f_row = floor_row.max(sig_row);
                let exc = f_row - sig_row;
                if exc > 10 {
                    let u = col as f32 / (DENSITY_W - 1) as f32;
                    let mut ch = (col as u64).wrapping_mul(668265263) ^ (s as u64).wrapping_mul(1597334677) ^ tick;
                    ch = ch.wrapping_mul(2246822519);
                    let col_jit = (((ch >> 16) & 0xFF) as f32 / 255.0 - 0.5) * 2.6;
                    let ripple = (u * freq_a + phase).sin() * 2.8
                        + (u * freq_b - phase * 0.65).cos() * 1.9
                        + col_jit;
                    let ry = (f_row as f32 - alpha * (exc as f32) + ripple)
                        .round()
                        .clamp(sig_row as f32, f_row as f32) as isize;
                    let r_lo = prev_r.unwrap_or(ry).min(ry);
                    let r_hi = prev_r.unwrap_or(ry).max(ry);
                    for rr in r_lo..=r_hi {
                        if rr >= sig_row && rr <= f_row && rr >= 0 && (rr as usize) < DENSITY_H {
                            let gi = (rr as usize) * DENSITY_W + col;
                            st.density_grid[gi] = (st.density_grid[gi] + slice_w).min(1.0);
                        }
                    }
                    prev_r = Some(ry);
                } else {
                    prev_r = None;
                }
            }
        }
    }

    // Channel Power & OBW over active trace
    let active_t = &st.trace_sa[st.sa_active_trace.min(3)];
    let span = (f_stop - f_start).max(1.0);
    let chp_frac = (st.sa_chp_bw_hz / span).clamp(0.05, 0.95);
    let i0 = ((0.5 - chp_frac * 0.5) * pts as f64) as usize;
    let i1 = ((0.5 + chp_frac * 0.5) * pts as f64).min(pts as f64) as usize;
    let mut sum_mw = 0.0;
    for &dbm in &active_t[i0..i1.max(i0 + 1)] {
        sum_mw += 10.0_f64.powf(dbm / 10.0);
    }
    let avg_mw = sum_mw / (i1.saturating_sub(i0).max(1)) as f64;
    st.chp_power_dbm =
        10.0 * avg_mw.max(1e-18).log10() + 10.0 * (st.sa_chp_bw_hz / rbw).max(1.0).log10();

    // 99% OBW estimate
    let total_mw: f64 = active_t.iter().map(|&d| 10.0_f64.powf(d / 10.0)).sum();
    let mut cum = 0.0;
    let mut lo_idx = 0;
    let mut hi_idx = pts - 1;
    for (idx, &d) in active_t.iter().enumerate() {
        cum += 10.0_f64.powf(d / 10.0);
        if cum >= total_mw * 0.005 {
            lo_idx = idx;
            break;
        }
    }
    cum = 0.0;
    for (idx, &d) in active_t.iter().enumerate().rev() {
        cum += 10.0_f64.powf(d / 10.0);
        if cum >= total_mw * 0.005 {
            hi_idx = idx;
            break;
        }
    }
    st.obw_hz = ((hi_idx.saturating_sub(lo_idx)) as f64 / pts as f64) * span;

    // True adjacent-bin ACPR integration (lower & upper adjacent channels)
    let ch_bins = (i1.saturating_sub(i0)).max(6);
    let lo_a = i0.saturating_sub(ch_bins);
    let lo_b = i0;
    let hi_a = i1;
    let hi_b = (i1 + ch_bins).min(pts);
    let lo_mw: f64 = active_t[lo_a..lo_b].iter().map(|&d| 10.0_f64.powf(d / 10.0)).sum::<f64>() / (lo_b.saturating_sub(lo_a).max(1) as f64);
    let hi_mw: f64 = active_t[hi_a..hi_b].iter().map(|&d| 10.0_f64.powf(d / 10.0)).sum::<f64>() / (hi_b.saturating_sub(hi_a).max(1) as f64);
    st.acpr_lower_dbc = (10.0 * (lo_mw / avg_mw.max(1e-18)).max(1e-6).log10()).clamp(-85.0, 0.0);
    st.acpr_upper_dbc = (10.0 * (hi_mw / avg_mw.max(1e-18)).max(1e-6).log10()).clamp(-85.0, 0.0);

    if st.sa_recording && st.sa_avg_frames % 2 == 0 {
        if st.sa_recorded_frames.len() >= 120 {
            st.sa_recorded_frames.pop_front();
        }
        st.sa_recorded_frames.push_back(st.trace_sa[0].clone());
    } else if st.sa_playing && !st.sa_recorded_frames.is_empty() && st.sa_avg_frames % 2 == 0 {
        let idx = st.sa_playback_idx % st.sa_recorded_frames.len();
        st.trace_sa[0] = st.sa_recorded_frames[idx].clone();
        st.sa_playback_idx = (idx + 1) % st.sa_recorded_frames.len();
    }
}

fn update_pm_vvm(st: &mut InstrumentState) {
    let jit = (st.sim_time_s * 3.1).sin() * 0.08 + (st.sim_time_s * 7.7).cos() * 0.04;
    let mut best_dbm = -68.0 + jit;
    for em in &st.emitters {
        if em.active {
            let df = (em.freq_hz - st.pm_freq_hz).abs();
            if df < 50.0e6 {
                best_dbm = best_dbm.max(em.power_dbm + jit);
            }
        }
    }
    if best_dbm < -60.0 {
        best_dbm = -11.7 + jit;
    }
    st.pm_last_dbm = best_dbm + st.pm_offset_db;

    let res_delta = (st.vvm_freq_hz - st.dut.resonant_freq_hz) / 1.5e8;
    let raw_mag = if st.vvm_two_port {
        -0.42 - st.dut.cable_loss_db_per_m * 0.8 + jit * 0.2
    } else {
        -12.5 - 10.0 * (-res_delta * res_delta).exp() + jit * 0.3
    };
    let raw_phase = -((st.vvm_freq_hz / 1.0e8) * 14.8 + jit * 2.0)
        .rem_euclid(360.0)
        + 180.0;
    st.vvm_mag_db = raw_mag - st.vvm_zero_mag_db;
    st.vvm_phase_deg = raw_phase - st.vvm_zero_phase_deg;
}

pub fn update_markers(st: &mut InstrumentState) {
    for m in 0..6 {
        if !st.markers[m].active {
            continue;
        }
        let u = st.markers[m].norm_pos.clamp(0.0, 1.0);
        match st.mode {
            Mode::Cat => {
                let len = st.trace_cat.len().max(1);
                let idx = ((u * (len - 1) as f64).round() as usize).min(len - 1);
                let x = if st.cat_meas.is_dtf() {
                    st.cat_start_m + u * (st.cat_stop_m - st.cat_start_m)
                } else {
                    st.cat_f_start_hz + u * (st.cat_f_stop_hz - st.cat_f_start_hz)
                };
                st.markers[m].last_x_val = x;
                st.markers[m].last_y_val = st.trace_cat[idx];
            }
            Mode::Na => {
                let len = st.trace_na_scalar.len().max(1);
                let idx = ((u * (len - 1) as f64).round() as usize).min(len - 1);
                st.markers[m].last_x_val = if st.na_td_on {
                    st.na_td_start_ns + u * (st.na_td_stop_ns - st.na_td_start_ns)
                } else {
                    st.na_start_hz + u * (st.na_stop_hz - st.na_start_hz)
                };
                st.markers[m].last_y_val = st.trace_na_scalar[idx];
            }
            Mode::Sa => {
                let t = &st.trace_sa[st.sa_active_trace.min(3)];
                let len = t.len().max(1);
                let idx = ((u * (len - 1) as f64).round() as usize).min(len - 1);
                st.markers[m].last_x_val = if st.sa_span_hz <= 0.0 {
                    u * st.sa_zero_span_ms
                } else {
                    st.sa_start_hz() + u * (st.sa_stop_hz() - st.sa_start_hz())
                };
                let mut y_val = t[idx] + st.sa_unit.offset_db();
                if st.sa_noise_marker {
                    y_val -= 10.0 * st.sa_rbw_hz().max(1.0).log10();
                }
                st.markers[m].last_y_val = y_val;
            }
            Mode::Pm | Mode::Vvm | Mode::Pulse | Mode::PulseGen => {}
        }
    }
}

pub fn marker_peak_search(st: &mut InstrumentState) {
    let m = st.active_marker.min(5);
    st.markers[m].active = true;
    let slice: &[f64] = match st.mode {
        Mode::Cat => &st.trace_cat,
        Mode::Na => &st.trace_na_scalar,
        Mode::Sa => &st.trace_sa[st.sa_active_trace.min(3)],
        _ => return,
    };
    if let Some((best_i, _)) = slice
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
    {
        st.markers[m].norm_pos = best_i as f64 / (slice.len().saturating_sub(1).max(1)) as f64;
        update_markers(st);
    }
}

fn update_pulse_trace(st: &mut InstrumentState) {
    let pts = 401;
    let mut tr = Vec::with_capacity(pts);
    let duty = (st.pulse_duty_pct / 100.0).clamp(0.05, 0.8);
    let jit = (st.sim_time_s * 5.0).sin() * 0.15;
    for i in 0..pts {
        let u = i as f64 / (pts - 1) as f64;
        let phase = (u * 2.0) % 1.0;
        let edge = 0.02;
        let env = if phase < edge {
            phase / edge
        } else if phase < duty {
            1.0 + 0.04 * ((phase - edge) * 35.0).sin() * (-(phase - edge) * 14.0).exp()
        } else if phase < duty + edge {
            1.0 - (phase - duty) / edge
        } else {
            0.0
        };
        let p_dbm = -62.0 + (st.pulse_peak_dbm + 62.0) * env.clamp(0.0, 1.05) + jit;
        tr.push(p_dbm.clamp(-75.0, 25.0));
    }
    st.pulse_trace = tr;
    st.pulse_avg_dbm = st.pulse_peak_dbm + 10.0 * duty.log10();
}

fn apply_trace_math(st: &mut InstrumentState) {
    if matches!(st.trace_math_op, TraceMathOp::Off | TraceMathOp::DataAndMem) {
        return;
    }
    let op = st.trace_math_op;
    let target: Option<&mut Vec<f64>> = match st.mode {
        Mode::Cat => Some(&mut st.trace_cat),
        Mode::Na => Some(&mut st.trace_na_scalar),
        Mode::Sa => Some(&mut st.trace_sa[st.sa_active_trace.min(3)]),
        _ => None,
    };
    let Some(tr) = target else { return; };
    if st.mem_trace.len() != tr.len() {
        return;
    }
    for (d, &m) in tr.iter_mut().zip(st.mem_trace.iter()) {
        *d = match op {
            TraceMathOp::DataMinusMem => *d - m,
            TraceMathOp::DataPlusMem => *d + m,
            TraceMathOp::DataDivMem => *d / if m.abs() < 1e-3 { 1e-3 } else { m },
            _ => *d,
        };
    }
}

pub fn marker_next_peak(st: &mut InstrumentState, dir: i32) {
    let m = st.active_marker.min(5);
    st.markers[m].active = true;
    let slice: &[f64] = match st.mode {
        Mode::Cat => &st.trace_cat,
        Mode::Na => &st.trace_na_scalar,
        Mode::Sa => &st.trace_sa[st.sa_active_trace.min(3)],
        _ => return,
    };
    if slice.len() < 5 {
        return;
    }
    let cur_idx = ((st.markers[m].norm_pos * (slice.len() - 1) as f64).round() as usize).min(slice.len() - 1);
    let mut peaks: Vec<(usize, f64)> = Vec::new();
    for i in 2..slice.len() - 2 {
        if slice[i] > slice[i - 1] && slice[i] >= slice[i + 1] && slice[i] > slice[i - 2] + 0.5 && slice[i] > slice[i + 2] + 0.5 {
            peaks.push((i, slice[i]));
        }
    }
    if peaks.is_empty() {
        marker_peak_search(st);
        return;
    }
    let chosen = if dir > 0 {
        peaks.iter().find(|&&(i, _)| i > cur_idx + 2).copied().or_else(|| peaks.first().copied())
    } else if dir < 0 {
        peaks.iter().rev().find(|&&(i, _)| i + 2 < cur_idx).copied().or_else(|| peaks.last().copied())
    } else {
        // Next highest peak below current
        let cur_val = slice[cur_idx];
        peaks.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        peaks.iter().find(|&&(i, v)| i.abs_diff(cur_idx) > 3 && v <= cur_val).copied().or_else(|| peaks.first().copied())
    };
    if let Some((best_i, _)) = chosen {
        st.markers[m].norm_pos = best_i as f64 / (slice.len() - 1) as f64;
        update_markers(st);
    }
}
