use crate::canvas::{Canvas2D, Rgb};
use crate::spec::{
    format_freq, format_freq_compact, format_time_ms, CatMeas, DemodMode, DisplayTheme,
    InstrumentState, MenuId, Mode, NaParamConv, NaTraceLayout, SaTraceMode, SaView, SoftkeyTone,
    TraceMathOp, VnaFormat, DENSITY_H, DENSITY_W, LCD_H, LCD_W, N9918A_TEMP_SHUTDOWN_C, N9918A_TEMP_WARN_C,
};
use crate::ui_menus::softkeys_for_menu;

struct Palette {
    bg: Rgb,
    plot_bg: Rgb,
    grid: Rgb,
    frame: Rgb,
    text: Rgb,
    muted: Rgb,
    trace_1: Rgb,
    trace_2: Rgb,
    trace_3: Rgb,
    trace_4: Rgb,
    marker: Rgb,
    badge_bg: Rgb,
    badge_fg: Rgb,
    limit_pass: Rgb,
    limit_fail: Rgb,
}

fn palette_for(theme: DisplayTheme) -> Palette {
    match theme {
        DisplayTheme::Indoor | DisplayTheme::OutdoorDusk => Palette {
            bg: Rgb(0, 0, 0),
            plot_bg: Rgb(0, 0, 0),
            grid: Rgb(92, 100, 114),
            frame: Rgb(48, 128, 36),
            text: Rgb(235, 240, 248),
            muted: Rgb(165, 178, 198),
            trace_1: Rgb(245, 224, 52),
            trace_2: Rgb(78, 212, 248),
            trace_3: Rgb(238, 120, 232),
            trace_4: Rgb(110, 235, 120),
            marker: Rgb(255, 230, 64),
            badge_bg: Rgb(42, 78, 34),
            badge_fg: Rgb(178, 242, 112),
            limit_pass: Rgb(62, 214, 92),
            limit_fail: Rgb(244, 66, 66),
        },
        DisplayTheme::OutdoorClouds | DisplayTheme::OutdoorSun => Palette {
            bg: Rgb(244, 246, 250),
            plot_bg: Rgb(255, 255, 255),
            grid: Rgb(190, 198, 210),
            frame: Rgb(36, 118, 30),
            text: Rgb(14, 18, 24),
            muted: Rgb(75, 86, 102),
            trace_1: Rgb(0, 72, 188),
            trace_2: Rgb(186, 48, 22),
            trace_3: Rgb(140, 20, 150),
            trace_4: Rgb(18, 128, 42),
            marker: Rgb(200, 32, 32),
            badge_bg: Rgb(46, 98, 36),
            badge_fg: Rgb(236, 255, 210),
            limit_pass: Rgb(18, 148, 48),
            limit_fail: Rgb(210, 24, 24),
        },
        DisplayTheme::NightVision => Palette {
            bg: Rgb(0, 0, 0),
            plot_bg: Rgb(0, 0, 0),
            grid: Rgb(88, 22, 22),
            frame: Rgb(118, 28, 28),
            text: Rgb(246, 86, 86),
            muted: Rgb(178, 56, 56),
            trace_1: Rgb(255, 112, 92),
            trace_2: Rgb(220, 64, 64),
            trace_3: Rgb(255, 160, 110),
            trace_4: Rgb(190, 48, 48),
            marker: Rgb(255, 190, 120),
            badge_bg: Rgb(74, 14, 14),
            badge_fg: Rgb(255, 128, 128),
            limit_pass: Rgb(220, 96, 96),
            limit_fail: Rgb(255, 42, 42),
        },
    }
}

pub fn render_lcd(canvas: &mut Canvas2D, st: &InstrumentState) {
    if !st.power_on {
        canvas.clear(Rgb(2, 3, 5));
        return;
    }
    if st.boot_elapsed_s < 2.2 {
        render_boot_splash(canvas, st.boot_elapsed_s);
        return;
    }

    let pal = palette_for(st.effective_theme());
    canvas.clear(pal.bg);

    render_top_bar(canvas, st, &pal);

    if matches!(st.menu, MenuId::SystemInfo) {
        render_system_info(canvas, st, &pal);
    } else if matches!(st.menu, MenuId::LicensedOptions) {
        render_licensed_options(canvas, st, &pal);
    } else if matches!(st.menu, MenuId::CatQuickSettings | MenuId::NaQuickSettings) {
        render_quick_settings(canvas, st, &pal);
    } else {
        if !st.full_screen {
            render_sidebar(canvas, st, &pal);
        }
        match st.mode {
            Mode::Cat => render_cat_view(canvas, st, &pal),
            Mode::Na => render_na_view(canvas, st, &pal),
            Mode::Sa => render_sa_view(canvas, st, &pal),
            Mode::Pm => render_pm_view(canvas, st, &pal),
            Mode::Vvm => render_vvm_view(canvas, st, &pal),
            Mode::Pulse => render_pulse_view(canvas, st, &pal),
            Mode::PulseGen => render_pulse_gen_view(canvas, st, &pal),
        }
    }

    if st.sa_adc_over_range && st.mode == Mode::Sa {
        let (gx, gy, gw, _) = plot_bounds(st);
        let bw = 290.0_f32.min(gw - 8.0);
        let bx = gx + (gw - bw) * 0.5;
        let by = gy + 4.0;
        canvas.fill_rect(bx, by, bw, 18.0, Rgb(214, 24, 24));
        canvas.draw_text_centered("ADC Over Range (> +27 dBm)", bx + bw * 0.5, by + 3.0, 10.0, Rgb(255, 255, 255));
    }

    let status_tooltip: Option<(String, Rgb)> = if let Some(pm) = st.pending_mode {
        let app_name = if pm == Mode::Sa && st.sa_view == SaView::Density {
            "RTSA"
        } else {
            pm.badge()
        };
        Some((format!("Loading Application: {}", app_name), pal.text))
    } else if st.sa_align_tooltip_s > 0.0 && st.mode == Mode::Sa {
        Some(("Amplitude Alignment completed successfully".to_string(), Rgb(86, 130, 150)))
    } else {
        None
    };
    if let Some((msg, msg_col)) = status_tooltip {
        let (gx, gy, gw, base_gh) = plot_bounds(st);
        let (py, ph) = if st.mode == Mode::Sa && st.sa_view == SaView::Density {
            (48.0, base_gh)
        } else if st.mode == Mode::Sa && st.sa_view == SaView::Spectrogram {
            (222.0, 148.0)
        } else if st.mode == Mode::Sa
            && matches!(st.sa_view, SaView::ChannelPower | SaView::OccupiedBw | SaView::Acpr)
        {
            (gy, 196.0)
        } else if st.marker_table_on {
            (gy, base_gh - 80.0)
        } else {
            (gy, base_gh)
        };
        let bw = (canvas.measure_text(&msg, 10.5) + 22.0).max(228.0).min(gw - 4.0);
        let bh = 24.0;
        let bx = (gx + gw - bw - 1.0).max(gx + 2.0);
        let max_by = if st.dialog_active() { 381.0 - bh } else { py + ph - bh - 1.0 };
        let by = (py + ph - bh - 1.0).min(max_by).max(py + 2.0);
        canvas.fill_rect(bx, by, bw, bh, pal.plot_bg);
        canvas.stroke_rect(bx, by, bw, bh, pal.text, 1.2);
        canvas.draw_text_centered(&msg, bx + bw * 0.5, by + 6.5, 10.5, msg_col);
    }

    if st.entry_active {
        render_entry_bar(canvas, st, &pal);
    } else if st.toast_timer_s > 0.0 && st.status_toast == "Module not installed" {
        render_dialog_banner(canvas, st, &pal, &st.status_toast);
    } else if st.toast_timer_s > 0.0 && !st.status_toast.is_empty() {
        canvas.fill_rect(120.0, 401.0, 400.0, 22.0, pal.badge_bg);
        canvas.stroke_rect(120.0, 401.0, 400.0, 22.0, pal.frame, 1.0);
        canvas.draw_text_centered(&st.status_toast, 320.0, 405.0, 11.5, pal.badge_fg);
    }

    if !st.full_screen {
        render_softkeys(canvas, st);
    } else {
        canvas.draw_text_right("Full Screen (Press any key to exit)", 632.0, 462.0, 9.5, pal.muted);
    }
}

fn render_boot_splash(canvas: &mut Canvas2D, elapsed_s: f64) {
    canvas.fill_gradient_v(
        0.0,
        0.0,
        LCD_W as f32,
        320.0,
        Rgb(90, 132, 224),
        Rgb(218, 232, 252),
    );
    canvas.fill_rect(0.0, 320.0, LCD_W as f32, (LCD_H - 320) as f32, Rgb(2, 4, 12));

    let cx = 152.0;
    let cy = 62.0;
    let cw = 336.0;
    let ch = 356.0;
    canvas.fill_rect(cx, cy, cw, ch, Rgb(248, 250, 255));
    canvas.fill_gradient_v(cx, cy, 148.0, 242.0, Rgb(4, 32, 152), Rgb(12, 68, 212));

    let mut pts = Vec::new();
    for i in 0..72 {
        let x = cx + (i as f32 / 71.0) * 148.0;
        let peak = if (i as i32 - 42).abs() < 4 { -44.0 } else { 0.0 };
        let y = cy + 128.0 + ((i as f32 * 0.65).sin() * 12.0) + peak;
        pts.push((x, y));
    }
    canvas.draw_polyline(&pts, Rgb(220, 238, 255), 1.4);

    canvas.draw_text("FieldFox", cx + 164.0, cy + 52.0, 22.0, Rgb(26, 48, 122));
    canvas.draw_text("Analyzer", cx + 164.0, cy + 80.0, 14.0, Rgb(70, 88, 130));
    canvas.draw_text("N9918A 26.5 GHz", cx + 164.0, cy + 104.0, 11.0, Rgb(96, 110, 142));

    canvas.fill_rect(cx, cy + 242.0, cw, 114.0, Rgb(224, 36, 86));
    canvas.draw_text("KEYSIGHT", cx + 178.0, cy + 282.0, 18.0, Rgb(255, 255, 255));
    canvas.draw_text("TECHNOLOGIES", cx + 178.0, cy + 304.0, 10.0, Rgb(255, 224, 232));

    let pct = ((elapsed_s / 2.2) * 100.0).clamp(5.0, 100.0) as u32;
    canvas.fill_rect(cx + 8.0, cy + 248.0, 140.0, 90.0, Rgb(255, 255, 255));
    canvas.draw_text("Starting", cx + 14.0, cy + 258.0, 8.5, Rgb(48, 56, 72));
    canvas.draw_text("Applications...", cx + 14.0, cy + 273.0, 8.5, Rgb(48, 56, 72));
    canvas.fill_rect(cx + 14.0, cy + 312.0, 126.0, 14.0, Rgb(220, 224, 234));
    canvas.fill_rect(
        cx + 14.0,
        cy + 312.0,
        126.0 * (pct as f32 / 100.0),
        14.0,
        Rgb(54, 102, 214),
    );
    canvas.draw_text_centered(&format!("{}%", pct), cx + 77.0, cy + 313.0, 10.0, Rgb(255, 255, 255));
}

fn render_top_bar(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    canvas.draw_text(&st.user_header, 6.0, 3.0, 10.5, pal.muted);

    // Battery % + icon to the LEFT of Date/Time (matching real FieldFox image_0c21b0.png)
    if !st.gps_grid.is_empty() {
        canvas.draw_text_right(&format!("GRID {}", st.gps_grid), 322.0, 3.0, 9.5, Rgb(140, 224, 150));
    }
    canvas.draw_text_right(&format!("{}%", st.battery_pct), 372.0, 3.0, 9.5, pal.text);
    canvas.stroke_rect(378.0, 4.0, 28.0, 10.5, pal.text, 1.0);
    canvas.fill_rect(406.0, 7.0, 3.0, 4.5, pal.text);
    let bars = ((st.battery_pct as f32 / 25.0).ceil() as usize).clamp(1, 4);
    for b in 0..bars {
        canvas.fill_rect(380.5 + (b as f32) * 6.2, 6.0, 4.5, 6.5, Rgb(62, 214, 92));
    }

    let now_str = if !st.clock_override.is_empty() {
        st.clock_override.clone()
    } else {
        chrono::Local::now().format("%a, %d %b %Y %I:%M:%S %p").to_string()
    };
    canvas.draw_text_right(&now_str, 634.0, 3.0, 9.5, pal.text);

    if st.internal_temp_c >= N9918A_TEMP_WARN_C {
        canvas.fill_rect(260.0, 2.0, 116.0, 14.0, Rgb(212, 122, 16));
        canvas.draw_text_centered("73C TEMP CTRL", 318.0, 3.0, 9.5, Rgb(255, 255, 255));
    }


}

