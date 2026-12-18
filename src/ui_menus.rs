use crate::spec::format_freq_compact;
use crate::dsp::{marker_next_peak, marker_peak_search, update_markers};
use crate::spec::{
    CatMeas, DemodMode, DisplayTheme, EntryTarget, EntryUnitKind, InstrumentState, MenuId, Mode,
    NaParamConv, NaTraceLayout, RadioStandard, SaDetector, SaTraceMode, SaView,
    SoftkeyLabel, SoftkeyTone, TraceMathOp, VnaFormat, VnaMeas, CAT_POINTS, N9918A_MAX_FREQ_HZ,
    N9918A_MIN_FREQ_HZ, SA_RBW_HZ, SA_VBW_HZ, VNA_IFBW_HZ,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HardKey {
    Power,
    Mode,
    FreqDist,
    ScaleAmptd,
    Marker,
    MkrTools,
    Measure,
    Bw,
    Sweep,
    MeasSetup,
    Cal,
    Trace,
    System,
    Limit,
    SaveRecall,
    Preset,
    RunHold,
    Back,
    Esc,
    Enter,
    Up,
    Down,
    Softkey(usize), // 0..5
    Digit(char),    // '0'..='9', '.', '-'
}

pub fn softkeys_for_menu(st: &InstrumentState) -> [SoftkeyLabel; 6] {
    if st.entry_active && !st.entry_buffer.is_empty() {
        return match st.entry_target.unit_kind() {
            EntryUnitKind::Frequency => [
                SoftkeyLabel::new("GHz", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("MHz", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("kHz", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("Hz", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("Backspace", "", SoftkeyTone::Black),
                SoftkeyLabel::new("Cancel", "", SoftkeyTone::Green),
            ],
            EntryUnitKind::Distance => [
                SoftkeyLabel::new("Meters", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("Feet", "", SoftkeyTone::Blue),
                SoftkeyLabel::blank(),
                SoftkeyLabel::blank(),
                SoftkeyLabel::new("Backspace", "", SoftkeyTone::Black),
                SoftkeyLabel::new("Cancel", "", SoftkeyTone::Green),
            ],
            EntryUnitKind::Time => [
                SoftkeyLabel::new("s", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("ms", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("us", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("ns", "", SoftkeyTone::Blue),
                SoftkeyLabel::new("Backspace", "", SoftkeyTone::Black),
                SoftkeyLabel::new("Cancel", "", SoftkeyTone::Green),
            ],
            EntryUnitKind::Decibel => [
                SoftkeyLabel::new("dB / dBm", "", SoftkeyTone::Blue),
                SoftkeyLabel::blank(),
                SoftkeyLabel::blank(),
                SoftkeyLabel::blank(),
                SoftkeyLabel::new("Backspace", "", SoftkeyTone::Black),
                SoftkeyLabel::new("Cancel", "", SoftkeyTone::Green),
            ],
            EntryUnitKind::Scalar => [
                SoftkeyLabel::new("Enter", "", SoftkeyTone::Blue),
                SoftkeyLabel::blank(),
                SoftkeyLabel::blank(),
                SoftkeyLabel::blank(),
                SoftkeyLabel::new("Backspace", "", SoftkeyTone::Black),
                SoftkeyLabel::new("Cancel", "", SoftkeyTone::Green),
            ],
        };
    }

    let mut keys = match st.menu {
        MenuId::ModeSelect => [
            SoftkeyLabel::new(
                "CAT",
                "",
                if st.mode == Mode::Cat {
                    SoftkeyTone::Yellow
                } else {
                    SoftkeyTone::Blue
                },
            ),
            SoftkeyLabel::new(
                "NA",
                "",
                if st.mode == Mode::Na {
                    SoftkeyTone::Yellow
                } else {
                    SoftkeyTone::Blue
                },
            ),
            SoftkeyLabel::new(
                "SA",
                "",
                if st.mode == Mode::Sa {
                    SoftkeyTone::Yellow
                } else {
                    SoftkeyTone::Blue
                },
            ),
            SoftkeyLabel::new(
                "Power",
                "Meter",
                if st.mode == Mode::Pm {
                    SoftkeyTone::Yellow
                } else {
                    SoftkeyTone::Blue
                },
            ),
            SoftkeyLabel::new(
                "Vector",
                "Voltmeter",
                if st.mode == Mode::Vvm {
                    SoftkeyTone::Yellow
                } else {
                    SoftkeyTone::Blue
                },
            ),
            SoftkeyLabel::new("More", "", SoftkeyTone::Green),
        ],
        MenuId::CatMeasure => [
            SoftkeyLabel::new(
                "Distance To",
                "Fault (dB)",
                tone_sel(st.cat_meas == CatMeas::DtfDb),
            ),
            SoftkeyLabel::new(
                "Return Loss",
                "& DTF",
                tone_sel(st.cat_meas == CatMeas::RlAndDtf),
            ),
            SoftkeyLabel::new(
                "Return Loss",
                "(dB)",
                tone_sel(st.cat_meas == CatMeas::ReturnLoss),
            ),
            SoftkeyLabel::new("VSWR", "", tone_sel(st.cat_meas == CatMeas::Vswr)),
            SoftkeyLabel::new("DTF", "(VSWR)", tone_sel(st.cat_meas == CatMeas::DtfVswr)),
            SoftkeyLabel::new("More", "", SoftkeyTone::Green),
        ],
        MenuId::CatMeasureMore => [
            SoftkeyLabel::new(
                "Cable Loss",
                "(1-Port)",
                tone_sel(st.cat_meas == CatMeas::CableLoss1Port),
            ),
            SoftkeyLabel::new(
                "Insertion",
                "Loss (2-Pt)",
                tone_sel(st.cat_meas == CatMeas::InsertionLoss2Port),
            ),
            SoftkeyLabel::new(
                "DTF",
                "(Lin)",
                tone_sel(st.cat_meas == CatMeas::DtfLin),
            ),
            SoftkeyLabel::new(
                "Vel Factor",
                &format!("{:.2}", st.cat_vf),
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new(
                "Cable Loss",
                &format!("{:.2}dB/m", st.cat_cable_loss_db_m),
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::CatFreqDist => {
            if st.cat_meas.is_dtf() || st.cat_meas == CatMeas::RlAndDtf {
                let unit = if st.cat_dtf_feet { "ft" } else { "m" };
                let mul = if st.cat_dtf_feet { 3.28084 } else { 1.0 };
                [
                    SoftkeyLabel::new(
                        "Start Dist",
                        &format!("{:.2} {}", st.cat_start_m * mul, unit),
                        SoftkeyTone::Blue,
                    ),
                    SoftkeyLabel::new(
                        "Stop Dist",
                        &format!("{:.2} {}", st.cat_stop_m * mul, unit),
                        SoftkeyTone::Blue,
                    ),
                    SoftkeyLabel::new("Freq Mode", if st.cat_lowpass { "Lowpass" } else { "Bandpass" }, SoftkeyTone::Blue),
                    SoftkeyLabel::new("DTF Units", if st.cat_dtf_feet { "Feet" } else { "Meters" }, SoftkeyTone::Blue),
                    SoftkeyLabel::new("Points", &format!("{}", st.cat_points()), SoftkeyTone::Blue),
                    SoftkeyLabel::new("More", "", SoftkeyTone::Green),
                ]
            } else {
                [
                    SoftkeyLabel::new("Start Freq", "", SoftkeyTone::Blue),
                    SoftkeyLabel::new("Stop Freq", "", SoftkeyTone::Blue),
                    SoftkeyLabel::new("Center", "", SoftkeyTone::Blue),
                    SoftkeyLabel::new("Span", "", SoftkeyTone::Blue),
                    SoftkeyLabel::new("Full Span", "30k-26.5G", SoftkeyTone::Blue),
                    SoftkeyLabel::new("Points", &format!("{}", st.cat_points()), SoftkeyTone::Blue),
                ]
            }
        }
        MenuId::CatFreqDistMore => [
            SoftkeyLabel::new("Min Start", "Freq", SoftkeyTone::Blue),
            SoftkeyLabel::new("Max Stop", "Freq", SoftkeyTone::Blue),
            SoftkeyLabel::new("Vel Factor", &format!("{:.2}", st.cat_vf), SoftkeyTone::Blue),
            SoftkeyLabel::new("Cable Loss", &format!("{:.2}dB/m", st.cat_cable_loss_db_m), SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::CatScale => [
            SoftkeyLabel::new("Autoscale", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Scale", &format!("{:.1} dB/", st.cat_scale), SoftkeyTone::Blue),
            SoftkeyLabel::new("Ref Level", &format!("{:.1} dB", st.cat_ref_level), SoftkeyTone::Blue),
            SoftkeyLabel::new("Ref Pos", &format!("{}", st.cat_ref_pos), SoftkeyTone::Blue),
            SoftkeyLabel::new("Out Power", match st.cat_power_mode { 1 => "Low", 2 => "Man", _ => "High" }, SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
        ],
        MenuId::CatBw => [
            SoftkeyLabel::new("Average", &format!("{}", st.cat_avg_count), SoftkeyTone::Blue),
            SoftkeyLabel::new("Avg +", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Avg -", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Restart", "Avg", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::CatSweep => [
            SoftkeyLabel::new("Points", &format!("{}", st.cat_points()), SoftkeyTone::Blue),
            SoftkeyLabel::new(
                "Continuous",
                if !st.hold { "ON" } else { "OFF" },
                tone_sel(!st.hold),
            ),
            SoftkeyLabel::new("Single", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Min Swp", &format!("{:.0} ms", st.cat_min_swp_ms), SoftkeyTone::Blue),
            SoftkeyLabel::new("Restart", "Avg", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
        ],
        MenuId::CatMeasSetup => [
            SoftkeyLabel::new("Settings", "Table", SoftkeyTone::Green),
            SoftkeyLabel::new("Out Power", match st.cat_power_mode { 1 => "Low", 2 => "Man", _ => "High" }, SoftkeyTone::Blue),
            SoftkeyLabel::new("Interf Rej", if st.cat_interf_rej { "ON" } else { "OFF" }, tone_sel(st.cat_interf_rej)),
            SoftkeyLabel::new("Coupled Frq", if st.cat_coupled_freq { "ON" } else { "OFF" }, tone_sel(st.cat_coupled_freq)),
            SoftkeyLabel::new("DTF Cable", "Specs", SoftkeyTone::Green),
            SoftkeyLabel::new("Window", st.cat_dtf_window.name(), SoftkeyTone::Blue),
        ],
        MenuId::CatCableSpecs => [
            SoftkeyLabel::new("Recall Coax", st.dut.name.split_whitespace().next().unwrap_or("Cable"), SoftkeyTone::Blue),
            SoftkeyLabel::new("Vel Factor", &format!("{:.2}", st.cat_vf), SoftkeyTone::Blue),
            SoftkeyLabel::new("Cable Loss", &format!("{:.2}dB/m", st.cat_cable_loss_db_m), SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::CatQuickSettings => [
            SoftkeyLabel::new("Edit /", "Toggle", SoftkeyTone::Blue),
            SoftkeyLabel::new("Next Row", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Prev Row", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Next Page", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Done", "", SoftkeyTone::Green),
        ],
        MenuId::CatCal => [
            SoftkeyLabel::new(
                "QuickCal",
                if st.cat_cal_on { "ON" } else { "OFF" },
                tone_sel(st.cat_cal_on),
            ),
            SoftkeyLabel::new(
                "Mech Cal",
                match st.cal_step {
                    1 => "Connect Open",
                    2 => "Connect Short",
                    3 => "Connect Load",
                    _ => "Start 1-Port",
                },
                if st.cal_step > 0 {
                    SoftkeyTone::Yellow
                } else {
                    SoftkeyTone::Blue
                },
            ),
            SoftkeyLabel::new(
                "Cal Status",
                if st.cat_cal_on { "ON*" } else { "CalRdy" },
                SoftkeyTone::Black,
            ),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Done", "", SoftkeyTone::Green),
        ],
        MenuId::CatLimit => [
            SoftkeyLabel::new(
                "Limit",
                if st.cat_limit_on { "ON" } else { "OFF" },
                tone_sel(st.cat_limit_on),
            ),
            SoftkeyLabel::new("Limit dB", &format!("{:.1} dB", st.cat_limit_db), SoftkeyTone::Blue),
            SoftkeyLabel::new("Limit +2dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Limit -2dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
        ],
        MenuId::NaMeasure => [
            SoftkeyLabel::new("S11", "", tone_sel(st.na_meas == VnaMeas::S11)),
            SoftkeyLabel::new("S21", "", tone_sel(st.na_meas == VnaMeas::S21)),
            SoftkeyLabel::new("S12", "", tone_sel(st.na_meas == VnaMeas::S12)),
            SoftkeyLabel::new("S22", "", tone_sel(st.na_meas == VnaMeas::S22)),
            SoftkeyLabel::new("Format", st.na_format.title(), SoftkeyTone::Green),
            SoftkeyLabel::new("Param Conv", st.na_param_conv.name(), tone_sel(st.na_param_conv != NaParamConv::Off)),
        ],
        MenuId::NaFormat => [
            SoftkeyLabel::new("Log Mag", "", tone_sel(st.na_format == VnaFormat::LogMag)),
            SoftkeyLabel::new("Lin Mag", "", tone_sel(st.na_format == VnaFormat::LinMag)),
            SoftkeyLabel::new("Phase", if st.na_format == VnaFormat::UnwrapPhase { "Unwrap" } else { "" }, tone_sel(matches!(st.na_format, VnaFormat::Phase | VnaFormat::UnwrapPhase))),
            SoftkeyLabel::new("Smith", if st.na_format == VnaFormat::Polar { "Polar" } else { "" }, tone_sel(matches!(st.na_format, VnaFormat::Smith | VnaFormat::Polar))),
            SoftkeyLabel::new("VSWR /", "Delay", tone_sel(matches!(st.na_format, VnaFormat::Vswr | VnaFormat::GroupDelay))),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::NaFreq => [
            SoftkeyLabel::new("Start", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Stop", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Center", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Span", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Full Span", "30k-26.5G", SoftkeyTone::Blue),
            SoftkeyLabel::new("TD Opt010", if st.na_td_on { "ON" } else { "OFF" }, tone_sel(st.na_td_on)),
        ],
        MenuId::NaScale => [
            SoftkeyLabel::new("Autoscale", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Scale", &format!("{:.1}", st.na_scale), SoftkeyTone::Blue),
            SoftkeyLabel::new("Ref Level", &format!("{:.1}", st.na_ref_level), SoftkeyTone::Blue),
            SoftkeyLabel::new("Ref Pos", &format!("{}", st.na_ref_pos), SoftkeyTone::Blue),
            SoftkeyLabel::new("Elec Delay", &format!("{:.2}ns", st.na_traces[st.na_active_trace.min(3)].elec_delay_ns), SoftkeyTone::Blue),
            SoftkeyLabel::new("Phase Off", &format!("{:.0}deg", st.na_traces[st.na_active_trace.min(3)].phase_offset_deg), SoftkeyTone::Blue),
        ],
        MenuId::NaBw => [
            SoftkeyLabel::new("IF BW +", &format!("{:.0} Hz", st.na_ifbw_hz()), SoftkeyTone::Blue),
            SoftkeyLabel::new("IF BW -", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Average", &format!("{}", st.na_avg_count), SoftkeyTone::Blue),
            SoftkeyLabel::new("Smoothing", if st.na_smooth_on { "ON" } else { "OFF" }, tone_sel(st.na_smooth_on)),
            SoftkeyLabel::new("Smooth %", &format!("{:.1}%", st.na_smooth_pct), SoftkeyTone::Blue),
            SoftkeyLabel::new("Restart", "Avg", SoftkeyTone::Blue),
        ],
        MenuId::NaSweep => [
            SoftkeyLabel::new("Points", &format!("{}", st.na_points()), SoftkeyTone::Blue),
            SoftkeyLabel::new("Continuous", if !st.hold { "ON" } else { "OFF" }, tone_sel(!st.hold)),
            SoftkeyLabel::new("Single", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Min Swp", &format!("{:.0} ms", st.na_min_swp_ms), SoftkeyTone::Blue),
            SoftkeyLabel::new("Trigger", if st.na_trig_ext { "Ext" } else { "Int" }, tone_sel(st.na_trig_ext)),
            SoftkeyLabel::new("Trig Slope", if st.na_trig_neg_slope { "Neg" } else { "Pos" }, SoftkeyTone::Blue),
        ],
        MenuId::NaTrace => [
            SoftkeyLabel::new("Num Traces", st.na_layout.name(), SoftkeyTone::Blue),
            SoftkeyLabel::new("Active Tr", &format!("Tr{}", st.na_active_trace + 1), SoftkeyTone::Blue),
            SoftkeyLabel::new("Format", st.na_format.title(), SoftkeyTone::Green),
            SoftkeyLabel::new("Meas", st.na_meas.title(), SoftkeyTone::Green),
            SoftkeyLabel::new("Trace Math", st.trace_math_op.name(), SoftkeyTone::Green),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::NaMeasSetup => [
            SoftkeyLabel::new("Settings", "Table", SoftkeyTone::Green),
            SoftkeyLabel::new("Out Power", &match st.na_power_mode { 0 => "High".to_string(), 1 => "Low".to_string(), _ => format!("{:.0}dBm", st.na_power_dbm) }, SoftkeyTone::Blue),
            SoftkeyLabel::new("System Z0", &format!("{:.0} Ohm", st.na_z0_ohm), SoftkeyTone::Blue),
            SoftkeyLabel::new("Port Ext", if st.na_port_ext_on { "ON" } else { "OFF" }, SoftkeyTone::Green),
            SoftkeyLabel::new("Transform", "Opt 010", SoftkeyTone::Green),
            SoftkeyLabel::new("Param Conv", st.na_param_conv.name(), SoftkeyTone::Blue),
        ],
        MenuId::NaPortExt => [
            SoftkeyLabel::new("Port Ext", if st.na_port_ext_on { "ON" } else { "OFF" }, tone_sel(st.na_port_ext_on)),
            SoftkeyLabel::new("Port 1 Ext", &format!("{:.2}ns", st.na_port1_ext_ns), SoftkeyTone::Blue),
            SoftkeyLabel::new("Port 2 Ext", &format!("{:.2}ns", st.na_port2_ext_ns), SoftkeyTone::Blue),
            SoftkeyLabel::new("Vel Factor", &format!("{:.2}", st.na_vf), SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::NaTransform => [
            SoftkeyLabel::new("Transform", if st.na_td_on { "ON" } else { "OFF" }, tone_sel(st.na_td_on)),
            SoftkeyLabel::new("Stimulus", st.na_td_stimulus.name(), SoftkeyTone::Blue),
            SoftkeyLabel::new("TD Start", &format!("{:.1}ns", st.na_td_start_ns), SoftkeyTone::Blue),
            SoftkeyLabel::new("TD Stop", &format!("{:.1}ns", st.na_td_stop_ns), SoftkeyTone::Blue),
            SoftkeyLabel::new("Window", st.na_td_window.name(), SoftkeyTone::Blue),
            SoftkeyLabel::new("Gating", if st.na_gate_on { "ON" } else { "OFF" }, SoftkeyTone::Green),
        ],
        MenuId::NaGating => [
            SoftkeyLabel::new("Gating", if st.na_gate_on { "ON" } else { "OFF" }, tone_sel(st.na_gate_on)),
            SoftkeyLabel::new("Gate Type", if st.na_gate_notch { "Notch" } else { "Bandpass" }, SoftkeyTone::Blue),
            SoftkeyLabel::new("Gate Start", &format!("{:.1}ns", st.na_gate_start_ns), SoftkeyTone::Blue),
            SoftkeyLabel::new("Gate Stop", &format!("{:.1}ns", st.na_gate_stop_ns), SoftkeyTone::Blue),
            SoftkeyLabel::new("Shape", st.na_gate_shape.name(), SoftkeyTone::Blue),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::NaQuickSettings => [
            SoftkeyLabel::new("Edit /", "Toggle", SoftkeyTone::Blue),
            SoftkeyLabel::new("Next Row", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Prev Row", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Next Page", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Done", "", SoftkeyTone::Green),
        ],
        MenuId::NaCal => [
            SoftkeyLabel::new("QuickCal", if st.na_cal_mode == 1 { "ON" } else { "OFF" }, tone_sel(st.na_cal_mode == 1)),
            SoftkeyLabel::new("Mech Cal", if st.na_cal_mode == 2 { "ON" } else { "OFF" }, tone_sel(st.na_cal_mode == 2)),
            SoftkeyLabel::new("Cal OFF", "", tone_sel(st.na_cal_mode == 0)),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Done", "", SoftkeyTone::Green),
        ],
        MenuId::SaMeasure => [
            SoftkeyLabel::new("Radio Std", st.sa_radio_std.name(), SoftkeyTone::Green),
            SoftkeyLabel::new("Channel", "Measurements", SoftkeyTone::Blue),
            SoftkeyLabel::new("Tune & Listen", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Interference", "Analysis", SoftkeyTone::Blue),
            SoftkeyLabel::new("Source", "", SoftkeyTone::Green),
            SoftkeyLabel::new("All Meas Off", "", SoftkeyTone::Blue),
        ],
        MenuId::SaChannelMeas => [
            SoftkeyLabel::new(
                "Channel",
                "Power",
                tone_sel(st.sa_view == SaView::ChannelPower),
            ),
            SoftkeyLabel::new(
                "Occupied",
                "BW",
                tone_sel(st.sa_view == SaView::OccupiedBw),
            ),
            SoftkeyLabel::new(
                "ACPR",
                "",
                tone_sel(st.sa_view == SaView::Acpr),
            ),
            SoftkeyLabel::new("Int BW +", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Int BW -", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SaInterference => [
            SoftkeyLabel::new(
                "Spectrogram",
                "",
                tone_sel(st.sa_view == SaView::Spectrogram),
            ),
            SoftkeyLabel::new(
                "Spectrum",
                "Normal",
                tone_sel(st.sa_view == SaView::Spectrum),
            ),
            SoftkeyLabel::new(
                "Density",
                "RTSA",
                tone_sel(st.sa_view == SaView::Density),
            ),
            SoftkeyLabel::new("Clear", "WF / Dens", SoftkeyTone::Blue),
            SoftkeyLabel::new(
                "Persist",
                &if st.rtsa_persistence_s == 0.0 {
                    "0 s (Off)".to_string()
                } else if st.rtsa_persistence_s < 0.0 {
                    "Inf".to_string()
                } else {
                    format!("{:.1} s", st.rtsa_persistence_s)
                },
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SaFreq => [
            SoftkeyLabel::new("Center", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Start Freq", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Stop Freq", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Zero/Last Span", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Span Freq", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Full Span", "", SoftkeyTone::Green),
        ],
        MenuId::SaScale => [
            SoftkeyLabel::new("Autoscale", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Ref Level", &format!("{:.0} {}", st.sa_ref_level + st.sa_unit.offset_db(), st.sa_unit.label()), SoftkeyTone::Blue),
            SoftkeyLabel::new("Scale", &format!("{:.1} dB/", st.sa_scale), SoftkeyTone::Blue),
            SoftkeyLabel::new(
                "RF Atten",
                if st.sa_atten_auto {
                    "Auto"
                } else {
                    "Manual"
                },
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new(
                "Preamp",
                if st.sa_preamp { "ON" } else { "OFF" },
                tone_sel(st.sa_preamp),
            ),
            SoftkeyLabel::new("Units", st.sa_unit.label(), SoftkeyTone::Blue),
        ],
        MenuId::SaBw => [
            SoftkeyLabel::new(
                "Res BW",
                if st.sa_rbw_auto { "Auto" } else { "Man" },
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new("RBW +", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("RBW -", "", SoftkeyTone::Blue),
            SoftkeyLabel::new(
                "Video BW",
                if st.sa_vbw_auto { "Auto" } else { "Man" },
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new("VBW +", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("VBW -", "", SoftkeyTone::Blue),
        ],
        MenuId::SaSweep => [
            SoftkeyLabel::new(
                "Sweep Type",
                if st.sa_sweep_fft { "FFT" } else { "Step" },
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new("Points", &format!("{}", st.sa_points()), SoftkeyTone::Blue),
            SoftkeyLabel::new("Continuous", if !st.hold { "ON" } else { "OFF" }, tone_sel(!st.hold)),
            SoftkeyLabel::new("Single", "", SoftkeyTone::Blue),
            SoftkeyLabel::new(
                "Detector",
                st.sa_detector.short(),
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::blank(),
        ],
        MenuId::SaTrace => [
            SoftkeyLabel::new(
                "Select",
                &format!("Trace {}", st.sa_active_trace + 1),
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new(
                "Clear/Write",
                "",
                tone_sel(st.sa_traces[st.sa_active_trace] == SaTraceMode::ClrWr),
            ),
            SoftkeyLabel::new(
                "Max Hold",
                "",
                tone_sel(st.sa_traces[st.sa_active_trace] == SaTraceMode::MaxHold),
            ),
            SoftkeyLabel::new(
                "Min Hold",
                "",
                tone_sel(st.sa_traces[st.sa_active_trace] == SaTraceMode::MinHold),
            ),
            SoftkeyLabel::new(
                "Average",
                "",
                tone_sel(st.sa_traces[st.sa_active_trace] == SaTraceMode::Average),
            ),
            SoftkeyLabel::new(
                "Blank",
                "",
                tone_sel(st.sa_traces[st.sa_active_trace] == SaTraceMode::Blank),
            ),
        ],
        MenuId::SaSource => [
            SoftkeyLabel::new(
                "Source",
                if st.sa_source_on { "ON" } else { "OFF" },
                tone_sel(st.sa_source_on),
            ),
            SoftkeyLabel::new("Power +3dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Power -3dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SaLimit => [
            SoftkeyLabel::new(
                "Disp Line",
                if st.sa_display_line_on { "ON" } else { "OFF" },
                tone_sel(st.sa_display_line_on),
            ),
            SoftkeyLabel::new(
                "Line Level",
                &format!("{:.0} dBm", st.sa_display_line_dbm),
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::new("Line +5dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Line -5dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Ref Pos", &format!("{}", st.sa_ref_pos), SoftkeyTone::Blue),
            SoftkeyLabel::new("Ext Gain", &format!("{:+.0} dB", st.sa_ext_gain_db), SoftkeyTone::Blue),
        ],
        MenuId::PmMain => [
            SoftkeyLabel::new("Freq", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Zero", if st.pm_zeroed { "Done" } else { "Ready" }, SoftkeyTone::Blue),
            SoftkeyLabel::new("Offset", &format!("{:.1} dB", st.pm_offset_db), SoftkeyTone::Blue),
            SoftkeyLabel::new("Continuous", if !st.hold { "ON" } else { "OFF" }, tone_sel(!st.hold)),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
        ],
        MenuId::PmFreq => [
            SoftkeyLabel::new("Set Freq", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("100 MHz", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("2.4 GHz", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("10 GHz", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::VvmMain => [
            SoftkeyLabel::new(
                "1-Port",
                "Cable Trim",
                tone_sel(!st.vvm_two_port),
            ),
            SoftkeyLabel::new(
                "2-Port",
                "Trans",
                tone_sel(st.vvm_two_port),
            ),
            SoftkeyLabel::new("A/B  B/A", match st.vvm_ratio_ab { 1 => "A/B", 2 => "B/A", _ => "OFF" }, tone_sel(st.vvm_ratio_ab > 0)),
            SoftkeyLabel::new("Zero", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Freq", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
        ],
        MenuId::VvmFreq => [
            SoftkeyLabel::new("Set Freq", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("1.0 GHz", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("2.4 GHz", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("10 GHz", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::MarkerMain => {
            let m = st.active_marker.min(5);
            [
                SoftkeyLabel::new(
                    &format!("Marker {}", m + 1),
                    if st.markers[m].active { "ON" } else { "OFF" },
                    tone_sel(st.markers[m].active),
                ),
                SoftkeyLabel::new("Next Mkr", &format!("M{}", (m + 1) % 6 + 1), SoftkeyTone::Blue),
                SoftkeyLabel::new(
                    "Delta",
                    if st.markers[m].is_delta { "ON" } else { "OFF" },
                    tone_sel(st.markers[m].is_delta),
                ),
                SoftkeyLabel::new("Peak", "Search", SoftkeyTone::Blue),
                SoftkeyLabel::new("All Mkr", "Off", SoftkeyTone::Blue),
                SoftkeyLabel::new("Mkr Tools", "", SoftkeyTone::Green),
            ]
        }
        MenuId::MarkerTools => [
            SoftkeyLabel::new("Next Peak", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Peak Left", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Peak Right", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Noise Mkr", if st.sa_noise_marker { "ON" } else { "OFF" }, tone_sel(st.sa_noise_marker)),
            SoftkeyLabel::new("Mkr Table", if st.marker_table_on { "ON" } else { "OFF" }, tone_sel(st.marker_table_on)),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SystemMain => [
            SoftkeyLabel::new("Display", "", SoftkeyTone::Green),
            SoftkeyLabel::new("Utilities", "", SoftkeyTone::Green),
            SoftkeyLabel::new("Volume", &format!("{}", st.audio_vol), SoftkeyTone::Blue),
            SoftkeyLabel::new("Preferences", "", SoftkeyTone::Green),
            SoftkeyLabel::new("System", "Configuration", SoftkeyTone::Green),
            SoftkeyLabel::new("Service", "Diagnostics", SoftkeyTone::Green),
        ],
        MenuId::SystemDisplay => [
            SoftkeyLabel::new("Display", "Colors", SoftkeyTone::Green),
            SoftkeyLabel::new("Trace W", if st.trace_wide { "Wide" } else { "Norm" }, tone_sel(st.trace_wide)),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SystemConfig => [
            SoftkeyLabel::new("Options", "(Licensing)", SoftkeyTone::Green),
            SoftkeyLabel::new("GNSS (GPS+)", "", SoftkeyTone::Green),
            SoftkeyLabel::new("Frequency Ref", "", SoftkeyTone::Green),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Security Level", "None High", SoftkeyTone::Blue),
            SoftkeyLabel::new("More", "", SoftkeyTone::Green),
        ],
        MenuId::SystemOptions => [
            SoftkeyLabel::new("Show Options", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Install Options", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Advanced", "", SoftkeyTone::Green),
        ],
        MenuId::ServiceDiagnostics => [
            SoftkeyLabel::new("System", "Information", SoftkeyTone::Blue),
            SoftkeyLabel::new("Event Log", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Battery", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Internal", "Temperatures", SoftkeyTone::Blue),
            SoftkeyLabel::new("Advanced", "", SoftkeyTone::Green),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SystemInfo => [
            SoftkeyLabel::new("Edit", "", SoftkeyTone::Grey),
            SoftkeyLabel::new(
                "Next Page",
                "",
                if st.sys_info_page < 2 { SoftkeyTone::Blue } else { SoftkeyTone::Grey },
            ),
            SoftkeyLabel::new(
                "Previous Page",
                "",
                if st.sys_info_page > 1 { SoftkeyTone::Blue } else { SoftkeyTone::Grey },
            ),
            SoftkeyLabel::new("Add Data", "", SoftkeyTone::Grey),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Done", "", SoftkeyTone::Green),
        ],
        MenuId::LicensedOptions => [
            SoftkeyLabel::new("Show Options", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Install Options", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Advanced", "", SoftkeyTone::Green),
        ],
        MenuId::DisplayColors => [
            SoftkeyLabel::new("Indoor", "", tone_sel(st.theme == DisplayTheme::Indoor)),
            SoftkeyLabel::new("Outdoor", "Dusk", tone_sel(st.theme == DisplayTheme::OutdoorDusk)),
            SoftkeyLabel::new("Outdoor", "Clouds", tone_sel(st.theme == DisplayTheme::OutdoorClouds)),
            SoftkeyLabel::new("Outdoor", "Sun", tone_sel(st.theme == DisplayTheme::OutdoorSun)),
            SoftkeyLabel::new("Night", "Vision", tone_sel(st.theme == DisplayTheme::NightVision)),
            SoftkeyLabel::new("Done", "", SoftkeyTone::Green),
        ],
        MenuId::ModeSelectMore => [
            SoftkeyLabel::new(
                "Pulse",
                "Meas (330)",
                if st.mode == Mode::Pulse { SoftkeyTone::Yellow } else { SoftkeyTone::Blue },
            ),
            SoftkeyLabel::new(
                "Pulse",
                "Generator",
                if st.mode == Mode::PulseGen { SoftkeyTone::Yellow } else { SoftkeyTone::Blue },
            ),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::TraceMath => [
            SoftkeyLabel::new("Data ->", "Mem", SoftkeyTone::Blue),
            SoftkeyLabel::new("Data &", "Mem", tone_sel(st.trace_math_op == TraceMathOp::DataAndMem)),
            SoftkeyLabel::new("D - M", "", tone_sel(st.trace_math_op == TraceMathOp::DataMinusMem)),
            SoftkeyLabel::new("D + M", "", tone_sel(st.trace_math_op == TraceMathOp::DataPlusMem)),
            SoftkeyLabel::new("Math Off", "", tone_sel(st.trace_math_op == TraceMathOp::Off)),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SaTuneListen => [
            SoftkeyLabel::new("Demod", st.sa_demod.name(), tone_sel(st.sa_demod != DemodMode::Off)),
            SoftkeyLabel::new("Squelch +", &format!("{:.0}dBm", st.sa_squelch_dbm), SoftkeyTone::Blue),
            SoftkeyLabel::new("Squelch -", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Vol +", &format!("{}%", st.audio_vol), SoftkeyTone::Blue),
            SoftkeyLabel::new("Vol -", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SaRecPlayback => [
            SoftkeyLabel::new("Record", if st.sa_recording { "REC" } else { "Start" }, if st.sa_recording { SoftkeyTone::Yellow } else { SoftkeyTone::Blue }),
            SoftkeyLabel::new("Play", if st.sa_playing { "PLAY" } else { "Start" }, tone_sel(st.sa_playing)),
            SoftkeyLabel::new("Stop", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Rewind", &format!("{} frms", st.sa_recorded_frames.len()), SoftkeyTone::Blue),
            SoftkeyLabel::new("Clear", "Rec", SoftkeyTone::Blue),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::NaLimit => [
            SoftkeyLabel::new("Limit", if st.na_limit_on { "ON" } else { "OFF" }, tone_sel(st.na_limit_on)),
            SoftkeyLabel::new("Limit dB", &format!("{:.1} dB", st.na_limit_db), SoftkeyTone::Blue),
            SoftkeyLabel::new("Limit +2dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Limit -2dB", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Build From", "Trace", SoftkeyTone::Blue),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::SaveRecall => [
            SoftkeyLabel::new("Save PNG", "Screen", SoftkeyTone::Green),
            SoftkeyLabel::new("Save CSV", "Trace", SoftkeyTone::Blue),
            SoftkeyLabel::new("Save", &format!("State {}", st.active_save_slot + 1), SoftkeyTone::Blue),
            SoftkeyLabel::new("Recall", &format!("State {}", st.active_save_slot + 1), SoftkeyTone::Blue),
            SoftkeyLabel::new("Next Slot", &format!("Slot {}", (st.active_save_slot + 1) % 3 + 1), SoftkeyTone::Blue),
            SoftkeyLabel::new("Done", "", SoftkeyTone::Green),
        ],
        MenuId::PulseMain => [
            SoftkeyLabel::new("Peak Pwr", "+3 dBm", SoftkeyTone::Blue),
            SoftkeyLabel::new("Peak Pwr", "-3 dBm", SoftkeyTone::Blue),
            SoftkeyLabel::new("Duty", &format!("{:.0}%", st.pulse_duty_pct), SoftkeyTone::Blue),
            SoftkeyLabel::new("PRF", &format!("{:.0}kHz", st.pulse_prf_khz), SoftkeyTone::Blue),
            SoftkeyLabel::new("Hold", if st.hold { "ON" } else { "OFF" }, tone_sel(st.hold)),
            SoftkeyLabel::new("Back", "", SoftkeyTone::Green),
        ],
        MenuId::PulseGenMain => [
            SoftkeyLabel::new("RF", if st.pg_rf_on { "off  [ON]" } else { "[OFF]  on" }, tone_sel(st.pg_rf_on)),
            SoftkeyLabel::new("CW", "", tone_sel(!st.pg_pulse_on)),
            SoftkeyLabel::new("Pulse", if st.pg_pulse_on { "[ Std Pulse ]" } else { "[ OFF ]" }, tone_sel(st.pg_pulse_on)),
            SoftkeyLabel::new("AM", if st.pg_am_on { "[ ON ]" } else { "[ OFF ]" }, tone_sel(st.pg_am_on)),
            SoftkeyLabel::new("FM", if st.pg_fm_on { "[ ON ]" } else { "[ OFF ]" }, tone_sel(st.pg_fm_on)),
            SoftkeyLabel::new("Spec Monitor", if st.pg_spec_monitor { "off  [ON]" } else { "[OFF]  on" }, tone_sel(st.pg_spec_monitor)),
        ],
        MenuId::PulseGenFreq => [
            SoftkeyLabel::new("Freq", &format_freq_compact(st.pg_freq_hz), SoftkeyTone::Blue),
            SoftkeyLabel::new("Span", &format_freq_compact(st.pg_span_hz), SoftkeyTone::Grey),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Do Cal", "@Freq", SoftkeyTone::Green),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
        ],
        MenuId::PulseGenAmptd => [
            SoftkeyLabel::new("Amplitude", &format!("{:.1} dBm", st.pg_amplitude_dbm), SoftkeyTone::Blue),
            SoftkeyLabel::new("Recall Cable", "", SoftkeyTone::Blue),
            SoftkeyLabel::new("Measure Cable", "", SoftkeyTone::Green),
            SoftkeyLabel::new("View Corrections", "OFF  ON", SoftkeyTone::Grey),
            SoftkeyLabel::new("Apply Corrections", "OFF  ON", SoftkeyTone::Grey),
            SoftkeyLabel::new("Save Cable", "", SoftkeyTone::Grey),
        ],
        MenuId::PulseGenPulse => [
            SoftkeyLabel::new("PRF", &format!("{:.3} kHz", st.pg_prf_khz), SoftkeyTone::Blue),
            SoftkeyLabel::new("PRI", &format!("{:.3} ms", 1.0 / st.pg_prf_khz.max(1e-4)), SoftkeyTone::Blue),
            SoftkeyLabel::new(
                "Pulse Width",
                &if st.pg_pulse_width_us < 1.0 {
                    format!("{:.1} ns", st.pg_pulse_width_us * 1000.0)
                } else {
                    format!("{:.1} us", st.pg_pulse_width_us)
                },
                SoftkeyTone::Blue,
            ),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Trig Delay", &format!("{:.4} s", st.pg_trig_delay_s), SoftkeyTone::Blue),
            SoftkeyLabel::new("Export Pulse To", "Sequence", SoftkeyTone::Blue),
        ],
        MenuId::NumericEntry => [
            SoftkeyLabel::new("Enter", "", SoftkeyTone::Blue),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::blank(),
            SoftkeyLabel::new("Backspace", "", SoftkeyTone::Black),
            SoftkeyLabel::new("Cancel", "", SoftkeyTone::Green),
        ],
    };
    if st.entry_active {
        if let Some(sk_i) = st.entry_softkey_idx {
            if sk_i < 6 {
                keys[sk_i].tone = SoftkeyTone::Yellow;
            }
        }
    }
    keys

}

fn tone_sel(selected: bool) -> SoftkeyTone {
    if selected {
        SoftkeyTone::Black
    } else {
        SoftkeyTone::Blue
    }
}

fn push_menu(st: &mut InstrumentState, next: MenuId) {
    if st.menu != next {
        st.menu_stack.push(st.menu);
        st.menu = next;
    }
}

fn default_menu_for_mode(mode: Mode) -> MenuId {
    match mode {
        Mode::Cat => MenuId::CatMeasure,
        Mode::Na => MenuId::NaFreq,
        Mode::Sa => MenuId::SaFreq,
        Mode::Pm => MenuId::PmMain,
        Mode::Vvm => MenuId::VvmMain,
        Mode::Pulse => MenuId::PulseMain,
        Mode::PulseGen => MenuId::PulseGenMain,
    }
}


pub fn handle_key(st: &mut InstrumentState, key: HardKey) {
    // Boot splash skip
    if st.boot_elapsed_s < 2.2 {
        st.boot_elapsed_s = 2.2;
        return;
    }

    if key == HardKey::Power {
        st.power_on = !st.power_on;
        if st.power_on {
            st.boot_elapsed_s = 0.0;
        }
        return;
    }

    if !st.power_on {
        return;
    }

    if st.full_screen {
        st.full_screen = false;
        return;
    }

    if st.entry_active {
        match key {
            HardKey::Digit(c) => {
                if c == '-' {
                    if st.entry_buffer.starts_with('-') {
                        st.entry_buffer.remove(0);
                    } else {
                        st.entry_buffer.insert(0, '-');
                    }
                } else if c == '.' {
                    if !st.entry_buffer.contains('.') {
                        st.entry_buffer.push('.');
                    }
                } else {
                    st.entry_buffer.push(c);
                }
                return;
            }
            HardKey::Back => {
                st.entry_buffer.pop();
                return;
            }
            HardKey::Esc => {
                st.entry_active = false;
                st.entry_softkey_idx = None;
                st.entry_buffer.clear();
                return;
            }
            HardKey::Enter => {
                commit_entry(st, 1.0);
                st.entry_softkey_idx = None;
                return;
            }
            HardKey::Up => {
                handle_step(st, 1);
                return;
            }
            HardKey::Down => {
                handle_step(st, -1);
                return;
            }
            HardKey::Softkey(idx) => {
                if !st.entry_buffer.is_empty() {
                    handle_entry_softkey(st, idx);
                    return;
                }
                // Buffer empty: fall through so user can click another softkey directly
            }
            _ => {
                st.entry_active = false;
                st.entry_softkey_idx = None;
                st.entry_buffer.clear();
            }
        }
    }

    match key {
        HardKey::Mode => push_menu(st, MenuId::ModeSelect),
        HardKey::FreqDist => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatFreqDist,
                Mode::Na => MenuId::NaFreq,
                Mode::Sa => MenuId::SaFreq,
                Mode::Pm => MenuId::PmFreq,
                Mode::Vvm => MenuId::VvmFreq,
                Mode::Pulse => MenuId::PulseMain,
                Mode::PulseGen => MenuId::PulseGenFreq,
            };
            push_menu(st, m);
        }
        HardKey::ScaleAmptd => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatScale,
                Mode::Na => MenuId::NaScale,
                Mode::Sa => MenuId::SaScale,
                Mode::Pm => MenuId::PmMain,
                Mode::Vvm => MenuId::VvmMain,
                Mode::Pulse => MenuId::PulseMain,
                Mode::PulseGen => MenuId::PulseGenAmptd,
            };
            push_menu(st, m);
        }
        HardKey::Marker => {
            let m = st.active_marker.min(5);
            if !st.markers[m].active {
                st.markers[m].active = true;
            }
            push_menu(st, MenuId::MarkerMain);
        }
        HardKey::MkrTools => push_menu(st, MenuId::MarkerTools),
        HardKey::Measure => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatMeasure,
                Mode::Na => MenuId::NaMeasure,
                Mode::Sa => MenuId::SaMeasure,
                Mode::Pm => MenuId::PmMain,
                Mode::Vvm => MenuId::VvmMain,
                Mode::Pulse => MenuId::PulseMain,
                Mode::PulseGen => MenuId::PulseGenMain,
            };
            push_menu(st, m);
        }
        HardKey::Bw => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatBw,
                Mode::Na => MenuId::NaBw,
                Mode::Sa => MenuId::SaBw,
                _ => st.menu,
            };
            push_menu(st, m);
        }
        HardKey::Sweep => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatSweep,
                Mode::Na => MenuId::NaSweep,
                Mode::Sa => MenuId::SaSweep,
                _ => st.menu,
            };
            push_menu(st, m);
        }
        HardKey::MeasSetup => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatMeasSetup,
                Mode::Na => MenuId::NaMeasSetup,
                Mode::Sa => MenuId::SaChannelMeas,
                _ => st.menu,
            };
            push_menu(st, m);
        }
        HardKey::Cal => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatCal,
                Mode::Na => MenuId::NaCal,
                _ => st.menu,
            };
            push_menu(st, m);
        }
        HardKey::Trace => {
            if st.mode == Mode::Sa {
                push_menu(st, MenuId::SaTrace);
            } else if st.mode == Mode::Na {
                push_menu(st, MenuId::NaTrace);
            } else if st.mode == Mode::Cat {
                push_menu(st, MenuId::TraceMath);
            }
        }
        HardKey::System => push_menu(st, MenuId::SystemMain),
        HardKey::Limit => {
            let m = match st.mode {
                Mode::Cat => MenuId::CatLimit,
                Mode::Na => MenuId::NaLimit,
                Mode::Sa => MenuId::SaLimit,
                _ => st.menu,
            };
            push_menu(st, m);
        }
        HardKey::SaveRecall => {
            push_menu(st, MenuId::SaveRecall);
        }
        HardKey::Preset => {
            st.preset();
        }
        HardKey::RunHold => {
            st.hold = !st.hold;
            st.toast(if st.hold { "Sweep HOLD" } else { "Sweep RUN" });
        }
        HardKey::Back => {
            if let Some(prev) = st.menu_stack.pop() {
                st.menu = prev;
            } else {
                st.menu = default_menu_for_mode(st.mode);
            }
        }
        HardKey::Esc => {
            st.menu_stack.clear();
            st.menu = default_menu_for_mode(st.mode);
        }
        HardKey::Up => handle_step(st, 1),
        HardKey::Down => handle_step(st, -1),
        HardKey::Enter => {
            st.single_sweep_pending = true;
        }
        HardKey::Digit(c) => {
            let target = match st.mode {
                Mode::Cat => EntryTarget::CatStopDist,
                Mode::Na => EntryTarget::NaCenterFreq,
                Mode::Sa => EntryTarget::SaCenterFreq,
                Mode::Pm => EntryTarget::PmFreq,
                Mode::Vvm => EntryTarget::VvmFreq,
            Mode::Pulse => EntryTarget::PmFreq,
            Mode::PulseGen => EntryTarget::PgFreq,
            };
            start_entry(st, target);
            st.entry_buffer.push(c);
        }
        HardKey::Softkey(idx) => {
            let was_active = st.entry_active;
            let was_target = st.entry_target;
            st.entry_active = false;
            st.entry_softkey_idx = None;
            st.entry_buffer.clear();
            handle_softkey(st, idx);
            if st.entry_active && (!was_active || st.entry_target != was_target) {
                st.entry_softkey_idx = Some(idx);
            }
        }
        HardKey::Power => {}
    }
}

pub fn handle_knob(st: &mut InstrumentState, steps: i32) {
    if st.boot_elapsed_s < 2.2 || !st.power_on || steps == 0 {
        return;
    }
    handle_step(st, steps);
}

fn adjust_entry_target(st: &mut InstrumentState, steps: i32) {
    let s = steps as f64;
    match st.entry_target {
        EntryTarget::CatStartDist => st.cat_start_m = (st.cat_start_m + s * 0.25).clamp(0.0, st.cat_stop_m - 0.1),
        EntryTarget::CatStopDist => st.cat_stop_m = (st.cat_stop_m + s * 0.25).clamp(st.cat_start_m + 0.1, st.cat_max_distance_m()),
        EntryTarget::CatRefLevel => st.cat_ref_level = (st.cat_ref_level + s * 1.0).clamp(-40.0, 40.0),
        EntryTarget::CatScale => st.cat_scale = (st.cat_scale + s * 0.5).clamp(0.5, 25.0),
        EntryTarget::CatVelocityFactor => {
            st.cat_vf = (st.cat_vf + s * 0.01).clamp(0.10, 1.0);
            st.dut.velocity_factor = st.cat_vf;
        }
        EntryTarget::CatCableLoss => {
            st.cat_cable_loss_db_m = (st.cat_cable_loss_db_m + s * 0.05).clamp(0.0, 5.0);
            st.dut.cable_loss_db_per_m = st.cat_cable_loss_db_m;
        }
        EntryTarget::CatStartFreq => {
            let span = (st.cat_f_stop_hz - st.cat_f_start_hz).max(1e3);
            st.cat_f_start_hz = (st.cat_f_start_hz + s * span * 0.02).clamp(N9918A_MIN_FREQ_HZ, st.cat_f_stop_hz - 1e3);
        }
        EntryTarget::CatStopFreq => {
            let span = (st.cat_f_stop_hz - st.cat_f_start_hz).max(1e3);
            st.cat_f_stop_hz = (st.cat_f_stop_hz + s * span * 0.02).clamp(st.cat_f_start_hz + 1e3, N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::CatCenterFreq => {
            let span = (st.cat_f_stop_hz - st.cat_f_start_hz).max(1e3);
            let c = ((st.cat_f_start_hz + st.cat_f_stop_hz) * 0.5 + s * span * 0.04).clamp(N9918A_MIN_FREQ_HZ, N9918A_MAX_FREQ_HZ);
            st.cat_f_start_hz = (c - span * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.cat_f_stop_hz = (c + span * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::CatSpanFreq => {
            let c = (st.cat_f_start_hz + st.cat_f_stop_hz) * 0.5;
            let sp = ((st.cat_f_stop_hz - st.cat_f_start_hz) * (if steps > 0 { 1.1 } else { 1.0 / 1.1 })).clamp(1e3, N9918A_MAX_FREQ_HZ);
            st.cat_f_start_hz = (c - sp * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.cat_f_stop_hz = (c + sp * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::CatRefPos => st.cat_ref_pos = (st.cat_ref_pos as i32 + steps).clamp(0, 10) as u8,
        EntryTarget::CatPower => {
            st.cat_power_mode = 2;
            st.cat_power_dbm = (st.cat_power_dbm + s * 1.0).clamp(-45.0, 10.0);
        }
        EntryTarget::CatMinSwpTime => st.cat_min_swp_ms = (st.cat_min_swp_ms + s * 10.0).clamp(0.0, 10000.0),

        EntryTarget::NaStartFreq => {
            let span = (st.na_stop_hz - st.na_start_hz).max(1e3);
            st.na_start_hz = (st.na_start_hz + s * span * 0.02).clamp(N9918A_MIN_FREQ_HZ, st.na_stop_hz - 1e3);
        }
        EntryTarget::NaStopFreq => {
            let span = (st.na_stop_hz - st.na_start_hz).max(1e3);
            st.na_stop_hz = (st.na_stop_hz + s * span * 0.02).clamp(st.na_start_hz + 1e3, N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::NaCenterFreq => {
            let span = (st.na_stop_hz - st.na_start_hz).max(1e3);
            let c = ((st.na_start_hz + st.na_stop_hz) * 0.5 + s * span * 0.04).clamp(N9918A_MIN_FREQ_HZ, N9918A_MAX_FREQ_HZ);
            st.na_start_hz = (c - span * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.na_stop_hz = (c + span * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::NaSpanFreq => {
            let c = (st.na_start_hz + st.na_stop_hz) * 0.5;
            let sp = ((st.na_stop_hz - st.na_start_hz) * (if steps > 0 { 1.1 } else { 1.0 / 1.1 })).clamp(1e3, N9918A_MAX_FREQ_HZ);
            st.na_start_hz = (c - sp * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.na_stop_hz = (c + sp * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::NaRefLevel => {
            st.na_ref_level = (st.na_ref_level + s * 1.0).clamp(-60.0, 40.0);
            st.sync_active_na_trace_from_fields();
        }
        EntryTarget::NaScale => {
            st.na_scale = (st.na_scale + s * 0.5).clamp(0.5, 25.0);
            st.sync_active_na_trace_from_fields();
        }
        EntryTarget::NaRefPos => {
            st.na_ref_pos = (st.na_ref_pos as i32 + steps).clamp(0, 10) as u8;
            st.sync_active_na_trace_from_fields();
        }
        EntryTarget::NaPower => {
            st.na_power_mode = 2;
            st.na_power_dbm = (st.na_power_dbm + s * 1.0).clamp(-45.0, 10.0);
        }
        EntryTarget::NaElecDelay => {
            let act = st.na_active_trace.min(3);
            st.na_traces[act].elec_delay_ns = (st.na_traces[act].elec_delay_ns + s * 0.5).clamp(-500.0, 500.0);
        }
        EntryTarget::NaPhaseOffset => {
            let act = st.na_active_trace.min(3);
            st.na_traces[act].phase_offset_deg = (st.na_traces[act].phase_offset_deg + s * 1.0).clamp(-360.0, 360.0);
        }
        EntryTarget::NaSmoothPct => st.na_smooth_pct = (st.na_smooth_pct + s * 0.5).clamp(0.5, 25.0),
        EntryTarget::NaMinSwpTime => st.na_min_swp_ms = (st.na_min_swp_ms + s * 10.0).clamp(0.0, 10000.0),
        EntryTarget::NaPort1Ext => st.na_port1_ext_ns = (st.na_port1_ext_ns + s * 0.5).clamp(-500.0, 500.0),
        EntryTarget::NaPort2Ext => st.na_port2_ext_ns = (st.na_port2_ext_ns + s * 0.5).clamp(-500.0, 500.0),
        EntryTarget::NaTdStart => st.na_td_start_ns = (st.na_td_start_ns + s * 0.5).clamp(-100.0, st.na_td_stop_ns - 0.5),
        EntryTarget::NaTdStop => st.na_td_stop_ns = (st.na_td_stop_ns + s * 0.5).clamp(st.na_td_start_ns + 0.5, 500.0),
        EntryTarget::NaGateStart => st.na_gate_start_ns = (st.na_gate_start_ns + s * 0.5).clamp(-100.0, st.na_gate_stop_ns - 0.2),
        EntryTarget::NaGateStop => st.na_gate_stop_ns = (st.na_gate_stop_ns + s * 0.5).clamp(st.na_gate_start_ns + 0.2, 500.0),

        EntryTarget::SaCenterFreq => {
            let step_hz = (st.sa_span_hz * 0.04).max(1e3) * s;
            st.sa_center_hz = (st.sa_center_hz + step_hz).clamp(0.0, N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::SaSpanFreq => {
            let factor = if steps > 0 { 1.1 } else { 1.0 / 1.1 };
            st.sa_span_hz = (st.sa_span_hz * factor).clamp(100.0, N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::SaStartFreq => {
            let stop = st.sa_stop_hz();
            let step_hz = (st.sa_span_hz * 0.02).max(1e3) * s;
            let start = (st.sa_start_hz() + step_hz).clamp(0.0, stop - 100.0);
            st.sa_center_hz = (start + stop) * 0.5;
            st.sa_span_hz = stop - start;
        }
        EntryTarget::SaStopFreq => {
            let start = st.sa_start_hz();
            let step_hz = (st.sa_span_hz * 0.02).max(1e3) * s;
            let stop = (st.sa_stop_hz() + step_hz).clamp(start + 100.0, N9918A_MAX_FREQ_HZ);
            st.sa_center_hz = (start + stop) * 0.5;
            st.sa_span_hz = stop - start;
        }
        EntryTarget::SaRefLevel => st.sa_ref_level = (st.sa_ref_level + s * 1.0).clamp(-110.0, 30.0),
        EntryTarget::SaScale => st.sa_scale = (st.sa_scale + s * 0.2).clamp(1.0, 20.0),
        EntryTarget::SaAtten => {
            st.sa_atten_auto = false;
            st.sa_atten_db = (st.sa_atten_db + s * 5.0).clamp(0.0, 30.0);
        }
        EntryTarget::SaDisplayLine => st.sa_display_line_dbm = (st.sa_display_line_dbm + s * 1.0).clamp(-140.0, 20.0),
        EntryTarget::PmFreq => st.pm_freq_hz = (st.pm_freq_hz + s * 10e6).clamp(100e3, N9918A_MAX_FREQ_HZ),
        EntryTarget::VvmFreq => st.vvm_freq_hz = (st.vvm_freq_hz + s * 25e6).clamp(100e3, N9918A_MAX_FREQ_HZ),
        EntryTarget::MarkerPos => {
            let m = st.active_marker.min(5);
            st.markers[m].active = true;
            st.markers[m].norm_pos = (st.markers[m].norm_pos + s * 0.015).clamp(0.0, 1.0);
            update_markers(st);
        }
        EntryTarget::PgFreq => st.pg_freq_hz = (st.pg_freq_hz + s * 10e6).clamp(100e3, N9918A_MAX_FREQ_HZ),
        EntryTarget::PgSpan => st.pg_span_hz = (st.pg_span_hz + s * 500.0).clamp(100.0, 1e6),
        EntryTarget::PgAmplitude => st.pg_amplitude_dbm = (st.pg_amplitude_dbm + s * 1.0).clamp(-60.0, 10.0),
        EntryTarget::PgPrf => {
            st.pg_prf_khz = (st.pg_prf_khz + s * 0.1).clamp(0.05, 500.0);
            let pri_us = 1000.0 / st.pg_prf_khz;
            st.pg_pulse_width_us = st.pg_pulse_width_us.min(pri_us * 0.9);
        }
        EntryTarget::PgPri => {
            let pri_ms = (1.0 / st.pg_prf_khz.max(1e-4) + s * 0.05).clamp(0.002, 20.0);
            st.pg_prf_khz = (1.0 / pri_ms).clamp(0.05, 500.0);
            st.pg_pulse_width_us = st.pg_pulse_width_us.min(pri_ms * 900.0);
        }
        EntryTarget::PgPulseWidth => {
            let max_w = (1000.0 / st.pg_prf_khz.max(1e-4)) * 0.95;
            let step = if st.pg_pulse_width_us < 1.0 { 0.05 } else { 10.0 };
            st.pg_pulse_width_us = (st.pg_pulse_width_us + s * step).clamp(0.01, max_w);
        }
        EntryTarget::PgTrigDelay => st.pg_trig_delay_s = (st.pg_trig_delay_s + s * 0.001).clamp(0.0, 1.0),
    }
}

fn handle_step(st: &mut InstrumentState, steps: i32) {
    let s = steps as f64;
    if st.entry_active && st.entry_buffer.is_empty() {
        adjust_entry_target(st, steps);
        return;
    }
    if matches!(st.menu, MenuId::MarkerMain | MenuId::MarkerTools) {
        let m = st.active_marker.min(5);
        st.markers[m].active = true;
        st.markers[m].norm_pos = (st.markers[m].norm_pos + s * 0.015).clamp(0.0, 1.0);
        update_markers(st);
        return;
    }

    match st.mode {
        Mode::Cat => {
            st.cat_stop_m = (st.cat_stop_m + s * 0.25).clamp(0.5, st.cat_max_distance_m());
        }
        Mode::Na => {
            let span = (st.na_stop_hz - st.na_start_hz).max(1e6);
            let step_hz = span * 0.04 * s;
            st.na_start_hz = (st.na_start_hz + step_hz).clamp(N9918A_MIN_FREQ_HZ, N9918A_MAX_FREQ_HZ - span);
            st.na_stop_hz = (st.na_start_hz + span).min(N9918A_MAX_FREQ_HZ);
        }
        Mode::Sa => {
            let step_hz = (st.sa_span_hz * 0.04).max(1e3) * s;
            st.sa_center_hz = (st.sa_center_hz + step_hz).clamp(0.0, N9918A_MAX_FREQ_HZ);
        }
        Mode::Pm => {
            st.pm_freq_hz = (st.pm_freq_hz + s * 10e6).clamp(100e3, N9918A_MAX_FREQ_HZ);
        }
        Mode::Vvm => {
            st.vvm_freq_hz = (st.vvm_freq_hz + s * 25e6).clamp(100e3, N9918A_MAX_FREQ_HZ);
        }
        Mode::Pulse => {
            st.pulse_peak_dbm = (st.pulse_peak_dbm + s * 0.5).clamp(-30.0, 20.0);
        }
        Mode::PulseGen => {
            st.pg_freq_hz = (st.pg_freq_hz + s * 10e6).clamp(100e3, N9918A_MAX_FREQ_HZ);
        }
    }
}

fn start_entry(st: &mut InstrumentState, target: EntryTarget) {
    st.entry_active = true;
    st.entry_target = target;
    st.entry_buffer.clear();
}

fn handle_entry_softkey(st: &mut InstrumentState, idx: usize) {
    match st.entry_target.unit_kind() {
        EntryUnitKind::Frequency => match idx {
            0 => commit_entry(st, 1e9),
            1 => commit_entry(st, 1e6),
            2 => commit_entry(st, 1e3),
            3 => commit_entry(st, 1.0),
            4 => {
                st.entry_buffer.pop();
            }
            _ => {
                st.entry_active = false;
                st.entry_buffer.clear();
            }
        },
        EntryUnitKind::Distance => match idx {
            0 => commit_entry(st, 1.0),
            1 => commit_entry(st, 0.3048),
            4 => {
                st.entry_buffer.pop();
            }
            5 => {
                st.entry_active = false;
                st.entry_buffer.clear();
            }
            _ => {}
        },
        EntryUnitKind::Time => match idx {
            0 => commit_entry(st, 1.0),
            1 => commit_entry(st, 1e-3),
            2 => commit_entry(st, 1e-6),
            3 => commit_entry(st, 1e-9),
            4 => {
                st.entry_buffer.pop();
            }
            5 => {
                st.entry_active = false;
                st.entry_buffer.clear();
            }
            _ => {}
        },
        EntryUnitKind::Decibel | EntryUnitKind::Scalar => match idx {
            0 => commit_entry(st, 1.0),
            4 => {
                st.entry_buffer.pop();
            }
            5 => {
                st.entry_active = false;
                st.entry_buffer.clear();
            }
            _ => {}
        },
    }
}

fn commit_entry(st: &mut InstrumentState, mult: f64) {
    let val_opt = st.entry_buffer.trim().parse::<f64>().ok();
    st.entry_active = false;
    st.entry_buffer.clear();
    let Some(raw) = val_opt else {
        return;
    };
    let val = raw * mult;

    match st.entry_target {
        EntryTarget::CatStartDist => st.cat_start_m = val.clamp(0.0, st.cat_stop_m - 0.1),
        EntryTarget::CatStopDist => {
            st.cat_stop_m = val.clamp(st.cat_start_m + 0.1, st.cat_max_distance_m())
        }
        EntryTarget::CatRefLevel => st.cat_ref_level = val.clamp(-40.0, 40.0),
        EntryTarget::CatScale => st.cat_scale = val.clamp(0.5, 25.0),
        EntryTarget::CatVelocityFactor => {
            st.cat_vf = val.clamp(0.10, 1.0);
            st.dut.velocity_factor = st.cat_vf;
        }
        EntryTarget::CatCableLoss => {
            st.cat_cable_loss_db_m = val.clamp(0.0, 5.0);
            st.dut.cable_loss_db_per_m = st.cat_cable_loss_db_m;
        }
        EntryTarget::CatStartFreq => st.cat_f_start_hz = val.clamp(N9918A_MIN_FREQ_HZ, st.cat_f_stop_hz - 1e3),
        EntryTarget::CatStopFreq => st.cat_f_stop_hz = val.clamp(st.cat_f_start_hz + 1e3, N9918A_MAX_FREQ_HZ),
        EntryTarget::CatCenterFreq => {
            let span = (st.cat_f_stop_hz - st.cat_f_start_hz).max(1e3);
            let c = val.clamp(N9918A_MIN_FREQ_HZ, N9918A_MAX_FREQ_HZ);
            st.cat_f_start_hz = (c - span * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.cat_f_stop_hz = (c + span * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::CatSpanFreq => {
            let c = (st.cat_f_start_hz + st.cat_f_stop_hz) * 0.5;
            let sp = val.clamp(1e3, N9918A_MAX_FREQ_HZ);
            st.cat_f_start_hz = (c - sp * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.cat_f_stop_hz = (c + sp * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::CatRefPos => st.cat_ref_pos = (val.round() as i32).clamp(0, 10) as u8,
        EntryTarget::CatPower => {
            st.cat_power_mode = 2;
            st.cat_power_dbm = val.clamp(-45.0, 10.0);
        }
        EntryTarget::CatMinSwpTime => {
            // val in seconds -> ms
            let ms = if val < 10.0 { val * 1000.0 } else { val };
            st.cat_min_swp_ms = ms.clamp(0.0, 10000.0);
        }

        EntryTarget::NaStartFreq => {
            st.na_start_hz = val.clamp(N9918A_MIN_FREQ_HZ, st.na_stop_hz - 1e3)
        }
        EntryTarget::NaStopFreq => {
            st.na_stop_hz = val.clamp(st.na_start_hz + 1e3, N9918A_MAX_FREQ_HZ)
        }
        EntryTarget::NaCenterFreq => {
            let span = (st.na_stop_hz - st.na_start_hz).max(1e3);
            let c = val.clamp(N9918A_MIN_FREQ_HZ, N9918A_MAX_FREQ_HZ);
            st.na_start_hz = (c - span * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.na_stop_hz = (c + span * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::NaSpanFreq => {
            let c = (st.na_start_hz + st.na_stop_hz) * 0.5;
            let sp = val.clamp(1e3, N9918A_MAX_FREQ_HZ);
            st.na_start_hz = (c - sp * 0.5).max(N9918A_MIN_FREQ_HZ);
            st.na_stop_hz = (c + sp * 0.5).min(N9918A_MAX_FREQ_HZ);
        }
        EntryTarget::NaRefLevel => {
            st.na_ref_level = val.clamp(-60.0, 40.0);
            st.sync_active_na_trace_from_fields();
        }
        EntryTarget::NaScale => {
            st.na_scale = val.clamp(0.5, 25.0);
            st.sync_active_na_trace_from_fields();
        }
        EntryTarget::NaRefPos => {
            st.na_ref_pos = (val.round() as i32).clamp(0, 10) as u8;
            st.sync_active_na_trace_from_fields();
        }
        EntryTarget::NaPower => {
            st.na_power_mode = 2;
            st.na_power_dbm = val.clamp(-45.0, 10.0);
        }
        EntryTarget::NaElecDelay => {
            // val in seconds -> ns (if entered via Enter with no unit, treat raw as ns if >=0.1? wait: Time Enter uses mult=1.0 -> seconds; let's handle ns nicely)
            let ns = if val.abs() < 1e-4 { val * 1e9 } else { val };
            let act = st.na_active_trace.min(3);
            st.na_traces[act].elec_delay_ns = ns.clamp(-500.0, 500.0);
        }
        EntryTarget::NaPhaseOffset => {
            let act = st.na_active_trace.min(3);
            st.na_traces[act].phase_offset_deg = val.clamp(-360.0, 360.0);
        }
        EntryTarget::NaSmoothPct => st.na_smooth_pct = val.clamp(0.5, 25.0),
        EntryTarget::NaMinSwpTime => {
            let ms = if val < 10.0 { val * 1000.0 } else { val };
            st.na_min_swp_ms = ms.clamp(0.0, 10000.0);
        }
        EntryTarget::NaPort1Ext => {
            let ns = if val.abs() < 1e-4 { val * 1e9 } else { val };
            st.na_port1_ext_ns = ns.clamp(-500.0, 500.0);
        }
        EntryTarget::NaPort2Ext => {
            let ns = if val.abs() < 1e-4 { val * 1e9 } else { val };
            st.na_port2_ext_ns = ns.clamp(-500.0, 500.0);
        }
        EntryTarget::NaTdStart => {
            let ns = if val.abs() < 1e-4 { val * 1e9 } else { val };
            st.na_td_start_ns = ns.clamp(-100.0, st.na_td_stop_ns - 0.5);
        }
        EntryTarget::NaTdStop => {
            let ns = if val.abs() < 1e-4 { val * 1e9 } else { val };
            st.na_td_stop_ns = ns.clamp(st.na_td_start_ns + 0.5, 500.0);
        }
        EntryTarget::NaGateStart => {
            let ns = if val.abs() < 1e-4 { val * 1e9 } else { val };
            st.na_gate_start_ns = ns.clamp(-100.0, st.na_gate_stop_ns - 0.2);
        }
        EntryTarget::NaGateStop => {
            let ns = if val.abs() < 1e-4 { val * 1e9 } else { val };
            st.na_gate_stop_ns = ns.clamp(st.na_gate_start_ns + 0.2, 500.0);
        }

        EntryTarget::SaCenterFreq => st.sa_center_hz = val.clamp(0.0, N9918A_MAX_FREQ_HZ),
        EntryTarget::SaSpanFreq => st.sa_span_hz = val.clamp(100.0, N9918A_MAX_FREQ_HZ),
        EntryTarget::SaStartFreq => {
            let stop = st.sa_stop_hz();
            let start = val.clamp(0.0, stop - 100.0);
            st.sa_center_hz = (start + stop) * 0.5;
            st.sa_span_hz = stop - start;
        }
        EntryTarget::SaStopFreq => {
            let start = st.sa_start_hz();
            let stop = val.clamp(start + 100.0, N9918A_MAX_FREQ_HZ);
            st.sa_center_hz = (start + stop) * 0.5;
            st.sa_span_hz = stop - start;
        }
        EntryTarget::SaRefLevel => st.sa_ref_level = val.clamp(-110.0, 30.0),
        EntryTarget::SaScale => st.sa_scale = val.clamp(1.0, 20.0),
        EntryTarget::SaAtten => {
            st.sa_atten_auto = false;
            st.sa_atten_db = (val / 5.0).round() * 5.0;
            st.sa_atten_db = st.sa_atten_db.clamp(0.0, 30.0);
        }
        EntryTarget::SaDisplayLine => st.sa_display_line_dbm = val.clamp(-140.0, 20.0),
        EntryTarget::PmFreq => st.pm_freq_hz = val.clamp(100e3, N9918A_MAX_FREQ_HZ),
        EntryTarget::VvmFreq => st.vvm_freq_hz = val.clamp(100e3, N9918A_MAX_FREQ_HZ),
        EntryTarget::MarkerPos => {
            let m = st.active_marker.min(5);
            st.markers[m].norm_pos = val.clamp(0.0, 1.0);
            update_markers(st);
        }
        EntryTarget::PgFreq => st.pg_freq_hz = val.clamp(100e3, N9918A_MAX_FREQ_HZ),
        EntryTarget::PgSpan => st.pg_span_hz = val.clamp(100.0, 1e6),
        EntryTarget::PgAmplitude => st.pg_amplitude_dbm = val.clamp(-60.0, 10.0),
        EntryTarget::PgPrf => {
            st.pg_prf_khz = (val / 1000.0).clamp(0.05, 500.0);
            st.pg_pulse_width_us = st.pg_pulse_width_us.min((1000.0 / st.pg_prf_khz) * 0.95);
        }
        EntryTarget::PgPri => {
            let pri_ms = (val * 1000.0).clamp(0.002, 20.0);
            st.pg_prf_khz = (1.0 / pri_ms).clamp(0.05, 500.0);
            st.pg_pulse_width_us = st.pg_pulse_width_us.min(pri_ms * 950.0);
        }
        EntryTarget::PgPulseWidth => {
            let us = val * 1e6;
            let max_w = (1000.0 / st.pg_prf_khz.max(1e-4)) * 0.95;
            st.pg_pulse_width_us = us.clamp(0.01, max_w);
        }
        EntryTarget::PgTrigDelay => st.pg_trig_delay_s = val.clamp(0.0, 1.0),
    }
}

fn request_mode_switch(st: &mut InstrumentState, target_mode: Mode, target_menu: MenuId) {
    if st.mode == target_mode && st.pending_mode.is_none() {
        st.menu = target_menu;
        return;
    }
    let seed = (st.sa_avg_frames as u64)
        .wrapping_mul(1664525)
        .wrapping_add((st.boot_elapsed_s * 10000.0) as u64)
        .wrapping_mul(22695477)
        .wrapping_add(1013904223);
    let frac = ((seed >> 8) & 0xFFFF) as f64 / 65535.0;
    st.pending_mode = Some(target_mode);
    st.pending_mode_menu = target_menu;
    st.pending_mode_timer_s = 0.10 + frac * 0.90;
}

fn handle_softkey(st: &mut InstrumentState, idx: usize) {
    match st.menu {
        MenuId::ModeSelect => match idx {
            0 => request_mode_switch(st, Mode::Cat, MenuId::CatMeasure),
            1 => request_mode_switch(st, Mode::Na, MenuId::NaFreq),
            2 => request_mode_switch(st, Mode::Sa, MenuId::SaFreq),
            3 => request_mode_switch(st, Mode::Pm, MenuId::PmMain),
            4 => request_mode_switch(st, Mode::Vvm, MenuId::VvmMain),
            5 => push_menu(st, MenuId::ModeSelectMore),
            _ => {}
        },
        MenuId::CatMeasure => match idx {
            0 => st.cat_meas = CatMeas::DtfDb,
            1 => st.cat_meas = CatMeas::RlAndDtf,
            2 => st.cat_meas = CatMeas::ReturnLoss,
            3 => st.cat_meas = CatMeas::Vswr,
            4 => st.cat_meas = CatMeas::DtfVswr,
            5 => push_menu(st, MenuId::CatMeasureMore),
            _ => {}
        },
        MenuId::CatMeasureMore => match idx {
            0 => st.cat_meas = CatMeas::CableLoss1Port,
            1 => st.cat_meas = CatMeas::InsertionLoss2Port,
            2 => st.cat_meas = CatMeas::DtfLin,
            3 => start_entry(st, EntryTarget::CatVelocityFactor),
            4 => start_entry(st, EntryTarget::CatCableLoss),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::CatFreqDist => {
            if st.cat_meas.is_dtf() || st.cat_meas == CatMeas::RlAndDtf {
                match idx {
                    0 => start_entry(st, EntryTarget::CatStartDist),
                    1 => start_entry(st, EntryTarget::CatStopDist),
                    2 => st.cat_lowpass = !st.cat_lowpass,
                    3 => st.cat_dtf_feet = !st.cat_dtf_feet,
                    4 => st.cat_points_idx = (st.cat_points_idx + 1) % CAT_POINTS.len(),
                    5 => push_menu(st, MenuId::CatFreqDistMore),
                    _ => {}
                }
            } else {
                match idx {
                    0 => start_entry(st, EntryTarget::CatStartFreq),
                    1 => start_entry(st, EntryTarget::CatStopFreq),
                    2 => start_entry(st, EntryTarget::CatCenterFreq),
                    3 => start_entry(st, EntryTarget::CatSpanFreq),
                    4 => {
                        st.cat_f_start_hz = N9918A_MIN_FREQ_HZ;
                        st.cat_f_stop_hz = N9918A_MAX_FREQ_HZ;
                    }
                    5 => st.cat_points_idx = (st.cat_points_idx + 1) % CAT_POINTS.len(),
                    _ => {}
                }
            }
        }
        MenuId::CatFreqDistMore => match idx {
            0 => start_entry(st, EntryTarget::CatStartFreq),
            1 => start_entry(st, EntryTarget::CatStopFreq),
            2 => start_entry(st, EntryTarget::CatVelocityFactor),
            3 => start_entry(st, EntryTarget::CatCableLoss),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::CatScale => match idx {
            0 => {
                if let (Some(&mn), Some(&mx)) = (
                    st.trace_cat.iter().min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)),
                    st.trace_cat.iter().max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)),
                ) {
                    let span = (mx - mn).max(2.0);
                    st.cat_scale = (span / 6.5).clamp(0.5, 25.0);
                    st.cat_ref_level = (mx + st.cat_scale * 0.8).clamp(-40.0, 40.0);
                    st.cat_ref_pos = 0;
                }
            }
            1 => start_entry(st, EntryTarget::CatScale),
            2 => start_entry(st, EntryTarget::CatRefLevel),
            3 => start_entry(st, EntryTarget::CatRefPos),
            4 => {
                st.cat_power_mode = (st.cat_power_mode + 1) % 3;
                st.cat_high_power = st.cat_power_mode == 0;
                if st.cat_power_mode == 2 {
                    start_entry(st, EntryTarget::CatPower);
                }
            }
            _ => {}
        },
        MenuId::CatBw => match idx {
            0 | 1 => {
                st.cat_avg_count = if st.cat_avg_count >= 32 { 1 } else { st.cat_avg_count * 2 };
                st.cat_avg_current = 1;
            }
            2 => {
                st.cat_avg_count = if st.cat_avg_count <= 1 { 1 } else { st.cat_avg_count / 2 };
                st.cat_avg_current = 1;
            }
            3 => {
                st.cat_avg_current = 1;
                st.toast("Averaging Restarted");
            }
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::CatSweep => match idx {
            0 => st.cat_points_idx = (st.cat_points_idx + 1) % CAT_POINTS.len(),
            1 => st.hold = !st.hold,
            2 => {
                st.hold = true;
                st.single_sweep_pending = true;
            }
            3 => start_entry(st, EntryTarget::CatMinSwpTime),
            4 => {
                st.cat_avg_current = 1;
                st.toast("Averaging Restarted");
            }
            _ => {}
        },
        MenuId::CatMeasSetup => match idx {
            0 => {
                st.quick_settings_row = 0;
                st.quick_settings_page = 0;
                push_menu(st, MenuId::CatQuickSettings);
            }
            1 => {
                st.cat_power_mode = (st.cat_power_mode + 1) % 3;
                st.cat_high_power = st.cat_power_mode == 0;
                if st.cat_power_mode == 2 {
                    start_entry(st, EntryTarget::CatPower);
                }
            }
            2 => st.cat_interf_rej = !st.cat_interf_rej,
            3 => st.cat_coupled_freq = !st.cat_coupled_freq,
            4 => push_menu(st, MenuId::CatCableSpecs),
            5 => st.cat_dtf_window = st.cat_dtf_window.next(),
            _ => {}
        },
        MenuId::CatCableSpecs => match idx {
            0 => {
                st.cat_cable_preset_idx = (st.cat_cable_preset_idx + 1) % 4;
                let (name, vf, loss) = match st.cat_cable_preset_idx {
                    0 => ("LMR-400", 0.85, 0.13),
                    1 => ("LDF4-50A 1/2\"", 0.88, 0.07),
                    2 => ("RG-214/U", 0.66, 0.31),
                    _ => ("RG-58C/U", 0.66, 0.56),
                };
                st.dut.name = name.to_string();
                st.cat_vf = vf;
                st.dut.velocity_factor = vf;
                st.cat_cable_loss_db_m = loss;
                st.dut.cable_loss_db_per_m = loss;
                st.toast(&format!("Cable: {}", name));
            }
            1 => start_entry(st, EntryTarget::CatVelocityFactor),
            2 => start_entry(st, EntryTarget::CatCableLoss),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::CatQuickSettings => match idx {
            0 => match (st.quick_settings_page, st.quick_settings_row) {
                (0, 0) => start_entry(st, EntryTarget::CatStartDist),
                (0, 1) => start_entry(st, EntryTarget::CatStopDist),
                (0, 2) => st.cat_points_idx = (st.cat_points_idx + 1) % CAT_POINTS.len(),
                (0, 3) => st.cat_lowpass = !st.cat_lowpass,
                (0, 4) => st.cat_dtf_feet = !st.cat_dtf_feet,
                (0, 5) => st.cat_interf_rej = !st.cat_interf_rej,
                (1, 0) => start_entry(st, EntryTarget::CatVelocityFactor),
                (1, 1) => start_entry(st, EntryTarget::CatCableLoss),
                (1, 2) => st.cat_dtf_window = st.cat_dtf_window.next(),
                (1, 3) => st.cat_coupled_freq = !st.cat_coupled_freq,
                (1, 4) => st.cat_avg_count = if st.cat_avg_count >= 16 { 1 } else { st.cat_avg_count * 2 },
                _ => st.cat_power_mode = (st.cat_power_mode + 1) % 3,
            },
            1 => st.quick_settings_row = (st.quick_settings_row + 1) % 6,
            2 => st.quick_settings_row = (st.quick_settings_row + 5) % 6,
            3 => st.quick_settings_page = (st.quick_settings_page + 1) % 2,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::CatCal => match idx {
            0 => {
                st.cat_cal_on = !st.cat_cal_on;
                st.cal_step = 0;
            }
            1 => {
                st.cal_step = (st.cal_step + 1) % 4;
                if st.cal_step == 0 {
                    st.cat_cal_on = true;
                    st.toast("1-Port Mechanical Cal Complete");
                }
            }
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::CatLimit => match idx {
            0 => st.cat_limit_on = !st.cat_limit_on,
            1 => start_entry(st, EntryTarget::CatRefLevel),
            2 => st.cat_limit_db = (st.cat_limit_db + 2.0).min(0.0),
            3 => st.cat_limit_db = (st.cat_limit_db - 2.0).max(-50.0),
            _ => {}
        },
        MenuId::NaMeasure => match idx {
            0 => {
                st.na_meas = VnaMeas::S11;
                st.sync_active_na_trace_from_fields();
            }
            1 => {
                st.na_meas = VnaMeas::S21;
                st.sync_active_na_trace_from_fields();
            }
            2 => {
                st.na_meas = VnaMeas::S12;
                st.sync_active_na_trace_from_fields();
            }
            3 => {
                st.na_meas = VnaMeas::S22;
                st.sync_active_na_trace_from_fields();
            }
            4 => push_menu(st, MenuId::NaFormat),
            5 => st.na_param_conv = st.na_param_conv.next(),
            _ => {}
        },
        MenuId::NaFormat => match idx {
            0 => {
                st.na_format = VnaFormat::LogMag;
                st.sync_active_na_trace_from_fields();
            }
            1 => {
                st.na_format = VnaFormat::LinMag;
                st.sync_active_na_trace_from_fields();
            }
            2 => {
                st.na_format = if st.na_format == VnaFormat::Phase {
                    VnaFormat::UnwrapPhase
                } else {
                    VnaFormat::Phase
                };
                st.sync_active_na_trace_from_fields();
            }
            3 => {
                st.na_format = if st.na_format == VnaFormat::Smith {
                    VnaFormat::Polar
                } else {
                    VnaFormat::Smith
                };
                st.sync_active_na_trace_from_fields();
            }
            4 => {
                st.na_format = if st.na_format == VnaFormat::Vswr {
                    VnaFormat::GroupDelay
                } else {
                    VnaFormat::Vswr
                };
                st.sync_active_na_trace_from_fields();
            }
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::NaFreq => match idx {
            0 => start_entry(st, EntryTarget::NaStartFreq),
            1 => start_entry(st, EntryTarget::NaStopFreq),
            2 => start_entry(st, EntryTarget::NaCenterFreq),
            3 => start_entry(st, EntryTarget::NaSpanFreq),
            4 => {
                st.na_start_hz = N9918A_MIN_FREQ_HZ;
                st.na_stop_hz = N9918A_MAX_FREQ_HZ;
            }
            5 => {
                st.na_td_on = !st.na_td_on;
                st.toast(if st.na_td_on { "Time Domain (Opt 010) ON" } else { "Time Domain OFF" });
            }
            _ => {}
        },
        MenuId::NaScale => match idx {
            0 => {
                if let (Some(&mn), Some(&mx)) = (
                    st.trace_na_scalar.iter().min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)),
                    st.trace_na_scalar.iter().max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)),
                ) {
                    let span = (mx - mn).max(1.0);
                    st.na_scale = (span / 6.5).clamp(0.5, 25.0);
                    st.na_ref_level = (mx + st.na_scale * 0.8).clamp(-60.0, 40.0);
                    st.na_ref_pos = 0;
                    st.sync_active_na_trace_from_fields();
                }
            }
            1 => start_entry(st, EntryTarget::NaScale),
            2 => start_entry(st, EntryTarget::NaRefLevel),
            3 => start_entry(st, EntryTarget::NaRefPos),
            4 => start_entry(st, EntryTarget::NaElecDelay),
            5 => start_entry(st, EntryTarget::NaPhaseOffset),
            _ => {}
        },
        MenuId::NaBw => match idx {
            0 => st.na_ifbw_idx = (st.na_ifbw_idx + 1).min(VNA_IFBW_HZ.len() - 1),
            1 => st.na_ifbw_idx = st.na_ifbw_idx.saturating_sub(1),
            2 => {
                st.na_avg_count = if st.na_avg_count >= 32 { 1 } else { st.na_avg_count * 2 };
                st.na_avg_current = 1;
            }
            3 => st.na_smooth_on = !st.na_smooth_on,
            4 => start_entry(st, EntryTarget::NaSmoothPct),
            5 => {
                st.na_avg_current = 1;
                st.toast("NA Averaging Restarted");
            }
            _ => {}
        },
        MenuId::NaSweep => match idx {
            0 => st.na_points_idx = (st.na_points_idx + 1) % CAT_POINTS.len(),
            1 => st.hold = !st.hold,
            2 => {
                st.hold = true;
                st.single_sweep_pending = true;
            }
            3 => start_entry(st, EntryTarget::NaMinSwpTime),
            4 => st.na_trig_ext = !st.na_trig_ext,
            5 => st.na_trig_neg_slope = !st.na_trig_neg_slope,
            _ => {}
        },
        MenuId::NaTrace => match idx {
            0 => {
                st.na_layout = st.na_layout.next();
                st.na_dual_trace = st.na_layout != NaTraceLayout::X1;
                if st.na_active_trace >= st.na_layout.count() {
                    st.na_active_trace = 0;
                    st.sync_fields_from_active_na_trace();
                }
            }
            1 => {
                let c = st.na_layout.count().max(1);
                st.na_active_trace = (st.na_active_trace + 1) % c;
                st.sync_fields_from_active_na_trace();
            }
            2 => push_menu(st, MenuId::NaFormat),
            3 => push_menu(st, MenuId::NaMeasure),
            4 => push_menu(st, MenuId::TraceMath),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::NaMeasSetup => match idx {
            0 => {
                st.quick_settings_row = 0;
                st.quick_settings_page = 0;
                push_menu(st, MenuId::NaQuickSettings);
            }
            1 => {
                st.na_power_mode = (st.na_power_mode + 1) % 3;
                if st.na_power_mode == 2 {
                    start_entry(st, EntryTarget::NaPower);
                }
            }
            2 => st.na_z0_ohm = if (st.na_z0_ohm - 50.0).abs() < 1.0 { 75.0 } else { 50.0 },
            3 => push_menu(st, MenuId::NaPortExt),
            4 => push_menu(st, MenuId::NaTransform),
            5 => st.na_param_conv = st.na_param_conv.next(),
            _ => {}
        },
        MenuId::NaPortExt => match idx {
            0 => st.na_port_ext_on = !st.na_port_ext_on,
            1 => start_entry(st, EntryTarget::NaPort1Ext),
            2 => start_entry(st, EntryTarget::NaPort2Ext),
            3 => start_entry(st, EntryTarget::CatVelocityFactor),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::NaTransform => match idx {
            0 => st.na_td_on = !st.na_td_on,
            1 => st.na_td_stimulus = st.na_td_stimulus.next(),
            2 => start_entry(st, EntryTarget::NaTdStart),
            3 => start_entry(st, EntryTarget::NaTdStop),
            4 => st.na_td_window = st.na_td_window.next(),
            5 => push_menu(st, MenuId::NaGating),
            _ => {}
        },
        MenuId::NaGating => match idx {
            0 => st.na_gate_on = !st.na_gate_on,
            1 => st.na_gate_notch = !st.na_gate_notch,
            2 => start_entry(st, EntryTarget::NaGateStart),
            3 => start_entry(st, EntryTarget::NaGateStop),
            4 => st.na_gate_shape = st.na_gate_shape.next(),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::NaQuickSettings => match idx {
            0 => match (st.quick_settings_page, st.quick_settings_row) {
                (0, 0) => start_entry(st, EntryTarget::NaStartFreq),
                (0, 1) => start_entry(st, EntryTarget::NaStopFreq),
                (0, 2) => st.na_points_idx = (st.na_points_idx + 1) % CAT_POINTS.len(),
                (0, 3) => st.na_ifbw_idx = (st.na_ifbw_idx + 1) % VNA_IFBW_HZ.len(),
                (0, 4) => st.na_avg_count = if st.na_avg_count >= 16 { 1 } else { st.na_avg_count * 2 },
                (0, 5) => st.na_smooth_on = !st.na_smooth_on,
                (1, 0) => st.na_z0_ohm = if (st.na_z0_ohm - 50.0).abs() < 1.0 { 75.0 } else { 50.0 },
                (1, 1) => st.na_port_ext_on = !st.na_port_ext_on,
                (1, 2) => st.na_td_on = !st.na_td_on,
                (1, 3) => st.na_gate_on = !st.na_gate_on,
                (1, 4) => st.na_param_conv = st.na_param_conv.next(),
                _ => st.na_power_mode = (st.na_power_mode + 1) % 3,
            },
            1 => st.quick_settings_row = (st.quick_settings_row + 1) % 6,
            2 => st.quick_settings_row = (st.quick_settings_row + 5) % 6,
            3 => st.quick_settings_page = (st.quick_settings_page + 1) % 2,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::NaCal => match idx {
            0 => st.na_cal_mode = 1,
            1 => st.na_cal_mode = 2,
            2 => st.na_cal_mode = 0,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SaMeasure => match idx {
            0 => {
                st.sa_radio_std = st.sa_radio_std.next();
                match st.sa_radio_std {
                    RadioStandard::None => st.toast("Radio Standard: None"),
                    RadioStandard::Gsm850 => {
                        st.sa_center_hz = 881.5e6;
                        st.sa_span_hz = 25.0e6;
                        st.sa_chp_bw_hz = 200.0e3;
                        st.toast("Radio Std: GSM 850 Downlink");
                    }
                    RadioStandard::LteB7 => {
                        st.sa_center_hz = 2.655e9;
                        st.sa_span_hz = 20.0e6;
                        st.sa_chp_bw_hz = 10.0e6;
                        st.toast("Radio Std: LTE Band 7");
                    }
                    RadioStandard::NrN78 => {
                        st.sa_center_hz = 3.5e9;
                        st.sa_span_hz = 40.0e6;
                        st.sa_chp_bw_hz = 20.0e6;
                        st.toast("Radio Std: 5G NR n78 (3.5 GHz)");
                    }
                    RadioStandard::Wifi24G => {
                        st.sa_center_hz = 2.437e9;
                        st.sa_span_hz = 40.0e6;
                        st.sa_chp_bw_hz = 20.0e6;
                        st.toast("Radio Std: WLAN 2.4 GHz Ch 6");
                    }
                }
            }
            1 => push_menu(st, MenuId::SaChannelMeas),
            2 => push_menu(st, MenuId::SaTuneListen),
            3 => push_menu(st, MenuId::SaInterference),
            4 => push_menu(st, MenuId::SaSource),
            5 => st.sa_view = SaView::Spectrum,
            _ => {}
        },
        MenuId::SaChannelMeas => match idx {
            0 => st.sa_view = SaView::ChannelPower,
            1 => st.sa_view = SaView::OccupiedBw,
            2 => st.sa_view = SaView::Acpr,
            3 => st.sa_chp_bw_hz = (st.sa_chp_bw_hz * 1.5).min(st.sa_span_hz.max(1e6) * 0.9),
            4 => st.sa_chp_bw_hz = (st.sa_chp_bw_hz / 1.5).max(100e3),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SaInterference => match idx {
            0 => st.sa_view = SaView::Spectrogram,
            1 => st.sa_view = SaView::Spectrum,
            2 => st.sa_view = SaView::Density,
            3 => {
                st.spectrogram_rows.clear();
                st.density_grid.fill(0.0);
                st.toast("Waterfall & Density Cleared");
            }
            4 => {
                st.rtsa_persistence_s = if st.rtsa_persistence_s == 0.0 {
                    0.2
                } else if st.rtsa_persistence_s > 0.0 && st.rtsa_persistence_s <= 0.3 {
                    0.5
                } else if st.rtsa_persistence_s > 0.3 && st.rtsa_persistence_s <= 0.6 {
                    2.0
                } else if st.rtsa_persistence_s > 0.6 && st.rtsa_persistence_s <= 2.5 {
                    5.0
                } else if st.rtsa_persistence_s > 2.5 {
                    -1.0
                } else {
                    0.0
                };
            }
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SaFreq => match idx {
            0 => start_entry(st, EntryTarget::SaCenterFreq),
            1 => start_entry(st, EntryTarget::SaStartFreq),
            2 => start_entry(st, EntryTarget::SaStopFreq),
            3 => {
                st.sa_span_hz = if st.sa_span_hz > 100.0 { 0.0 } else { 10.0e6 };
            }
            4 => start_entry(st, EntryTarget::SaSpanFreq),
            5 => {
                st.sa_center_hz = N9918A_MAX_FREQ_HZ * 0.5;
                st.sa_span_hz = N9918A_MAX_FREQ_HZ;
            }
            _ => {}
        },
        MenuId::SaScale => match idx {
            0 => {
                let peak = st.trace_sa[st.sa_active_trace.min(3)]
                    .iter()
                    .copied()
                    .fold(-120.0_f64, f64::max);
                st.sa_ref_level = ((peak / 10.0).ceil() * 10.0).clamp(-80.0, 30.0);
            }
            1 => start_entry(st, EntryTarget::SaRefLevel),
            2 => start_entry(st, EntryTarget::SaScale),
            3 => {
                if st.sa_atten_auto {
                    start_entry(st, EntryTarget::SaAtten);
                } else {
                    st.sa_atten_auto = true;
                }
            }
            4 => st.sa_preamp = !st.sa_preamp,
            5 => st.sa_unit = st.sa_unit.next(),
            _ => {}
        },
        MenuId::SaBw => match idx {
            0 => st.sa_rbw_auto = !st.sa_rbw_auto,
            1 => {
                st.sa_rbw_auto = false;
                st.sa_rbw_idx = (st.sa_rbw_idx + 1).min(SA_RBW_HZ.len() - 1);
            }
            2 => {
                st.sa_rbw_auto = false;
                st.sa_rbw_idx = st.sa_rbw_idx.saturating_sub(1);
            }
            3 => st.sa_vbw_auto = !st.sa_vbw_auto,
            4 => {
                st.sa_vbw_auto = false;
                st.sa_vbw_idx = (st.sa_vbw_idx + 1).min(SA_VBW_HZ.len() - 1);
            }
            5 => {
                st.sa_vbw_auto = false;
                st.sa_vbw_idx = st.sa_vbw_idx.saturating_sub(1);
            }
            _ => {}
        },
        MenuId::SaSweep => match idx {
            0 => st.sa_sweep_fft = !st.sa_sweep_fft,
            1 => st.sa_points_idx = (st.sa_points_idx + 1) % CAT_POINTS.len(),
            2 => st.hold = !st.hold,
            3 => {
                st.hold = true;
                st.single_sweep_pending = true;
            }
            4 => {
                st.sa_detector = match st.sa_detector {
                    SaDetector::Normal => SaDetector::Peak,
                    SaDetector::Peak => SaDetector::NegPeak,
                    SaDetector::NegPeak => SaDetector::Sample,
                    SaDetector::Sample => SaDetector::Rms,
                    SaDetector::Rms => SaDetector::Normal,
                };
            }
            _ => {}
        },
        MenuId::SaTrace => {
            let t = st.sa_active_trace.min(3);
            match idx {
                0 => st.sa_active_trace = (t + 1) % 4,
                1 => st.sa_traces[t] = SaTraceMode::ClrWr,
                2 => st.sa_traces[t] = SaTraceMode::MaxHold,
                3 => st.sa_traces[t] = SaTraceMode::MinHold,
                4 => {
                    st.sa_traces[t] = SaTraceMode::Average;
                    st.sa_avg_frames = 0;
                }
                5 => st.sa_traces[t] = SaTraceMode::Blank,
                _ => {}
            }
        }
        MenuId::SaSource => match idx {
            0 => st.sa_source_on = !st.sa_source_on,
            1 => st.sa_source_dbm = (st.sa_source_dbm + 3.0).min(5.0),
            2 => st.sa_source_dbm = (st.sa_source_dbm - 3.0).max(-45.0),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SaLimit => match idx {
            0 => st.sa_display_line_on = !st.sa_display_line_on,
            1 => start_entry(st, EntryTarget::SaDisplayLine),
            2 => st.sa_display_line_dbm = (st.sa_display_line_dbm + 5.0).min(20.0),
            3 => st.sa_display_line_dbm = (st.sa_display_line_dbm - 5.0).max(-130.0),
            4 => st.sa_ref_pos = (st.sa_ref_pos + 1) % 9,
            5 => st.sa_ext_gain_db = if st.sa_ext_gain_db >= 20.0 { -20.0 } else { st.sa_ext_gain_db + 10.0 },
            _ => {}
        },
        MenuId::PmMain => match idx {
            0 => push_menu(st, MenuId::PmFreq),
            1 => {
                st.pm_zeroed = true;
                st.toast("Power Meter Zeroed");
            }
            2 => st.pm_offset_db = if st.pm_offset_db == 0.0 { 10.0 } else { 0.0 },
            3 => st.hold = !st.hold,
            _ => {}
        },
        MenuId::PmFreq => match idx {
            0 => start_entry(st, EntryTarget::PmFreq),
            1 => st.pm_freq_hz = 100.0e6,
            2 => st.pm_freq_hz = 2.4e9,
            3 => st.pm_freq_hz = 10.0e9,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::VvmMain => match idx {
            0 => st.vvm_two_port = false,
            1 => st.vvm_two_port = true,
            2 => st.vvm_ratio_ab = (st.vvm_ratio_ab + 1) % 3,
            3 => {
                st.vvm_zero_mag_db += st.vvm_mag_db;
                st.vvm_zero_phase_deg += st.vvm_phase_deg;
                st.toast("VVM Zeroed");
            }
            4 => push_menu(st, MenuId::VvmFreq),
            _ => {}
        },
        MenuId::VvmFreq => match idx {
            0 => start_entry(st, EntryTarget::VvmFreq),
            1 => st.vvm_freq_hz = 1.0e9,
            2 => st.vvm_freq_hz = 2.4e9,
            3 => st.vvm_freq_hz = 10.0e9,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::MarkerMain => {
            let m = st.active_marker.min(5);
            match idx {
                0 => st.markers[m].active = !st.markers[m].active,
                1 => {
                    st.active_marker = (m + 1) % 6;
                    st.markers[st.active_marker].active = true;
                }
                2 => st.markers[m].is_delta = !st.markers[m].is_delta,
                3 => marker_peak_search(st),
                4 => {
                    for mk in &mut st.markers {
                        mk.active = false;
                    }
                }
                5 => push_menu(st, MenuId::MarkerTools),
                _ => {}
            }
        }
        MenuId::MarkerTools => match idx {
            0 => marker_next_peak(st, 0),
            1 => marker_next_peak(st, -1),
            2 => marker_next_peak(st, 1),
            3 => st.sa_noise_marker = !st.sa_noise_marker,
            4 => st.marker_table_on = !st.marker_table_on,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SystemMain => match idx {
            0 => push_menu(st, MenuId::SystemDisplay),
            1 => st.toast_for("Module not installed", 1.0),
            2 => {
                st.audio_vol = match st.audio_vol {
                    0..=24 => 25,
                    25..=49 => 50,
                    50..=74 => 75,
                    75..=99 => 100,
                    _ => 0,
                };
                st.toast(&format!("Volume: {}", st.audio_vol));
            }
            3 => st.toast_for("Module not installed", 1.0),
            4 => push_menu(st, MenuId::SystemConfig),
            5 => push_menu(st, MenuId::ServiceDiagnostics),
            _ => {}
        },
        MenuId::SystemDisplay => match idx {
            0 => push_menu(st, MenuId::DisplayColors),
            1 => st.trace_wide = !st.trace_wide,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SystemConfig => match idx {
            0 => push_menu(st, MenuId::SystemOptions),
            1 => st.toast(&format!("GNSS (GPS+): {}", if st.gps_grid.is_empty() { "No Fix" } else { &st.gps_grid })),
            2 => st.toast_for("Module not installed", 1.0),
            4 => st.toast_for("Module not installed", 1.0),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SystemOptions => match idx {
            0 => push_menu(st, MenuId::LicensedOptions),
            1 => st.toast_for("Module not installed", 1.0),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::ServiceDiagnostics => match idx {
            0 => {
                st.sys_info_page = 1;
                push_menu(st, MenuId::SystemInfo);
            }
            1 => st.toast_for("Module not installed", 1.0),
            2 => st.toast(&format!("Battery: {}% (Li-Ion 10.8V)", st.battery_pct)),
            3 => st.toast(&format!("Internal Temp: {:.1} C", st.internal_temp_c)),
            4 => st.toast_for("Module not installed", 1.0),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SystemInfo => match idx {
            1 => {
                if st.sys_info_page < 2 {
                    st.sys_info_page += 1;
                }
            }
            2 => {
                if st.sys_info_page > 1 {
                    st.sys_info_page -= 1;
                }
            }
            5 => handle_key(st, HardKey::Esc),
            _ => {}
        },
        MenuId::LicensedOptions => match idx {
            0 => {}
            1 => st.toast_for("Module not installed", 1.0),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::DisplayColors => match idx {
            0 => st.theme = DisplayTheme::Indoor,
            1 => st.theme = DisplayTheme::OutdoorDusk,
            2 => st.theme = DisplayTheme::OutdoorClouds,
            3 => st.theme = DisplayTheme::OutdoorSun,
            4 => st.theme = DisplayTheme::NightVision,
            5 => handle_key(st, HardKey::Esc),
            _ => {}
        },
        MenuId::ModeSelectMore => match idx {
            0 => request_mode_switch(st, Mode::Pulse, MenuId::PulseMain),
            1 => request_mode_switch(st, Mode::PulseGen, MenuId::PulseGenMain),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::TraceMath => match idx {
            0 => {
                let snap = match st.mode {
                    Mode::Cat => st.trace_cat.clone(),
                    Mode::Na => st.trace_na_scalar.clone(),
                    Mode::Sa => st.trace_sa[st.sa_active_trace.min(3)].clone(),
                    _ => Vec::new(),
                };
                if !snap.is_empty() {
                    st.mem_trace = snap;
                    if st.trace_math_op == TraceMathOp::Off {
                        st.trace_math_op = TraceMathOp::DataAndMem;
                    }
                    st.toast("Trace Stored to Memory");
                }
            }
            1 => st.trace_math_op = TraceMathOp::DataAndMem,
            2 => st.trace_math_op = TraceMathOp::DataMinusMem,
            3 => st.trace_math_op = TraceMathOp::DataPlusMem,
            4 => st.trace_math_op = TraceMathOp::Off,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SaTuneListen => match idx {
            0 => st.sa_demod = st.sa_demod.next(),
            1 => st.sa_squelch_dbm = (st.sa_squelch_dbm + 5.0).min(-20.0),
            2 => st.sa_squelch_dbm = (st.sa_squelch_dbm - 5.0).max(-120.0),
            3 => st.audio_vol = (st.audio_vol + 10).min(100),
            4 => st.audio_vol = st.audio_vol.saturating_sub(10),
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SaRecPlayback => match idx {
            0 => {
                st.sa_recording = !st.sa_recording;
                if st.sa_recording {
                    st.sa_playing = false;
                    st.toast("Recording SA Waterfall...");
                }
            }
            1 => {
                if !st.sa_recorded_frames.is_empty() {
                    st.sa_playing = !st.sa_playing;
                    st.sa_recording = false;
                } else {
                    st.toast("No Recorded Frames");
                }
            }
            2 => {
                st.sa_recording = false;
                st.sa_playing = false;
            }
            3 => {
                st.sa_playback_idx = 0;
                st.toast("Playback Rewound");
            }
            4 => {
                st.sa_recording = false;
                st.sa_playing = false;
                st.sa_recorded_frames.clear();
                st.sa_playback_idx = 0;
                st.toast("Recording Cleared");
            }
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::NaLimit => match idx {
            0 => st.na_limit_on = !st.na_limit_on,
            1 => start_entry(st, EntryTarget::NaRefLevel),
            2 => st.na_limit_db = (st.na_limit_db + 2.0).min(10.0),
            3 => st.na_limit_db = (st.na_limit_db - 2.0).max(-60.0),
            4 => {
                if let Some(&mx) = st.trace_na_scalar.iter().max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)) {
                    st.na_limit_db = (mx + 3.0).clamp(-60.0, 10.0);
                    st.na_limit_on = true;
                    st.toast("Limit Built From Trace");
                }
            }
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::SaveRecall => match idx {
            0 => {
                st.pending_save_png = true;
                st.toast("Saving PNG Screenshot...");
            }
            1 => {
                st.pending_save_csv = true;
                st.toast("Saving CSV Trace...");
            }
            2 => {
                let slot = st.active_save_slot.min(2);
                st.saved_slots[slot] = Some((st.mode, st.sa_center_hz, st.sa_span_hz, st.na_start_hz));
                st.toast(&format!("State Saved to Slot {}", slot + 1));
            }
            3 => {
                let slot = st.active_save_slot.min(2);
                if let Some((m, c, sp, ns)) = st.saved_slots[slot] {
                    st.mode = m;
                    st.sa_center_hz = c;
                    st.sa_span_hz = sp;
                    st.na_start_hz = ns;
                    st.menu = default_menu_for_mode(m);
                    st.toast(&format!("Recalled State Slot {}", slot + 1));
                } else {
                    st.toast(&format!("Slot {} Empty", slot + 1));
                }
            }
            4 => st.active_save_slot = (st.active_save_slot + 1) % 3,
            5 => handle_key(st, HardKey::Back),
            _ => {}
        },
        MenuId::PulseMain => match idx {
            0 => st.pulse_peak_dbm = (st.pulse_peak_dbm + 3.0).min(20.0),
            1 => st.pulse_peak_dbm = (st.pulse_peak_dbm - 3.0).max(-30.0),
            2 => st.pulse_duty_pct = if st.pulse_duty_pct >= 50.0 { 10.0 } else { st.pulse_duty_pct + 10.0 },
            3 => st.pulse_prf_khz = if st.pulse_prf_khz >= 100.0 { 10.0 } else { st.pulse_prf_khz + 15.0 },
            4 => st.hold = !st.hold,
            5 => push_menu(st, MenuId::ModeSelect),
            _ => {}
        },
        MenuId::PulseGenMain => match idx {
            0 => st.pg_rf_on = !st.pg_rf_on,
            1 => st.pg_pulse_on = false,
            2 => {
                if !st.pg_pulse_on {
                    st.pg_pulse_on = true;
                }
                push_menu(st, MenuId::PulseGenPulse);
            }
            3 => st.pg_am_on = !st.pg_am_on,
            4 => st.pg_fm_on = !st.pg_fm_on,
            5 => st.pg_spec_monitor = !st.pg_spec_monitor,
            _ => {}
        },
        MenuId::PulseGenFreq => match idx {
            0 => start_entry(st, EntryTarget::PgFreq),
            1 => start_entry(st, EntryTarget::PgSpan),
            3 => st.toast("PGen Source Cal @Freq Complete"),
            _ => {}
        },
        MenuId::PulseGenAmptd => match idx {
            0 => start_entry(st, EntryTarget::PgAmplitude),
            1 => st.toast("No Cable Correction File"),
            2 => st.toast("Cable Loss Measured"),
            _ => {}
        },
        MenuId::PulseGenPulse => match idx {
            0 => start_entry(st, EntryTarget::PgPrf),
            1 => start_entry(st, EntryTarget::PgPri),
            2 => start_entry(st, EntryTarget::PgPulseWidth),
            4 => start_entry(st, EntryTarget::PgTrigDelay),
            5 => st.toast("Pulse Exported to Sequence"),
            _ => {}
        },
        MenuId::NumericEntry => {}
    }
}
