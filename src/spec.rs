use std::collections::VecDeque;

pub const LCD_W: u32 = 640;
pub const LCD_H: u32 = 480;
pub const C_LIGHT: f64 = 299_792_458.0;

pub const N9918A_MIN_FREQ_HZ: f64 = 30_000.0;
pub const N9918A_MAX_FREQ_HZ: f64 = 26.5e9;
pub const N9918A_MAX_SAFE_DBM: f64 = 27.0;
pub const N9918A_PREAMP_GAIN_DB: f64 = 22.0;
pub const N9918A_DANL_1HZ_DBM: f64 = -155.0;
pub const N9918A_TEMP_WARN_C: f64 = 73.0;
pub const N9918A_TEMP_SHUTDOWN_C: f64 = 75.0;

pub const CAT_POINTS: &[usize] = &[101, 201, 401, 601, 801, 1001, 1601, 4001, 10001];
pub const VNA_IFBW_HZ: &[f64] = &[10.0, 30.0, 100.0, 300.0, 1e3, 3e3, 10e3, 30e3, 100e3];
pub const SA_RBW_HZ: &[f64] = &[
    10.0, 30.0, 100.0, 300.0, 1e3, 3e3, 10e3, 30e3, 100e3, 300e3, 1e6, 3e6, 5e6,
];
pub const SA_VBW_HZ: &[f64] = &[
    1.0, 3.0, 10.0, 30.0, 100.0, 300.0, 1e3, 3e3, 10e3, 30e3, 100e3, 300e3, 1e6, 3e6,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Cat,
    Na,
    Sa,
    Pm,
    Vvm,
    Pulse,
    PulseGen,
}