fn render_sidebar(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    // Narrow 38px left sidebar matching real FieldFox proportions (image_0c0f67.jpg)
    let badge_txt = if st.mode == Mode::Sa && st.sa_view == SaView::Density {
        "RTSA"
    } else {
        st.mode.badge()
    };
    let frame_h = if st.dialog_active() { 365.0 } else { 411.0 };
    canvas.stroke_rect(2.0, 18.0, 40.0, frame_h, pal.frame, 1.0);
    let badge_w = (canvas.measure_text(badge_txt, 9.5) + 6.0).clamp(22.0, 40.0);
    canvas.fill_rect(2.0, 18.0, badge_w, 16.0, pal.frame);
    canvas.draw_text_centered(badge_txt, 2.0 + badge_w * 0.5, 20.0, 9.5, Rgb(255, 255, 255));

    if st.hold {
        canvas.fill_rect(4.0, 38.0, 32.0, 13.0, Rgb(186, 36, 36));
        canvas.draw_text_centered("Hold", 20.0, 39.0, 9.0, Rgb(255, 255, 255));
    } else {
        // Blue/cyan elliptical continuous-sweep arrow matching image_0c21b0.png
        let ox = 16.0;
        let oy = 43.0;
        let mut oval = Vec::with_capacity(21);
        for k in 0..=20 {
            let a = (k as f32 / 20.0) * std::f32::consts::TAU * 0.85;
            oval.push((ox + a.cos() * 10.0, oy + a.sin() * 4.2));
        }
        canvas.draw_polyline(&oval, Rgb(92, 168, 255), 1.2);
        canvas.fill_rect(ox + 7.5, oy - 3.5, 3.5, 3.5, Rgb(92, 168, 255));
    }

    let mut y = 55.0;
    let step = 13.5;
    fn sb_item(canvas: &mut Canvas2D, y: &mut f32, step: f32, txt: &str, col: Rgb) {
        let max_w = 35.0;
        let sz = 9.5;
        if canvas.measure_text(txt, sz) <= max_w {
            canvas.draw_text(txt, 4.0, *y, sz, col);
            *y += step;
            return;
        }
        // Wrap cleanly onto subsequent lines inside the 36px sidebar
        let mut line = String::new();
        for ch in txt.chars() {
            let mut next = line.clone();
            next.push(ch);
            if !line.is_empty() && canvas.measure_text(&next, sz) > max_w {
                canvas.draw_text(&line, 4.0, *y, sz, col);
                *y += step - 1.5;
                line.clear();
            }
            line.push(ch);
        }
        if !line.is_empty() {
            canvas.draw_text(&line, 4.0, *y, sz, col);
            *y += step;
        }
    }

    match st.mode {
        Mode::Cat => {
            sb_item(canvas, &mut y, step, "Log", pal.text);
            sb_item(canvas, &mut y, step, &format!("{:.1}", st.cat_scale), pal.text);
            sb_item(canvas, &mut y, step, "dB/", pal.text);
            y += 10.0;
            if st.cat_cal_on {
                sb_item(canvas, &mut y, step, "Cal", pal.text);
                sb_item(canvas, &mut y, step, "ON*", pal.limit_pass);
            } else {
                sb_item(canvas, &mut y, step, "Cal", pal.muted);
                sb_item(canvas, &mut y, step, "Rdy", pal.muted);
            }
            y += 8.0;
            sb_item(canvas, &mut y, step, "VF", pal.muted);
            sb_item(canvas, &mut y, step, &format!("{:.3}", st.cat_vf), pal.text);
            y += 8.0;
            sb_item(canvas, &mut y, step, "Data", pal.text);
            y += 6.0;
            sb_item(canvas, &mut y, step, "Avg", pal.muted);
            if st.cat_avg_count > 1 {
                sb_item(canvas, &mut y, step, &format!("{}/{}", st.cat_avg_current, st.cat_avg_count), pal.marker);
            } else {
                sb_item(canvas, &mut y, step, "1", pal.text);
            }
            if st.cat_interf_rej {
                sb_item(canvas, &mut y, step, "IntfR", pal.limit_pass);
            }
        }
        Mode::Na => {
            sb_item(canvas, &mut y, step, st.na_format.title(), pal.text);
            sb_item(canvas, &mut y, step, &format!("{:.1}", st.na_scale), pal.text);
            let unit_div = match st.na_param_conv {
                NaParamConv::ZAuto => "Ohm/",
                NaParamConv::YAuto => "mS/",
                NaParamConv::InvS => "1/S",
                NaParamConv::Off => match st.na_format {
                    VnaFormat::Phase | VnaFormat::UnwrapPhase => "deg/",
                    VnaFormat::GroupDelay => "ns/",
                    VnaFormat::Vswr | VnaFormat::LinMag => "/div",
                    _ => "dB/",
                },
            };
            sb_item(canvas, &mut y, step, unit_div, pal.text);
            y += 10.0;
            match st.na_cal_mode {
                1 => {
                    sb_item(canvas, &mut y, step, "CAL", pal.limit_pass);
                    sb_item(canvas, &mut y, step, "ON Q", pal.limit_pass);
                }
                2 => {
                    sb_item(canvas, &mut y, step, "CAL", pal.limit_pass);
                    sb_item(canvas, &mut y, step, "ON U", pal.limit_pass);
                }
                _ => {
                    sb_item(canvas, &mut y, step, "Uncal", pal.muted);
                }
            }
            y += 8.0;
            sb_item(canvas, &mut y, step, "IFBW", pal.muted);
            sb_item(canvas, &mut y, step, &format_freq_compact(st.na_ifbw_hz()), pal.text);
            if st.na_avg_count > 1 {
                sb_item(canvas, &mut y, step, &format!("Avg{}", st.na_avg_count), pal.marker);
            }
            if st.na_smooth_on {
                sb_item(canvas, &mut y, step, "Smo", pal.limit_pass);
            }
            if st.na_port_ext_on {
                sb_item(canvas, &mut y, step, "PExt", pal.limit_pass);
            }
            if st.na_td_on {
                sb_item(canvas, &mut y, step, "TD", pal.trace_2);
            }
            if st.na_gate_on {
                sb_item(canvas, &mut y, step, "Gate", pal.marker);
            }
            if st.na_trig_ext {
                sb_item(canvas, &mut y, step, "Wait", pal.limit_fail);
            }
            if (st.na_z0_ohm - 75.0).abs() < 1.0 {
                sb_item(canvas, &mut y, step, "75ohm", pal.muted);
            }
        }
        Mode::Sa => {
            sb_item(canvas, &mut y, step, "Log", pal.text);
            sb_item(canvas, &mut y, step, &format!("{:.1}", st.sa_scale), pal.text);
            sb_item(canvas, &mut y, step, "dB/", pal.text);
            y += 10.0;
            if st.sa_source_on {
                sb_item(canvas, &mut y, step, "Srcw", pal.limit_pass);
            }
            if st.sa_preamp {
                sb_item(canvas, &mut y, step, "PA", pal.limit_pass);
            }
            if st.sa_ext_gain_db.abs() > 0.1 {
                sb_item(canvas, &mut y, step, "ExtG", pal.marker);
            }
            if st.sa_demod != DemodMode::Off {
                sb_item(canvas, &mut y, step, st.sa_demod.name(), pal.trace_2);
            }
            if st.sa_recording {
                sb_item(canvas, &mut y, step, "REC", pal.limit_fail);
            } else if st.sa_playing {
                sb_item(canvas, &mut y, step, "PLAY", pal.limit_pass);
            }
            y = y.max(198.0);
            sb_item(canvas, &mut y, step, st.sa_detector.short(), pal.text);

            // 1 2 3 4 Trace state strip
            let mut tx = 4.0;
            for i in 0..4 {
                let col = match i {
                    0 => pal.trace_1,
                    1 => pal.trace_2,
                    2 => pal.trace_3,
                    _ => pal.trace_4,
                };
                let c = if i == st.sa_active_trace { col } else { pal.muted };
                canvas.draw_text(&format!("{}", i + 1), tx, y, 9.5, c);
                let letter = st.sa_traces[i].letter();
                if letter != ' ' {
                    canvas.draw_text(&letter.to_string(), tx, y + 11.0, 9.5, col);
                }
                tx += 9.0;
            }
            y += 30.0;
            sb_item(canvas, &mut y, step, if st.sa_avg_power { "PAvg" } else { "LgAv" }, pal.muted);
            let sweep_lbl = if st.sa_span_hz <= 0.0 {
                "Time"
            } else if st.sa_sweep_fft && st.sa_rbw_hz() <= 200_000.0 {
                "FFT"
            } else {
                "Step"
            };
            canvas.draw_text(sweep_lbl, 4.0, 386.0, 9.5, pal.text);
        }
        Mode::Pm | Mode::Vvm => {
            sb_item(canvas, &mut y, step, "CW", pal.text);
            sb_item(
                canvas,
                &mut y,
                step,
                if st.hold { "HOLD" } else { "RUN" },
                if st.hold { pal.marker } else { pal.limit_pass },
            );
        }
        Mode::Pulse => {
            sb_item(canvas, &mut y, step, "Pulse", pal.text);
            sb_item(canvas, &mut y, step, "10.0", pal.text);
            sb_item(canvas, &mut y, step, "dB/", pal.text);
            y += 8.0;
            sb_item(
                canvas,
                &mut y,
                step,
                if st.hold { "HOLD" } else { "RUN" },
                if st.hold { pal.marker } else { pal.limit_pass },
            );
            y += 14.0;
            sb_item(canvas, &mut y, step, "Opt 330", pal.trace_2);
        }
        Mode::PulseGen => {
            sb_item(canvas, &mut y, step, "No Cal", pal.muted);
            y += 6.0;
            sb_item(canvas, &mut y, step, "Avg", pal.text);
            sb_item(canvas, &mut y, step, "10", pal.text);
            if st.pg_spec_monitor {
                y += 126.0;
                canvas.fill_rect(2.0, y, 24.0, 14.0, pal.frame);
                canvas.draw_text_centered("SA", 14.0, y + 1.5, 9.0, Rgb(255, 255, 255));
                y += 28.0;
                sb_item(canvas, &mut y, step, "20.0", pal.text);
                sb_item(canvas, &mut y, step, "dB/", pal.text);
            }
        }
    }
}

fn draw_limit_badge(canvas: &mut Canvas2D, txt: &str, x: f32, y: f32, col: Rgb) {
    let sz = 28.0;
    canvas.draw_text(txt, x, y, sz, col);
    canvas.draw_text(txt, x + 1.0, y, sz, col);
    canvas.draw_text(txt, x, y + 0.8, sz, col);
    canvas.draw_text(txt, x + 1.0, y + 0.8, sz, col);
}

fn draw_outer_green_frame(
    canvas: &mut Canvas2D,
    st: &InstrumentState,
    pal: &Palette,
    has_top: bool,
    has_bottom: bool,
) {
    if !has_top && !has_bottom {
        return;
    }
    let squish = if st.dialog_active() { 46.0 } else { 0.0 };
    let (_, gy, _, gh) = plot_bounds(st);
    let bottom_y = 18.0 + (if st.full_screen { 440.0 } else { 411.0 }) - squish;
    let (fx, fw) = if st.full_screen { (4.0, 632.0) } else { (42.0, 594.0) };
    if has_top {
        // Top bar rectangle touching top of graph & left sidebar right edge (x=42)
        canvas.stroke_rect(fx, 18.0, fw, (gy - 18.0).max(1.0), pal.frame, 1.0);
    }
    if has_bottom {
        // Bottom footer rectangle touching bottom of graph & left sidebar right edge (x=42)
        canvas.stroke_rect(fx, gy + gh, fw, (bottom_y - (gy + gh)).max(1.0), pal.frame, 1.0);
    }
}

fn plot_bounds(st: &InstrumentState) -> (f32, f32, f32, f32) {
    let squish = if st.dialog_active() { 46.0 } else { 0.0 };
    if st.full_screen {
        (38.0, 44.0, 592.0, 382.0 - squish)
    } else {
        (76.0, 48.0, 558.0, 339.0 - squish)
    }
}

fn draw_graticule(
    canvas: &mut Canvas2D,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    cols: usize,
    rows: usize,
    pal: &Palette,
) {
    canvas.fill_rect(x, y, w, h, pal.plot_bg);
    for c in 1..cols {
        let gx = x + (c as f32 / cols as f32) * w;
        canvas.draw_dashed_line(gx, y, gx, y + h, Rgb(108, 118, 134), 1.0, 2.0, 3.0);
    }
    for r in 1..rows {
        let gy = y + (r as f32 / rows as f32) * h;
        canvas.draw_dashed_line(x, gy, x + w, gy, Rgb(108, 118, 134), 1.0, 2.0, 3.0);
    }
    canvas.stroke_rect(x, y, w, h, Rgb(140, 148, 160), 0.9);
    // Authentic Keysight 45-degree beveled top corner ticks
    canvas.draw_line(x, y + 7.0, x + 7.0, y, Rgb(210, 218, 230), 1.4);
    canvas.draw_line(x + w - 7.0, y, x + w, y + 7.0, Rgb(210, 218, 230), 1.4);
}

fn draw_ref_arrow(canvas: &mut Canvas2D, gx: f32, gy: f32, gh: f32, ref_pos: u8, col: Rgb) {
    let ay = gy + ((ref_pos.min(8) as f32) / 8.0) * gh;
    canvas.draw_line(gx - 6.0, ay - 3.5, gx - 1.0, ay, col, 1.5);
    canvas.draw_line(gx - 6.0, ay + 3.5, gx - 1.0, ay, col, 1.5);
    canvas.draw_line(gx - 6.0, ay - 3.5, gx - 6.0, ay + 3.5, col, 1.5);
}

fn render_marker_table(canvas: &mut Canvas2D, st: &InstrumentState, gx: f32, ty: f32, gw: f32, pal: &Palette) {
    canvas.fill_rect(gx, ty, gw, 74.0, Rgb(10, 14, 22));
    canvas.stroke_rect(gx, ty, gw, 74.0, pal.grid, 1.0);
    canvas.draw_text("Mkr  Active", gx + 6.0, ty + 3.0, 9.5, pal.muted);
    canvas.draw_text("X-Axis", gx + 120.0, ty + 3.0, 9.5, pal.muted);
    canvas.draw_text("Y-Axis", gx + 280.0, ty + 3.0, 9.5, pal.muted);
    canvas.draw_text("Mode", gx + 420.0, ty + 3.0, 9.5, pal.muted);

    for (i, mk) in st.markers.iter().enumerate() {
        let row = i % 3;
        let col_off = if i >= 3 { gw * 0.5 } else { 0.0 };
        let ry = ty + 18.0 + (row as f32) * 18.0;
        let col = if mk.active {
            if i == st.active_marker { pal.marker } else { pal.text }
        } else {
            pal.muted
        };
        let x_txt = if !mk.active {
            "---".to_string()
        } else if st.mode == Mode::Cat && st.cat_meas.is_dtf() {
            if st.cat_dtf_feet {
                format!("{:.3} ft", mk.last_x_val * 3.28084)
            } else {
                format!("{:.3} m", mk.last_x_val)
            }
        } else if st.mode == Mode::Na && st.na_td_on {
            format!("{:.2} ns", mk.last_x_val)
        } else if st.mode == Mode::Sa && st.sa_span_hz <= 0.0 {
            format!("{:.2} ms", mk.last_x_val)
        } else {
            format_freq_compact(mk.last_x_val)
        };
        let y_txt = if !mk.active {
            "---".to_string()
        } else if st.mode == Mode::Sa {
            format!("{:.2} {}", mk.last_y_val, st.sa_unit.label())
        } else {
            format!("{:.2} dB", mk.last_y_val)
        };
        canvas.draw_text(
            &format!("M{}: {}  {}", i + 1, x_txt, y_txt),
            gx + 6.0 + col_off,
            ry,
            9.5,
            col,
        );
    }
}

