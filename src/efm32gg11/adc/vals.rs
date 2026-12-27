#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Adcbiasprog {
    #[doc = "Normal power (use for 1Msps operation)."]
    Normal = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    #[doc = "Scaling bias to 1/2."]
    Scale2 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    #[doc = "Scaling bias to 1/4."]
    Scale4 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    #[doc = "Scaling bias to 1/8."]
    Scale8 = 0x0c,
    _RESERVED_d = 0x0d,
    #[doc = "Scaling bias to 1/16."]
    Scale16 = 0x0e,
    #[doc = "Scaling bias to 1/32."]
    Scale32 = 0x0f,
}
impl Adcbiasprog {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Adcbiasprog {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Adcbiasprog {
    #[inline(always)]
    fn from(val: u8) -> Adcbiasprog {
        Adcbiasprog::from_bits(val)
    }
}
impl From<Adcbiasprog> for u8 {
    #[inline(always)]
    fn from(val: Adcbiasprog) -> u8 {
        Adcbiasprog::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum At {
    #[doc = "1 conversion clock cycle acquisition time for scan."]
    _1cycle = 0x0,
    #[doc = "2 conversion clock cycles acquisition time for scan."]
    _2cycles = 0x01,
    #[doc = "3 conversion clock cycles acquisition time for scan."]
    _3cycles = 0x02,
    #[doc = "4 conversion clock cycles acquisition time for scan."]
    _4cycles = 0x03,
    #[doc = "8 conversion clock cycles acquisition time for scan."]
    _8cycles = 0x04,
    #[doc = "16 conversion clock cycles acquisition time for scan."]
    _16cycles = 0x05,
    #[doc = "32 conversion clock cycles acquisition time for scan."]
    _32cycles = 0x06,
    #[doc = "64 conversion clock cycles acquisition time for scan."]
    _64cycles = 0x07,
    #[doc = "128 conversion clock cycles acquisition time for scan."]
    _128cycles = 0x08,
    #[doc = "256 conversion clock cycles acquisition time for scan."]
    _256cycles = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl At {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> At {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for At {
    #[inline(always)]
    fn from(val: u8) -> At {
        At::from_bits(val)
    }
}
impl From<At> for u8 {
    #[inline(always)]
    fn from(val: At) -> u8 {
        At::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Chconrefwarmidle {
    #[doc = "Keep scan reference warm and APORT switches for first scan channel closed if WARMUPMODE is not NORMAL."]
    Prefscan = 0x0,
    #[doc = "Keep single reference warm and keep APORT switches for single channel closed if WARMUPMODE is not NORMAL."]
    Prefsingle = 0x01,
    #[doc = "Keep last used reference warm and keep APORT switches for corresponding channel closed if WARMUPMODE is not NORMAL."]
    Keepprev = 0x02,
    _RESERVED_3 = 0x03,
}
impl Chconrefwarmidle {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Chconrefwarmidle {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Chconrefwarmidle {
    #[inline(always)]
    fn from(val: u8) -> Chconrefwarmidle {
        Chconrefwarmidle::from_bits(val)
    }
}
impl From<Chconrefwarmidle> for u8 {
    #[inline(always)]
    fn from(val: Chconrefwarmidle) -> u8 {
        Chconrefwarmidle::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Input0to7negsel {
    #[doc = "Selects ADCn_INPUT1 as negative channel input."]
    Input1 = 0x0,
    #[doc = "Selects ADCn_INPUT3 as negative channel input."]
    Input3 = 0x01,
    #[doc = "Selects ADCn_INPUT5 as negative channel input."]
    Input5 = 0x02,
    #[doc = "Selects ADCn_INPUT7 as negative channel input."]
    Input7 = 0x03,
}
impl Input0to7negsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Input0to7negsel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Input0to7negsel {
    #[inline(always)]
    fn from(val: u8) -> Input0to7negsel {
        Input0to7negsel::from_bits(val)
    }
}
impl From<Input0to7negsel> for u8 {
    #[inline(always)]
    fn from(val: Input0to7negsel) -> u8 {
        Input0to7negsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Input8to15negsel {
    #[doc = "Selects ADCn_INPUT8 as negative channel input."]
    Input8 = 0x0,
    #[doc = "Selects ADCn_INPUT10 as negative channel input."]
    Input10 = 0x01,
    #[doc = "Selects ADCn_INPUT12 as negative channel input."]
    Input12 = 0x02,
    #[doc = "Selects ADCn_INPUT14 as negative channel input."]
    Input14 = 0x03,
}
impl Input8to15negsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Input8to15negsel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Input8to15negsel {
    #[inline(always)]
    fn from(val: u8) -> Input8to15negsel {
        Input8to15negsel::from_bits(val)
    }
}
impl From<Input8to15negsel> for u8 {
    #[inline(always)]
    fn from(val: Input8to15negsel) -> u8 {
        Input8to15negsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Inputsel {
    Aport0ch0to7 = 0x0,
    Aport0ch8to15 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    Aport1ch0to7 = 0x04,
    Aport1ch8to15 = 0x05,
    Aport1ch16to23 = 0x06,
    Aport1ch24to31 = 0x07,
    Aport2ch0to7 = 0x08,
    Aport2ch8to15 = 0x09,
    Aport2ch16to23 = 0x0a,
    Aport2ch24to31 = 0x0b,
    Aport3ch0to7 = 0x0c,
    Aport3ch8to15 = 0x0d,
    Aport3ch16to23 = 0x0e,
    Aport3ch24to31 = 0x0f,
    Aport4ch0to7 = 0x10,
    Aport4ch8to15 = 0x11,
    Aport4ch16to23 = 0x12,
    Aport4ch24to31 = 0x13,
    _RESERVED_14 = 0x14,
    _RESERVED_15 = 0x15,
    _RESERVED_16 = 0x16,
    _RESERVED_17 = 0x17,
    _RESERVED_18 = 0x18,
    _RESERVED_19 = 0x19,
    _RESERVED_1a = 0x1a,
    _RESERVED_1b = 0x1b,
    _RESERVED_1c = 0x1c,
    _RESERVED_1d = 0x1d,
    _RESERVED_1e = 0x1e,
    _RESERVED_1f = 0x1f,
}
impl Inputsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Inputsel {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Inputsel {
    #[inline(always)]
    fn from(val: u8) -> Inputsel {
        Inputsel::from_bits(val)
    }
}
impl From<Inputsel> for u8 {
    #[inline(always)]
    fn from(val: Inputsel) -> u8 {
        Inputsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ovsrsel {
    #[doc = "2 samples for each conversion result."]
    X2 = 0x0,
    #[doc = "4 samples for each conversion result."]
    X4 = 0x01,
    #[doc = "8 samples for each conversion result."]
    X8 = 0x02,
    #[doc = "16 samples for each conversion result."]
    X16 = 0x03,
    #[doc = "32 samples for each conversion result."]
    X32 = 0x04,
    #[doc = "64 samples for each conversion result."]
    X64 = 0x05,
    #[doc = "128 samples for each conversion result."]
    X128 = 0x06,
    #[doc = "256 samples for each conversion result."]
    X256 = 0x07,
    #[doc = "512 samples for each conversion result."]
    X512 = 0x08,
    #[doc = "1024 samples for each conversion result."]
    X1024 = 0x09,
    #[doc = "2048 samples for each conversion result."]
    X2048 = 0x0a,
    #[doc = "4096 samples for each conversion result."]
    X4096 = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Ovsrsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ovsrsel {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ovsrsel {
    #[inline(always)]
    fn from(val: u8) -> Ovsrsel {
        Ovsrsel::from_bits(val)
    }
}
impl From<Ovsrsel> for u8 {
    #[inline(always)]
    fn from(val: Ovsrsel) -> u8 {
        Ovsrsel::to_bits(val)
    }
}
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Presc(u8);
impl Presc {
    pub const Nodivision: Self = Self(0x0);
}
impl Presc {
    pub const fn from_bits(val: u8) -> Presc {
        Self(val & 0x7f)
    }
    pub const fn to_bits(self) -> u8 {
        self.0
    }
}
impl core::fmt::Debug for Presc {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        match self.0 {
            0x0 => f.write_str("Nodivision"),
            other => core::write!(f, "0x{:02X}", other),
        }
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Presc {
    fn format(&self, f: defmt::Formatter) {
        match self.0 {
            0x0 => defmt::write!(f, "Nodivision"),
            other => defmt::write!(f, "0x{:02X}", other),
        }
    }
}
impl From<u8> for Presc {
    #[inline(always)]
    fn from(val: u8) -> Presc {
        Presc::from_bits(val)
    }
}
impl From<Presc> for u8 {
    #[inline(always)]
    fn from(val: Presc) -> u8 {
        Presc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Progerr {
    _RESERVED_0 = 0x0,
    Busconf = 0x01,
    Negselconf = 0x02,
    _RESERVED_3 = 0x03,
}
impl Progerr {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Progerr {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Progerr {
    #[inline(always)]
    fn from(val: u8) -> Progerr {
        Progerr::from_bits(val)
    }
}
impl From<Progerr> for u8 {
    #[inline(always)]
    fn from(val: Progerr) -> u8 {
        Progerr::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ref {
    #[doc = "VFS = 1.25V with internal VBGR reference."]
    _1v25 = 0x0,
    #[doc = "VFS = 2.5V with internal VBGR reference."]
    _2v5 = 0x01,
    #[doc = "VFS = AVDD with AVDD as reference source."]
    Vdd = 0x02,
    #[doc = "VFS = 5V with internal VBGR reference."]
    _5v = 0x03,
    #[doc = "Single ended external reference."]
    Extsingle = 0x04,
    #[doc = "Differential external reference, 2x."]
    _2xextdiff = 0x05,
    #[doc = "VFS=2xAVDD with AVDD as the reference source."]
    _2xvdd = 0x06,
    #[doc = "Use SCANCTRLX to configure reference."]
    Conf = 0x07,
}
impl Ref {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ref {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ref {
    #[inline(always)]
    fn from(val: u8) -> Ref {
        Ref::from_bits(val)
    }
}
impl From<Ref> for u8 {
    #[inline(always)]
    fn from(val: Ref) -> u8 {
        Ref::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Repdelay {
    #[doc = "No delay."]
    Nodelay = 0x0,
    #[doc = "4 conversion clock cycles."]
    _4cycles = 0x01,
    #[doc = "8 conversion clock cycles."]
    _8cycles = 0x02,
    #[doc = "16 conversion clock cycles."]
    _16cycles = 0x03,
    #[doc = "32 conversion clock cycles."]
    _32cycles = 0x04,
    #[doc = "64 conversion clock cycles."]
    _64cycles = 0x05,
    #[doc = "128 conversion clock cycles."]
    _128cycles = 0x06,
    #[doc = "256 conversion clock cycles."]
    _256cycles = 0x07,
}
impl Repdelay {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Repdelay {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Repdelay {
    #[inline(always)]
    fn from(val: u8) -> Repdelay {
        Repdelay::from_bits(val)
    }
}
impl From<Repdelay> for u8 {
    #[inline(always)]
    fn from(val: Repdelay) -> u8 {
        Repdelay::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Res {
    #[doc = "12-bit resolution."]
    _12bit = 0x0,
    #[doc = "8-bit resolution."]
    _8bit = 0x01,
    #[doc = "6-bit resolution."]
    _6bit = 0x02,
    #[doc = "Oversampling enabled. Oversampling rate is set in OVSRSEL."]
    Ovs = 0x03,
}
impl Res {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Res {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Res {
    #[inline(always)]
    fn from(val: u8) -> Res {
        Res::from_bits(val)
    }
}
impl From<Res> for u8 {
    #[inline(always)]
    fn from(val: Res) -> u8 {
        Res::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ScanctrlxPrssel {
    #[doc = "PRS ch 0 triggers scan sequence."]
    Prsch0 = 0x0,
    #[doc = "PRS ch 1 triggers scan sequence."]
    Prsch1 = 0x01,
    #[doc = "PRS ch 2 triggers scan sequence."]
    Prsch2 = 0x02,
    #[doc = "PRS ch 3 triggers scan sequence."]
    Prsch3 = 0x03,
    #[doc = "PRS ch 4 triggers scan sequence."]
    Prsch4 = 0x04,
    #[doc = "PRS ch 5 triggers scan sequence."]
    Prsch5 = 0x05,
    #[doc = "PRS ch 6 triggers scan sequence."]
    Prsch6 = 0x06,
    #[doc = "PRS ch 7 triggers scan sequence."]
    Prsch7 = 0x07,
    #[doc = "PRS ch 8 triggers scan sequence."]
    Prsch8 = 0x08,
    #[doc = "PRS ch 9 triggers scan sequence."]
    Prsch9 = 0x09,
    #[doc = "PRS ch 10 triggers scan sequence."]
    Prsch10 = 0x0a,
    #[doc = "PRS ch 11 triggers scan sequence."]
    Prsch11 = 0x0b,
    #[doc = "PRS ch 12 triggers scan sequence."]
    Prsch12 = 0x0c,
    #[doc = "PRS ch 13 triggers scan sequence."]
    Prsch13 = 0x0d,
    #[doc = "PRS ch 14 triggers scan sequence."]
    Prsch14 = 0x0e,
    #[doc = "PRS ch 15 triggers scan sequence."]
    Prsch15 = 0x0f,
    #[doc = "PRS ch 16 triggers scan sequence."]
    Prsch16 = 0x10,
    #[doc = "PRS ch 17 triggers scan sequence."]
    Prsch17 = 0x11,
    #[doc = "PRS ch 18 triggers scan sequence."]
    Prsch18 = 0x12,
    #[doc = "PRS ch 19 triggers scan sequence."]
    Prsch19 = 0x13,
    #[doc = "PRS ch 20 triggers scan sequence."]
    Prsch20 = 0x14,
    #[doc = "PRS ch 21 triggers scan sequence."]
    Prsch21 = 0x15,
    #[doc = "PRS ch 22 triggers scan sequence."]
    Prsch22 = 0x16,
    #[doc = "PRS ch 23 triggers scan sequence."]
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
impl ScanctrlxPrssel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ScanctrlxPrssel {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ScanctrlxPrssel {
    #[inline(always)]
    fn from(val: u8) -> ScanctrlxPrssel {
        ScanctrlxPrssel::from_bits(val)
    }
}
impl From<ScanctrlxPrssel> for u8 {
    #[inline(always)]
    fn from(val: ScanctrlxPrssel) -> u8 {
        ScanctrlxPrssel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ScanctrlxVrefsel {
    #[doc = "Internal 0.83V Bandgap reference."]
    Vbgr = 0x0,
    #[doc = "Scaled AVDD: AVDD*(the VREF attenuation factor)."]
    Vddxwatt = 0x01,
    #[doc = "Scaled singled ended external Vref: ADCn_EXTP*(the VREF attenuation factor)."]
    Vrefpwatt = 0x02,
    #[doc = "Raw single ended external Vref: ADCn_EXTP."]
    Vrefp = 0x03,
    _RESERVED_4 = 0x04,
    #[doc = "Scaled differential external Vref from : (ADCn_EXTP-ADCn_EXTN)*(the VREF attenuation factor)."]
    Vrefpnwatt = 0x05,
    #[doc = "Raw differential external Vref from : (ADCn_EXTP-ADCn_EXTN)."]
    Vrefpn = 0x06,
    #[doc = "Internal Bandgap reference at low setting 0.78V."]
    Vbgrlow = 0x07,
}
impl ScanctrlxVrefsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ScanctrlxVrefsel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ScanctrlxVrefsel {
    #[inline(always)]
    fn from(val: u8) -> ScanctrlxVrefsel {
        ScanctrlxVrefsel::from_bits(val)
    }
}
impl From<ScanctrlxVrefsel> for u8 {
    #[inline(always)]
    fn from(val: ScanctrlxVrefsel) -> u8 {
        ScanctrlxVrefsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SinglectrlxPrssel {
    #[doc = "PRS ch 0 triggers single channel."]
    Prsch0 = 0x0,
    #[doc = "PRS ch 1 triggers single channel."]
    Prsch1 = 0x01,
    #[doc = "PRS ch 2 triggers single channel."]
    Prsch2 = 0x02,
    #[doc = "PRS ch 3 triggers single channel."]
    Prsch3 = 0x03,
    #[doc = "PRS ch 4 triggers single channel."]
    Prsch4 = 0x04,
    #[doc = "PRS ch 5 triggers single channel."]
    Prsch5 = 0x05,
    #[doc = "PRS ch 6 triggers single channel."]
    Prsch6 = 0x06,
    #[doc = "PRS ch 7 triggers single channel."]
    Prsch7 = 0x07,
    #[doc = "PRS ch 8 triggers single channel."]
    Prsch8 = 0x08,
    #[doc = "PRS ch 9 triggers single channel."]
    Prsch9 = 0x09,
    #[doc = "PRS ch 10 triggers single channel."]
    Prsch10 = 0x0a,
    #[doc = "PRS ch 11 triggers single channel."]
    Prsch11 = 0x0b,
    #[doc = "PRS ch 12 triggers single channel."]
    Prsch12 = 0x0c,
    #[doc = "PRS ch 13 triggers single channel."]
    Prsch13 = 0x0d,
    #[doc = "PRS ch 14 triggers single channel."]
    Prsch14 = 0x0e,
    #[doc = "PRS ch 15 triggers single channel."]
    Prsch15 = 0x0f,
    #[doc = "PRS ch 16 triggers single channel."]
    Prsch16 = 0x10,
    #[doc = "PRS ch 17 triggers single channel."]
    Prsch17 = 0x11,
    #[doc = "PRS ch 18 triggers single channel."]
    Prsch18 = 0x12,
    #[doc = "PRS ch 19 triggers single channel."]
    Prsch19 = 0x13,
    #[doc = "PRS ch 20 triggers single channel."]
    Prsch20 = 0x14,
    #[doc = "PRS ch 21 triggers single channel."]
    Prsch21 = 0x15,
    #[doc = "PRS ch 22 triggers single channel."]
    Prsch22 = 0x16,
    #[doc = "PRS ch 23 triggers single channel."]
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
impl SinglectrlxPrssel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SinglectrlxPrssel {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SinglectrlxPrssel {
    #[inline(always)]
    fn from(val: u8) -> SinglectrlxPrssel {
        SinglectrlxPrssel::from_bits(val)
    }
}
impl From<SinglectrlxPrssel> for u8 {
    #[inline(always)]
    fn from(val: SinglectrlxPrssel) -> u8 {
        SinglectrlxPrssel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum SinglectrlxVrefsel {
    #[doc = "Internal 0.83V Bandgap reference."]
    Vbgr = 0x0,
    #[doc = "Scaled AVDD: AVDD*(the VREF attenuation factor)."]
    Vddxwatt = 0x01,
    #[doc = "Scaled singled ended external Vref: ADCn_EXTP*(the VREF attenuation factor)."]
    Vrefpwatt = 0x02,
    #[doc = "Raw single ended external Vref: ADCn_EXTP."]
    Vrefp = 0x03,
    #[doc = "Special mode used to generate ENTROPY."]
    Ventropy = 0x04,
    #[doc = "Scaled differential external Vref from : (ADCn_EXTP-ADCn_EXTN)*(the VREF attenuation factor)."]
    Vrefpnwatt = 0x05,
    #[doc = "Raw differential external Vref from : (ADCn_EXTP-ADCn_EXTN)."]
    Vrefpn = 0x06,
    #[doc = "Internal Bandgap reference at low setting 0.78V."]
    Vbgrlow = 0x07,
}
impl SinglectrlxVrefsel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> SinglectrlxVrefsel {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for SinglectrlxVrefsel {
    #[inline(always)]
    fn from(val: u8) -> SinglectrlxVrefsel {
        SinglectrlxVrefsel::from_bits(val)
    }
}
impl From<SinglectrlxVrefsel> for u8 {
    #[inline(always)]
    fn from(val: SinglectrlxVrefsel) -> u8 {
        SinglectrlxVrefsel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Warmupmode {
    #[doc = "ADC is shut down after each conversion. 5us warmup time is used before each conversion."]
    Normal = 0x0,
    #[doc = "ADC is kept in standby mode between conversions. 1us warmup time is used before each conversion."]
    Keepinstandby = 0x01,
    #[doc = "ADC is kept in slow acquisition mode between conversions. 1us warmup time is used before each conversion."]
    Keepinslowacc = 0x02,
    #[doc = "ADC is kept on after conversions, allowing for continuous conversion."]
    Keepadcwarm = 0x03,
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