impl Mode {
    pub fn badge(self) -> &'static str {
        match self {
            Mode::Cat => "CAT",
            Mode::Na => "NA",
            Mode::Sa => "SA",
            Mode::Pm => "PM",
            Mode::Vvm => "VVM",
            Mode::Pulse => "PLS",
            Mode::PulseGen => "PGen",
        }
    }

    pub fn full_name(self) -> &'static str {
        match self {
            Mode::Cat => "Cable & Antenna Analyzer",
            Mode::Na => "Network Analyzer",
            Mode::Sa => "Spectrum Analyzer",
            Mode::Pm => "Built-in Power Meter",
            Mode::Vvm => "Vector Voltmeter",
            Mode::Pulse => "Pulse Measurements (Opt 330)",
            Mode::PulseGen => "Pulse Generator",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoftkeyTone {
    Blue,
    Green,
    Black,
    Yellow,
    Grey,
}

#[derive(Clone, Debug)]
pub struct SoftkeyLabel {
    pub line1: String,
    pub line2: String,
    pub tone: SoftkeyTone,
}

impl SoftkeyLabel {
    pub fn new(l1: &str, l2: &str, tone: SoftkeyTone) -> Self {
        Self {
            line1: l1.to_string(),
            line2: l2.to_string(),
            tone,
        }
    }
    pub fn blank() -> Self {
        Self::new("", "", SoftkeyTone::Grey)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
    ModeSelect,
    ModeSelectMore,
    TraceMath,
    SaTuneListen,
    SaRecPlayback,
    NaLimit,
    SaveRecall,
    PulseMain,
    PulseGenMain,
    PulseGenFreq,
    PulseGenAmptd,
    PulseGenPulse,
    CatMeasure,
    CatMeasureMore,
    CatFreqDist,
    CatFreqDistMore,
    CatScale,
    CatBw,
    CatSweep,
    CatMeasSetup,
    CatCableSpecs,
    CatQuickSettings,
    CatCal,
    CatLimit,
    NaMeasure,
    NaFormat,
    NaFreq,
    NaScale,
    NaBw,
    NaSweep,
    NaTrace,
    NaMeasSetup,
    NaPortExt,
    NaTransform,
    NaGating,
    NaQuickSettings,
    NaCal,
    SaMeasure,
    SaChannelMeas,
    SaInterference,
    SaFreq,
    SaScale,
    SaBw,
    SaSweep,
    SaTrace,
    SaSource,
    SaLimit,
    PmMain,
    PmFreq,
    VvmMain,
    VvmFreq,
    MarkerMain,
    MarkerTools,
    SystemMain,
    SystemDisplay,
    SystemConfig,
    SystemOptions,
    ServiceDiagnostics,
    SystemInfo,
    LicensedOptions,
    DisplayColors,
    NumericEntry,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryTarget {
    CatStartDist,
    CatStopDist,
    CatRefLevel,
    CatScale,
    CatVelocityFactor,
    CatCableLoss,
    CatStartFreq,
    CatStopFreq,
    CatCenterFreq,
    CatSpanFreq,
    CatRefPos,
    CatPower,
    CatMinSwpTime,
    NaStartFreq,
    NaStopFreq,
    NaCenterFreq,
    NaSpanFreq,
    NaRefLevel,
    NaScale,
    NaRefPos,
    NaPower,
    NaElecDelay,
    NaPhaseOffset,
    NaSmoothPct,
    NaMinSwpTime,
    NaPort1Ext,
    NaPort2Ext,
    NaTdStart,
    NaTdStop,
    NaGateStart,
    NaGateStop,
    SaCenterFreq,
    SaSpanFreq,
    SaStartFreq,
    SaStopFreq,
    SaRefLevel,
    SaScale,
    SaAtten,
    SaDisplayLine,
    PmFreq,
    VvmFreq,
    MarkerPos,
    PgFreq,
    PgSpan,
    PgAmplitude,
    PgPrf,
    PgPri,
    PgPulseWidth,
    PgTrigDelay,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EntryUnitKind {
    Frequency,
    Distance,
    Time,
    Decibel,
    Scalar,
}

impl EntryTarget {
    pub fn label(self) -> &'static str {
        match self {
            EntryTarget::CatStartDist => "Start Dist",
            EntryTarget::CatStopDist => "Stop Dist",
            EntryTarget::CatRefLevel => "Ref Level",
            EntryTarget::CatScale => "Scale / Div",
            EntryTarget::CatVelocityFactor => "Velocity Factor",
            EntryTarget::CatCableLoss => "Cable Loss (dB/m)",
            EntryTarget::CatStartFreq => "CAT Start Freq",
            EntryTarget::CatStopFreq => "CAT Stop Freq",
            EntryTarget::CatCenterFreq => "CAT Center Freq",
            EntryTarget::CatSpanFreq => "CAT Span",
            EntryTarget::CatRefPos => "CAT Ref Pos (0-10)",
            EntryTarget::CatPower => "CAT Output Power",
            EntryTarget::CatMinSwpTime => "CAT Min Swp Time",
            EntryTarget::NaStartFreq => "Start Freq",
            EntryTarget::NaStopFreq => "Stop Freq",
            EntryTarget::NaCenterFreq => "Center Freq",
            EntryTarget::NaSpanFreq => "Span",
            EntryTarget::NaRefLevel => "Ref Level",
            EntryTarget::NaScale => "Scale / Div",
            EntryTarget::NaRefPos => "Ref Pos (0-10)",
            EntryTarget::NaPower => "Source Power",
            EntryTarget::NaElecDelay => "Electrical Delay",
            EntryTarget::NaPhaseOffset => "Phase Offset (deg)",
            EntryTarget::NaSmoothPct => "Smooth Aperture %",
            EntryTarget::NaMinSwpTime => "NA Min Swp Time",
            EntryTarget::NaPort1Ext => "Port 1 Extension",
            EntryTarget::NaPort2Ext => "Port 2 Extension",
            EntryTarget::NaTdStart => "TD Start Time",
            EntryTarget::NaTdStop => "TD Stop Time",
            EntryTarget::NaGateStart => "Gate Start Time",
            EntryTarget::NaGateStop => "Gate Stop Time",
            EntryTarget::SaCenterFreq => "Center Freq",
            EntryTarget::SaSpanFreq => "Span",
            EntryTarget::SaStartFreq => "Start Freq",
            EntryTarget::SaStopFreq => "Stop Freq",
            EntryTarget::SaRefLevel => "Ref Level",
            EntryTarget::SaScale => "Scale / Div",
            EntryTarget::SaAtten => "RF Atten",
            EntryTarget::SaDisplayLine => "Display Line",
            EntryTarget::PmFreq => "PM Frequency",
            EntryTarget::VvmFreq => "VVM Frequency",
            EntryTarget::MarkerPos => "Marker Position",
            EntryTarget::PgFreq => "Freq",
            EntryTarget::PgSpan => "Span",
            EntryTarget::PgAmplitude => "Amplitude",
            EntryTarget::PgPrf => "PRF",
            EntryTarget::PgPri => "PRI",
            EntryTarget::PgPulseWidth => "Pulse Width",
            EntryTarget::PgTrigDelay => "Trig Delay",
        }
    }

    pub fn unit_kind(self) -> EntryUnitKind {
        match self {
            EntryTarget::CatStartDist | EntryTarget::CatStopDist => EntryUnitKind::Distance,
            EntryTarget::CatMinSwpTime
            | EntryTarget::NaElecDelay
            | EntryTarget::NaMinSwpTime
            | EntryTarget::NaPort1Ext
            | EntryTarget::NaPort2Ext
            | EntryTarget::NaTdStart
            | EntryTarget::NaTdStop
            | EntryTarget::NaGateStart
            | EntryTarget::NaGateStop
            | EntryTarget::PgPri
            | EntryTarget::PgPulseWidth
            | EntryTarget::PgTrigDelay => EntryUnitKind::Time,
            EntryTarget::CatStartFreq
            | EntryTarget::CatStopFreq
            | EntryTarget::CatCenterFreq
            | EntryTarget::CatSpanFreq
            | EntryTarget::NaStartFreq
            | EntryTarget::NaStopFreq
            | EntryTarget::NaCenterFreq
            | EntryTarget::NaSpanFreq
            | EntryTarget::SaCenterFreq
            | EntryTarget::SaSpanFreq
            | EntryTarget::SaStartFreq
            | EntryTarget::SaStopFreq
            | EntryTarget::PmFreq
            | EntryTarget::VvmFreq
            | EntryTarget::PgFreq
            | EntryTarget::PgSpan
            | EntryTarget::PgPrf => EntryUnitKind::Frequency,
            EntryTarget::CatRefLevel
            | EntryTarget::CatScale
            | EntryTarget::CatPower
            | EntryTarget::NaRefLevel
            | EntryTarget::NaScale
            | EntryTarget::NaPower
            | EntryTarget::SaRefLevel
            | EntryTarget::SaScale
            | EntryTarget::SaAtten
            | EntryTarget::SaDisplayLine
            | EntryTarget::PgAmplitude => EntryUnitKind::Decibel,
            EntryTarget::CatVelocityFactor
            | EntryTarget::CatCableLoss
            | EntryTarget::CatRefPos
            | EntryTarget::NaRefPos
            | EntryTarget::NaPhaseOffset
            | EntryTarget::NaSmoothPct
            | EntryTarget::MarkerPos => {
                EntryUnitKind::Scalar
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CatMeas {
    DtfDb,
    RlAndDtf,
    ReturnLoss,
    Vswr,
    DtfVswr,
    DtfLin,
    CableLoss1Port,
    InsertionLoss2Port,
}

impl CatMeas {
    pub fn title(self) -> &'static str {
        match self {
            CatMeas::DtfDb => "Distance To Fault (dB)",
            CatMeas::RlAndDtf => "Return Loss & DTF",
            CatMeas::ReturnLoss => "Return Loss (dB)",
            CatMeas::Vswr => "VSWR",
            CatMeas::DtfVswr => "DTF (VSWR)",
            CatMeas::DtfLin => "DTF (Linear)",
            CatMeas::CableLoss1Port => "Cable Loss (1-Port)",
            CatMeas::InsertionLoss2Port => "Insertion Loss (2-Port)",
        }
    }

    pub fn is_dtf(self) -> bool {
        matches!(self, CatMeas::DtfDb | CatMeas::DtfVswr | CatMeas::DtfLin)
    }

    pub fn is_vswr(self) -> bool {
        matches!(self, CatMeas::Vswr | CatMeas::DtfVswr)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VnaMeas {
    S11,
    S21,
    S12,
    S22,
}

impl VnaMeas {
    pub fn title(self) -> &'static str {
        match self {
            VnaMeas::S11 => "S11",
            VnaMeas::S21 => "S21",
            VnaMeas::S12 => "S12",
            VnaMeas::S22 => "S22",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VnaFormat {
    LogMag,
    LinMag,
    Vswr,
    Phase,
    UnwrapPhase,
    Smith,
    Polar,
    GroupDelay,
}

impl VnaFormat {
    pub fn title(self) -> &'static str {
        match self {
            VnaFormat::LogMag => "LogMag",
            VnaFormat::LinMag => "LinMag",
            VnaFormat::Vswr => "VSWR",
            VnaFormat::Phase => "Phase",
            VnaFormat::UnwrapPhase => "Unwrap",
            VnaFormat::Smith => "Smith",
            VnaFormat::Polar => "Polar",
            VnaFormat::GroupDelay => "Delay",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DtfWindow {
    Min,
    Medium,
    Max,
}

impl DtfWindow {
    pub fn name(self) -> &'static str {
        match self {
            DtfWindow::Min => "Min",
            DtfWindow::Medium => "Medium",
            DtfWindow::Max => "Max",
        }
    }
    pub fn next(self) -> Self {
        match self {
            DtfWindow::Min => DtfWindow::Medium,
            DtfWindow::Medium => DtfWindow::Max,
            DtfWindow::Max => DtfWindow::Min,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NaTraceLayout {
    X1,
    X2,
    X2H,
    X3H,
    X3,
    X4,
}

impl NaTraceLayout {
    pub fn name(self) -> &'static str {
        match self {
            NaTraceLayout::X1 => "x1",
            NaTraceLayout::X2 => "x2",
            NaTraceLayout::X2H => "x2H",
            NaTraceLayout::X3H => "x3H",
            NaTraceLayout::X3 => "X3",
            NaTraceLayout::X4 => "x4",
        }
    }
    pub fn count(self) -> usize {
        match self {
            NaTraceLayout::X1 => 1,
            NaTraceLayout::X2 | NaTraceLayout::X2H => 2,
            NaTraceLayout::X3H | NaTraceLayout::X3 => 3,
            NaTraceLayout::X4 => 4,
        }
    }
    pub fn next(self) -> Self {
        match self {
            NaTraceLayout::X1 => NaTraceLayout::X2,
            NaTraceLayout::X2 => NaTraceLayout::X2H,
            NaTraceLayout::X2H => NaTraceLayout::X3H,
            NaTraceLayout::X3H => NaTraceLayout::X3,
            NaTraceLayout::X3 => NaTraceLayout::X4,
            NaTraceLayout::X4 => NaTraceLayout::X1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NaParamConv {
    Off,
    ZAuto,
    YAuto,
    InvS,
}

impl NaParamConv {
    pub fn name(self) -> &'static str {
        match self {
            NaParamConv::Off => "OFF",
            NaParamConv::ZAuto => "Z Conv",
            NaParamConv::YAuto => "Y Conv",
            NaParamConv::InvS => "1/S",
        }
    }
    pub fn next(self) -> Self {
        match self {
            NaParamConv::Off => NaParamConv::ZAuto,
            NaParamConv::ZAuto => NaParamConv::YAuto,
            NaParamConv::YAuto => NaParamConv::InvS,
            NaParamConv::InvS => NaParamConv::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NaTdStimulus {
    LowpassImpulse,
    LowpassStep,
    Bandpass,
}

impl NaTdStimulus {
    pub fn name(self) -> &'static str {
        match self {
            NaTdStimulus::LowpassImpulse => "LP Imp",
            NaTdStimulus::LowpassStep => "LP Step",
            NaTdStimulus::Bandpass => "Bandpass",
        }
    }
    pub fn next(self) -> Self {
        match self {
            NaTdStimulus::LowpassImpulse => NaTdStimulus::LowpassStep,
            NaTdStimulus::LowpassStep => NaTdStimulus::Bandpass,
            NaTdStimulus::Bandpass => NaTdStimulus::LowpassImpulse,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NaGateShape {
    Minimum,
    Normal,
    Wide,
    Maximum,
}

impl NaGateShape {
    pub fn name(self) -> &'static str {
        match self {
            NaGateShape::Minimum => "Minimum",
            NaGateShape::Normal => "Normal",
            NaGateShape::Wide => "Wide",
            NaGateShape::Maximum => "Maximum",
        }
    }
    pub fn next(self) -> Self {
        match self {
            NaGateShape::Minimum => NaGateShape::Normal,
            NaGateShape::Normal => NaGateShape::Wide,
            NaGateShape::Wide => NaGateShape::Maximum,
            NaGateShape::Maximum => NaGateShape::Minimum,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct NaTraceConfig {
    pub meas: VnaMeas,
    pub format: VnaFormat,
    pub ref_level: f64,
    pub scale: f64,
    pub ref_pos: u8,
    pub elec_delay_ns: f64,
    pub phase_offset_deg: f64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaDetector {
    Normal,
    Peak,
    NegPeak,
    Sample,
    Rms,
}

impl SaDetector {
    pub fn short(self) -> &'static str {
        match self {
            SaDetector::Normal => "Nrm",
            SaDetector::Peak => "Pk",
            SaDetector::NegPeak => "NPk",
            SaDetector::Sample => "Smp",
            SaDetector::Rms => "#RMS",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaTraceMode {
    ClrWr,
    MaxHold,
    MinHold,
    Average,
    View,
    Blank,
}

impl SaTraceMode {
    pub fn letter(self) -> char {
        match self {
            SaTraceMode::ClrWr => 'W',
            SaTraceMode::MaxHold => 'M',
            SaTraceMode::MinHold => 'm',
            SaTraceMode::Average => 'A',
            SaTraceMode::View => 'V',
            SaTraceMode::Blank => ' ',
        }
    }
}

pub const DENSITY_W: usize = 401;
pub const DENSITY_H: usize = 220;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaView {
    Spectrum,
    Spectrogram,
    Density,
    ChannelPower,
    OccupiedBw,
    Acpr,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RadioStandard {
    None,
    Gsm850,
    LteB7,
    NrN78,
    Wifi24G,
}

impl RadioStandard {
    pub fn name(self) -> &'static str {
        match self {
            RadioStandard::None => "None",
            RadioStandard::Gsm850 => "GSM 850",
            RadioStandard::LteB7 => "LTE B7",
            RadioStandard::NrN78 => "5G NR n78",
            RadioStandard::Wifi24G => "WLAN 2.4G",
        }
    }
    pub fn next(self) -> Self {
        match self {
            RadioStandard::None => RadioStandard::Gsm850,
            RadioStandard::Gsm850 => RadioStandard::LteB7,
            RadioStandard::LteB7 => RadioStandard::NrN78,
            RadioStandard::NrN78 => RadioStandard::Wifi24G,
            RadioStandard::Wifi24G => RadioStandard::None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SaUnit {
    Dbm,
    Dbuv,
    Dbmv,
}

impl SaUnit {
    pub fn label(self) -> &'static str {
        match self {
            SaUnit::Dbm => "dBm",
            SaUnit::Dbuv => "dBuV",
            SaUnit::Dbmv => "dBmV",
        }
    }
    pub fn offset_db(self) -> f64 {
        match self {
            SaUnit::Dbm => 0.0,
            SaUnit::Dbuv => 107.0,
            SaUnit::Dbmv => 47.0,
        }
    }
    pub fn next(self) -> Self {
        match self {
            SaUnit::Dbm => SaUnit::Dbuv,
            SaUnit::Dbuv => SaUnit::Dbmv,
            SaUnit::Dbmv => SaUnit::Dbm,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DisplayTheme {
    Indoor,
    OutdoorDusk,
    OutdoorClouds,
    OutdoorSun,
    NightVision,
}

impl DisplayTheme {
    pub fn name(self) -> &'static str {
        match self {
            DisplayTheme::Indoor => "Indoor",
            DisplayTheme::OutdoorDusk => "Outdoor Dusk",
            DisplayTheme::OutdoorClouds => "Outdoor Clouds",
            DisplayTheme::OutdoorSun => "Outdoor Sun",
            DisplayTheme::NightVision => "Night Vision",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modulation {
    Cw,
    Fm,
    PulsedRadar,
    Fhss,
    WidebandOfdm,
}

#[derive(Clone, Debug)]
pub struct Emitter {
    pub name: String,
    pub freq_hz: f64,
    pub bw_hz: f64,
    pub power_dbm: f64,
    pub modulation: Modulation,
    pub hop_span_hz: f64,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct FaultPoint {
    pub distance_m: f64,
    pub reflection_db: f64,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct DutModel {
    pub name: String,
    pub cable_loss_db_per_m: f64,
    pub velocity_factor: f64,
    pub base_rl_db: f64,
    pub resonant_freq_hz: f64,
    pub resonant_depth_db: f64,
    pub faults: Vec<FaultPoint>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TraceMathOp {
    Off,
    DataAndMem,
    DataMinusMem,
    DataPlusMem,
    DataDivMem,
}

impl TraceMathOp {
    pub fn name(self) -> &'static str {
        match self {
            TraceMathOp::Off => "OFF",
            TraceMathOp::DataAndMem => "D&M",
            TraceMathOp::DataMinusMem => "D-M",
            TraceMathOp::DataPlusMem => "D+M",
            TraceMathOp::DataDivMem => "D/M",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DemodMode {
    Off,
    Am,
    Fm,
}

impl DemodMode {
    pub fn name(self) -> &'static str {
        match self {
            DemodMode::Off => "OFF",
            DemodMode::Am => "AM",
            DemodMode::Fm => "FM",
        }
    }
    pub fn next(self) -> Self {
        match self {
            DemodMode::Off => DemodMode::Am,
            DemodMode::Am => DemodMode::Fm,
            DemodMode::Fm => DemodMode::Off,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScenarioPreset {
    RadarAndLteField,
    DamagedCoaxLine,
    BandpassFilterTest,
    HighPowerOverload,
    MilTacticalUhf,
    MilCounterUavEw,
    MilNavalApgRadar,
    MilAircraftHarness,
}

impl ScenarioPreset {
    pub fn label(self) -> &'static str {
        match self {
            ScenarioPreset::RadarAndLteField => "1: X-Band Radar + LTE + FHSS",
            ScenarioPreset::DamagedCoaxLine => "2: Damaged Heliax Feedline",
            ScenarioPreset::BandpassFilterTest => "3: 2.4 GHz Cavity Filter",
            ScenarioPreset::HighPowerOverload => "4: +30 dBm ADC Overload",
            ScenarioPreset::MilTacticalUhf => "5: MIL UHF SATCOM + SINCGARS",
            ScenarioPreset::MilCounterUavEw => "6: Counter-UAS + Barrage Jammer",
            ScenarioPreset::MilNavalApgRadar => "7: Naval X-Band Radar + Link-16",
            ScenarioPreset::MilAircraftHarness => "8: Fighter Avionics Coax DTF",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ScenarioPreset::RadarAndLteField => ScenarioPreset::DamagedCoaxLine,
            ScenarioPreset::DamagedCoaxLine => ScenarioPreset::BandpassFilterTest,
            ScenarioPreset::BandpassFilterTest => ScenarioPreset::HighPowerOverload,
            ScenarioPreset::HighPowerOverload => ScenarioPreset::MilTacticalUhf,
            ScenarioPreset::MilTacticalUhf => ScenarioPreset::MilCounterUavEw,
            ScenarioPreset::MilCounterUavEw => ScenarioPreset::MilNavalApgRadar,
            ScenarioPreset::MilNavalApgRadar => ScenarioPreset::MilAircraftHarness,
            ScenarioPreset::MilAircraftHarness => ScenarioPreset::RadarAndLteField,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            ScenarioPreset::RadarAndLteField => ScenarioPreset::MilAircraftHarness,
            ScenarioPreset::DamagedCoaxLine => ScenarioPreset::RadarAndLteField,
            ScenarioPreset::BandpassFilterTest => ScenarioPreset::DamagedCoaxLine,
            ScenarioPreset::HighPowerOverload => ScenarioPreset::BandpassFilterTest,
            ScenarioPreset::MilTacticalUhf => ScenarioPreset::HighPowerOverload,
            ScenarioPreset::MilCounterUavEw => ScenarioPreset::MilTacticalUhf,
            ScenarioPreset::MilNavalApgRadar => ScenarioPreset::MilCounterUavEw,
            ScenarioPreset::MilAircraftHarness => ScenarioPreset::MilNavalApgRadar,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Marker {
    pub active: bool,
    pub is_delta: bool,
    pub norm_pos: f64,
    pub last_x_val: f64,
    pub last_y_val: f64,
}

impl Marker {
    pub fn inactive() -> Self {
        Self {
            active: false,
            is_delta: false,
            norm_pos: 0.5,
            last_x_val: 0.0,
            last_y_val: 0.0,
        }
    }
}

pub struct InstrumentState {
    pub power_on: bool,
    pub boot_elapsed_s: f64,
    pub sim_time_s: f64,
    pub battery_pct: u8,
    pub internal_temp_c: f64,
    pub theme: DisplayTheme,
    pub scenario: ScenarioPreset,
    pub full_screen: bool,
    pub trace_wide: bool,
    pub marker_table_on: bool,
    pub user_header: String,
    pub status_toast: String,
    pub toast_timer_s: f64,

    pub mode: Mode,
    pub menu: MenuId,
    pub menu_stack: Vec<MenuId>,
    pub hold: bool,
    pub single_sweep_pending: bool,
    pub cal_step: u8, // 0=idle, 1=open, 2=short, 3=load

    // Numeric entry state
    pub entry_active: bool,
    pub entry_target: EntryTarget,
    pub entry_buffer: String,

    // System info pagination & Quick Settings cursor
    pub sys_info_page: u8,
    pub sys_info_row: usize,
    pub quick_settings_row: usize,
    pub quick_settings_page: u8,

    // CAT mode state
    pub cat_meas: CatMeas,
    pub cat_start_m: f64,
    pub cat_stop_m: f64,
    pub cat_points_idx: usize,
    pub cat_f_start_hz: f64,
    pub cat_f_stop_hz: f64,
    pub cat_ref_level: f64,
    pub cat_scale: f64,
    pub cat_cal_on: bool,
    pub cat_vf: f64,
    pub cat_cable_loss_db_m: f64,
    pub cat_lowpass: bool,
    pub cat_high_power: bool,
    pub cat_limit_on: bool,
    pub cat_limit_db: f64,
    pub cat_avg_count: u8,
    pub cat_avg_current: u8,
    pub cat_dtf_feet: bool,
    pub cat_coupled_freq: bool,
    pub cat_interf_rej: bool,
    pub cat_power_mode: u8, // 0=High, 1=Low, 2=Man
    pub cat_power_dbm: f64,
    pub cat_ref_pos: u8,
    pub cat_dtf_window: DtfWindow,
    pub cat_min_swp_ms: f64,
    pub cat_cable_preset_idx: usize,

    // NA / VNA mode state
    pub na_meas: VnaMeas,
    pub na_format: VnaFormat,
    pub na_start_hz: f64,
    pub na_stop_hz: f64,
    pub na_points_idx: usize,
    pub na_ifbw_idx: usize,
    pub na_ref_level: f64,
    pub na_scale: f64,
    pub na_ref_pos: u8,
    pub na_power_mode: u8, // 0=High, 1=Low, 2=Man
    pub na_power_dbm: f64,
    pub na_cal_mode: u8, // 0=Uncal, 1=QuickCal (Q), 2=MechCal (U)
    pub na_limit_on: bool,
    pub na_limit_db: f64,
    pub na_dual_trace: bool,
    pub na_layout: NaTraceLayout,
    pub na_active_trace: usize,
    pub na_traces: [NaTraceConfig; 4],
    pub na_trace_buffers: [Vec<f64>; 4],
    pub na_trace_complex_bufs: [Vec<(f64, f64)>; 4],
    pub na_param_conv: NaParamConv,
    pub na_avg_count: u8,
    pub na_avg_current: u8,
    pub na_smooth_on: bool,
    pub na_smooth_pct: f64,
    pub na_z0_ohm: f64,
    pub na_trig_ext: bool,
    pub na_trig_neg_slope: bool,
    pub na_min_swp_ms: f64,
    pub na_port_ext_on: bool,
    pub na_port1_ext_ns: f64,
    pub na_port2_ext_ns: f64,
    pub na_vf: f64,
    pub na_td_on: bool,
    pub na_td_stimulus: NaTdStimulus,
    pub na_td_start_ns: f64,
    pub na_td_stop_ns: f64,
    pub na_td_window: DtfWindow,
    pub na_td_feet: bool,
    pub na_gate_on: bool,
    pub na_gate_notch: bool,
    pub na_gate_start_ns: f64,
    pub na_gate_stop_ns: f64,
    pub na_gate_shape: NaGateShape,

    // SA mode state (plus Opt 236 Interference Analyzer)
    pub sa_view: SaView,
    pub sa_center_hz: f64,
    pub sa_span_hz: f64,
    pub sa_points_idx: usize,
    pub sa_rbw_idx: usize,
    pub sa_rbw_auto: bool,
    pub sa_vbw_idx: usize,
    pub sa_vbw_auto: bool,
    pub sa_ref_level: f64,
    pub sa_scale: f64,
    pub sa_atten_db: f64,
    pub sa_atten_auto: bool,
    pub sa_preamp: bool,
    pub sa_detector: SaDetector,
    pub sa_sweep_fft: bool, // true = FFT, false = Step
    pub sa_traces: [SaTraceMode; 4],
    pub sa_active_trace: usize,
    pub sa_avg_power: bool, // false=LgAv, true=PAvg
    pub sa_source_on: bool,
    pub sa_source_dbm: f64,
    pub sa_display_line_on: bool,
    pub sa_display_line_dbm: f64,
    pub sa_chp_bw_hz: f64,
    pub sa_adc_over_range: bool,
    pub sa_radio_std: RadioStandard,
    pub sa_unit: SaUnit,
    pub sa_ref_pos: u8,
    pub sa_ext_gain_db: f64,
    pub sa_zero_span_ms: f64,
    pub sa_noise_marker: bool,

    // PM (Opt 310) & VVM (Opt 308)
    pub pm_freq_hz: f64,
    pub pm_zeroed: bool,
    pub pm_offset_db: f64,
    pub pm_last_dbm: f64,

    pub vvm_freq_hz: f64,
    pub vvm_two_port: bool,
    pub vvm_zero_mag_db: f64,
    pub vvm_zero_phase_deg: f64,
    pub vvm_mag_db: f64,
    pub vvm_phase_deg: f64,

    // Markers (M1..M6)
    pub markers: [Marker; 6],
    pub active_marker: usize,

    // RF Environment
    pub emitters: Vec<Emitter>,
    pub dut: DutModel,

    // Trace buffers
    pub trace_cat: Vec<f64>,
    pub trace_cat_rl: Vec<f64>,
    pub trace_na_complex: Vec<(f64, f64)>,
    pub trace_na_scalar: Vec<f64>,
    pub trace_sa: [Vec<f64>; 4],
    pub sa_avg_frames: u32,
    pub spectrogram_rows: VecDeque<Vec<f64>>,
    pub chp_power_dbm: f64,
    pub obw_hz: f64,
    pub acpr_lower_dbc: f64,
    pub acpr_upper_dbc: f64,

    // Remaining Chapters: Trace Math, Tune & Listen, Record/Playback, Pulse Opt 330, Save/Recall, VVM Ratio, PM FOPS
    pub trace_math_op: TraceMathOp,
    pub mem_trace: Vec<f64>,
    pub sa_demod: DemodMode,
    pub sa_squelch_dbm: f64,
    pub audio_vol: u8,
    pub sa_recording: bool,
    pub sa_playing: bool,
    pub sa_recorded_frames: VecDeque<Vec<f64>>,
    pub sa_playback_idx: usize,
    pub vvm_ratio_ab: u8, // 0=Off, 1=A/B, 2=B/A
    pub pm_fops_on: bool,
    pub pulse_peak_dbm: f64,
    pub pulse_avg_dbm: f64,
    pub pulse_width_us: f64,
    pub pulse_prf_khz: f64,
    pub pulse_duty_pct: f64,
    pub pulse_trace: Vec<f64>,
    pub saved_slots: [Option<(Mode, f64, f64, f64)>; 3],
    pub active_save_slot: usize,
    pub pending_save_png: bool,
    pub pending_save_csv: bool,
    pub user_preset_mode: Option<Mode>,
    pub limit_beep: bool,
    pub clock_override: String,
    pub ext_noise_offset_db: f64,
    pub density_grid: Vec<f32>,
    pub rtsa_persistence_s: f64,
    pub gps_grid: String,
    pub last_density_key: (i64, i64, i64, i64),
    pub pending_mode: Option<Mode>,
    pub pending_mode_menu: MenuId,
    pub pending_mode_timer_s: f64,
    pub sa_align_tooltip_s: f64,
    pub entry_softkey_idx: Option<usize>,
    // Pulse Generator (PulsG) mode state
    pub pg_rf_on: bool,
    pub pg_pulse_on: bool,
    pub pg_am_on: bool,
    pub pg_fm_on: bool,
    pub pg_spec_monitor: bool,
    pub pg_freq_hz: f64,
    pub pg_span_hz: f64,
    pub pg_amplitude_dbm: f64,
    pub pg_prf_khz: f64,
    pub pg_pulse_width_us: f64,
    pub pg_trig_delay_s: f64,
}

impl Default for InstrumentState {
    fn default() -> Self {
        let s = Self {
            power_on: true,
            boot_elapsed_s: 5.0,
            sim_time_s: 0.0,
            battery_pct: 83,
            internal_temp_c: 42.0,
            theme: DisplayTheme::Indoor,
            scenario: ScenarioPreset::RadarAndLteField,
            full_screen: false,
            trace_wide: false,
            marker_table_on: false,
            user_header: "N9918A-MY61272927".to_string(),
            status_toast: String::new(),
            toast_timer_s: 0.0,

            mode: Mode::Sa,
            menu: MenuId::SaMeasure,
            menu_stack: Vec::new(),
            hold: false,
            single_sweep_pending: false,
            cal_step: 0,

            entry_active: false,
            entry_target: EntryTarget::SaCenterFreq,
            entry_buffer: String::new(),

            sys_info_page: 1,
            sys_info_row: 0,
            quick_settings_row: 0,
            quick_settings_page: 0,

            cat_meas: CatMeas::DtfDb,
            cat_start_m: 0.0,
            cat_stop_m: 3.0,
            cat_points_idx: 3, // 601 pts
            cat_f_start_hz: 1.502e9,
            cat_f_stop_hz: 16.48e9,
            cat_ref_level: 0.0,
            cat_scale: 10.0,
            cat_cal_on: true,
            cat_vf: 0.69,
            cat_cable_loss_db_m: 0.22,
            cat_lowpass: true,
            cat_high_power: true,
            cat_limit_on: true,
            cat_limit_db: -15.0,
            cat_avg_count: 1,
            cat_avg_current: 1,
            cat_dtf_feet: false,
            cat_coupled_freq: false,
            cat_interf_rej: false,
            cat_power_mode: 0,
            cat_power_dbm: -15.0,
            cat_ref_pos: 0,
            cat_dtf_window: DtfWindow::Medium,
            cat_min_swp_ms: 0.0,
            cat_cable_preset_idx: 0,

            na_meas: VnaMeas::S11,
            na_format: VnaFormat::LogMag,
            na_start_hz: 1.0e9,
            na_stop_hz: 5.0e9,
            na_points_idx: 2, // 401 pts
            na_ifbw_idx: 6,   // 10 kHz
            na_ref_level: 0.0,
            na_scale: 10.0,
            na_ref_pos: 0,
            na_power_mode: 2,
            na_power_dbm: -15.0,
            na_cal_mode: 1,
            na_limit_on: false,
            na_limit_db: -15.0,
            na_dual_trace: false,
            na_layout: NaTraceLayout::X1,
            na_active_trace: 0,
            na_traces: [
                NaTraceConfig { meas: VnaMeas::S11, format: VnaFormat::LogMag, ref_level: 0.0, scale: 10.0, ref_pos: 0, elec_delay_ns: 0.0, phase_offset_deg: 0.0 },
                NaTraceConfig { meas: VnaMeas::S21, format: VnaFormat::LogMag, ref_level: 0.0, scale: 10.0, ref_pos: 0, elec_delay_ns: 0.0, phase_offset_deg: 0.0 },
                NaTraceConfig { meas: VnaMeas::S12, format: VnaFormat::LogMag, ref_level: 0.0, scale: 10.0, ref_pos: 0, elec_delay_ns: 0.0, phase_offset_deg: 0.0 },
                NaTraceConfig { meas: VnaMeas::S22, format: VnaFormat::LogMag, ref_level: 0.0, scale: 10.0, ref_pos: 0, elec_delay_ns: 0.0, phase_offset_deg: 0.0 },
            ],
            na_trace_buffers: [
                vec![-26.0; 401],
                vec![-3.0; 401],
                vec![-3.0; 401],
                vec![-26.0; 401],
            ],
            na_trace_complex_bufs: [
                vec![(0.05, 0.0); 401],
                vec![(0.7, 0.0); 401],
                vec![(0.7, 0.0); 401],
                vec![(0.05, 0.0); 401],
            ],
            na_param_conv: NaParamConv::Off,
            na_avg_count: 1,
            na_avg_current: 1,
            na_smooth_on: false,
            na_smooth_pct: 5.0,
            na_z0_ohm: 50.0,
            na_trig_ext: false,
            na_trig_neg_slope: false,
            na_min_swp_ms: 0.0,
            na_port_ext_on: false,
            na_port1_ext_ns: 0.0,
            na_port2_ext_ns: 0.0,
            na_vf: 0.69,
            na_td_on: false,
            na_td_stimulus: NaTdStimulus::LowpassImpulse,
            na_td_start_ns: -2.0,
            na_td_stop_ns: 20.0,
            na_td_window: DtfWindow::Medium,
            na_td_feet: false,
            na_gate_on: false,
            na_gate_notch: false,
            na_gate_start_ns: 4.0,
            na_gate_stop_ns: 10.0,
            na_gate_shape: NaGateShape::Normal,

            sa_view: SaView::Spectrum,
            sa_center_hz: 271.0e6,
            sa_span_hz: 482.0e6,
            sa_points_idx: 2, // 401 pts
            sa_rbw_idx: 7,    // 30 kHz
            sa_rbw_auto: false,
            sa_vbw_idx: 8, // 30 kHz
            sa_vbw_auto: true,
            sa_ref_level: -30.0,
            sa_scale: 10.0,
            sa_atten_db: 0.0,
            sa_atten_auto: false,
            sa_preamp: false,
            sa_detector: SaDetector::Peak,
            sa_sweep_fft: true,
            sa_traces: [
                SaTraceMode::ClrWr,
                SaTraceMode::Blank,
                SaTraceMode::Blank,
                SaTraceMode::Blank,
            ],
            sa_active_trace: 0,
            sa_avg_power: false,
            sa_source_on: false,
            sa_source_dbm: -15.0,
            sa_display_line_on: false,
            sa_display_line_dbm: -50.0,
            sa_chp_bw_hz: 5.0e6,
            sa_adc_over_range: false,
            sa_radio_std: RadioStandard::None,
            sa_unit: SaUnit::Dbm,
            sa_ref_pos: 0,
            sa_ext_gain_db: 0.0,
            sa_zero_span_ms: 4.0,
            sa_noise_marker: false,

            pm_freq_hz: 2.0e6,
            pm_zeroed: true,
            pm_offset_db: 0.0,
            pm_last_dbm: -11.7,

            vvm_freq_hz: 2.4e9,
            vvm_two_port: false,
            vvm_zero_mag_db: 0.0,
            vvm_zero_phase_deg: 0.0,
            vvm_mag_db: -0.42,
            vvm_phase_deg: -14.8,

            markers: [
                Marker {
                    active: true,
                    is_delta: false,
                    norm_pos: 0.5,
                    last_x_val: 10.0e9,
                    last_y_val: -22.0,
                },
                Marker::inactive(),
                Marker::inactive(),
                Marker::inactive(),
                Marker::inactive(),
                Marker::inactive(),
            ],
            active_marker: 0,

            emitters: Vec::new(),
            dut: DutModel {
                name: "No Vehicle Connected".to_string(),
                cable_loss_db_per_m: 0.22,
                velocity_factor: 0.69,
                base_rl_db: -34.0,
                resonant_freq_hz: 150.0e6,
                resonant_depth_db: -26.0,
                faults: Vec::new(),
            },

            trace_cat: vec![-60.0; 601],
            trace_cat_rl: vec![-28.0; 601],
            trace_na_complex: vec![(0.05, 0.0); 401],
            trace_na_scalar: vec![-26.0; 401],
            trace_sa: [
                vec![-95.0; 401],
                vec![-95.0; 401],
                vec![-95.0; 401],
                vec![-95.0; 401],
            ],
            sa_avg_frames: 0,
            spectrogram_rows: VecDeque::with_capacity(72),
            chp_power_dbm: -24.0,
            obw_hz: 4.5e6,
            acpr_lower_dbc: -44.2,
            acpr_upper_dbc: -43.8,
            trace_math_op: TraceMathOp::Off,
            mem_trace: Vec::new(),
            sa_demod: DemodMode::Off,
            sa_squelch_dbm: -75.0,
            audio_vol: 65,
            sa_recording: false,
            sa_playing: false,
            sa_recorded_frames: VecDeque::with_capacity(120),
            sa_playback_idx: 0,
            vvm_ratio_ab: 0,
            pm_fops_on: false,
            pulse_peak_dbm: 4.2,
            pulse_avg_dbm: -5.8,
            pulse_width_us: 2.5,
            pulse_prf_khz: 40.0,
            pulse_duty_pct: 10.0,
            pulse_trace: vec![-60.0; 401],
            saved_slots: [None, None, None],
            active_save_slot: 0,
            pending_save_png: false,
            pending_save_csv: false,
            user_preset_mode: None,
            limit_beep: false,
            clock_override: String::new(),
            ext_noise_offset_db: 0.0,
            density_grid: vec![0.0; DENSITY_W * DENSITY_H],
            rtsa_persistence_s: 0.2,
            gps_grid: String::new(),
            last_density_key: (0, 0, 0, 0),
            pending_mode: None,
            pending_mode_menu: MenuId::CatMeasure,
            pending_mode_timer_s: 0.0,
            sa_align_tooltip_s: 0.0,
            entry_softkey_idx: None,
            pg_rf_on: false,
            pg_pulse_on: false,
            pg_am_on: false,
            pg_fm_on: false,
            pg_spec_monitor: false,
            pg_freq_hz: 1_000_000_000.0,
            pg_span_hz: 5_000.0,
            pg_amplitude_dbm: -30.0,
            pg_prf_khz: 1.0,
            pg_pulse_width_us: 300.0,
            pg_trig_delay_s: 0.0,
        };
        s
    }
}

impl InstrumentState {
    pub fn preset(&mut self) {
        let scenario = self.scenario;
        let emitters = std::mem::take(&mut self.emitters);
        *self = InstrumentState {
            boot_elapsed_s: 5.0,
            sim_time_s: self.sim_time_s,
            scenario,
            ..Default::default()
        };
        self.emitters = emitters;
        self.toast("Instrument Preset Restored");
    }

    pub fn toast(&mut self, msg: &str) {
        self.status_toast = msg.to_string();
        self.toast_timer_s = 2.5;
    }

    pub fn toast_for(&mut self, msg: &str, duration_s: f64) {
        self.status_toast = msg.to_string();
        self.toast_timer_s = duration_s;
    }

    pub fn dialog_active(&self) -> bool {
        self.entry_active || (self.toast_timer_s > 0.0 && self.status_toast == "Module not installed")
    }

    pub fn apply_scenario(&mut self, preset: ScenarioPreset) {
        self.scenario = preset;
        match preset {
            ScenarioPreset::RadarAndLteField => {
                self.emitters = vec![
                    Emitter {
                        name: "X-Band Radar".into(),
                        freq_hz: 10.002e9,
                        bw_hz: 120.0e3,
                        power_dbm: -14.0,
                        modulation: Modulation::Fhss,
                        hop_span_hz: 4.0e6,
                        active: true,
                    },
                    Emitter {
                        name: "5G NR n78".into(),
                        freq_hz: 3.5e9,
                        bw_hz: 20.0e6,
                        power_dbm: -26.0,
                        modulation: Modulation::WidebandOfdm,
                        hop_span_hz: 0.0,
                        active: true,
                    },
                    Emitter {
                        name: "FHSS Tactical".into(),
                        freq_hz: 10.002e9,
                        bw_hz: 80.0e3,
                        power_dbm: -32.0,
                        modulation: Modulation::Fhss,
                        hop_span_hz: 4.0e6,
                        active: false,
                    },
                    Emitter {
                        name: "100 MHz Ref".into(),
                        freq_hz: 100.0e6,
                        bw_hz: 10.0e3,
                        power_dbm: -12.0,
                        modulation: Modulation::Cw,
                        hop_span_hz: 0.0,
                        active: true,
                    },
                ];
                self.dut = DutModel {
                    name: "3m Test Jumper".into(),
                    cable_loss_db_per_m: 0.22,
                    velocity_factor: 0.69,
                    base_rl_db: -34.0,
                    resonant_freq_hz: 2.45e9,
                    resonant_depth_db: -26.0,
                    faults: vec![
                        FaultPoint {
                            distance_m: 1.03,
                            reflection_db: -2.17,
                            label: "Open/Loose".into(),
                        },
                        FaultPoint {
                            distance_m: 1.95,
                            reflection_db: -22.5,
                            label: "Pinch".into(),
                        },
                    ],
                };
            }
            ScenarioPreset::DamagedCoaxLine => {
                self.emitters = vec![Emitter {
                    name: "VHF Beacon".into(),
                    freq_hz: 156.8e6,
                    bw_hz: 25.0e3,
                    power_dbm: -22.0,
                    modulation: Modulation::Fm,
                    hop_span_hz: 0.0,
                    active: true,
                }];
                self.dut = DutModel {
                    name: "Damaged Heliax 1/2\"".into(),
                    cable_loss_db_per_m: 0.35,
                    velocity_factor: 0.88,
                    base_rl_db: -25.0,
                    resonant_freq_hz: 1.8e9,
                    resonant_depth_db: -14.0,
                    faults: vec![
                        FaultPoint {
                            distance_m: 0.85,
                            reflection_db: -12.4,
                            label: "Water Ingress".into(),
                        },
                        FaultPoint {
                            distance_m: 2.15,
                            reflection_db: -4.8,
                            label: "Crushed Jacket".into(),
                        },
                    ],
                };
                self.cat_vf = 0.88;
            }
            ScenarioPreset::BandpassFilterTest => {
                self.emitters = vec![Emitter {
                    name: "ISM 2.45 GHz".into(),
                    freq_hz: 2.45e9,
                    bw_hz: 4.0e6,
                    power_dbm: -24.0,
                    modulation: Modulation::WidebandOfdm,
                    hop_span_hz: 0.0,
                    active: true,
                }];
                self.dut = DutModel {
                    name: "2.45 GHz Cavity BPF".into(),
                    cable_loss_db_per_m: 0.12,
                    velocity_factor: 0.70,
                    base_rl_db: -4.0,
                    resonant_freq_hz: 2.45e9,
                    resonant_depth_db: -28.0,
                    faults: vec![FaultPoint {
                        distance_m: 0.45,
                        reflection_db: -18.0,
                        label: "Input Iris".into(),
                    }],
                };
            }
            ScenarioPreset::HighPowerOverload => {
                self.emitters = vec![Emitter {
                    name: "High Power Tx".into(),
                    freq_hz: 10.0e9,
                    bw_hz: 200.0e3,
                    power_dbm: 30.0,
                    modulation: Modulation::Cw,
                    hop_span_hz: 0.0,
                    active: true,
                }];
            }
            ScenarioPreset::MilTacticalUhf => {
                self.sa_center_hz = 243.0e6;
                self.sa_span_hz = 20.0e6;
                self.emitters = vec![
                    Emitter {
                        name: "UHF Guard 243.0".into(),
                        freq_hz: 243.0e6,
                        bw_hz: 25.0e3,
                        power_dbm: -18.0,
                        modulation: Modulation::Fm,
                        hop_span_hz: 0.0,
                        active: true,
                    },
                    Emitter {
                        name: "SINCGARS/HAVEQUICK".into(),
                        freq_hz: 244.5e6,
                        bw_hz: 150.0e3,
                        power_dbm: -14.0,
                        modulation: Modulation::Fhss,
                        hop_span_hz: 8.0e6,
                        active: true,
                    },
                ];
            }
            ScenarioPreset::MilCounterUavEw => {
                self.sa_center_hz = 2.44e9;
                self.sa_span_hz = 40.0e6;
                self.emitters = vec![
                    Emitter {
                        name: "UAS C2 Link".into(),
                        freq_hz: 2.435e9,
                        bw_hz: 6.0e6,
                        power_dbm: -24.0,
                        modulation: Modulation::WidebandOfdm,
                        hop_span_hz: 0.0,
                        active: true,
                    },
                    Emitter {
                        name: "EW Barrage Jammer".into(),
                        freq_hz: 2.445e9,
                        bw_hz: 12.0e6,
                        power_dbm: -12.0,
                        modulation: Modulation::Fhss,
                        hop_span_hz: 16.0e6,
                        active: true,
                    },
                ];
            }
            ScenarioPreset::MilNavalApgRadar => {
                self.sa_center_hz = 9.41e9;
                self.sa_span_hz = 50.0e6;
                self.emitters = vec![
                    Emitter {
                        name: "X-Band Naval Radar".into(),
                        freq_hz: 9.41e9,
                        bw_hz: 1.5e6,
                        power_dbm: -10.0,
                        modulation: Modulation::PulsedRadar,
                        hop_span_hz: 0.0,
                        active: true,
                    },
                    Emitter {
                        name: "Link-16 Spur".into(),
                        freq_hz: 9.422e9,
                        bw_hz: 400.0e3,
                        power_dbm: -28.0,
                        modulation: Modulation::Fhss,
                        hop_span_hz: 12.0e6,
                        active: true,
                    },
                ];
            }
            ScenarioPreset::MilAircraftHarness => {
                self.dut = DutModel {
                    name: "MIL-DTL-17 RG-142".into(),
                    cable_loss_db_per_m: 0.28,
                    velocity_factor: 0.70,
                    base_rl_db: -32.0,
                    resonant_freq_hz: 1.09e9,
                    resonant_depth_db: -24.0,
                    faults: vec![
                        FaultPoint {
                            distance_m: 1.42,
                            reflection_db: -3.4,
                            label: "Loose SMA Bulkhead".into(),
                        },
                        FaultPoint {
                            distance_m: 2.65,
                            reflection_db: -10.8,
                            label: "Chafed Shield".into(),
                        },
                    ],
                };
                self.cat_vf = 0.70;
                self.cat_cable_loss_db_m = 0.28;
                self.emitters = vec![Emitter {
                    name: "IFF 1090 MHz".into(),
                    freq_hz: 10.002e9,
                    bw_hz: 120.0e3,
                    power_dbm: -16.0,
                    modulation: Modulation::PulsedRadar,
                    hop_span_hz: 0.0,
                    active: true,
                }];
            }
        }
        self.spectrogram_rows.clear();
        for r in 0..72 {
            let block = (r / 24) % 3;
            let peak_bin: f64 = match block {
                0 => 168.0,
                1 => 144.0,
                _ => 120.0,
            };
            let mut row = Vec::with_capacity(240);
            for b in 0..240 {
                let d = (b as f64 - peak_bin).abs();
                let sig = if d < 4.5 {
                    -10.0 - d * 6.0
                } else if d < 28.0 {
                    -42.0 - d * 1.9
                } else {
                    -98.0 - (d - 28.0) * 0.25
                };
                let jit = (((r * 37 + b * 17) % 19) as f64 - 9.0) * 1.4;
                row.push((sig + jit).clamp(-145.0, -5.0));
            }
            self.spectrogram_rows.push_back(row);
        }
        self.toast(preset.label());
    }

    pub fn cat_points(&self) -> usize {
        CAT_POINTS[self.cat_points_idx.min(CAT_POINTS.len() - 1)]
    }

    pub fn na_points(&self) -> usize {
        CAT_POINTS[self.na_points_idx.min(CAT_POINTS.len() - 1)]
    }

    pub fn sa_points(&self) -> usize {
        CAT_POINTS[self.sa_points_idx.min(CAT_POINTS.len() - 1)]
    }

    pub fn cat_max_distance_m(&self) -> f64 {
        let bw = (self.cat_f_stop_hz - self.cat_f_start_hz).max(1.0e6);
        (self.cat_vf * C_LIGHT * (self.cat_points() as f64)) / (2.0 * bw)
    }

    pub fn cat_resolution_m(&self) -> f64 {
        let bw = (self.cat_f_stop_hz - self.cat_f_start_hz).max(1.0e6);
        (self.cat_vf * C_LIGHT) / (2.0 * bw)
    }

    pub fn sa_rbw_hz(&self) -> f64 {
        if self.sa_rbw_auto {
            let target = (self.sa_span_hz / 100.0).max(10.0);
            *SA_RBW_HZ
                .iter()
                .find(|&&r| r >= target)
                .unwrap_or(&5.0e6)
        } else {
            SA_RBW_HZ[self.sa_rbw_idx.min(SA_RBW_HZ.len() - 1)]
        }
    }

    pub fn sa_vbw_hz(&self) -> f64 {
        if self.sa_vbw_auto {
            let rbw = self.sa_rbw_hz();
            *SA_VBW_HZ.iter().find(|&&v| v >= rbw).unwrap_or(&3.0e6)
        } else {
            SA_VBW_HZ[self.sa_vbw_idx.min(SA_VBW_HZ.len() - 1)]
        }
    }

    pub fn sa_start_hz(&self) -> f64 {
        (self.sa_center_hz - self.sa_span_hz * 0.5).max(0.0)
    }

    pub fn sa_stop_hz(&self) -> f64 {
        (self.sa_center_hz + self.sa_span_hz * 0.5).min(N9918A_MAX_FREQ_HZ)
    }

    pub fn sa_sweep_time_ms(&self) -> f64 {
        let rbw = self.sa_rbw_hz().max(10.0);
        let pts = self.sa_points() as f64;
        if self.sa_sweep_fft && rbw <= 200_000.0 {
            ((self.sa_span_hz / rbw) * 0.35 + pts * 0.05).clamp(12.0, 2500.0)
        } else {
            ((self.sa_span_hz / (rbw * rbw)) * 1.2e5 + pts * 0.12).clamp(18.0, 4500.0)
        }
    }

    pub fn na_ifbw_hz(&self) -> f64 {
        VNA_IFBW_HZ[self.na_ifbw_idx.min(VNA_IFBW_HZ.len() - 1)]
    }

    pub fn sync_active_na_trace_from_fields(&mut self) {
        let i = self.na_active_trace.min(3);
        self.na_traces[i].meas = self.na_meas;
        self.na_traces[i].format = self.na_format;
        self.na_traces[i].ref_level = self.na_ref_level;
        self.na_traces[i].scale = self.na_scale;
        self.na_traces[i].ref_pos = self.na_ref_pos;
    }

    pub fn sync_fields_from_active_na_trace(&mut self) {
        let i = self.na_active_trace.min(3);
        let t = self.na_traces[i];
        self.na_meas = t.meas;
        self.na_format = t.format;
        self.na_ref_level = t.ref_level;
        self.na_scale = t.scale;
        self.na_ref_pos = t.ref_pos;
    }

    pub fn cat_alias_free(&self) -> bool {
        self.cat_stop_m <= self.cat_max_distance_m()
    }

    pub fn effective_theme(&self) -> DisplayTheme {
        if self.internal_temp_c >= N9918A_TEMP_WARN_C {
            DisplayTheme::OutdoorSun
        } else {
            self.theme
        }
    }
}

pub fn format_freq(hz: f64) -> String {
    let abs = hz.abs();
    if abs >= 1.0e9 {
        format!("{:.6} GHz", hz / 1.0e9)
    } else if abs >= 1.0e6 {
        format!("{:.3} MHz", hz / 1.0e6)
    } else if abs >= 1.0e3 {
        format!("{:.2} kHz", hz / 1.0e3)
    } else {
        format!("{:.0} Hz", hz)
    }
}

pub fn format_freq_compact(hz: f64) -> String {
    let abs = hz.abs();
    if abs >= 1.0e9 {
        format!("{:.3} GHz", hz / 1.0e9)
    } else if abs >= 1.0e6 {
        format!("{:.2} MHz", hz / 1.0e6)
    } else if abs >= 1.0e3 {
        format!("{:.1} kHz", hz / 1.0e3)
    } else {
        format!("{:.0} Hz", hz)
    }
}

pub fn format_time_ms(ms: f64) -> String {
    if ms >= 1000.0 {
        format!("{:.3} s", ms / 1000.0)
    } else {
        format!("{:.1} ms", ms)
    }
}