fn render_cat_view(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    draw_outer_green_frame(canvas, st, pal, true, true);
    let (gx, gy, gw, base_gh) = plot_bounds(st);
    let gh = if st.marker_table_on {
        base_gh - 80.0
    } else {
        base_gh
    };
    let hdr_x = if st.full_screen { 12.0 } else { 48.0 };
    let line_w: f32 = if st.trace_wide { 2.4 } else { 1.35 };

    canvas.draw_text(&format!("Ref {:.2} dB", st.cat_ref_level), hdr_x, 22.0, 10.5, pal.text);
    canvas.draw_text_centered(st.cat_meas.title(), 320.0, 22.0, 11.0, pal.trace_1);

    let dist_mul = if st.cat_dtf_feet { 3.28084 } else { 1.0 };
    let dist_unit = if st.cat_dtf_feet { "ft" } else { "m" };

    let act_m = st.active_marker.min(5);
    let disp_m = if st.markers[act_m].active {
        Some((act_m, &st.markers[act_m]))
    } else {
        st.markers.iter().enumerate().find(|(_, m)| m.active)
    };
    if let Some((mi, mk)) = disp_m {
        let m_str = if st.cat_meas.is_dtf() {
            if st.cat_meas == CatMeas::DtfLin {
                format!("M{}: {:.6} {}  {:.3}", mi + 1, mk.last_x_val * dist_mul, dist_unit, mk.last_y_val)
            } else {
                format!("M{}: {:.6} {}  {:.3} dB", mi + 1, mk.last_x_val * dist_mul, dist_unit, mk.last_y_val)
            }
        } else {
            format!("M{}: {}  {:.2} dB", mi + 1, format_freq_compact(mk.last_x_val), mk.last_y_val)
        };
        canvas.draw_text_right(&m_str, 630.0, 21.5, 11.0, pal.marker);
    }

    if st.cat_meas == CatMeas::RlAndDtf {
        let half_h = (gh - 16.0) * 0.5;
        draw_graticule(canvas, gx, gy, gw, half_h, 10, 5, pal);
        plot_trace_into(canvas, &st.trace_cat_rl, gx, gy, gw, half_h, st.cat_ref_level, st.cat_scale * 2.0, 5, pal.trace_2, line_w);
        canvas.draw_text("RL (dB)", gx + 6.0, gy + 4.0, 9.5, pal.trace_2);

        let gy2 = gy + half_h + 16.0;
        draw_graticule(canvas, gx, gy2, gw, half_h, 10, 5, pal);
        plot_trace_into(canvas, &st.trace_cat, gx, gy2, gw, half_h, st.cat_ref_level, st.cat_scale * 2.0, 5, pal.trace_1, line_w);
        canvas.draw_text("DTF (dB)", gx + 6.0, gy2 + 4.0, 9.5, pal.trace_1);
    } else {
        draw_graticule(canvas, gx, gy, gw, gh, 10, 8, pal);
        let (top_val, scale_v) = if st.cat_meas.is_vswr() {
            (5.0, 0.5)
        } else if st.cat_meas == CatMeas::DtfLin {
            (1.0, 0.125)
        } else {
            (st.cat_ref_level + (st.cat_ref_pos as f64) * st.cat_scale, st.cat_scale)
        };
        for r in 1..8 {
            let val = top_val - (r as f64) * scale_v;
            let ly = gy + (r as f32 / 8.0) * gh - 5.0;
            let lbl = if st.cat_meas == CatMeas::DtfLin || st.cat_meas.is_vswr() {
                format!("{:.2}", val)
            } else {
                format!("{:.0}", val)
            };
            canvas.draw_text_right(&lbl, gx - 6.0, ly, 9.0, pal.muted);
        }
        // Reference Position triangle
        let ref_y = gy + ((st.cat_ref_pos.min(8) as f32) / 8.0) * gh;
        canvas.fill_diamond(gx - 4.0, ref_y, 3.5, pal.marker);

        if st.trace_math_op == TraceMathOp::DataAndMem && !st.mem_trace.is_empty() {
            plot_trace_into(canvas, &st.mem_trace, gx, gy, gw, gh, top_val, scale_v, 8, pal.trace_2, 1.1);
        }
        plot_trace_into(canvas, &st.trace_cat, gx, gy, gw, gh, top_val, scale_v, 8, pal.trace_1, line_w);

        if st.cat_limit_on && !st.cat_meas.is_vswr() && st.cat_meas != CatMeas::DtfLin {
            let norm_y = ((top_val - st.cat_limit_db) / (scale_v * 8.0)).clamp(0.0, 1.0) as f32;
            let ly = gy + norm_y * gh;
            let max_trace = st.trace_cat.iter().copied().fold(-100.0_f64, f64::max);
            let pass = max_trace <= st.cat_limit_db;
            let col = if pass { pal.limit_pass } else { pal.limit_fail };
            canvas.draw_line(gx, ly, gx + gw, ly, col, 1.5);
            draw_limit_badge(canvas, if pass { "Pass" } else { "Fail" }, gx + gw - 86.0, gy + 10.0, col);
        }

        draw_markers(canvas, st, gx, gy, gw, gh, top_val, scale_v, 8, pal);
    }

    if st.marker_table_on {
        render_marker_table(canvas, st, gx, gy + gh + 6.0, gw, pal);
    }

    let pwr_str = match st.cat_power_mode {
        1 => "Low".to_string(),
        2 => format!("{:.0}dBm", st.cat_power_dbm),
        _ => "High".to_string(),
    };
    let fy = (if st.full_screen { 428.0 } else { 392.0 }) - if st.dialog_active() { 46.0 } else { 0.0 };
    if st.cat_meas.is_dtf() {
        let res_m = st.cat_resolution_m();
        let res_str = if !st.cat_dtf_feet && res_m < 1.0 {
            format!("{:.2} mm", res_m * 1000.0)
        } else {
            format!("{:.3} {}", res_m * dist_mul, dist_unit)
        };
        let swp_ms = 145.0_f64.max(st.cat_min_swp_ms);

        canvas.draw_text(&format!("Start {:.3} {}  ({})", st.cat_start_m * dist_mul, dist_unit, format_freq_compact(st.cat_f_start_hz)), hdr_x, fy, 9.5, pal.text);
        canvas.draw_text(&format!("Points {}  Res {}", st.cat_points(), res_str), hdr_x, fy + 16.0, 9.5, pal.text);

        canvas.draw_text_centered(
            if st.cat_lowpass { "Mode: Lowpass" } else { "Mode: Bandpass" },
            344.0,
            fy,
            9.5,
            pal.text,
        );
        canvas.draw_text_centered(
            &format!("Output Power {}", pwr_str),
            344.0,
            fy + 16.0,
            9.5,
            pal.text,
        );

        canvas.draw_text_right(&format!("Stop {:.3} {}  ({})", st.cat_stop_m * dist_mul, dist_unit, format_freq_compact(st.cat_f_stop_hz)), 630.0, fy, 9.5, pal.text);
        canvas.draw_text_right(&format!("Swp {:.0} ms  Max {:.2} {}", swp_ms, st.cat_max_distance_m() * dist_mul, dist_unit), 630.0, fy + 16.0, 9.5, pal.text);
    } else {
        canvas.draw_text(&format!("Start {}", format_freq(st.cat_f_start_hz)), hdr_x, fy, 9.5, pal.text);
        canvas.draw_text(&format!("Points {}  Pwr {}", st.cat_points(), pwr_str), hdr_x, fy + 16.0, 9.5, pal.text);
        if st.cat_meas == CatMeas::CableLoss1Port && !st.trace_cat.is_empty() {
            let avg_loss: f64 = st.trace_cat.iter().sum::<f64>() / st.trace_cat.len() as f64;
            canvas.draw_text_centered(&format!("Avg Cable Loss: {:.2} dB", -avg_loss), 340.0, fy + 16.0, 9.5, pal.text);
        }
        canvas.draw_text_right(&format!("Stop {}", format_freq(st.cat_f_stop_hz)), 630.0, fy, 9.5, pal.text);
        canvas.draw_text_right(&format!("Swp {:.0} ms", 145.0_f64.max(st.cat_min_swp_ms)), 630.0, fy + 16.0, 9.5, pal.text);
    }
}

fn na_trace_top_scale(st: &InstrumentState, tr_idx: usize) -> (f64, f64) {
    let cfg = st.na_traces[tr_idx.min(3)];
    match st.na_param_conv {
        NaParamConv::ZAuto => return (200.0, 25.0),
        NaParamConv::YAuto => return (80.0, 10.0),
        NaParamConv::InvS if cfg.format == VnaFormat::LogMag => return (40.0, 5.0),
        _ => {}
    }
    match cfg.format {
        VnaFormat::Phase => (180.0, 45.0),
        VnaFormat::UnwrapPhase => (360.0, 90.0),
        VnaFormat::Vswr => (5.0, 0.5),
        VnaFormat::LinMag => (1.0, 0.125),
        VnaFormat::GroupDelay => (10.0, 1.25),
        _ => (cfg.ref_level + (cfg.ref_pos as f64) * cfg.scale, cfg.scale),
    }
}

fn render_na_view(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    draw_outer_green_frame(canvas, st, pal, true, true);
    let (gx, gy, gw, base_gh) = plot_bounds(st);
    let gh = if st.marker_table_on { base_gh - 80.0 } else { base_gh };
    let hdr_x = if st.full_screen { 12.0 } else { 48.0 };
    let line_w: f32 = if st.trace_wide { 2.4 } else { 1.35 };
    let tr_colors = [pal.trace_1, pal.trace_2, pal.trace_3, pal.trace_4];

    let unit_str = match st.na_param_conv {
        NaParamConv::ZAuto => "Ohm",
        NaParamConv::YAuto => "mS",
        NaParamConv::InvS => "1/S",
        NaParamConv::Off => match st.na_format {
            VnaFormat::Phase | VnaFormat::UnwrapPhase => "deg",
            VnaFormat::GroupDelay => "ns",
            _ => "dB",
        },
    };
    canvas.draw_text(&format!("Ref {:.2} {}", st.na_ref_level, unit_str), hdr_x, 22.0, 10.5, pal.text);
    let td_tag = if st.na_td_on { " [TD]" } else { "" };
    canvas.draw_text_centered(
        &format!("Tr{} {}  {}{}", st.na_active_trace + 1, st.na_meas.title(), st.na_format.title(), td_tag),
        336.0,
        22.0,
        11.0,
        tr_colors[st.na_active_trace.min(3)],
    );

    if let Some(m0) = st.markers.first().filter(|m| m.active) {
        let mx = if st.na_td_on {
            format!("{:.2} ns", m0.last_x_val)
        } else {
            format_freq_compact(m0.last_x_val)
        };
        let m_str = format!("M1: {}  {:.2} {}", mx, m0.last_y_val, unit_str);
        canvas.draw_text_right(&m_str, 630.0, 22.0, 10.5, pal.marker);
    }

    let layout = if st.na_layout != NaTraceLayout::X1 {
        st.na_layout
    } else if st.na_dual_trace {
        NaTraceLayout::X2H
    } else {
        NaTraceLayout::X1
    };

    if matches!(st.na_format, VnaFormat::Smith | VnaFormat::Polar) && layout == NaTraceLayout::X1 && !st.na_td_on {
        canvas.fill_rect(gx, gy, gw, gh, pal.plot_bg);
        canvas.stroke_rect(gx, gy, gw, gh, pal.muted, 1.0);
        let cx = gx + gw * 0.52;
        let cy = gy + gh * 0.5;
        let r0 = gh * 0.44;
        let outer_col = Rgb(146, 154, 166);
        let grid_col = Rgb(116, 124, 136);

        // Outer unit circle
        canvas.stroke_circle(cx, cy, r0, outer_col, 1.25);
        // Horizontal real axis (dotted/dashed)
        canvas.draw_dashed_line(cx - r0, cy, cx + r0, cy, grid_col, 0.9, 2.0, 2.0);

        if st.na_format == VnaFormat::Smith {
            // Left reference impedance callout
            canvas.draw_text("50 Ohm", gx + 20.0, gy + gh * 0.24, 10.0, pal.text);

            // Real-axis origin and infinity labels
            canvas.draw_text_right("0", cx - r0 - 8.0, cy - 5.0, 8.0, pal.text);
            canvas.draw_text("inf", cx + r0 + 6.0, cy - 5.0, 8.0, pal.text);

            // Constant-resistance dashed circles: 10, 25, 50, 100, 250 Ohm (r_norm = 0.2, 0.5, 1.0, 2.0, 5.0)
            let r_vals: [(f32, &str); 5] = [
                (0.2, "10"),
                (0.5, "25"),
                (1.0, "50"),
                (2.0, "100"),
                (5.0, "250"),
            ];
            for &(r_norm, lbl) in &r_vals {
                let rad = r0 / (1.0 + r_norm);
                let center_x = cx + r0 - rad;
                let segs = ((rad * 0.65).round() as usize).clamp(32, 96);
                for s in (0..segs).step_by(2) {
                    let a0 = (s as f32 / segs as f32) * std::f32::consts::TAU;
                    let a1 = ((s + 1) as f32 / segs as f32) * std::f32::consts::TAU;
                    let x0 = center_x + rad * a0.cos();
                    let y0 = cy + rad * a0.sin();
                    let x1 = center_x + rad * a1.cos();
                    let y1 = cy + rad * a1.sin();
                    canvas.draw_line(x0, y0, x1, y1, grid_col, 0.85);
                }
                // Label on the real axis just inside left crossing of this resistance circle
                let lx = center_x - rad + 4.0;
                canvas.draw_text(lbl, lx, cy - 11.0, 7.6, pal.text);
            }

            // Constant-reactance dashed arcs: +/-j10, +/-j25, +/-j50, +/-j100, +/-j250 Ohm
            let x_vals: [(f32, &str, &str); 5] = [
                (0.2, "j10", "-j10"),
                (0.5, "j25", "-j25"),
                (1.0, "j50", "-j50"),
                (2.0, "j100", "-j100"),
                (5.0, "j250", "-j250"),
            ];
            for &(x_abs, lbl_pos, lbl_neg) in &x_vals {
                for &sign in &[1.0_f32, -1.0_f32] {
                    let x_norm = x_abs * sign;
                    let rad = r0 / x_abs;
                    let center_x = cx + r0;
                    let center_y = cy - r0 / x_norm;
                    // Sample full circle of this reactance curve, drawing dashed segments clipped inside unit circle
                    let segs = 180_usize;
                    for s in (0..segs).step_by(2) {
                        let a0 = (s as f32 / segs as f32) * std::f32::consts::TAU;
                        let a1 = ((s + 1) as f32 / segs as f32) * std::f32::consts::TAU;
                        let x0 = center_x + rad * a0.cos();
                        let y0 = center_y + rad * a0.sin();
                        let x1 = center_x + rad * a1.cos();
                        let y1 = center_y + rad * a1.sin();
                        let d0 = (x0 - cx) * (x0 - cx) + (y0 - cy) * (y0 - cy);
                        let d1 = (x1 - cx) * (x1 - cx) + (y1 - cy) * (y1 - cy);
                        if d0 <= r0 * r0 && d1 <= r0 * r0 {
                            canvas.draw_line(x0, y0, x1, y1, grid_col, 0.85);
                        }
                    }
                    // Outer perimeter label where reactance arc meets unit circle:
                    // Gamma = (j*x - 1) / (j*x + 1) = (x^2 - 1)/(x^2 + 1) + j * (2x)/(x^2 + 1)
                    let denom = x_norm * x_norm + 1.0;
                    let gx_n = (x_norm * x_norm - 1.0) / denom;
                    let gy_n = -(2.0 * x_norm) / denom;
                    let lx = cx + gx_n * (r0 + 16.0);
                    let ly = cy + gy_n * (r0 + 11.0) - 5.0;
                    let lbl = if sign > 0.0 { lbl_pos } else { lbl_neg };
                    canvas.draw_text_centered(lbl, lx, ly, 7.6, pal.text);
                }
            }
        } else {
            canvas.draw_dashed_line(cx, cy - r0, cx, cy + r0, grid_col, 0.9, 2.0, 2.0);
            for &frac in &[0.25_f32, 0.5, 0.75] {
                canvas.stroke_circle(cx, cy, r0 * frac, grid_col, 0.9);
            }
        }

        // Complex reflection coefficient trace
        let mut pts = Vec::with_capacity(st.trace_na_complex.len());
        for &(re, im) in &st.trace_na_complex {
            pts.push((cx + (re as f32) * r0, cy - (im as f32) * r0));
        }
        canvas.draw_polyline(&pts, pal.trace_1, line_w.max(1.5));

        // Active marker diamond directly on the Smith/Polar trace + Z = R + jX readout
        if st.na_format == VnaFormat::Smith && !st.trace_na_complex.is_empty() {
            let act_m = st.active_marker.min(5);
            let m_opt = if st.markers[act_m].active {
                Some((act_m, &st.markers[act_m]))
            } else {
                st.markers.iter().enumerate().find(|(_, m)| m.active)
            };
            if let Some((mi, mk)) = m_opt {
                let idx = ((mk.norm_pos.clamp(0.0, 1.0)) * (st.trace_na_complex.len() - 1) as f64).round() as usize;
                let (re, im) = st.trace_na_complex[idx];
                let mx = cx + (re as f32) * r0;
                let my = cy - (im as f32) * r0;
                canvas.fill_diamond(mx, my, 4.5, pal.marker);
                // Convert reflection Gamma -> impedance Z = Z0 * (1 + G)/(1 - G)
                let dr = 1.0 - re;
                let di = -im;
                let denom = (dr * dr + di * di).max(1e-6);
                let z_r = 50.0 * ((1.0 + re) * dr + im * di) / denom;
                let z_x = 50.0 * (im * dr - (1.0 + re) * di) / denom;
                let sign_ch = if z_x >= 0.0 { "+" } else { "-" };
                let z_txt = format!("M{}: {:.1} Ohm {}j{:.1} Ohm", mi + 1, z_r, sign_ch, z_x.abs());
                canvas.draw_text_right(&z_txt, gx + gw - 8.0, gy + 6.0, 8.8, pal.marker);
            }
        }
    } else if layout == NaTraceLayout::X1 {
        draw_graticule(canvas, gx, gy, gw, gh, 10, 8, pal);
        let (top_val, scale_v) = na_trace_top_scale(st, st.na_active_trace);
        for r in 1..8 {
            let val = top_val - (r as f64) * scale_v;
            let ly = gy + (r as f32 / 8.0) * gh - 5.0;
            canvas.draw_text_right(&format!("{:.0}", val), gx - 6.0, ly, 9.5, pal.muted);
        }
        let ref_y = gy + ((st.na_ref_pos.min(8) as f32) / 8.0) * gh;
        canvas.fill_diamond(gx - 4.0, ref_y, 3.5, pal.marker);
        if st.trace_math_op == TraceMathOp::DataAndMem && !st.mem_trace.is_empty() {
            plot_trace_into(canvas, &st.mem_trace, gx, gy, gw, gh, top_val, scale_v, 8, pal.trace_2, 1.1);
        }
        plot_trace_into(canvas, &st.trace_na_scalar, gx, gy, gw, gh, top_val, scale_v, 8, pal.trace_1, line_w);
        if st.na_limit_on && !st.trace_na_scalar.is_empty() {
            let norm_y = ((top_val - st.na_limit_db) / (scale_v * 8.0)).clamp(0.0, 1.0) as f32;
            let ly = gy + norm_y * gh;
            let max_trace = st.trace_na_scalar.iter().copied().fold(-200.0_f64, f64::max);
            let pass = max_trace <= st.na_limit_db;
            let col = if pass { pal.limit_pass } else { pal.limit_fail };
            canvas.draw_line(gx, ly, gx + gw, ly, col, 1.5);
            draw_limit_badge(canvas, if pass { "Pass" } else { "Fail" }, gx + gw - 86.0, gy + 10.0, col);
        }
        if st.na_td_on && st.na_gate_on {
            let td_span = (st.na_td_stop_ns - st.na_td_start_ns).max(0.5);
            let gs = ((st.na_gate_start_ns - st.na_td_start_ns) / td_span).clamp(0.0, 1.0) as f32;
            let ge = ((st.na_gate_stop_ns - st.na_td_start_ns) / td_span).clamp(0.0, 1.0) as f32;
            let x1 = gx + gs * gw;
            let x2 = gx + ge * gw;
            let gcol = if st.na_gate_notch { pal.limit_fail } else { pal.limit_pass };
            canvas.draw_line(x1, gy, x1, gy + gh, gcol, 1.5);
            canvas.draw_line(x2, gy, x2, gy + gh, gcol, 1.5);
            canvas.draw_text("G1", x1 + 3.0, gy + 4.0, 9.0, gcol);
            canvas.draw_text("G2", x2 + 3.0, gy + 4.0, 9.0, gcol);
        }
        draw_markers(canvas, st, gx, gy, gw, gh, top_val, scale_v, 8, pal);
    } else if layout == NaTraceLayout::X2 {
        draw_graticule(canvas, gx, gy, gw, gh, 10, 8, pal);
        let (top_val, scale_v) = na_trace_top_scale(st, 0);
        for tr_i in 0..2 {
            plot_trace_into(canvas, &st.na_trace_buffers[tr_i], gx, gy, gw, gh, top_val, scale_v, 8, tr_colors[tr_i], line_w);
            let lbl = format!("Tr{} {}", tr_i + 1, st.na_traces[tr_i].meas.title());
            canvas.draw_text(&lbl, gx + 6.0 + (tr_i as f32) * 85.0, gy + 4.0, 9.5, tr_colors[tr_i]);
        }
        draw_markers(canvas, st, gx, gy, gw, gh, top_val, scale_v, 8, pal);
    } else {
        let rects: Vec<(f32, f32, f32, f32)> = match layout {
            NaTraceLayout::X2H => {
                let hh = (gh - 12.0) * 0.5;
                vec![(gx, gy, gw, hh), (gx, gy + hh + 12.0, gw, hh)]
            }
            NaTraceLayout::X3H => {
                let hh = (gh - 20.0) / 3.0;
                vec![(gx, gy, gw, hh), (gx, gy + hh + 10.0, gw, hh), (gx, gy + (hh + 10.0) * 2.0, gw, hh)]
            }
            NaTraceLayout::X3 => {
                let hh = (gh - 12.0) * 0.5;
                let hw = (gw - 12.0) * 0.5;
                vec![(gx, gy, gw, hh), (gx, gy + hh + 12.0, hw, hh), (gx + hw + 12.0, gy + hh + 12.0, hw, hh)]
            }
            _ => {
                let hh = (gh - 12.0) * 0.5;
                let hw = (gw - 12.0) * 0.5;
                vec![
                    (gx, gy, hw, hh),
                    (gx + hw + 12.0, gy, hw, hh),
                    (gx, gy + hh + 12.0, hw, hh),
                    (gx + hw + 12.0, gy + hh + 12.0, hw, hh),
                ]
            }
        };
        for (tr_i, (rx, ry, rw, rh)) in rects.iter().enumerate() {
            draw_graticule(canvas, *rx, *ry, *rw, *rh, 8, 4, pal);
            if tr_i == st.na_active_trace {
                canvas.stroke_rect(*rx, *ry, *rw, *rh, pal.marker, 1.2);
            }
            let (top_val, scale_v) = na_trace_top_scale(st, tr_i);
            plot_trace_into(canvas, &st.na_trace_buffers[tr_i], *rx, *ry, *rw, *rh, top_val, scale_v * 2.0, 4, tr_colors[tr_i], line_w);
            let cfg = st.na_traces[tr_i];
            canvas.draw_text(&format!("Tr{} {} {}", tr_i + 1, cfg.meas.title(), cfg.format.title()), *rx + 5.0, *ry + 4.0, 9.0, tr_colors[tr_i]);
        }
    }

    if st.marker_table_on {
        render_marker_table(canvas, st, gx, gy + gh + 6.0, gw, pal);
    }

    let fy = (if st.full_screen { 430.0 } else { 392.0 }) - if st.dialog_active() { 46.0 } else { 0.0 };
    if st.na_td_on {
        canvas.draw_text(&format!("TD Start {:.2} ns", st.na_td_start_ns), hdr_x, fy, 9.5, pal.text);
        canvas.draw_text(&format!("Stimulus: {}  Win: {}", st.na_td_stimulus.name(), st.na_td_window.name()), hdr_x, fy + 17.0, 9.5, pal.text);
        canvas.draw_text_right(&format!("TD Stop {:.2} ns", st.na_td_stop_ns), 630.0, fy, 9.5, pal.text);
        canvas.draw_text_right(&format!("Pts {}", st.na_points()), 630.0, fy + 17.0, 9.5, pal.text);
    } else {
        let pwr_str = match st.na_power_mode {
            0 => "High".to_string(),
            1 => "Low".to_string(),
            _ => format!("{:.0}dBm", st.na_power_dbm),
        };
        canvas.draw_text(&format!("Start {}", format_freq(st.na_start_hz)), hdr_x, fy, 9.5, pal.text);
        canvas.draw_text(&format!("IF BW {}  Pwr {}  Z0 {:.0}", format_freq_compact(st.na_ifbw_hz()), pwr_str, st.na_z0_ohm), hdr_x, fy + 17.0, 9.5, pal.text);
        canvas.draw_text_right(&format!("Stop {}", format_freq(st.na_stop_hz)), 630.0, fy, 9.5, pal.text);
        canvas.draw_text_right(&format!("Pts {}", st.na_points()), 630.0, fy + 17.0, 9.5, pal.text);
    }
}

