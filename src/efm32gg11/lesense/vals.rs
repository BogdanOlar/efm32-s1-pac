#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AcmpMode {
    #[doc = "LESENSE does not control ACMP0."]
    Disable = 0x0,
    #[doc = "LESENSE controls the input mux (POSSEL) of ACMP0."]
    Mux = 0x01,
    #[doc = "LESENSE controls the input mux (POSSEL) and the threshold value (VDDLEVEL) of ACMP0."]
    Muxthres = 0x02,
    _RESERVED_3 = 0x03,
}
impl AcmpMode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> AcmpMode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for AcmpMode {
    #[inline(always)]
    fn from(val: u8) -> AcmpMode {
        AcmpMode::from_bits(val)
    }
}
impl From<AcmpMode> for u8 {
    #[inline(always)]
    fn from(val: AcmpMode) -> u8 {
        AcmpMode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum AltexconfIdleconf {
    #[doc = "ALTEX0 output is disabled in idle phase."]
    Disable = 0x0,
    #[doc = "ALTEX0 output is high in idle phase."]
    High = 0x01,
    #[doc = "ALTEX0 output is low in idle phase."]
    Low = 0x02,
    _RESERVED_3 = 0x03,
}
impl AltexconfIdleconf {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> AltexconfIdleconf {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for AltexconfIdleconf {
    #[inline(always)]
    fn from(val: u8) -> AltexconfIdleconf {
        AltexconfIdleconf::from_bits(val)
    }
}
impl From<AltexconfIdleconf> for u8 {
    #[inline(always)]
    fn from(val: AltexconfIdleconf) -> u8 {
        AltexconfIdleconf::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Auxpresc {
    #[doc = "High frequency timer is clocked with AUXHFRCO/1."]
    Div1 = 0x0,
    #[doc = "High frequency timer is clocked with AUXHFRCO/2."]
    Div2 = 0x01,
    #[doc = "High frequency timer is clocked with AUXHFRCO/4."]
    Div4 = 0x02,
    #[doc = "High frequency timer is clocked with AUXHFRCO/8."]
    Div8 = 0x03,
}
impl Auxpresc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Auxpresc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Auxpresc {
    #[inline(always)]
    fn from(val: u8) -> Auxpresc {
        Auxpresc::from_bits(val)
    }
}
impl From<Auxpresc> for u8 {
    #[inline(always)]
    fn from(val: Auxpresc) -> u8 {
        Auxpresc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Biasmode {
    #[doc = "Bias module is controlled by the EMU and is not affected by LESENSE."]
    Donttouch = 0x0,
    #[doc = "Bias module duty cycled between low power and high accuracy mode."]
    Dutycycle = 0x01,
    #[doc = "Bias module always in high accuracy mode."]
    Highacc = 0x02,
    _RESERVED_3 = 0x03,
}
impl Biasmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Biasmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Biasmode {
    #[inline(always)]
    fn from(val: u8) -> Biasmode {
        Biasmode::from_bits(val)
    }
}
impl From<Biasmode> for u8 {
    #[inline(always)]
    fn from(val: Biasmode) -> u8 {
        Biasmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChEvalMode {
    #[doc = "Threshold comparison is used to evaluate sensor result."]
    Thres = 0x0,
    #[doc = "Sliding window is used to evaluate sensor result."]
    Slidingwin = 0x01,
    #[doc = "Step detection is used to evaluate sensor result."]
    Stepdet = 0x02,
    _RESERVED_3 = 0x03,
}
impl ChEvalMode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChEvalMode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChEvalMode {
    #[inline(always)]
    fn from(val: u8) -> ChEvalMode {
        ChEvalMode::from_bits(val)
    }
}
impl From<ChEvalMode> for u8 {
    #[inline(always)]
    fn from(val: ChEvalMode) -> u8 {
        ChEvalMode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChEvalStrsample {
    #[doc = "Nothing will be stored in the result buffer."]
    Disable = 0x0,
    #[doc = "The sensor sample data will be stored in the result buffer."]
    Data = 0x01,
    #[doc = "The data source (i.e., the channel) will be stored alongside the sensor sample data."]
    Datasrc = 0x02,
    _RESERVED_3 = 0x03,
}
impl ChEvalStrsample {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChEvalStrsample {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChEvalStrsample {
    #[inline(always)]
    fn from(val: u8) -> ChEvalStrsample {
        ChEvalStrsample::from_bits(val)
    }
}
impl From<ChEvalStrsample> for u8 {
    #[inline(always)]
    fn from(val: ChEvalStrsample) -> u8 {
        ChEvalStrsample::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChInteractExmode {
    #[doc = "Disabled."]
    Disable = 0x0,
    #[doc = "Push Pull, GPIO is driven high."]
    High = 0x01,
    #[doc = "Push Pull, GPIO is driven low."]
    Low = 0x02,
    #[doc = "VDAC output."]
    Dacout = 0x03,
}
impl ChInteractExmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChInteractExmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChInteractExmode {
    #[inline(always)]
    fn from(val: u8) -> ChInteractExmode {
        ChInteractExmode::from_bits(val)
    }
}
impl From<ChInteractExmode> for u8 {
    #[inline(always)]
    fn from(val: ChInteractExmode) -> u8 {
        ChInteractExmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChInteractSample {
    #[doc = "Counter output will be used in evaluation."]
    Acmpcount = 0x0,
    #[doc = "ACMP output will be used in evaluation."]
    Acmp = 0x01,
    #[doc = "ADC output will be used in evaluation."]
    Adc = 0x02,
    #[doc = "Differential ADC output will be used in evaluation."]
    Adcdiff = 0x03,
}
impl ChInteractSample {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChInteractSample {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChInteractSample {
    #[inline(always)]
    fn from(val: u8) -> ChInteractSample {
        ChInteractSample::from_bits(val)
    }
}
impl From<ChInteractSample> for u8 {
    #[inline(always)]
    fn from(val: ChInteractSample) -> u8 {
        ChInteractSample::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChInteractSetif {
    #[doc = "No interrupt is generated."]
    None = 0x0,
    #[doc = "Set interrupt flag if the sensor triggers."]
    Level = 0x01,
    #[doc = "Set interrupt flag on positive edge of the sensor state."]
    Posedge = 0x02,
    #[doc = "Set interrupt flag on negative edge of the sensor state."]
    Negedge = 0x03,
    #[doc = "Set interrupt flag on both edges of the sensor state."]
    Bothedges = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl ChInteractSetif {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChInteractSetif {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChInteractSetif {
    #[inline(always)]
    fn from(val: u8) -> ChInteractSetif {
        ChInteractSetif::from_bits(val)
    }
}
impl From<ChInteractSetif> for u8 {
    #[inline(always)]
    fn from(val: ChInteractSetif) -> u8 {
        ChInteractSetif::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DecctrlPrssel {
    #[doc = "PRS Channel 0 selected as input."]
    Prsch0 = 0x0,
    #[doc = "PRS Channel 1 selected as input."]
    Prsch1 = 0x01,
    #[doc = "PRS Channel 2 selected as input."]
    Prsch2 = 0x02,
    #[doc = "PRS Channel 3 selected as input."]
    Prsch3 = 0x03,
    #[doc = "PRS Channel 4 selected as input."]
    Prsch4 = 0x04,
    #[doc = "PRS Channel 5 selected as input."]
    Prsch5 = 0x05,
    #[doc = "PRS Channel 6 selected as input."]
    Prsch6 = 0x06,
    #[doc = "PRS Channel 7 selected as input."]
    Prsch7 = 0x07,
    #[doc = "PRS Channel 8 selected as input."]
    Prsch8 = 0x08,
    #[doc = "PRS Channel 9 selected as input."]
    Prsch9 = 0x09,
    #[doc = "PRS Channel 10 selected as input."]
    Prsch10 = 0x0a,
    #[doc = "PRS Channel 11 selected as input."]
    Prsch11 = 0x0b,
    #[doc = "PRS Channel 12 selected as input."]
    Prsch12 = 0x0c,
    #[doc = "PRS Channel 13 selected as input."]
    Prsch13 = 0x0d,
    #[doc = "PRS Channel 14 selected as input."]
    Prsch14 = 0x0e,
    #[doc = "PRS Channel 15 selected as input."]
    Prsch15 = 0x0f,
    #[doc = "PRS Channel 16 selected as input."]
    Prsch16 = 0x10,
    #[doc = "PRS Channel 17 selected as input."]
    Prsch17 = 0x11,
    #[doc = "PRS Channel 18 selected as input."]
    Prsch18 = 0x12,
    #[doc = "PRS Channel 19 selected as input."]
    Prsch19 = 0x13,
    #[doc = "PRS Channel 20 selected as input."]
    Prsch20 = 0x14,
    #[doc = "PRS Channel 21 selected as input."]
    Prsch21 = 0x15,
    #[doc = "PRS Channel 22 selected as input."]
    Prsch22 = 0x16,
    #[doc = "PRS Channel 23 selected as input."]
    Prsch23 = 0x17,
    _RESERVED_18 = 0x18,
    _RESERVED_19 = 0x19,
    _RESERVED_1a = 0x1a,
    _RESERVED_1b = 0x1b,
    _RESERVED_1c = 0x1c,
    _RESERVED_1d = 0x1d,
    _RESERVED_1e = 0x1e,
    _RESERVED_1f = 0x1f,
}
impl DecctrlPrssel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> DecctrlPrssel {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for DecctrlPrssel {
    #[inline(always)]
    fn from(val: u8) -> DecctrlPrssel {
        DecctrlPrssel::from_bits(val)
    }
}
impl From<DecctrlPrssel> for u8 {
    #[inline(always)]
    fn from(val: DecctrlPrssel) -> u8 {
        DecctrlPrssel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dmawu {
    #[doc = "No DMA wake-up from EM2."]
    Disable = 0x0,
    #[doc = "DMA wake-up from EM2 when data is valid in the result buffer."]
    Bufdatav = 0x01,
    #[doc = "DMA wake-up from EM2 when the result buffer is full/half-full depending on BUFIDL configuration."]
    Buflevel = 0x02,
    _RESERVED_3 = 0x03,
}
impl Dmawu {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dmawu {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dmawu {
    #[inline(always)]
    fn from(val: u8) -> Dmawu {
        Dmawu::from_bits(val)
    }
}
impl From<Dmawu> for u8 {
    #[inline(always)]
    fn from(val: Dmawu) -> u8 {
        Dmawu::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum IdleconfCh {
    #[doc = "CH0 output is disabled in idle phase."]
    Disable = 0x0,
    #[doc = "CH0 output is high in idle phase."]
    High = 0x01,
    #[doc = "CH0 output is low in idle phase."]
    Low = 0x02,
    #[doc = "CH0 output is connected to VDAC output in idle phase. Note that this mode is only available on channels 0, 1, 2, 3, 12, 13, 14, 15."]
    Dac = 0x03,
}
impl IdleconfCh {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> IdleconfCh {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for IdleconfCh {
    #[inline(always)]
    fn from(val: u8) -> IdleconfCh {
        IdleconfCh::from_bits(val)
    }
}
impl From<IdleconfCh> for u8 {
    #[inline(always)]
    fn from(val: IdleconfCh) -> u8 {
        IdleconfCh::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lfpresc {
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/1."]
    Div1 = 0x0,
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/2."]
    Div2 = 0x01,
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/4."]
    Div4 = 0x02,
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/8."]
    Div8 = 0x03,
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/16."]
    Div16 = 0x04,
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/32."]
    Div32 = 0x05,
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/64."]
    Div64 = 0x06,
    #[doc = "Low frequency timer is clocked with LFACLKLESENSE/128."]
    Div128 = 0x07,
}
impl Lfpresc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lfpresc {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lfpresc {
    #[inline(always)]
    fn from(val: u8) -> Lfpresc {
        Lfpresc::from_bits(val)
    }
}
impl From<Lfpresc> for u8 {
    #[inline(always)]
    fn from(val: Lfpresc) -> u8 {
        Lfpresc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pcpresc {
    #[doc = "The period counter clock frequency is LFACLKLESENSE/1."]
    Div1 = 0x0,
    #[doc = "The period counter clock frequency is LFACLKLESENSE/2."]
    Div2 = 0x01,
    #[doc = "The period counter clock frequency is LFACLKLESENSE/4."]
    Div4 = 0x02,
    #[doc = "The period counter clock frequency is LFACLKLESENSE/8."]
    Div8 = 0x03,
    #[doc = "The period counter clock frequency is LFACLKLESENSE/16."]
    Div16 = 0x04,
    #[doc = "The period counter clock frequency is LFACLKLESENSE/32."]
    Div32 = 0x05,
    #[doc = "The period counter clock frequency is LFACLKLESENSE/64."]
    Div64 = 0x06,
    #[doc = "The period counter clock frequency is LFACLKLESENSE/128."]
    Div128 = 0x07,
}
impl Pcpresc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pcpresc {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pcpresc {
    #[inline(always)]
    fn from(val: u8) -> Pcpresc {
        Pcpresc::from_bits(val)
    }
}
impl From<Pcpresc> for u8 {
    #[inline(always)]
    fn from(val: Pcpresc) -> u8 {
        Pcpresc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Prssel {
    #[doc = "PRS Channel 0 selected as input."]
    Prsch0 = 0x0,
    #[doc = "PRS Channel 1 selected as input."]
    Prsch1 = 0x01,
    #[doc = "PRS Channel 2 selected as input."]
    Prsch2 = 0x02,
    #[doc = "PRS Channel 3 selected as input."]
    Prsch3 = 0x03,
    #[doc = "PRS Channel 4 selected as input."]
    Prsch4 = 0x04,
    #[doc = "PRS Channel 5 selected as input."]
    Prsch5 = 0x05,
    #[doc = "PRS Channel 6 selected as input."]
    Prsch6 = 0x06,
    #[doc = "PRS Channel 7 selected as input."]
    Prsch7 = 0x07,
    #[doc = "PRS Channel 8 selected as input."]
    Prsch8 = 0x08,
    #[doc = "PRS Channel 9 selected as input."]
    Prsch9 = 0x09,
    #[doc = "PRS Channel 10 selected as input."]
    Prsch10 = 0x0a,
    #[doc = "PRS Channel 11 selected as input."]
    Prsch11 = 0x0b,
    #[doc = "PRS Channel 12 selected as input."]
    Prsch12 = 0x0c,
    #[doc = "PRS Channel 13 selected as input."]
    Prsch13 = 0x0d,
    #[doc = "PRS Channel 14 selected as input."]
    Prsch14 = 0x0e,
    #[doc = "PRS Channel 15 selected as input."]
    Prsch15 = 0x0f,
    #[doc = "PRS Channel 16 selected as input."]
    Prsch16 = 0x10,
    #[doc = "PRS Channel 17 selected as input."]
    Prsch17 = 0x11,
    #[doc = "PRS Channel 18 selected as input."]
    Prsch18 = 0x12,
    #[doc = "PRS Channel 19 selected as input."]
    Prsch19 = 0x13,
    #[doc = "PRS Channel 20 selected as input."]
    Prsch20 = 0x14,
    #[doc = "PRS Channel 21 selected as input."]
    Prsch21 = 0x15,
    #[doc = "PRS Channel 22 selected as input."]
    Prsch22 = 0x16,
    #[doc = "PRS Channel 23 selected as input."]
    Prsch23 = 0x17,
    _RESERVED_18 = 0x18,
    _RESERVED_19 = 0x19,
    _RESERVED_1a = 0x1a,
    _RESERVED_1b = 0x1b,
    _RESERVED_1c = 0x1c,
    _RESERVED_1d = 0x1d,
    _RESERVED_1e = 0x1e,
    _RESERVED_1f = 0x1f,
}
impl Prssel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Prssel {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Prssel {
    #[inline(always)]
    fn from(val: u8) -> Prssel {
        Prssel::from_bits(val)
    }
}
impl From<Prssel> for u8 {
    #[inline(always)]
    fn from(val: Prssel) -> u8 {
        Prssel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Scanconf {
    #[doc = "The channel configuration register registers used are directly mapped to the channel number."]
    Dirmap = 0x0,
    #[doc = "The channel configuration register registers used are CHX+8_CONF for channels 0-7 and CHX-8_CONF for channels 8-15."]
    Invmap = 0x01,
    #[doc = "The channel configuration register registers used toggles between CHX_CONF and CHX+8_CONF when channel x triggers."]
    Toggle = 0x02,
    #[doc = "The decoder state defines the CONF registers to be used."]
    Decdef = 0x03,
}
impl Scanconf {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Scanconf {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Scanconf {
    #[inline(always)]
    fn from(val: u8) -> Scanconf {
        Scanconf::from_bits(val)
    }
}
impl From<Scanconf> for u8 {
    #[inline(always)]
    fn from(val: Scanconf) -> u8 {
        Scanconf::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Scanmode {
    #[doc = "A new scan is started each time the period counter overflows."]
    Periodic = 0x0,
    #[doc = "A single scan is performed when START in CMD is set."]
    Oneshot = 0x01,
    #[doc = "Pulse on PRS channel."]
    Prs = 0x02,
    _RESERVED_3 = 0x03,
}
impl Scanmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Scanmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Scanmode {
    #[inline(always)]
    fn from(val: u8) -> Scanmode {
        Scanmode::from_bits(val)
    }
}
impl From<Scanmode> for u8 {
    #[inline(always)]
    fn from(val: Scanmode) -> u8 {
        Scanmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Warmupmode {
    #[doc = "The analog comparators and VDAC are shut down when LESENSE is idle."]
    Normal = 0x0,
    #[doc = "The analog comparators are kept powered up when LESENSE is idle."]
    Keepacmpwarm = 0x01,
    #[doc = "The VDAC is kept powered up when LESENSE is idle."]
    Keepdacwarm = 0x02,
    #[doc = "The analog comparators and VDAC are kept powered up when LESENSE is idle."]
    Keepacmpdacwarm = 0x03,
}
impl Warmupmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Warmupmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Warmupmode {
    #[inline(always)]
    fn from(val: u8) -> Warmupmode {
        Warmupmode::from_bits(val)
    }
}
impl From<Warmupmode> for u8 {
    #[inline(always)]
    fn from(val: Warmupmode) -> u8 {
        Warmupmode::to_bits(val)
    }
}