fn render_sa_view(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    let (gx, gy, gw, base_gh) = plot_bounds(st);
    let hdr_x = if st.full_screen { 12.0 } else { 48.0 };
    let line_w: f32 = if st.trace_wide { 2.4 } else { 1.35 };
    let unit_off = st.sa_unit.offset_db();
    let unit_lbl = st.sa_unit.label();
    let top_val = st.sa_ref_level + unit_off + (st.sa_ref_pos as f64) * st.sa_scale;

    let atten_str = if st.sa_atten_auto {
        format!("Atten {:.0} dB", (st.sa_ref_level + 20.0).clamp(5.0, 30.0))
    } else {
        format!("#Atten {:.0} dB", st.sa_atten_db)
    };

    if st.sa_view == SaView::Density {
        // Authentic Keysight FieldFox RTSA (Option 350) Density Spectrum View
        let fx = if st.full_screen { 4.0 } else { 42.0 };
        let fw = 636.0 - fx;
        let dy_top = 48.0;
        let dh_bot = dy_top + base_gh;
        let d_bottom = 18.0 + if st.dialog_active() { 365.0 } else { 411.0 };
        // Top bar rectangle touching Density graph top & sidebar right edge (x=42)
        canvas.stroke_rect(fx, 18.0, fw, (dy_top - 18.0).max(1.0), pal.frame, 1.0);
        // Bottom footer rectangle touching Density graph bottom & sidebar right edge (x=42)
        canvas.stroke_rect(fx, dh_bot, fw, (d_bottom - dh_bot).max(1.0), pal.frame, 1.0);

        canvas.draw_text(&format!("Ref {:.2} {}", top_val, unit_lbl), hdr_x, 21.0, 9.5, pal.text);
        canvas.draw_text(&atten_str, hdr_x + 126.0, 21.0, 9.5, pal.text);
        if st.sa_ext_gain_db.abs() > 0.01 {
            canvas.draw_text(&format!("Ext Gain {:.0} dB", st.sa_ext_gain_db), hdr_x + 126.0, 32.0, 7.8, pal.muted);
        }
        canvas.draw_text("100% POI 12.0 us", hdr_x + 224.0, 21.0, 8.8, pal.text);
        canvas.draw_text("Min Detectable 180 ns", hdr_x + 224.0, 32.0, 7.8, pal.muted);

        // Logarithmic persistence color legend with tick marks (0.1% / 1% / 10% / 100%)
        let leg_x = 466.0;
        let leg_w = 154.0;
        let leg_y = 33.0;
        let ticks_lbl = [("0.1%", 0.0_f32), ("1%", 0.33_f32), ("10%", 0.66_f32), ("100%", 1.0_f32)];
        for (lbl, pos) in ticks_lbl.iter() {
            let tx = leg_x + pos * leg_w;
            canvas.draw_line(tx, leg_y - 4.0, tx, leg_y, pal.muted, 0.8);
            if *pos >= 0.99 {
                canvas.draw_text_right(lbl, tx + 4.0, 20.0, 7.5, pal.muted);
            } else if *pos <= 0.01 {
                canvas.draw_text(lbl, tx - 2.0, 20.0, 7.5, pal.muted);
            } else {
                canvas.draw_text_centered(lbl, tx, 20.0, 7.5, pal.muted);
            }
        }
        let lsteps = leg_w as i32;
        for px in 0..lsteps {
            let t = px as f32 / (lsteps - 1).max(1) as f32;
            canvas.fill_rect(leg_x + px as f32, leg_y, 1.5, 6.5, density_color(t));
        }

        let dy = 48.0;
        let dh = base_gh;
        canvas.fill_rect(gx, dy, gw, dh, pal.plot_bg);

        // Direct pixel-by-pixel heatmap blitting (no blocky rectangles)
        if st.density_grid.len() == DENSITY_W * DENSITY_H {
            let x0 = gx.round() as i32;
            let y0 = dy.round() as i32;
            let pw = gw.round() as i32;
            let ph = dh.round() as i32;
            for py in 0..ph {
                let fy = (py as f32 / (ph - 1).max(1) as f32) * (DENSITY_H - 1) as f32;
                let r0 = (fy.floor() as usize).min(DENSITY_H - 1);
                let r1 = (r0 + 1).min(DENSITY_H - 1);
                let wy = fy - r0 as f32;
                let row0 = r0 * DENSITY_W;
                let row1 = r1 * DENSITY_W;
                for px in 0..pw {
                    let fx_idx = (px as f32 / (pw - 1).max(1) as f32) * (DENSITY_W - 1) as f32;
                    let c0 = (fx_idx.floor() as usize).min(DENSITY_W - 1);
                    let c1 = (c0 + 1).min(DENSITY_W - 1);
                    let wx = fx_idx - c0 as f32;
                    let v00 = st.density_grid[row0 + c0];
                    let v10 = st.density_grid[row0 + c1];
                    let v01 = st.density_grid[row1 + c0];
                    let v11 = st.density_grid[row1 + c1];
                    let v0 = v00 + (v10 - v00) * wx;
                    let v1 = v01 + (v11 - v01) * wx;
                    let hit = v0 + (v1 - v0) * wy;
                    if hit > 0.015 {
                        let k = 10.0_f32;
                        let norm = ((1.0 + k * hit).ln() / (1.0 + k).ln()).clamp(0.0, 1.0);
                        canvas.set_pixel(x0 + px, y0 + py, density_color(norm));
                    }
                }
            }
        }

        // Crisp subtle dotted grid overlay
        for i in 1..10 {
            let xx = gx + (i as f32 / 10.0) * gw;
            canvas.draw_dashed_line(xx, dy, xx, dy + dh, pal.grid, 1.0, 2.0, 3.0);
        }
        for i in 1..8 {
            let yy = dy + (i as f32 / 8.0) * dh;
            canvas.draw_dashed_line(gx, yy, gx + gw, yy, pal.grid, 1.0, 2.0, 3.0);
        }
        canvas.stroke_rect(gx, dy, gw, dh, pal.muted, 0.9);

        // Authentic Keysight 45-degree beveled top corner ticks
        canvas.draw_line(gx, dy + 7.0, gx + 7.0, dy, pal.text, 1.4);
        canvas.draw_line(gx + gw - 7.0, dy, gx + gw, dy + 7.0, pal.text, 1.4);

        // Live razor-sharp vector trace ridge along the current sweep
        let active_tr = &st.trace_sa[st.sa_active_trace.min(3)];
        if active_tr.len() >= 2 {
            let mut pts = Vec::with_capacity(active_tr.len());
            for (i, &val_dbm) in active_tr.iter().enumerate() {
                let u = i as f32 / (active_tr.len() - 1).max(1) as f32;
                let norm = ((top_val - (val_dbm + unit_off)) / (8.0 * st.sa_scale)).clamp(0.0, 1.0) as f32;
                pts.push((gx + u * gw, dy + norm * dh));
            }
            canvas.draw_polyline(&pts, Rgb(255, 240, 110), 1.25);
        }

        // Active markers overlaid on Density Spectrum
        draw_markers(canvas, st, gx, dy, gw, dh, top_val, st.sa_scale, 8, pal);
        let act_m = st.active_marker.min(5);
        let disp_m = if st.markers[act_m].active {
            Some((act_m, &st.markers[act_m]))
        } else {
            st.markers.iter().enumerate().find(|(_, m)| m.active)
        };
        if let Some((mi, mk)) = disp_m {
            let x_str = if st.sa_span_hz <= 0.0 {
                format!("{:.2} ms", mk.last_x_val)
            } else {
                format_freq_compact(mk.last_x_val)
            };
            let y_unit = if st.sa_noise_marker { format!("{}/Hz", unit_lbl) } else { unit_lbl.to_string() };
            let m_str = format!("M{}: {}  {:.2} {}", mi + 1, x_str, mk.last_y_val, y_unit);
            canvas.fill_rect_alpha(gx + gw - 196.0, dy + 4.0, 192.0, 15.0, pal.plot_bg, 170);
            canvas.draw_text_right(&m_str, gx + gw - 8.0, dy + 6.5, 9.2, pal.marker);
        }

        for i in 1..8 {
            let yy = dy + (i as f32 / 8.0) * dh - 4.0;
            let lbl = format!("{:.1}", top_val - (i as f64) * st.sa_scale);
            canvas.draw_text_right(&lbl, gx - 6.0, yy, 7.6, pal.muted);
        }

        let p_str = if st.rtsa_persistence_s == 0.0 {
            "Persistence 0 s".to_string()
        } else if st.rtsa_persistence_s < 0.0 {
            "Persistence Inf".to_string()
        } else {
            format!("Persistence {:.1} s", st.rtsa_persistence_s)
        };
        let foot_y = if st.dialog_active() { 346.0 } else { 392.0 };
        canvas.draw_text(&format!("Center {}", format_freq(st.sa_center_hz)), hdr_x, foot_y, 9.5, pal.text);
        canvas.draw_text_centered("IF Path 100 MHz", 340.0, foot_y, 9.5, pal.text);
        canvas.draw_text_right(&format!("Span {}", format_freq(st.sa_span_hz)), 628.0, foot_y, 9.5, pal.text);
        canvas.draw_text(&format!("Res BW {}", format_freq(st.sa_rbw_hz())), hdr_x, foot_y + 17.0, 9.5, pal.text);
        canvas.draw_text_centered(&p_str, 340.0, foot_y + 17.0, 9.5, pal.text);
        canvas.draw_text_right("Acq Time 20.0 ms (401 pts)", 628.0, foot_y + 17.0, 9.5, pal.text);
        return;
    }

    if st.sa_view == SaView::Spectrogram {
        // Real FieldFox Spectrogram layout (image_0c0f67.jpg):
        // Top color legend (0 .. -150 dBm) + axis ticks + rainbow bar + waterfall
        let ax_x0 = 392.0;
        let ax_w = 185.0;
        let ax_y = 32.0;
        canvas.draw_line(ax_x0, ax_y, ax_x0 + ax_w, ax_y, pal.muted, 1.0);
        let ticks = ["0", "-30", "-60", "-90", "-120", "-150"];
        for (ti, lbl) in ticks.iter().enumerate() {
            let tx = ax_x0 + (ti as f32 / 5.0) * ax_w;
            canvas.draw_line(tx, ax_y, tx, ax_y + 4.0, pal.muted, 1.0);
            canvas.draw_text_centered(lbl, tx, 21.0, 8.5, pal.muted);
        }
        canvas.draw_text("dBm", ax_x0 + ax_w + 15.0, 21.0, 8.5, pal.muted);

        // Rainbow bar spans the active waterfall color range (top_val down to bottom of graticule)
        let wf_max_dbm = top_val;
        let wf_min_dbm = top_val - 10.0 * st.sa_scale;
        let x_red = ax_x0 + ((-wf_max_dbm / 150.0).clamp(0.0, 1.0) as f32) * ax_w;
        let x_blue = ax_x0 + ((-wf_min_dbm / 150.0).clamp(0.0, 1.0) as f32) * ax_w;
        let bar_x0 = x_red.min(x_blue);
        let bar_w = (x_blue - x_red).abs().max(24.0);
        let steps = bar_w.round() as i32;
        for px in 0..steps {
            let t = 1.0 - (px as f32 / (steps - 1).max(1) as f32);
            canvas.fill_rect(bar_x0 + px as f32, 37.0, 1.5, 7.0, waterfall_color(t));
        }

        let wf_y = 46.0;
        let wf_h = 142.0;
        canvas.fill_rect(gx, wf_y, gw, wf_h, pal.plot_bg);
        canvas.stroke_rect(gx, wf_y, gw, wf_h, pal.grid, 1.0);

        let rows_count = st.spectrogram_rows.len().min(72);
        if rows_count > 0 {
            let row_h = (wf_h / 72.0).max(2.0);
            for (r_idx, row) in st.spectrogram_rows.iter().take(rows_count).enumerate() {
                let ry = wf_y + (r_idx as f32) * row_h;
                let bins = row.len();
                let bin_w = gw / bins as f32;
                for (b_idx, &dbm) in row.iter().enumerate() {
                    let norm = ((dbm - wf_min_dbm) / (wf_max_dbm - wf_min_dbm).max(1.0)).clamp(0.0, 1.0) as f32;
                    canvas.fill_rect(
                        gx + (b_idx as f32) * bin_w,
                        ry,
                        bin_w.ceil(),
                        row_h.ceil(),
                        waterfall_color(norm),
                    );
                }
            }
        }

        // Green frame enclosing lower live trace + Ref/Atten + Spectrogram label
        let fx = if st.full_screen { 4.0 } else { 42.0 };
        let fw = if st.full_screen { 632.0 } else { 594.0 };
        canvas.stroke_rect(fx, 198.0, fw, 236.0, pal.frame, 1.0);
        canvas.draw_text(&format!("Ref {:.2} {}  {}", st.sa_ref_level + unit_off, unit_lbl, atten_str), hdr_x, 203.0, 10.0, pal.text);
        canvas.draw_text_centered("Spectrogram", 320.0, 203.0, 10.5, pal.text);
        let act_m = st.active_marker.min(5);
        let disp_m = if st.markers[act_m].active {
            Some((act_m, &st.markers[act_m]))
        } else {
            st.markers.iter().enumerate().find(|(_, m)| m.active)
        };
        if let Some((mi, mk)) = disp_m {
            let x_str = if st.sa_span_hz <= 0.0 {
                format!("{:.2} ms", mk.last_x_val)
            } else {
                format_freq_compact(mk.last_x_val)
            };
            let y_unit = if st.sa_noise_marker { format!("{}/Hz", unit_lbl) } else { unit_lbl.to_string() };
            let m_str = format!("M{}: {}  {:.2} {}", mi + 1, x_str, mk.last_y_val, y_unit);
            canvas.draw_text_right(&m_str, 630.0, 203.0, 10.0, pal.marker);
        }

        let s_gy = 222.0;
        let s_gh = 148.0;
        draw_graticule(canvas, gx, s_gy, gw, s_gh, 10, 10, pal);
        let s_scale = st.sa_scale;
        for r in 1..=9 {
            let val = top_val - (r as f64) * s_scale;
            let ly = s_gy + (r as f32 / 10.0) * s_gh - 5.0;
            canvas.draw_text_right(&format!("{:.0}", val), gx - 6.0, ly, 9.0, pal.muted);
        }
        plot_sa_traces(canvas, st, gx, s_gy, gw, s_gh, top_val, s_scale, 10, pal, unit_off, line_w);
        draw_markers(canvas, st, gx, s_gy, gw, s_gh, top_val, s_scale, 10, pal);
    } else {
        draw_outer_green_frame(canvas, st, pal, true, true);
        canvas.draw_text(
            &format!("Ref {:.2} {}  {}", st.sa_ref_level + unit_off, unit_lbl, atten_str),
            hdr_x,
            22.0,
            10.5,
            pal.text,
        );
        if st.sa_recording {
            canvas.fill_rect(264.0, 20.0, 44.0, 15.0, pal.limit_fail);
            canvas.draw_text_centered("REC", 286.0, 21.5, 9.5, Rgb(255, 255, 255));
        } else if st.sa_playing {
            canvas.fill_rect(264.0, 20.0, 48.0, 15.0, pal.limit_pass);
            canvas.draw_text_centered("PLAY", 288.0, 21.5, 9.5, Rgb(8, 16, 8));
        } else if st.sa_demod != DemodMode::Off {
            canvas.draw_text_centered(
                &format!("{} Sq:{:.0}dBm", st.sa_demod.name(), st.sa_squelch_dbm),
                320.0,
                22.0,
                9.5,
                pal.trace_2,
            );
        }

        let act_m = st.active_marker.min(5);
        let disp_m = if st.markers[act_m].active {
            Some((act_m, &st.markers[act_m]))
        } else {
            st.markers.iter().enumerate().find(|(_, m)| m.active)
        };
        if let Some((mi, mk)) = disp_m {
            let x_str = if st.sa_span_hz <= 0.0 {
                format!("{:.2} ms", mk.last_x_val)
            } else {
                format_freq_compact(mk.last_x_val)
            };
            let y_unit = if st.sa_noise_marker { format!("{}/Hz", unit_lbl) } else { unit_lbl.to_string() };
            let m_str = format!("M{}: {}  {:.2} {}", mi + 1, x_str, mk.last_y_val, y_unit);
            canvas.draw_text_right(&m_str, 630.0, 22.0, 10.5, pal.marker);
        }

        let is_meas_card = matches!(st.sa_view, SaView::ChannelPower | SaView::OccupiedBw | SaView::Acpr);
        let gh = if is_meas_card {
            196.0
        } else if st.marker_table_on {
            base_gh - 80.0
        } else {
            base_gh
        };

        draw_graticule(canvas, gx, gy, gw, gh, 10, 8, pal);
        for r in 1..8 {
            let val = top_val - (r as f64) * st.sa_scale;
            let ly = gy + (r as f32 / 8.0) * gh - 5.0;
            canvas.draw_text_right(&format!("{:.0}", val), gx - 6.0, ly, 9.5, pal.muted);
        }
        draw_ref_arrow(canvas, gx, gy, gh, st.sa_ref_pos, pal.marker);

        if st.sa_view == SaView::ChannelPower {
            // Authentic Keysight FieldFox Channel Power (CHP) layout
            let chp_frac = (st.sa_chp_bw_hz / st.sa_span_hz.max(1.0)).clamp(0.05, 0.95) as f32;
            let bx = gx + gw * (0.5 - chp_frac * 0.5);
            let bw = gw * chp_frac;

            // Shade integrated channel area under active trace in red
            let act_tr = &st.trace_sa[st.sa_active_trace.min(3)];
            if act_tr.len() >= 2 {
                let n = act_tr.len();
                let span_v = (st.sa_scale * 8.0).max(1e-6);
                let bot_y = gy + gh - 1.0;
                let px_x0 = bx.round() as i32;
                let px_x1 = (bx + bw).round() as i32;
                for px in px_x0..=px_x1 {
                    let u = ((px as f32 - gx) / gw).clamp(0.0, 1.0);
                    let idx = ((u * (n - 1) as f32).round() as usize).min(n - 1);
                    let val = act_tr[idx] + unit_off;
                    let norm_y = ((top_val - val) / span_v).clamp(0.0, 1.0) as f32;
                    let ty = gy + norm_y * gh;
                    if bot_y > ty {
                        canvas.fill_rect(px as f32, ty, 1.5, bot_y - ty, Rgb(224, 14, 14));
                    }
                }
            }
            // Crisp vertical yellow dashed integration-band limit lines
            canvas.draw_dashed_line(bx, gy, bx, gy + gh, pal.marker, 1.1, 3.0, 3.0);
            canvas.draw_dashed_line(bx + bw, gy, bx + bw, gy + gh, pal.marker, 1.1, 3.0, 3.0);

            // Header label "CHP" next to Atten
            canvas.draw_text_centered("CHP", 320.0, 22.0, 10.5, pal.text);

            // Frequency & sweep info directly under plot (above readout card)
            let mid_y = gy + gh + 8.0;
            let rbw_prefix = if st.sa_rbw_auto { "Res BW " } else { "#Res BW " };
            canvas.draw_text(&format!("Center {}", format_freq(st.sa_center_hz)), hdr_x, mid_y, 9.5, pal.text);
            canvas.draw_text(&format!("{}{}", rbw_prefix, format_freq_compact(st.sa_rbw_hz())), hdr_x, mid_y + 15.0, 9.2, pal.muted);
            canvas.draw_text_right(&format!("Span {}", format_freq(st.sa_span_hz)), 630.0, mid_y, 9.5, pal.text);
            canvas.draw_text_right(&format!("Swp {:.1} ms ({} pts)", st.sa_sweep_time_ms(), st.sa_points()), 630.0, mid_y + 15.0, 9.2, pal.muted);

            // Section title + Radio Standard
            let ttl_y = mid_y + 39.0;
            canvas.draw_text_centered("Channel Power", 240.0, ttl_y, 13.0, pal.text);
            canvas.draw_text_right("Radio Standard: None", 618.0, ttl_y + 1.0, 11.0, pal.text);

            // Bordered black measurement readout card with big white numbers & olive-green labels
            let box_y = ttl_y + 22.0;
            let box_h = 104.0;
            let olive = if matches!(st.effective_theme(), DisplayTheme::OutdoorClouds | DisplayTheme::OutdoorSun) {
                Rgb(58, 102, 24)
            } else if st.effective_theme() == DisplayTheme::NightVision {
                pal.muted
            } else {
                Rgb(158, 176, 84)
            };
            canvas.fill_rect(gx, box_y, gw, box_h, pal.plot_bg);
            canvas.stroke_rect(gx, box_y, gw, box_h, pal.muted, 1.0);

            let psd = st.chp_power_dbm - 10.0 * st.sa_chp_bw_hz.max(1.0).log10();
            canvas.draw_text("Channel Power", gx + 48.0, box_y + 22.0, 12.0, olive);
            canvas.draw_text_right(&format!("{:.2}", st.chp_power_dbm + unit_off), gx + 372.0, box_y + 12.0, 26.0, pal.text);
            canvas.draw_text(&format!("{} / {}", unit_lbl, format_freq_compact(st.sa_chp_bw_hz)), gx + 388.0, box_y + 22.0, 12.0, olive);

            canvas.draw_text("Power Spectral Density", gx + 48.0, box_y + 64.0, 12.0, olive);
            canvas.draw_text_right(&format!("{:.2}", psd + unit_off), gx + 372.0, box_y + 54.0, 26.0, pal.text);
            canvas.draw_text(&format!("{} / Hz", unit_lbl), gx + 388.0, box_y + 64.0, 12.0, olive);
        } else if st.sa_view == SaView::OccupiedBw {
            let box_y = gy + gh + 10.0;
            canvas.fill_rect(gx, box_y, gw, 114.0, pal.plot_bg);
            canvas.stroke_rect(gx, box_y, gw, 114.0, pal.grid, 1.0);
            canvas.draw_text("Occupied Bandwidth (99% Power)", gx + 12.0, box_y + 10.0, 11.0, pal.text);
            canvas.draw_text(&format!("Occupied BW:       {}", format_freq_compact(st.obw_hz)), gx + 16.0, box_y + 38.0, 14.0, pal.trace_1);
            canvas.draw_text(&format!("Total Power:       {:.2} {}", st.chp_power_dbm + unit_off, unit_lbl), gx + 16.0, box_y + 68.0, 11.5, pal.trace_2);
            canvas.draw_text("Transmit Freq Error: +0.00 Hz", gx + 16.0, box_y + 92.0, 11.0, pal.muted);
        } else if st.sa_view == SaView::Acpr {
            let box_y = gy + gh + 10.0;
            canvas.fill_rect(gx, box_y, gw, 114.0, pal.plot_bg);
            canvas.stroke_rect(gx, box_y, gw, 114.0, pal.grid, 1.0);
            canvas.draw_text("Adjacent Channel Power Ratio (ACPR)", gx + 12.0, box_y + 10.0, 11.0, pal.text);
            canvas.draw_text(&format!("Main Carrier:      {:.2} {}", st.chp_power_dbm + unit_off, unit_lbl), gx + 16.0, box_y + 36.0, 12.5, pal.trace_1);
            canvas.draw_text(&format!("Lower Adj (-1):    {:.2} dBc   ({:.2} {})", st.acpr_lower_dbc, st.chp_power_dbm + st.acpr_lower_dbc + unit_off, unit_lbl), gx + 16.0, box_y + 64.0, 11.0, pal.trace_2);
            canvas.draw_text(&format!("Upper Adj (+1):    {:.2} dBc   ({:.2} {})", st.acpr_upper_dbc, st.chp_power_dbm + st.acpr_upper_dbc + unit_off, unit_lbl), gx + 16.0, box_y + 88.0, 11.0, pal.trace_2);
        } else if st.marker_table_on {
            render_marker_table(canvas, st, gx, gy + gh + 6.0, gw, pal);
        }

        if st.sa_display_line_on {
            let norm_y = ((top_val - (st.sa_display_line_dbm + unit_off)) / (st.sa_scale * 8.0)).clamp(0.0, 1.0) as f32;
            let ly = gy + norm_y * gh;
            canvas.draw_dashed_line(gx, ly, gx + gw, ly, Rgb(68, 222, 242), 1.3, 6.0, 4.0);
            canvas.draw_text(&format!("DL {:.0} {}", st.sa_display_line_dbm + unit_off, unit_lbl), gx + 6.0, ly - 13.0, 9.5, Rgb(68, 222, 242));
        }

        plot_sa_traces(canvas, st, gx, gy, gw, gh, top_val, st.sa_scale, 8, pal, unit_off, line_w);
        draw_markers(canvas, st, gx, gy, gw, gh, top_val, st.sa_scale, 8, pal);
    }

    if st.sa_view == SaView::ChannelPower {
        return;
    }

    let fy = (if st.full_screen { 430.0 } else { 392.0 }) - if st.dialog_active() { 46.0 } else { 0.0 };
    let rbw_prefix = if st.sa_rbw_auto { "Res BW " } else { "#Res BW " };
    let vbw_prefix = if st.sa_vbw_auto { "VBW " } else { "#VBW " };
    canvas.draw_text(&format!("Center {}", format_freq(st.sa_center_hz)), hdr_x, fy, 9.5, pal.text);
    canvas.draw_text(&format!("{}{}", rbw_prefix, format_freq_compact(st.sa_rbw_hz())), hdr_x, fy + 17.0, 9.5, pal.text);

    canvas.draw_text_centered(&format!("{}{}", vbw_prefix, format_freq_compact(st.sa_vbw_hz())), 348.0, fy + 17.0, 9.5, pal.text);

    if st.sa_span_hz <= 0.0 {
        canvas.draw_text_right("Span 0 Hz (Zero Span)", 630.0, fy, 9.5, pal.text);
        canvas.draw_text_right(
            &format!("Swp {:.1} ms ({} pts)", st.sa_zero_span_ms, st.sa_points()),
            630.0,
            fy + 17.0,
            9.5,
            pal.text,
        );
    } else {
        canvas.draw_text_right(&format!("Span {}", format_freq(st.sa_span_hz)), 630.0, fy, 9.5, pal.text);
        canvas.draw_text_right(
            &format!("Swp {} ({} pts)", format_time_ms(st.sa_sweep_time_ms()), st.sa_points()),
            630.0,
            fy + 17.0,
            9.5,
            pal.text,
        );
    }
}

fn plot_sa_traces(
    canvas: &mut Canvas2D,
    st: &InstrumentState,
    gx: f32,
    gy: f32,
    gw: f32,
    gh: f32,
    top_val: f64,
    scale: f64,
    divs: usize,
    pal: &Palette,
    unit_off: f64,
    line_w: f32,
) {
    if st.trace_math_op == TraceMathOp::DataAndMem && !st.mem_trace.is_empty() {
        let shifted_mem: Vec<f64> = st.mem_trace.iter().map(|&v| v + unit_off).collect();
        plot_trace_into(canvas, &shifted_mem, gx, gy, gw, gh, top_val, scale, divs, pal.trace_2, 1.1);
    }
    for t_idx in (0..4).rev() {
        if st.sa_traces[t_idx] == SaTraceMode::Blank {
            continue;
        }
        let col = match t_idx {
            0 => pal.trace_1,
            1 => pal.trace_2,
            2 => pal.trace_3,
            _ => pal.trace_4,
        };
        let shifted: Vec<f64> = st.trace_sa[t_idx].iter().map(|&v| v + unit_off).collect();
        plot_trace_into(canvas, &shifted, gx, gy, gw, gh, top_val, scale, divs, col, line_w);
    }
}

fn plot_trace_into(
    canvas: &mut Canvas2D,
    data: &[f64],
    gx: f32,
    gy: f32,
    gw: f32,
    gh: f32,
    top_val: f64,
    scale_per_div: f64,
    divs: usize,
    col: Rgb,
    line_w: f32,
) {
    if data.len() < 2 {
        return;
    }
    let span_v = (scale_per_div * divs as f64).max(1e-6);
    let mut pts = Vec::with_capacity(data.len());
    for (i, &v) in data.iter().enumerate() {
        let u = i as f32 / (data.len() - 1) as f32;
        let norm_y = ((top_val - v) / span_v).clamp(0.0, 1.0) as f32;
        pts.push((gx + u * gw, gy + norm_y * gh));
    }
    canvas.draw_polyline(&pts, col, line_w);
}

fn draw_markers(
    canvas: &mut Canvas2D,
    st: &InstrumentState,
    gx: f32,
    gy: f32,
    gw: f32,
    gh: f32,
    top_val: f64,
    scale_per_div: f64,
    divs: usize,
    pal: &Palette,
) {
    let span_v = (scale_per_div * divs as f64).max(1e-6);
    for (i, mk) in st.markers.iter().enumerate() {
        if !mk.active {
            continue;
        }
        let mx = gx + (mk.norm_pos.clamp(0.0, 1.0) as f32) * gw;
        let my = gy + (((top_val - mk.last_y_val) / span_v).clamp(0.0, 1.0) as f32) * gh;
        let col = if i == st.active_marker { pal.marker } else { pal.trace_2 };
        canvas.fill_diamond(mx, my, 5.0, col);
        canvas.draw_text(&format!("{}", i + 1), mx + 5.0, my - 13.0, 9.5, col);
    }
}

fn render_pm_view(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    // Authentic Keysight FieldFox Channel Power Meter layout
    let title_y = 24.0;
    canvas.draw_text_centered("Channel Power Meter", 339.0, title_y, 12.5, pal.text);

    // Crisp white-bordered analog gauge box
    let gx = 56.0;
    let gy = 48.0;
    let gw = 566.0;
    let gh = if st.dialog_active() { 146.0 } else { 184.0 };
    canvas.fill_rect(gx, gy, gw, gh, pal.plot_bg);
    canvas.stroke_rect(gx, gy, gw, gh, pal.text, 1.2);

    // Wide sweeping -100 to 0 dBm curved meter scale
    let cx = gx + gw * 0.5;
    let r_arc = if st.dialog_active() { 340.0 } else { 390.0 };
    let cy = gy + r_arc + 78.0;
    let a_start = -122.0_f32;
    let a_end = -58.0_f32;

    // Fine 1 dB minor ticks in muted blue-white
    let minor_col = Rgb(92, 134, 212);
    for step in 0..=100 {
        let deg = a_start + (step as f32 / 100.0) * (a_end - a_start);
        let rad = deg.to_radians();
        if step % 10 == 0 {
            let r_in = r_arc - 28.0;
            let r_out = r_arc + 10.0;
            let x1 = cx + r_in * rad.cos();
            let y1 = cy + r_in * rad.sin();
            let x2 = cx + r_out * rad.cos();
            let y2 = cy + r_out * rad.sin();
            if y1 <= gy + gh - 2.0 && y2 >= gy + 2.0 {
                canvas.draw_line(x1, y1, x2, y2, pal.text, 1.8);
            }
            let r_lbl = r_arc + 22.0;
            let lx = cx + r_lbl * rad.cos();
            let ly = cy + r_lbl * rad.sin() - 6.0;
            let dbm = -100 + step;
            canvas.draw_text_centered(&format!("{}", dbm), lx, ly, 9.0, pal.text);
        } else {
            let r_in = r_arc - 24.0;
            let r_out = r_arc - 3.0;
            let x1 = cx + r_in * rad.cos();
            let y1 = cy + r_in * rad.sin();
            let x2 = cx + r_out * rad.cos();
            let y2 = cy + r_out * rad.sin();
            if y1 <= gy + gh - 2.0 && y2 >= gy + 2.0 {
                canvas.draw_line(x1, y1, x2, y2, minor_col, 1.0);
            }
        }
    }

    canvas.draw_text_centered("dBm", cx, gy + gh - 34.0, 16.0, pal.text);

    // Live red needle clipped cleanly to the bottom edge of the gauge box
    let norm = ((st.pm_last_dbm - (-100.0)) / 100.0).clamp(0.0, 1.0) as f32;
    let needle_rad = (a_start + norm * (a_end - a_start)).to_radians();
    let dx = needle_rad.cos();
    let dy = needle_rad.sin();
    let bot_y = gy + gh - 1.5;
    let t_bot = if dy.abs() > 0.001 { (bot_y - cy) / dy } else { r_arc };
    let r_start = t_bot.max(0.0).min(r_arc - 10.0);
    let r_tip = r_arc + 2.0;
    canvas.draw_line(
        cx + r_start * dx,
        cy + r_start * dy,
        cx + r_tip * dx,
        cy + r_tip * dy,
        Rgb(236, 62, 62),
        2.6,
    );

    // Info row directly below the gauge box
    let info_y = gy + gh + 8.0;
    canvas.draw_text(&format!("f = {}", format_freq(st.pm_freq_hz)), gx, info_y, 9.5, pal.text);
    canvas.draw_text_right(
        &format!("Radio Standard = {}", st.sa_radio_std.name()),
        gx + gw,
        info_y,
        9.5,
        pal.text,
    );

    // Digital readout row
    let read_y = info_y + (if st.dialog_active() { 26.0 } else { 42.0 });
    canvas.draw_text("Avg", 56.0, read_y + 10.0, 9.5, pal.text);
    canvas.draw_text("Off", 56.0, read_y + 26.0, 9.5, pal.text);

    let val_str = format!("{:.2}", st.pm_last_dbm);
    let bw_str = format!("dBm / {}", format_freq(st.sa_chp_bw_hz));
    let val_w = canvas.measure_text(&val_str, 44.0);
    let bw_w = canvas.measure_text(&bw_str, 18.0);
    let total_w = val_w + 10.0 + bw_w;
    let rx = (348.0 - total_w * 0.5).max(106.0);
    canvas.draw_text(&val_str, rx, read_y, 44.0, pal.text);
    canvas.draw_text(&bw_str, rx + val_w + 10.0, read_y + 20.0, 18.0, pal.text);

    // Bottom yellow caution triangle + red warning text (hidden only while dialog banner covers it)
    if !st.dialog_active() {
        let wy = 382.0;
        let wx = 74.0;
        let tri_h = 20.0;
        let tri_hw = 11.5;
        let y_top = wy + 1.0;
        let y_bot = y_top + tri_h;
        for row in 0..=(tri_h as i32) {
            let t = row as f32 / tri_h;
            let hw = t * tri_hw;
            canvas.draw_line(wx - hw, y_top + row as f32, wx + hw, y_top + row as f32, Rgb(246, 224, 48), 1.0);
        }
        canvas.draw_line(wx, y_top, wx - tri_hw, y_bot, Rgb(0, 0, 0), 1.0);
        canvas.draw_line(wx, y_top, wx + tri_hw, y_bot, Rgb(0, 0, 0), 1.0);
        canvas.draw_line(wx - tri_hw, y_bot, wx + tri_hw, y_bot, Rgb(0, 0, 0), 1.0);
        canvas.draw_line(wx, y_top + 6.0, wx, y_top + 13.0, Rgb(0, 0, 0), 1.8);
        canvas.fill_rect(wx - 1.0, y_top + 15.5, 2.0, 2.2, Rgb(0, 0, 0));

        let warn_col = Rgb(218, 66, 66);
        canvas.draw_text(
            "Caution: Use an external attenuator to avoid damaging the RF IN port -",
            96.0,
            wy - 1.0,
            8.5,
            warn_col,
        );
        canvas.draw_text(
            "Max safe input level +27 dBm (0.5 W)",
            96.0,
            wy + 13.0,
            8.5,
            warn_col,
        );
    }
}

fn render_vvm_view(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    draw_outer_green_frame(canvas, st, pal, true, true);
    canvas.draw_text_centered(
        if st.vvm_two_port {
            "Vector Voltmeter (Opt 308) - 2-Port Transmission"
        } else {
            "Vector Voltmeter (Opt 308) - 1-Port Cable Trimming"
        },
        339.0,
        28.0,
        12.5,
        pal.trace_1,
    );

    canvas.fill_rect(86.0, 74.0, 506.0, 104.0, pal.plot_bg);
    canvas.stroke_rect(86.0, 74.0, 506.0, 104.0, pal.grid, 1.2);
    canvas.draw_text("Magnitude (dB)", 102.0, 84.0, 11.0, pal.muted);
    canvas.draw_text_centered(&format!("{:+.2} dB", st.vvm_mag_db), 339.0, 112.0, 32.0, pal.trace_1);

    canvas.fill_rect(86.0, 194.0, 506.0, 104.0, pal.plot_bg);
    canvas.stroke_rect(86.0, 194.0, 506.0, 104.0, pal.grid, 1.2);
    canvas.draw_text("Phase (Degrees)", 102.0, 204.0, 11.0, pal.muted);
    canvas.draw_text_centered(&format!("{:+.1} deg", st.vvm_phase_deg), 339.0, 232.0, 32.0, pal.trace_2);

    canvas.fill_rect(86.0, 314.0, 506.0, 74.0, pal.plot_bg);
    canvas.stroke_rect(86.0, 314.0, 506.0, 74.0, pal.grid, 1.0);
    let elec_len_mm = (st.vvm_phase_deg.abs() / 360.0) * (299.792458 / (st.vvm_freq_hz / 1e6)) * 1000.0;
    canvas.draw_text("Electrical Length", 102.0, 324.0, 10.5, pal.muted);
    canvas.draw_text_centered(&format!("{:.2} mm  (VF {:.2})", elec_len_mm, st.cat_vf), 339.0, 348.0, 16.0, pal.text);

    let ratio_lbl = match st.vvm_ratio_ab {
        1 => "  [Ratio: A/B]",
        2 => "  [Ratio: B/A]",
        _ => "",
    };
    canvas.draw_text_centered(&format!("CW Frequency: {}{}", format_freq(st.vvm_freq_hz), ratio_lbl), 339.0, 408.0, 11.5, pal.text);
}

fn render_pulse_view(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    draw_outer_green_frame(canvas, st, pal, true, true);
    let (gx, gy, gw, _) = plot_bounds(st);
    let hdr_x = if st.full_screen { 12.0 } else { 48.0 };
    let gh = 204.0;
    let line_w = if st.trace_wide { 2.4 } else { 1.4 };

    canvas.draw_text("Ref 20.00 dBm  10.0 dB/", hdr_x, 22.0, 10.5, pal.text);
    canvas.draw_text_centered("Pulse Measurements (Opt 330)", 340.0, 22.0, 11.0, pal.trace_1);

    draw_graticule(canvas, gx, gy, gw, gh, 10, 8, pal);
    let top_val = 20.0;
    let scale_v = 13.75;
    for r in 1..8 {
        let val = top_val - (r as f64) * scale_v;
        let ly = gy + (r as f32 / 8.0) * gh - 5.0;
        canvas.draw_text_right(&format!("{:.0}", val), gx - 6.0, ly, 9.0, pal.muted);
    }
    plot_trace_into(canvas, &st.pulse_trace, gx, gy, gw, gh, top_val, scale_v, 8, pal.trace_1, line_w);
    draw_markers(canvas, st, gx, gy, gw, gh, top_val, scale_v, 8, pal);

    let box_y = gy + gh + 10.0;
    canvas.fill_rect(gx, box_y, gw, 112.0, Rgb(12, 18, 30));
    canvas.stroke_rect(gx, box_y, gw, 112.0, pal.grid, 1.0);
    canvas.draw_text("Pulse Envelope & Timing Metrics", gx + 12.0, box_y + 8.0, 10.5, pal.muted);
    canvas.draw_text(&format!("Peak Power:   {:.2} dBm", st.pulse_peak_dbm), gx + 16.0, box_y + 32.0, 13.0, pal.trace_1);
    canvas.draw_text(&format!("Avg Power:    {:.2} dBm", st.pulse_avg_dbm), gx + 16.0, box_y + 58.0, 12.0, pal.trace_2);
    canvas.draw_text(&format!("CW Freq:      {}", format_freq(st.pm_freq_hz)), gx + 16.0, box_y + 84.0, 10.5, pal.text);

    canvas.draw_text(&format!("Pulse Width:  {:.2} us", st.pulse_width_us), gx + 300.0, box_y + 32.0, 12.0, pal.text);
    canvas.draw_text(&format!("PRF:          {:.2} kHz", st.pulse_prf_khz), gx + 300.0, box_y + 58.0, 12.0, pal.text);
    canvas.draw_text(&format!("Duty Cycle:   {:.2}%", st.pulse_duty_pct), gx + 300.0, box_y + 84.0, 12.0, pal.limit_pass);

    let fy = (if st.full_screen { 430.0 } else { 392.0 }) - if st.dialog_active() { 46.0 } else { 0.0 };
    canvas.draw_text(&format!("Carrier: {}", format_freq(st.pm_freq_hz)), hdr_x, fy, 9.5, pal.text);
    canvas.draw_text_right("Time Span: 100.0 us  Gate: Auto", 630.0, fy, 9.5, pal.muted);
}

fn render_system_info(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    let page = st.sys_info_page.clamp(1, 2);
    canvas.draw_text_right(&format!("Page {}/2", page), 618.0, 26.0, 10.5, pal.text);
    canvas.draw_text("Press [Done] to exit.", 4.0, 46.0, 11.5, pal.text);

    let tx = 2.0;
    let ty = 66.0;
    let tw = 636.0;
    let col_x = 198.0;
    let hdr_h = 18.0;
    let hdr_bg = Rgb(14, 152, 14);
    let hdr_fg = Rgb(245, 255, 245);
    let div = Rgb(90, 96, 104);

    canvas.fill_rect(tx, ty, tw, hdr_h, hdr_bg);
    canvas.draw_line(col_x, ty, col_x, ty + hdr_h, div, 0.8);
    canvas.draw_text("Setting", tx + 4.0, ty + 3.0, 10.5, hdr_fg);
    canvas.draw_text("Value", col_x + 4.0, ty + 3.0, 10.5, hdr_fg);

    let rows: Vec<(&str, &str)> = if page == 1 {
        vec![
            ("Model Number", "N9918A"),
            ("Serial Number", "MY61272927"),
            ("Firmware Release", "A.11.78"),
            ("Firmware Build", "2020-07-10.17:09 GMT"),
            ("Network Identity", "K-N9918A-02926 , 141.121.85.67"),
            ("FPGA Rev", "IOGA=4.115,RFGA=1.81,MeasDriver=B.05.08.00"),
            ("SBM Boot Rev", "2.07  2018-10-26"),
            ("SBM Main Rev", "4.02  2019-05-23"),
            ("BIOS Rev", "CPU=2,FS=A.02.06.00,PL=B.05.08.00,EB=A.02.04.04,BM=SD0:3"),
            ("RF Serial Number", "1402-00058"),
            ("RF Part Number", "N9927-63001"),
            ("RF Identity", "ID=0x0301,HW=008,OF=H,OP=0x0000,XT=0x0000,NM=2 Port"),
            ("SB Serial Number", "1852-00006"),
            ("SB Part Number", "N9927-63074"),
            ("SB Identity", "ID=0x0402,HW=002,OF=B,OP=0x0000,XT=0x0000,NM=Syste"),
            ("FP FW Rev", "4:4"),
            ("FP Serial Number", "0"),
            ("FP Part Number", "N9912-63003"),
        ]
    } else {
        vec![
            ("FP Identity", "ID=0x0400,HW=0,NM=FrontPanel"),
            ("UserData Erased", "No"),
            ("Reflectometer Cal", "Port 1: 2023-03-02, Port 2: 2023-03-02"),
            ("SA Factory Cal", "Version 1b, Completed 2023-03-02"),
            ("Storage", "Bytes used: 5,566,464, Avail: 4,285,190,144"),
            ("RAM Info", "P:931MB"),
            ("Internal Temp", "44.2 C"),
            ("High-Temp Warning", "73.0 C (Auto Outdoor Sun)"),
            ("Thermal Shutdown", "75.0 C"),
            ("Battery Charge", "100%"),
            ("Fan / Cooling", "3400 RPM (Auto)"),
            ("LO Lock Status", "Locked (10 MHz Internal Ref)"),
            ("Display Theme", st.theme.name()),
            ("Self-Test Status", "PASS (Last Run: Boot)"),
        ]
    };

    let row_h = 16.5;
    for (i, (k, v)) in rows.iter().enumerate() {
        let ry = ty + hdr_h + (i as f32) * row_h;
        canvas.fill_rect(tx, ry, tw, row_h, pal.plot_bg);
        if page == 1 && i == 0 {
            canvas.fill_rect(col_x, ry, tx + tw - col_x, row_h, Rgb(0, 0, 238));
        }
        canvas.draw_line(tx, ry + row_h, tx + tw, ry + row_h, div, 0.7);
        canvas.draw_line(col_x, ry, col_x, ry + row_h, div, 0.7);
        canvas.draw_text(k, tx + 4.0, ry + 2.5, 9.5, pal.muted);
        let val_str;
        let val_out = if page == 2 && i == 6 {
            val_str = format!("{:.1} C (Warn {:.0}C / Shut {:.0}C)", st.internal_temp_c, N9918A_TEMP_WARN_C, N9918A_TEMP_SHUTDOWN_C);
            val_str.as_str()
        } else if page == 2 && i == 9 {
            val_str = format!("{}% (Li-Ion 10.8V, Good)", st.battery_pct);
            val_str.as_str()
        } else {
            v
        };
        let v_fg = if page == 1 && i == 0 { Rgb(245, 248, 255) } else { pal.text };
        canvas.draw_text(val_out, col_x + 4.0, ry + 2.5, 9.5, v_fg);
    }
    canvas.stroke_rect(tx, ty, tw, hdr_h + (rows.len() as f32) * row_h, div, 0.8);
}

fn render_licensed_options(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    canvas.draw_text("Licensed Options", 4.0, 28.0, 14.0, pal.text);
    canvas.draw_text("Model #N9918A", 206.0, 24.0, 11.5, pal.muted);
    canvas.draw_text("Serial #MY61272927", 206.0, 41.0, 11.5, pal.muted);

    let tx = 2.0;
    let ty = 64.0;
    let sb_w = 12.0;
    let tw = 636.0 - sb_w;
    let col1 = 82.0;
    let col2 = 468.0;
    let hdr_h = 18.0;
    let hdr_bg = Rgb(14, 152, 14);
    let hdr_fg = Rgb(245, 255, 245);
    let div = Rgb(90, 96, 104);

    canvas.fill_rect(tx, ty, tw, hdr_h, hdr_bg);
    canvas.draw_line(col1, ty, col1, ty + hdr_h, div, 0.8);
    canvas.draw_line(col2, ty, col2, ty + hdr_h, div, 0.8);
    canvas.draw_text("Option #", tx + 4.0, ty + 3.0, 10.0, hdr_fg);
    canvas.draw_text("Feature", col1 + 4.0, ty + 3.0, 10.0, hdr_fg);
    canvas.draw_text("Expiration", col2 + 4.0, ty + 3.0, 10.0, hdr_fg);

    let opts = [
        ("010", "Vector network analyzer time domain", ""),
        ("112", "QuickCal", ""),
        ("210", "Vector network analyzer transmission/reflection", ""),
        ("211", "Vector network analyzer full 2-port S-parameters", ""),
        ("233", "Spectrum analyzer", ""),
        ("235", "Pre-amplifier", ""),
        ("236", "Interference analyzer and spectrogram", ""),
        ("307", "GPS receiver", ""),
        ("308", "Vector voltmeter", ""),
        ("310", "Built-in power meter", ""),
        ("370", "Over the air LTE FDD measurements", ""),
        ("377", "Over the air 5G measurements", ""),
    ];
    let row_h = 22.0;
    let total_h = hdr_h + (opts.len() as f32) * row_h;
    for (i, (opt, feat, exp)) in opts.iter().enumerate() {
        let ry = ty + hdr_h + (i as f32) * row_h;
        canvas.fill_rect(tx, ry, tw, row_h, pal.plot_bg);
        canvas.draw_line(tx, ry + row_h, tx + tw, ry + row_h, div, 0.7);
        canvas.draw_line(col1, ry, col1, ry + row_h, div, 0.7);
        canvas.draw_line(col2, ry, col2, ry + row_h, div, 0.7);
        canvas.draw_text(opt, tx + 4.0, ry + 5.0, 10.0, pal.text);
        canvas.draw_text(feat, col1 + 4.0, ry + 5.0, 10.0, pal.text);
        if !exp.is_empty() {
            canvas.draw_text(exp, col2 + 4.0, ry + 5.0, 10.0, pal.text);
        }
    }
    canvas.stroke_rect(tx, ty, tw, total_h, div, 0.8);

    // Right-side scrollbar track matching real FieldFox Licensed Options UI
    let sbx = tx + tw;
    canvas.fill_rect(sbx, ty, sb_w, total_h, Rgb(22, 24, 28));
    canvas.stroke_rect(sbx, ty, sb_w, total_h, div, 0.8);
    canvas.fill_rect(sbx + 1.0, ty + 14.0, sb_w - 2.0, total_h - 46.0, Rgb(186, 192, 198));
    canvas.draw_text_centered("^", sbx + sb_w * 0.5, ty + 2.0, 8.0, Rgb(210, 214, 220));
    canvas.draw_text_centered("v", sbx + sb_w * 0.5, ty + total_h - 11.0, 8.0, Rgb(210, 214, 220));
    let _ = st;
}

fn entry_current_value_str(st: &InstrumentState) -> String {
    use crate::spec::EntryTarget::*;
    match st.entry_target {
        CatStartDist => format!("{:.2} m", st.cat_start_m),
        CatStopDist => format!("{:.2} m", st.cat_stop_m),
        CatRefLevel => format!("{:.2} dB", st.cat_ref_level),
        CatScale => format!("{:.2} dB/", st.cat_scale),
        CatVelocityFactor => format!("{:.3}", st.cat_vf),
        CatCableLoss => format!("{:.2} dB/m", st.cat_cable_loss_db_m),
        CatStartFreq => format_freq(st.cat_f_start_hz),
        CatStopFreq => format_freq(st.cat_f_stop_hz),
        CatCenterFreq => format_freq((st.cat_f_start_hz + st.cat_f_stop_hz) * 0.5),
        CatSpanFreq => format_freq(st.cat_f_stop_hz - st.cat_f_start_hz),
        CatRefPos => format!("{}", st.cat_ref_pos),
        CatPower => format!("{:.1} dBm", st.cat_power_dbm),
        CatMinSwpTime => format!("{:.1} ms", st.cat_min_swp_ms),
        NaStartFreq => format_freq(st.na_start_hz),
        NaStopFreq => format_freq(st.na_stop_hz),
        NaCenterFreq => format_freq((st.na_start_hz + st.na_stop_hz) * 0.5),
        NaSpanFreq => format_freq(st.na_stop_hz - st.na_start_hz),
        NaRefLevel => format!("{:.2} dB", st.na_ref_level),
        NaScale => format!("{:.2} dB/", st.na_scale),
        NaRefPos => format!("{}", st.na_ref_pos),
        NaPower => format!("{:.1} dBm", st.na_power_dbm),
        NaElecDelay => format!("{:.2} ns", st.na_traces[st.na_active_trace.min(3)].elec_delay_ns),
        NaPhaseOffset => format!("{:.1} deg", st.na_traces[st.na_active_trace.min(3)].phase_offset_deg),
        NaSmoothPct => format!("{:.1}%", st.na_smooth_pct),
        NaMinSwpTime => format!("{:.1} ms", st.na_min_swp_ms),
        NaPort1Ext => format!("{:.2} ns", st.na_port1_ext_ns),
        NaPort2Ext => format!("{:.2} ns", st.na_port2_ext_ns),
        NaTdStart => format!("{:.2} ns", st.na_td_start_ns),
        NaTdStop => format!("{:.2} ns", st.na_td_stop_ns),
        NaGateStart => format!("{:.2} ns", st.na_gate_start_ns),
        NaGateStop => format!("{:.2} ns", st.na_gate_stop_ns),
        SaCenterFreq => format_freq(st.sa_center_hz),
        SaSpanFreq => format_freq(st.sa_span_hz),
        SaStartFreq => format_freq(st.sa_start_hz()),
        SaStopFreq => format_freq(st.sa_stop_hz()),
        SaRefLevel => format!("{:.2} dBm", st.sa_ref_level),
        SaScale => format!("{:.2} dB/", st.sa_scale),
        SaAtten => if st.sa_atten_auto { "Auto".to_string() } else { format!("{:.0} dB", st.sa_atten_db) },
        SaDisplayLine => format!("{:.2} dBm", st.sa_display_line_dbm),
        PmFreq => format_freq(st.pm_freq_hz),
        VvmFreq => format_freq(st.vvm_freq_hz),
        MarkerPos => format!("{:.3}", st.markers[st.active_marker.min(5)].norm_pos),
        PgFreq => format_freq(st.pg_freq_hz),
        PgSpan => format_freq_compact(st.pg_span_hz),
        PgAmplitude => format!("{:.1} dBm", st.pg_amplitude_dbm),
        PgPrf => format!("{:.3} kHz", st.pg_prf_khz),
        PgPri => format!("{:.3} ms", 1.0 / st.pg_prf_khz.max(1e-4)),
        PgPulseWidth => if st.pg_pulse_width_us < 1.0 {
            format!("{:.2} ns", st.pg_pulse_width_us * 1000.0)
        } else {
            format!("{:.1} us", st.pg_pulse_width_us)
        },
        PgTrigDelay => format!("{:.4} s", st.pg_trig_delay_s),
    }
}

fn render_pulse_gen_view(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {

    canvas.draw_text_centered("Pulse Generator", 320.0, 22.0, 13.0, pal.text);
    canvas.draw_text_centered(
        if st.pg_pulse_on { "Pulse" } else { "CW" },
        320.0,
        40.0,
        19.0,
        pal.text,
    );

    // Top-right 3-row blue-bordered status box (RF / MOD / Pulse)
    let sx = 492.0;
    let sw = 138.0;
    let mod_on = st.pg_am_on || st.pg_fm_on;
    let rows = [("RF", st.pg_rf_on), ("MOD", mod_on), ("Pulse", st.pg_pulse_on)];
    for (i, (lbl, on)) in rows.iter().enumerate() {
        let ry = 22.0 + (i as f32) * 18.0;
        canvas.fill_rect(sx, ry, sw, 17.0, pal.plot_bg);
        canvas.stroke_rect(sx, ry, sw, 17.0, pal.frame, 1.0);
        if *on {
            canvas.draw_text(lbl, sx + 8.0, ry + 3.0, 9.5, pal.text);
            canvas.fill_circle(sx + sw - 16.0, ry + 8.5, 4.5, pal.limit_pass);
        } else {
            canvas.draw_text(&format!("{} OFF", lbl), sx + 8.0, ry + 3.0, 9.5, pal.muted);
        }
    }

    // Large white-bordered Frequency & Amplitude box
    let bx = 56.0;
    let by = 82.0;
    let bw = 574.0;
    let bh = 104.0;
    canvas.fill_rect(bx, by, bw, bh, pal.plot_bg);
    canvas.stroke_rect(bx, by, bw, bh, pal.text, 1.1);

    canvas.draw_text("Frequency", bx + 36.0, by + 16.0, 12.0, pal.muted);
    canvas.draw_text_right(
        &format!("{:.2}", st.pg_freq_hz / 1e6),
        bx + 260.0,
        by + 44.0,
        29.0,
        pal.text,
    );
    canvas.draw_text("MHz", bx + 272.0, by + 56.0, 13.0, pal.text);

    canvas.draw_text("Amplitude", bx + 340.0, by + 16.0, 12.0, pal.muted);
    canvas.draw_text_right("Default Power", bx + bw - 14.0, by + 10.0, 8.5, pal.limit_pass);
    canvas.draw_text_right("Cable Cal OFF", bx + bw - 14.0, by + 22.0, 8.5, pal.limit_fail);
    canvas.draw_text_right(
        &format!("{:.2}", st.pg_amplitude_dbm),
        bx + 494.0,
        by + 44.0,
        29.0,
        pal.text,
    );
    canvas.draw_text("dBm", bx + 506.0, by + 56.0, 13.0, pal.text);

    // Blue-bordered Port 2 Power box below main panel
    let px = 228.0;
    let py = 194.0;
    let pw = 402.0;
    let ph = 48.0;
    canvas.fill_rect(px, py, pw, ph, pal.plot_bg);
    canvas.stroke_rect(px, py, pw, ph, pal.frame, 1.0);
    canvas.draw_text("Port 2 Power", px + 26.0, py + 16.0, 11.5, pal.muted);
    let noise_jit = ((st.boot_elapsed_s * 7.3).sin() * 0.45) + ((st.sa_avg_frames as f64) * 0.13).cos() * 0.3;
    let p2 = if st.pg_rf_on {
        st.pg_amplitude_dbm - 0.31 + noise_jit * 0.08
    } else {
        -131.5 + noise_jit
    };
    canvas.draw_text_right(&format!("{:.2} dBm *", p2), px + pw - 22.0, py + 12.0, 19.0, pal.text);

    if st.pg_spec_monitor {
        let gx = 68.0;
        let gy = 278.0;
        let gw = 562.0;
        let gh = 92.0;
        canvas.draw_text("Ref 0.00 dB", 48.0, 258.0, 9.5, pal.text);
        draw_graticule(canvas, gx, gy, gw, gh, 10, 5, pal);
        for r in 1..5 {
            let v = -20.0 * (r as f64);
            let ly = gy + (r as f32 / 5.0) * gh - 4.0;
            canvas.draw_text_right(&format!("{:.0}", v), gx - 6.0, ly, 8.2, pal.muted);
        }
        let n = 201_usize;
        let mut pts = Vec::with_capacity(n);
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32;
            let mut dbm = -98.0 + ((i as f64 * 1.7 + st.boot_elapsed_s * 9.0).sin() * 1.8);
            if st.pg_rf_on {
                let dc = (u - 0.5).abs();
                let carrier = (st.pg_amplitude_dbm - 8.0).max(-95.0) - ((dc * 550.0).powi(2) as f64);
                if carrier > dbm {
                    dbm = carrier;
                }
                if st.pg_pulse_on {
                    for sb in [0.16_f32, 0.84_f32] {
                        let ds = (u - sb).abs();
                        let sbp = (st.pg_amplitude_dbm - 12.0).max(-95.0) - ((ds * 550.0).powi(2) as f64);
                        if sbp > dbm {
                            dbm = sbp;
                        }
                    }
                }
            }
            let norm = ((-dbm) / 100.0).clamp(0.0, 1.0) as f32;
            pts.push((gx + u * gw, gy + norm * gh));
        }
        canvas.draw_polyline(&pts, pal.trace_1, 1.2);
        let fy = if st.dialog_active() { 346.0 } else { 382.0 };
        canvas.draw_text(&format!("Src {}  RcvOffs -{:.2} kHz", format_freq_compact(st.pg_freq_hz), st.pg_prf_khz), 48.0, fy, 8.8, pal.text);
        canvas.draw_text_centered("Res BW Auto", 320.0, fy, 8.8, pal.muted);
        canvas.draw_text_right(&format!("Span {}", format_freq_compact(st.pg_span_hz)), 630.0, fy, 8.8, pal.text);
    } else if st.pg_pulse_on {
        let dx = 126.0;
        let dy = 264.0;
        let dw = 388.0;
        let dh = 92.0;
        canvas.fill_rect(dx, dy, dw, dh, pal.plot_bg);
        canvas.stroke_rect(dx, dy, dw, dh, pal.frame, 1.0);
        canvas.draw_text("Std Pulse", dx + 6.0, dy + 4.0, 8.5, pal.text);

        let pri_ms = 1.0 / st.pg_prf_khz.max(1e-4);
        let duty = ((st.pg_pulse_width_us / (pri_ms * 1000.0)) as f32).clamp(0.18, 0.82);
        let y_hi = dy + 34.0;
        let y_lo = dy + 74.0;
        let period_w = 152.0;
        let x0 = dx + 26.0;
        let pw_px = period_w * duty;

        let mut pts = Vec::new();
        pts.push((dx + 8.0, y_lo));
        for c in 0..2 {
            let cx = x0 + (c as f32) * period_w;
            pts.push((cx, y_lo));
            pts.push((cx, y_hi));
            pts.push((cx + pw_px, y_hi));
            pts.push((cx + pw_px, y_lo));
        }
        let cx2 = x0 + 2.0 * period_w;
        if cx2 < dx + dw - 6.0 {
            pts.push((cx2, y_lo));
            pts.push((cx2, y_hi));
            pts.push((dx + dw - 8.0, y_hi));
        }
        canvas.draw_polyline(&pts, pal.text, 1.3);

        canvas.draw_dashed_line(x0, dy + 16.0, x0, y_hi, pal.muted, 0.9, 2.0, 2.0);
        canvas.draw_dashed_line(x0 + period_w, dy + 16.0, x0 + period_w, y_hi, pal.muted, 0.9, 2.0, 2.0);
        canvas.draw_text_centered(&format!("PRI: {:.2} ms", pri_ms), x0 + period_w * 0.5, dy + 18.0, 9.5, pal.text);
        canvas.draw_line(x0 + 2.0, dy + 23.0, x0 + 26.0, dy + 23.0, pal.limit_pass, 1.2);
        canvas.draw_line(x0 + period_w - 26.0, dy + 23.0, x0 + period_w - 2.0, dy + 23.0, pal.limit_pass, 1.2);

        let w_str = if st.pg_pulse_width_us < 1.0 {
            format!("W  {:.2} ns", st.pg_pulse_width_us * 1000.0)
        } else {
            format!("W  {:.2} us", st.pg_pulse_width_us)
        };
        canvas.draw_text_centered(&w_str, x0 + pw_px * 0.5, y_hi + 14.0, 9.0, pal.text);
        canvas.draw_text_centered(&format!("PRF: {:.3} kHz", st.pg_prf_khz), 320.0, dy + dh + 10.0, 10.5, pal.text);
    } else {
        canvas.draw_text(
            if st.pg_rf_on { "CW  RF ON" } else { "CW  RF OFF" },
            132.0,
            262.0,
            10.5,
            if st.pg_rf_on { pal.limit_pass } else { pal.text },
        );
    }
}

fn render_dialog_banner(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette, txt: &str) {
    // Authentic FieldFox full-width banner adapting to active theme palette
    let bx = 2.0;
    let by = 385.0;
    let bw = 636.0;
    let bh = 44.0;
    let fg = if matches!(st.effective_theme(), DisplayTheme::OutdoorClouds | DisplayTheme::OutdoorSun) {
        pal.text
    } else {
        pal.marker
    };
    canvas.fill_rect(bx, by, bw, bh, pal.plot_bg);
    canvas.stroke_rect(bx, by, bw, bh, pal.muted, 1.0);
    canvas.draw_text_centered(txt, bx + bw * 0.5, by + 13.5, 16.0, fg);
}

fn render_entry_bar(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    let txt = if st.entry_buffer.is_empty() {
        format!("{}: {}", st.entry_target.label(), entry_current_value_str(st))
    } else {
        format!("{}: {}_", st.entry_target.label(), st.entry_buffer)
    };
    render_dialog_banner(canvas, st, pal, &txt);
}

fn render_softkeys(canvas: &mut Canvas2D, st: &InstrumentState) {
    let labels = softkeys_for_menu(st);
    let y = 433.0;
    let h = 46.0;
    let x0 = 2.0;
    let kw = 106.0;

    let pal = palette_for(st.effective_theme());
    canvas.fill_rect(0.0, y - 2.0, LCD_W as f32, h + 4.0, pal.bg);

    for (i, sk) in labels.iter().enumerate() {
        let x = x0 + (i as f32) * kw;
        let is_on_off_toggle = matches!(sk.line2.as_str(), "ON" | "OFF" | "off  [ON]" | "[OFF]  on");
        let eff_tone = if is_on_off_toggle && sk.tone == SoftkeyTone::Black {
            SoftkeyTone::Blue
        } else {
            sk.tone
        };
        let (top, bot, border, fg) = match eff_tone {
            SoftkeyTone::Blue => (Rgb(8, 30, 188), Rgb(0, 2, 22), Rgb(216, 224, 238), Rgb(246, 248, 255)),
            SoftkeyTone::Green => (Rgb(14, 142, 18), Rgb(1, 16, 2), Rgb(216, 232, 218), Rgb(246, 255, 246)),
            SoftkeyTone::Black => (Rgb(48, 52, 60), Rgb(2, 3, 5), Rgb(232, 236, 244), Rgb(255, 255, 255)),
            SoftkeyTone::Yellow => (Rgb(255, 238, 18), Rgb(240, 214, 8), Rgb(0, 0, 0), Rgb(0, 0, 0)),
            SoftkeyTone::Grey => (Rgb(96, 104, 116), Rgb(16, 18, 24), Rgb(200, 208, 220), Rgb(210, 218, 228)),
        };

        canvas.fill_gradient_v(x, y, kw, h, top, bot);
        if sk.tone == SoftkeyTone::Yellow {
            canvas.stroke_rect(x + 0.5, y + 0.5, kw - 1.0, h - 1.0, Rgb(0, 0, 0), 1.5);
        } else {
            canvas.draw_line(x, y + 0.5, x + kw, y + 0.5, border, 1.0);
            canvas.draw_line(x, y + h - 0.5, x + kw, y + h - 0.5, Rgb(76, 82, 96), 1.0);
            canvas.draw_line(x + 0.5, y, x + 0.5, y + h, border, 1.0);
            canvas.draw_line(x + kw - 0.5, y, x + kw - 0.5, y + h, Rgb(120, 128, 144), 1.0);
        }

        let cx = x + kw * 0.5;
        if sk.line2.is_empty() {
            canvas.draw_text_centered(&sk.line1, cx, y + 17.5, 9.5, fg);
        } else {
            canvas.draw_text_centered(&sk.line1, cx, y + 9.0, 9.0, fg);
            let l2 = sk.line2.as_str();
            let toggle_state: Option<bool> = match l2 {
                "ON" | "off  [ON]" => Some(true),
                "OFF" | "[OFF]  on" => Some(false),
                _ => None,
            };
            if let Some(is_on) = toggle_state {
                let sz = 9.0;
                let off_w = canvas.measure_text("OFF", sz);
                let gap_w = canvas.measure_text("  ", sz);
                let on_w = canvas.measure_text("ON", sz);
                let start_x = cx - (off_w + gap_w + on_w) * 0.5;
                let ty = y + 25.0;
                let ul_y = ty + 12.0;
                if is_on {
                    canvas.draw_text("OFF", start_x, ty, sz, fg);
                    let on_x = start_x + off_w + gap_w;
                    canvas.draw_text("ON", on_x, ty, sz, fg);
                    canvas.draw_text("ON", on_x + 0.9, ty, sz, fg);
                    canvas.draw_line(on_x, ul_y, on_x + on_w + 0.9, ul_y, fg, 1.3);
                } else {
                    canvas.draw_text("OFF", start_x, ty, sz, fg);
                    canvas.draw_text("OFF", start_x + 0.9, ty, sz, fg);
                    canvas.draw_line(start_x, ul_y, start_x + off_w + 0.9, ul_y, fg, 1.3);
                    canvas.draw_text("ON", start_x + off_w + gap_w, ty, sz, fg);
                }
            } else {
                canvas.draw_text_centered(l2, cx, y + 25.0, 9.0, fg);
            }
        }
    }
}

fn waterfall_color(t: f32) -> Rgb {
    let v = t.clamp(0.0, 1.0);
    if v < 0.22 {
        let u = v / 0.22;
        Rgb((58.0 - u * 34.0) as u8, (28.0 + u * 44.0) as u8, (158.0 + u * 62.0) as u8)
    } else if v < 0.44 {
        let u = (v - 0.22) / 0.22;
        Rgb((24.0 + u * 14.0) as u8, (72.0 + u * 142.0) as u8, (220.0 - u * 32.0) as u8)
    } else if v < 0.66 {
        let u = (v - 0.44) / 0.22;
        Rgb((38.0 + u * 172.0) as u8, (214.0 + u * 22.0) as u8, (188.0 - u * 148.0) as u8)
    } else if v < 0.82 {
        let u = (v - 0.66) / 0.16;
        Rgb((210.0 + u * 36.0) as u8, (236.0 - u * 136.0) as u8, (40.0 - u * 24.0) as u8)
    } else {
        let u = (v - 0.82) / 0.18;
        Rgb((246.0 - u * 38.0) as u8, (100.0 - u * 78.0) as u8, (16.0 + u * 8.0) as u8)
    }
}

fn render_quick_settings(canvas: &mut Canvas2D, st: &InstrumentState, pal: &Palette) {
    draw_outer_green_frame(canvas, st, pal, false, false);
    let x = 50.0;
    let y = 26.0;
    let w = 580.0;
    let h = 396.0;
    canvas.fill_rect(x, y, w, h, Rgb(12, 16, 24));
    canvas.stroke_rect(x, y, w, h, pal.frame, 1.2);

    let title = if st.mode == Mode::Cat {
        format!("CAT Quick Settings  (Page {}/2)", st.quick_settings_page + 1)
    } else {
        format!("NA Quick Settings  (Page {}/2)", st.quick_settings_page + 1)
    };
    canvas.draw_text(&title, x + 12.0, y + 8.0, 12.0, pal.trace_1);

    let rows: [(&str, String); 6] = if st.mode == Mode::Cat {
        if st.quick_settings_page == 0 {
            let unit = if st.cat_dtf_feet { "ft" } else { "m" };
            let mul = if st.cat_dtf_feet { 3.28084 } else { 1.0 };
            [
                ("Start Distance", format!("{:.3} {}", st.cat_start_m * mul, unit)),
                ("Stop Distance", format!("{:.3} {}", st.cat_stop_m * mul, unit)),
                ("Resolution (Points)", format!("{}", st.cat_points())),
                ("DTF Frequency Mode", if st.cat_lowpass { "Lowpass" } else { "Bandpass" }.to_string()),
                ("DTF Units", if st.cat_dtf_feet { "Feet" } else { "Meters" }.to_string()),
                ("Interference Rejection", if st.cat_interf_rej { "ON" } else { "OFF" }.to_string()),
            ]
        } else {
            [
                ("Velocity Factor", format!("{:.3}", st.cat_vf)),
                ("Cable Loss", format!("{:.3} dB/m", st.cat_cable_loss_db_m)),
                ("DTF Window", st.cat_dtf_window.name().to_string()),
                ("Coupled Frequency", if st.cat_coupled_freq { "ON" } else { "OFF" }.to_string()),
                ("Trace Averaging", format!("{}", st.cat_avg_count)),
                ("Output Power", match st.cat_power_mode { 1 => "Low".into(), 2 => format!("{:.1} dBm", st.cat_power_dbm), _ => "High".into() }),
            ]
        }
    } else if st.quick_settings_page == 0 {
        [
            ("Start Frequency", format_freq(st.na_start_hz)),
            ("Stop Frequency", format_freq(st.na_stop_hz)),
            ("Resolution (Points)", format!("{}", st.na_points())),
            ("IF Bandwidth", format_freq_compact(st.na_ifbw_hz())),
            ("Trace Averaging", format!("{}", st.na_avg_count)),
            ("Trace Smoothing", if st.na_smooth_on { format!("ON ({:.1}%)", st.na_smooth_pct) } else { "OFF".into() }),
        ]
    } else {
        [
            ("System Impedance (Z0)", format!("{:.0} Ohm", st.na_z0_ohm)),
            ("Port Extensions", if st.na_port_ext_on { format!("ON ({:.2}/{:.2} ns)", st.na_port1_ext_ns, st.na_port2_ext_ns) } else { "OFF".into() }),
            ("Time Domain (Opt 010)", if st.na_td_on { "ON".into() } else { "OFF".into() }),
            ("Time Domain Gating", if st.na_gate_on { "ON".into() } else { "OFF".into() }),
            ("Parameter Conversion", st.na_param_conv.name().to_string()),
            ("Output Power", match st.na_power_mode { 0 => "High".into(), 1 => "Low".into(), _ => format!("{:.1} dBm", st.na_power_dbm) }),
        ]
    };

    for (idx, (k, v)) in rows.iter().enumerate() {
        let ry = y + 40.0 + (idx as f32) * 38.0;
        let sel = idx == st.quick_settings_row;
        if sel {
            canvas.fill_rect(x + 8.0, ry - 4.0, w - 16.0, 30.0, Rgb(30, 56, 94));
            canvas.stroke_rect(x + 8.0, ry - 4.0, w - 16.0, 30.0, pal.marker, 1.0);
        } else {
            canvas.draw_line(x + 10.0, ry + 26.0, x + w - 10.0, ry + 26.0, pal.grid, 0.8);
        }
        canvas.draw_text(k, x + 18.0, ry + 2.0, 11.0, if sel { pal.marker } else { pal.text });
        canvas.draw_text_right(v, x + w - 18.0, ry + 2.0, 11.0, if sel { pal.limit_pass } else { pal.trace_2 });
    }

    if st.mode == Mode::Cat {
        let calc_y = y + 292.0;
        canvas.draw_text("Calculated DTF Values:", x + 18.0, calc_y, 10.5, pal.muted);
        canvas.draw_text(&format!("Range Res: {:.3} m   Max Dist: {:.2} m   Alias-Free: {}", st.cat_resolution_m(), st.cat_max_distance_m(), if st.cat_alias_free() { "True" } else { "False" }), x + 18.0, calc_y + 20.0, 10.0, pal.text);
        canvas.draw_text(&format!("Cable: {} (VF {:.2}, {:.2} dB/m)", st.dut.name, st.cat_vf, st.cat_cable_loss_db_m), x + 18.0, calc_y + 40.0, 10.0, pal.muted);
    }
}

fn density_color(t: f32) -> Rgb {
    let v = t.clamp(0.0, 1.0);
    if v < 0.22 {
        // Deep blue -> vibrant blue-cyan
        let u = v / 0.22;
        Rgb(
            (26.0 + 16.0 * u) as u8,
            (46.0 + 96.0 * u) as u8,
            (168.0 + 54.0 * u) as u8,
        )
    } else if v < 0.48 {
        // Blue-cyan -> rich Keysight green
        let u = (v - 0.22) / 0.26;
        Rgb(
            (42.0 + 18.0 * u) as u8,
            (142.0 + 54.0 * u) as u8,
            (222.0 - 160.0 * u) as u8,
        )
    } else if v < 0.82 {
        // Green -> vibrant golden yellow (holds yellow-gold across dense noise-floor core)
        let u = (v - 0.48) / 0.34;
        Rgb(
            (60.0 + 172.0 * u) as u8,
            (196.0 + 18.0 * u) as u8,
            (62.0 - 16.0 * u) as u8,
        )
    } else {
        // Golden yellow -> warm #eb6b34 (Rgb(235, 107, 52)) only at highest peak density
        let u = (v - 0.82) / 0.18;
        Rgb(
            (232.0 + 3.0 * u) as u8,
            (214.0 - 107.0 * u) as u8,
            (46.0 + 6.0 * u) as u8,
        )
    }
}
