#[doc = "Calibration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cal(pub u32);
impl Cal {
    #[doc = "Input Buffer Offset Calibration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn offsettrim(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x07;
        val as u8
    }
    #[doc = "Input Buffer Offset Calibration Value."]
    #[inline(always)]
    pub const fn set_offsettrim(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
    }
    #[doc = "Gain Error Trim Value."]
    #[must_use]
    #[inline(always)]
    pub const fn gainerrtrim(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x3f;
        val as u8
    }
    #[doc = "Gain Error Trim Value."]
    #[inline(always)]
    pub const fn set_gainerrtrim(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
    }
    #[doc = "Gain Error Trim Value for CH1."]
    #[must_use]
    #[inline(always)]
    pub const fn gainerrtrimch1(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "Gain Error Trim Value for CH1."]
    #[inline(always)]
    pub const fn set_gainerrtrimch1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
}
impl Default for Cal {
    #[inline(always)]
    fn default() -> Cal {
        Cal(0)
    }
}
impl core::fmt::Debug for Cal {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cal")
            .field("offsettrim", &self.offsettrim())
            .field("gainerrtrim", &self.gainerrtrim())
            .field("gainerrtrimch1", &self.gainerrtrimch1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cal {{ offsettrim: {=u8:?}, gainerrtrim: {=u8:?}, gainerrtrimch1: {=u8:?} }}",
            self.offsettrim(),
            self.gainerrtrim(),
            self.gainerrtrimch1()
        )
    }
}
#[doc = "Channel 0 Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChCtrl(pub u32);
impl ChCtrl {
    #[doc = "Conversion Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn convmode(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Conversion Mode."]
    #[inline(always)]
    pub const fn set_convmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Channel 0 Trigger Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn trigmode(&self) -> super::vals::ChCtrlTrigmode {
        let val = (self.0 >> 4usize) & 0x07;
        super::vals::ChCtrlTrigmode::from_bits(val as u8)
    }
    #[doc = "Channel 0 Trigger Mode."]
    #[inline(always)]
    pub const fn set_trigmode(&mut self, val: super::vals::ChCtrlTrigmode) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
    }
    #[doc = "Channel 0 PRS Asynchronous Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn prsasync(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 PRS Asynchronous Enable."]
    #[inline(always)]
    pub const fn set_prsasync(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Channel 0 PRS Trigger Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prssel(&self) -> super::vals::ChCtrlPrssel {
        let val = (self.0 >> 12usize) & 0x0f;
        super::vals::ChCtrlPrssel::from_bits(val as u8)
    }
    #[doc = "Channel 0 PRS Trigger Select."]
    #[inline(always)]
    pub const fn set_prssel(&mut self, val: super::vals::ChCtrlPrssel) {
        self.0 = (self.0 & !(0x0f << 12usize)) | (((val.to_bits() as u32) & 0x0f) << 12usize);
    }
}
impl Default for ChCtrl {
    #[inline(always)]
    fn default() -> ChCtrl {
        ChCtrl(0)
    }
}
impl core::fmt::Debug for ChCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChCtrl")
            .field("convmode", &self.convmode())
            .field("trigmode", &self.trigmode())
            .field("prsasync", &self.prsasync())
            .field("prssel", &self.prssel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChCtrl {{ convmode: {=bool:?}, trigmode: {:?}, prsasync: {=bool:?}, prssel: {:?} }}",
            self.convmode(),
            self.trigmode(),
            self.prsasync(),
            self.prssel()
        )
    }
}
#[doc = "Channel 0 Data Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChData(pub u32);
impl ChData {
    #[doc = "Channel 0 Data."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "Channel 0 Data."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
}
impl Default for ChData {
    #[inline(always)]
    fn default() -> ChData {
        ChData(0)
    }
}
impl core::fmt::Debug for ChData {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChData")
            .field("data", &self.data())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChData {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ChData {{ data: {=u16:?} }}", self.data())
    }
}
#[doc = "Command Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd(pub u32);
impl Cmd {
    #[doc = "DAC Channel 0 Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_en(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 2usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "DAC Channel 0 Enable."]
    #[inline(always)]
    pub const fn set_ch_en(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 2usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "DAC Channel 0 Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_dis(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 1usize + n * 2usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "DAC Channel 0 Disable."]
    #[inline(always)]
    pub const fn set_ch_dis(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 1usize + n * 2usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_en(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 16usize + n * 2usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Enable."]
    #[inline(always)]
    pub const fn set_opa_en(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 16usize + n * 2usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_dis(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 17usize + n * 2usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Disable."]
    #[inline(always)]
    pub const fn set_opa_dis(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 17usize + n * 2usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Cmd {
    #[inline(always)]
    fn default() -> Cmd {
        Cmd(0)
    }
}
impl core::fmt::Debug for Cmd {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cmd")
            .field("ch_en[0]", &self.ch_en(0usize))
            .field("ch_en[1]", &self.ch_en(1usize))
            .field("ch_dis[0]", &self.ch_dis(0usize))
            .field("ch_dis[1]", &self.ch_dis(1usize))
            .field("opa_en[0]", &self.opa_en(0usize))
            .field("opa_en[1]", &self.opa_en(1usize))
            .field("opa_en[2]", &self.opa_en(2usize))
            .field("opa_en[3]", &self.opa_en(3usize))
            .field("opa_dis[0]", &self.opa_dis(0usize))
            .field("opa_dis[1]", &self.opa_dis(1usize))
            .field("opa_dis[2]", &self.opa_dis(2usize))
            .field("opa_dis[3]", &self.opa_dis(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cmd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cmd {{ ch_en[0]: {=bool:?}, ch_en[1]: {=bool:?}, ch_dis[0]: {=bool:?}, ch_dis[1]: {=bool:?}, opa_en[0]: {=bool:?}, opa_en[1]: {=bool:?}, opa_en[2]: {=bool:?}, opa_en[3]: {=bool:?}, opa_dis[0]: {=bool:?}, opa_dis[1]: {=bool:?}, opa_dis[2]: {=bool:?}, opa_dis[3]: {=bool:?} }}",
            self.ch_en(0usize),
            self.ch_en(1usize),
            self.ch_dis(0usize),
            self.ch_dis(1usize),
            self.opa_en(0usize),
            self.opa_en(1usize),
            self.opa_en(2usize),
            self.opa_en(3usize),
            self.opa_dis(0usize),
            self.opa_dis(1usize),
            self.opa_dis(2usize),
            self.opa_dis(3usize)
        )
    }
}
#[doc = "Combined Data Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Combdata(pub u32);
impl Combdata {
    #[doc = "Channel 0 Data."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_data(&self, n: usize) -> u16 {
        assert!(n < 2usize);
        let offs = 0usize + n * 16usize;
        let val = (self.0 >> offs) & 0x0fff;
        val as u16
    }
    #[doc = "Channel 0 Data."]
    #[inline(always)]
    pub const fn set_ch_data(&mut self, n: usize, val: u16) {
        assert!(n < 2usize);
        let offs = 0usize + n * 16usize;
        self.0 = (self.0 & !(0x0fff << offs)) | (((val as u32) & 0x0fff) << offs);
    }
}
impl Default for Combdata {
    #[inline(always)]
    fn default() -> Combdata {
        Combdata(0)
    }
}
impl core::fmt::Debug for Combdata {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Combdata")
            .field("ch_data[0]", &self.ch_data(0usize))
            .field("ch_data[1]", &self.ch_data(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Combdata {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Combdata {{ ch_data[0]: {=u16:?}, ch_data[1]: {=u16:?} }}",
            self.ch_data(0usize),
            self.ch_data(1usize)
        )
    }
}
#[doc = "Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Differential Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn diff(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Differential Mode."]
    #[inline(always)]
    pub const fn set_diff(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Sine Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn sinemode(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Sine Mode."]
    #[inline(always)]
    pub const fn set_sinemode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "PRS Controlled Output Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn outenprs(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "PRS Controlled Output Enable."]
    #[inline(always)]
    pub const fn set_outenprs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Channel 0 Start Reset Prescaler."]
    #[must_use]
    #[inline(always)]
    pub const fn ch0prescrst(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Start Reset Prescaler."]
    #[inline(always)]
    pub const fn set_ch0prescrst(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Reference Selection."]
    #[must_use]
    #[inline(always)]
    pub const fn refsel(&self) -> super::vals::Refsel {
        let val = (self.0 >> 8usize) & 0x07;
        super::vals::Refsel::from_bits(val as u8)
    }
    #[doc = "Reference Selection."]
    #[inline(always)]
    pub const fn set_refsel(&mut self, val: super::vals::Refsel) {
        self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
    }
    #[doc = "Prescaler Setting for DAC Clock."]
    #[must_use]
    #[inline(always)]
    pub const fn presc(&self) -> super::vals::Presc {
        let val = (self.0 >> 16usize) & 0x7f;
        super::vals::Presc::from_bits(val as u8)
    }
    #[doc = "Prescaler Setting for DAC Clock."]
    #[inline(always)]
    pub const fn set_presc(&mut self, val: super::vals::Presc) {
        self.0 = (self.0 & !(0x7f << 16usize)) | (((val.to_bits() as u32) & 0x7f) << 16usize);
    }
    #[doc = "Refresh Period."]
    #[must_use]
    #[inline(always)]
    pub const fn refreshperiod(&self) -> super::vals::Refreshperiod {
        let val = (self.0 >> 24usize) & 0x03;
        super::vals::Refreshperiod::from_bits(val as u8)
    }
    #[doc = "Refresh Period."]
    #[inline(always)]
    pub const fn set_refreshperiod(&mut self, val: super::vals::Refreshperiod) {
        self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
    }
    #[doc = "Warm-up Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn warmupmode(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Warm-up Mode."]
    #[inline(always)]
    pub const fn set_warmupmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Clock Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dacclkmode(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Mode."]
    #[inline(always)]
    pub const fn set_dacclkmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
    }
}
impl Default for Ctrl {
    #[inline(always)]
    fn default() -> Ctrl {
        Ctrl(0)
    }
}
impl core::fmt::Debug for Ctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ctrl")
            .field("diff", &self.diff())
            .field("sinemode", &self.sinemode())
            .field("outenprs", &self.outenprs())
            .field("ch0prescrst", &self.ch0prescrst())
            .field("refsel", &self.refsel())
            .field("presc", &self.presc())
            .field("refreshperiod", &self.refreshperiod())
            .field("warmupmode", &self.warmupmode())
            .field("dacclkmode", &self.dacclkmode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ diff: {=bool:?}, sinemode: {=bool:?}, outenprs: {=bool:?}, ch0prescrst: {=bool:?}, refsel: {:?}, presc: {:?}, refreshperiod: {:?}, warmupmode: {=bool:?}, dacclkmode: {=bool:?} }}",
            self.diff(),
            self.sinemode(),
            self.outenprs(),
            self.ch0prescrst(),
            self.refsel(),
            self.presc(),
            self.refreshperiod(),
            self.warmupmode(),
            self.dacclkmode()
        )
    }
}
#[doc = "Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ien(pub u32);
impl Ien {
    #[doc = "CH0CD Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_cd(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0CD Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ch_cd(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "CH0OF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_of(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0OF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ch_of(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "CH0UF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_uf(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0UF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ch_uf(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "CH0BL Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_bl(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0BL Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ch_bl(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "EM23ERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn em23err(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "EM23ERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_em23err(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "OPA0APORTCONFLICT Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_aportconflict(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0APORTCONFLICT Interrupt Enable."]
    #[inline(always)]
    pub const fn set_opa_aportconflict(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0PRSTIMEDERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_prstimederr(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0PRSTIMEDERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_opa_prstimederr(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0OUTVALID Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_outvalid(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0OUTVALID Interrupt Enable."]
    #[inline(always)]
    pub const fn set_opa_outvalid(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ien {
    #[inline(always)]
    fn default() -> Ien {
        Ien(0)
    }
}
impl core::fmt::Debug for Ien {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ien")
            .field("ch_cd[0]", &self.ch_cd(0usize))
            .field("ch_cd[1]", &self.ch_cd(1usize))
            .field("ch_of[0]", &self.ch_of(0usize))
            .field("ch_of[1]", &self.ch_of(1usize))
            .field("ch_uf[0]", &self.ch_uf(0usize))
            .field("ch_uf[1]", &self.ch_uf(1usize))
            .field("ch_bl[0]", &self.ch_bl(0usize))
            .field("ch_bl[1]", &self.ch_bl(1usize))
            .field("em23err", &self.em23err())
            .field("opa_aportconflict[0]", &self.opa_aportconflict(0usize))
            .field("opa_aportconflict[1]", &self.opa_aportconflict(1usize))
            .field("opa_aportconflict[2]", &self.opa_aportconflict(2usize))
            .field("opa_aportconflict[3]", &self.opa_aportconflict(3usize))
            .field("opa_prstimederr[0]", &self.opa_prstimederr(0usize))
            .field("opa_prstimederr[1]", &self.opa_prstimederr(1usize))
            .field("opa_prstimederr[2]", &self.opa_prstimederr(2usize))
            .field("opa_prstimederr[3]", &self.opa_prstimederr(3usize))
            .field("opa_outvalid[0]", &self.opa_outvalid(0usize))
            .field("opa_outvalid[1]", &self.opa_outvalid(1usize))
            .field("opa_outvalid[2]", &self.opa_outvalid(2usize))
            .field("opa_outvalid[3]", &self.opa_outvalid(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ien {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ien {{ ch_cd[0]: {=bool:?}, ch_cd[1]: {=bool:?}, ch_of[0]: {=bool:?}, ch_of[1]: {=bool:?}, ch_uf[0]: {=bool:?}, ch_uf[1]: {=bool:?}, ch_bl[0]: {=bool:?}, ch_bl[1]: {=bool:?}, em23err: {=bool:?}, opa_aportconflict[0]: {=bool:?}, opa_aportconflict[1]: {=bool:?}, opa_aportconflict[2]: {=bool:?}, opa_aportconflict[3]: {=bool:?}, opa_prstimederr[0]: {=bool:?}, opa_prstimederr[1]: {=bool:?}, opa_prstimederr[2]: {=bool:?}, opa_prstimederr[3]: {=bool:?}, opa_outvalid[0]: {=bool:?}, opa_outvalid[1]: {=bool:?}, opa_outvalid[2]: {=bool:?}, opa_outvalid[3]: {=bool:?} }}",
            self.ch_cd(0usize),
            self.ch_cd(1usize),
            self.ch_of(0usize),
            self.ch_of(1usize),
            self.ch_uf(0usize),
            self.ch_uf(1usize),
            self.ch_bl(0usize),
            self.ch_bl(1usize),
            self.em23err(),
            self.opa_aportconflict(0usize),
            self.opa_aportconflict(1usize),
            self.opa_aportconflict(2usize),
            self.opa_aportconflict(3usize),
            self.opa_prstimederr(0usize),
            self.opa_prstimederr(1usize),
            self.opa_prstimederr(2usize),
            self.opa_prstimederr(3usize),
            self.opa_outvalid(0usize),
            self.opa_outvalid(1usize),
            self.opa_outvalid(2usize),
            self.opa_outvalid(3usize)
        )
    }
}
#[doc = "Interrupt Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct If(pub u32);
impl If {
    #[doc = "Channel 0 Conversion Done Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_cd(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Conversion Done Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch_cd(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Channel 0 Data Overflow Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_of(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Data Overflow Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch_of(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Channel 0 Data Underflow Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_uf(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Data Underflow Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch_uf(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Channel 0 Buffer Level Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_bl(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Buffer Level Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch_bl(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "EM2/3 Entry Error Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn em23err(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "EM2/3 Entry Error Flag."]
    #[inline(always)]
    pub const fn set_em23err(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "OPA0 Bus Conflict Output Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_aportconflict(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Bus Conflict Output Interrupt Flag."]
    #[inline(always)]
    pub const fn set_opa_aportconflict(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 PRS Trigger Mode Error Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_prstimederr(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 PRS Trigger Mode Error Interrupt Flag."]
    #[inline(always)]
    pub const fn set_opa_prstimederr(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 Output Valid Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_outvalid(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Output Valid Interrupt Flag."]
    #[inline(always)]
    pub const fn set_opa_outvalid(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for If {
    #[inline(always)]
    fn default() -> If {
        If(0)
    }
}
impl core::fmt::Debug for If {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("If")
            .field("ch_cd[0]", &self.ch_cd(0usize))
            .field("ch_cd[1]", &self.ch_cd(1usize))
            .field("ch_of[0]", &self.ch_of(0usize))
            .field("ch_of[1]", &self.ch_of(1usize))
            .field("ch_uf[0]", &self.ch_uf(0usize))
            .field("ch_uf[1]", &self.ch_uf(1usize))
            .field("ch_bl[0]", &self.ch_bl(0usize))
            .field("ch_bl[1]", &self.ch_bl(1usize))
            .field("em23err", &self.em23err())
            .field("opa_aportconflict[0]", &self.opa_aportconflict(0usize))
            .field("opa_aportconflict[1]", &self.opa_aportconflict(1usize))
            .field("opa_aportconflict[2]", &self.opa_aportconflict(2usize))
            .field("opa_aportconflict[3]", &self.opa_aportconflict(3usize))
            .field("opa_prstimederr[0]", &self.opa_prstimederr(0usize))
            .field("opa_prstimederr[1]", &self.opa_prstimederr(1usize))
            .field("opa_prstimederr[2]", &self.opa_prstimederr(2usize))
            .field("opa_prstimederr[3]", &self.opa_prstimederr(3usize))
            .field("opa_outvalid[0]", &self.opa_outvalid(0usize))
            .field("opa_outvalid[1]", &self.opa_outvalid(1usize))
            .field("opa_outvalid[2]", &self.opa_outvalid(2usize))
            .field("opa_outvalid[3]", &self.opa_outvalid(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for If {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "If {{ ch_cd[0]: {=bool:?}, ch_cd[1]: {=bool:?}, ch_of[0]: {=bool:?}, ch_of[1]: {=bool:?}, ch_uf[0]: {=bool:?}, ch_uf[1]: {=bool:?}, ch_bl[0]: {=bool:?}, ch_bl[1]: {=bool:?}, em23err: {=bool:?}, opa_aportconflict[0]: {=bool:?}, opa_aportconflict[1]: {=bool:?}, opa_aportconflict[2]: {=bool:?}, opa_aportconflict[3]: {=bool:?}, opa_prstimederr[0]: {=bool:?}, opa_prstimederr[1]: {=bool:?}, opa_prstimederr[2]: {=bool:?}, opa_prstimederr[3]: {=bool:?}, opa_outvalid[0]: {=bool:?}, opa_outvalid[1]: {=bool:?}, opa_outvalid[2]: {=bool:?}, opa_outvalid[3]: {=bool:?} }}",
            self.ch_cd(0usize),
            self.ch_cd(1usize),
            self.ch_of(0usize),
            self.ch_of(1usize),
            self.ch_uf(0usize),
            self.ch_uf(1usize),
            self.ch_bl(0usize),
            self.ch_bl(1usize),
            self.em23err(),
            self.opa_aportconflict(0usize),
            self.opa_aportconflict(1usize),
            self.opa_aportconflict(2usize),
            self.opa_aportconflict(3usize),
            self.opa_prstimederr(0usize),
            self.opa_prstimederr(1usize),
            self.opa_prstimederr(2usize),
            self.opa_prstimederr(3usize),
            self.opa_outvalid(0usize),
            self.opa_outvalid(1usize),
            self.opa_outvalid(2usize),
            self.opa_outvalid(3usize)
        )
    }
}
#[doc = "Interrupt Flag Set Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ifs(pub u32);
impl Ifs {
    #[doc = "Set CH0CD Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_cd(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set CH0CD Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch_cd(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set CH0OF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_of(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set CH0OF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch_of(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set CH0UF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_uf(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set CH0UF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch_uf(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set EM23ERR Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn em23err(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Set EM23ERR Interrupt Flag."]
    #[inline(always)]
    pub const fn set_em23err(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Set OPA0APORTCONFLICT Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_aportconflict(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set OPA0APORTCONFLICT Interrupt Flag."]
    #[inline(always)]
    pub const fn set_opa_aportconflict(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set OPA0PRSTIMEDERR Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_prstimederr(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set OPA0PRSTIMEDERR Interrupt Flag."]
    #[inline(always)]
    pub const fn set_opa_prstimederr(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set OPA0OUTVALID Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_outvalid(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set OPA0OUTVALID Interrupt Flag."]
    #[inline(always)]
    pub const fn set_opa_outvalid(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Ifs {
    #[inline(always)]
    fn default() -> Ifs {
        Ifs(0)
    }
}
impl core::fmt::Debug for Ifs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ifs")
            .field("ch_cd[0]", &self.ch_cd(0usize))
            .field("ch_cd[1]", &self.ch_cd(1usize))
            .field("ch_of[0]", &self.ch_of(0usize))
            .field("ch_of[1]", &self.ch_of(1usize))
            .field("ch_uf[0]", &self.ch_uf(0usize))
            .field("ch_uf[1]", &self.ch_uf(1usize))
            .field("em23err", &self.em23err())
            .field("opa_aportconflict[0]", &self.opa_aportconflict(0usize))
            .field("opa_aportconflict[1]", &self.opa_aportconflict(1usize))
            .field("opa_aportconflict[2]", &self.opa_aportconflict(2usize))
            .field("opa_aportconflict[3]", &self.opa_aportconflict(3usize))
            .field("opa_prstimederr[0]", &self.opa_prstimederr(0usize))
            .field("opa_prstimederr[1]", &self.opa_prstimederr(1usize))
            .field("opa_prstimederr[2]", &self.opa_prstimederr(2usize))
            .field("opa_prstimederr[3]", &self.opa_prstimederr(3usize))
            .field("opa_outvalid[0]", &self.opa_outvalid(0usize))
            .field("opa_outvalid[1]", &self.opa_outvalid(1usize))
            .field("opa_outvalid[2]", &self.opa_outvalid(2usize))
            .field("opa_outvalid[3]", &self.opa_outvalid(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ifs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ifs {{ ch_cd[0]: {=bool:?}, ch_cd[1]: {=bool:?}, ch_of[0]: {=bool:?}, ch_of[1]: {=bool:?}, ch_uf[0]: {=bool:?}, ch_uf[1]: {=bool:?}, em23err: {=bool:?}, opa_aportconflict[0]: {=bool:?}, opa_aportconflict[1]: {=bool:?}, opa_aportconflict[2]: {=bool:?}, opa_aportconflict[3]: {=bool:?}, opa_prstimederr[0]: {=bool:?}, opa_prstimederr[1]: {=bool:?}, opa_prstimederr[2]: {=bool:?}, opa_prstimederr[3]: {=bool:?}, opa_outvalid[0]: {=bool:?}, opa_outvalid[1]: {=bool:?}, opa_outvalid[2]: {=bool:?}, opa_outvalid[3]: {=bool:?} }}",
            self.ch_cd(0usize),
            self.ch_cd(1usize),
            self.ch_of(0usize),
            self.ch_of(1usize),
            self.ch_uf(0usize),
            self.ch_uf(1usize),
            self.em23err(),
            self.opa_aportconflict(0usize),
            self.opa_aportconflict(1usize),
            self.opa_aportconflict(2usize),
            self.opa_aportconflict(3usize),
            self.opa_prstimederr(0usize),
            self.opa_prstimederr(1usize),
            self.opa_prstimederr(2usize),
            self.opa_prstimederr(3usize),
            self.opa_outvalid(0usize),
            self.opa_outvalid(1usize),
            self.opa_outvalid(2usize),
            self.opa_outvalid(3usize)
        )
    }
}
#[doc = "Operational Amplifier APORT Conflict Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OpaAportconflict(pub u32);
impl OpaAportconflict {
    #[doc = "1 If the Bus Connected to APORT1X is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport1xconflict(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT1X is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport1xconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "1 If the Bus Connected to APORT1X is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport1yconflict(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT1X is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport1yconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "1 If the Bus Connected to APORT2X is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport2xconflict(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT2X is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport2xconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "1 If the Bus Connected to APORT2Y is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport2yconflict(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT2Y is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport2yconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "1 If the Bus Connected to APORT3X is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport3xconflict(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT3X is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport3xconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "1 If the Bus Connected to APORT3Y is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport3yconflict(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT3Y is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport3yconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "1 If the Bus Connected to APORT4X is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport4xconflict(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT4X is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport4xconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "1 If the Bus Connected to APORT4Y is in Conflict With Another Peripheral."]
    #[must_use]
    #[inline(always)]
    pub const fn aport4yconflict(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT4Y is in Conflict With Another Peripheral."]
    #[inline(always)]
    pub const fn set_aport4yconflict(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
}
impl Default for OpaAportconflict {
    #[inline(always)]
    fn default() -> OpaAportconflict {
        OpaAportconflict(0)
    }
}
impl core::fmt::Debug for OpaAportconflict {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OpaAportconflict")
            .field("aport1xconflict", &self.aport1xconflict())
            .field("aport1yconflict", &self.aport1yconflict())
            .field("aport2xconflict", &self.aport2xconflict())
            .field("aport2yconflict", &self.aport2yconflict())
            .field("aport3xconflict", &self.aport3xconflict())
            .field("aport3yconflict", &self.aport3yconflict())
            .field("aport4xconflict", &self.aport4xconflict())
            .field("aport4yconflict", &self.aport4yconflict())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OpaAportconflict {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "OpaAportconflict {{ aport1xconflict: {=bool:?}, aport1yconflict: {=bool:?}, aport2xconflict: {=bool:?}, aport2yconflict: {=bool:?}, aport3xconflict: {=bool:?}, aport3yconflict: {=bool:?}, aport4xconflict: {=bool:?}, aport4yconflict: {=bool:?} }}",
            self.aport1xconflict(),
            self.aport1yconflict(),
            self.aport2xconflict(),
            self.aport2yconflict(),
            self.aport3xconflict(),
            self.aport3yconflict(),
            self.aport4xconflict(),
            self.aport4yconflict()
        )
    }
}
#[doc = "Operational Amplifier APORT Request Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OpaAportreq(pub u32);
impl OpaAportreq {
    #[doc = "1 If the Bus Connected to APORT2X is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport1xreq(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT2X is Requested."]
    #[inline(always)]
    pub const fn set_aport1xreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "1 If the Bus Connected to APORT1X is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport1yreq(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT1X is Requested."]
    #[inline(always)]
    pub const fn set_aport1yreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "1 If the Bus Connected to APORT2X is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport2xreq(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT2X is Requested."]
    #[inline(always)]
    pub const fn set_aport2xreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "1 If the Bus Connected to APORT2Y is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport2yreq(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT2Y is Requested."]
    #[inline(always)]
    pub const fn set_aport2yreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "1 If the Bus Connected to APORT3X is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport3xreq(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT3X is Requested."]
    #[inline(always)]
    pub const fn set_aport3xreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "1 If the Bus Connected to APORT3Y is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport3yreq(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT3Y is Requested."]
    #[inline(always)]
    pub const fn set_aport3yreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "1 If the Bus Connected to APORT4X is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport4xreq(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT4X is Requested."]
    #[inline(always)]
    pub const fn set_aport4xreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "1 If the Bus Connected to APORT4Y is Requested."]
    #[must_use]
    #[inline(always)]
    pub const fn aport4yreq(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "1 If the Bus Connected to APORT4Y is Requested."]
    #[inline(always)]
    pub const fn set_aport4yreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
}
impl Default for OpaAportreq {
    #[inline(always)]
    fn default() -> OpaAportreq {
        OpaAportreq(0)
    }
}
impl core::fmt::Debug for OpaAportreq {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OpaAportreq")
            .field("aport1xreq", &self.aport1xreq())
            .field("aport1yreq", &self.aport1yreq())
            .field("aport2xreq", &self.aport2xreq())
            .field("aport2yreq", &self.aport2yreq())
            .field("aport3xreq", &self.aport3xreq())
            .field("aport3yreq", &self.aport3yreq())
            .field("aport4xreq", &self.aport4xreq())
            .field("aport4yreq", &self.aport4yreq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OpaAportreq {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "OpaAportreq {{ aport1xreq: {=bool:?}, aport1yreq: {=bool:?}, aport2xreq: {=bool:?}, aport2yreq: {=bool:?}, aport3xreq: {=bool:?}, aport3yreq: {=bool:?}, aport4xreq: {=bool:?}, aport4yreq: {=bool:?} }}",
            self.aport1xreq(),
            self.aport1yreq(),
            self.aport2xreq(),
            self.aport2yreq(),
            self.aport3xreq(),
            self.aport3yreq(),
            self.aport4xreq(),
            self.aport4yreq()
        )
    }
}
#[doc = "Operational Amplifier Calibration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OpaCal(pub u32);
impl OpaCal {
    #[doc = "Compensation Cap Cm1 Trim Value."]
    #[must_use]
    #[inline(always)]
    pub const fn cm1(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Compensation Cap Cm1 Trim Value."]
    #[inline(always)]
    pub const fn set_cm1(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Compensation Cap Cm2 Trim Value."]
    #[must_use]
    #[inline(always)]
    pub const fn cm2(&self) -> u8 {
        let val = (self.0 >> 5usize) & 0x0f;
        val as u8
    }
    #[doc = "Compensation Cap Cm2 Trim Value."]
    #[inline(always)]
    pub const fn set_cm2(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 5usize)) | (((val as u32) & 0x0f) << 5usize);
    }
    #[doc = "Compensation Cap Cm3 Trim Value."]
    #[must_use]
    #[inline(always)]
    pub const fn cm3(&self) -> u8 {
        let val = (self.0 >> 10usize) & 0x03;
        val as u8
    }
    #[doc = "Compensation Cap Cm3 Trim Value."]
    #[inline(always)]
    pub const fn set_cm3(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 10usize)) | (((val as u32) & 0x03) << 10usize);
    }
    #[doc = "Gm Trim Value."]
    #[must_use]
    #[inline(always)]
    pub const fn gm(&self) -> u8 {
        let val = (self.0 >> 13usize) & 0x07;
        val as u8
    }
    #[doc = "Gm Trim Value."]
    #[inline(always)]
    pub const fn set_gm(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 13usize)) | (((val as u32) & 0x07) << 13usize);
    }
    #[doc = "Gm3 Trim Value."]
    #[must_use]
    #[inline(always)]
    pub const fn gm3(&self) -> u8 {
        let val = (self.0 >> 17usize) & 0x03;
        val as u8
    }
    #[doc = "Gm3 Trim Value."]
    #[inline(always)]
    pub const fn set_gm3(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 17usize)) | (((val as u32) & 0x03) << 17usize);
    }
    #[doc = "OPAx Non-Inverting Input Offset Configuration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn offsetp(&self) -> u8 {
        let val = (self.0 >> 20usize) & 0x1f;
        val as u8
    }
    #[doc = "OPAx Non-Inverting Input Offset Configuration Value."]
    #[inline(always)]
    pub const fn set_offsetp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 20usize)) | (((val as u32) & 0x1f) << 20usize);
    }
    #[doc = "OPAx Inverting Input Offset Configuration Value."]
    #[must_use]
    #[inline(always)]
    pub const fn offsetn(&self) -> u8 {
        let val = (self.0 >> 26usize) & 0x1f;
        val as u8
    }
    #[doc = "OPAx Inverting Input Offset Configuration Value."]
    #[inline(always)]
    pub const fn set_offsetn(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 26usize)) | (((val as u32) & 0x1f) << 26usize);
    }
}
impl Default for OpaCal {
    #[inline(always)]
    fn default() -> OpaCal {
        OpaCal(0)
    }
}
impl core::fmt::Debug for OpaCal {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OpaCal")
            .field("cm1", &self.cm1())
            .field("cm2", &self.cm2())
            .field("cm3", &self.cm3())
            .field("gm", &self.gm())
            .field("gm3", &self.gm3())
            .field("offsetp", &self.offsetp())
            .field("offsetn", &self.offsetn())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OpaCal {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "OpaCal {{ cm1: {=u8:?}, cm2: {=u8:?}, cm3: {=u8:?}, gm: {=u8:?}, gm3: {=u8:?}, offsetp: {=u8:?}, offsetn: {=u8:?} }}",
            self.cm1(),
            self.cm2(),
            self.cm3(),
            self.gm(),
            self.gm3(),
            self.offsetp(),
            self.offsetn()
        )
    }
}
#[doc = "Operational Amplifier Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OpaCtrl(pub u32);
impl OpaCtrl {
    #[doc = "OPAx Operation Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn drivestrength(&self) -> super::vals::OpaCtrlDrivestrength {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::OpaCtrlDrivestrength::from_bits(val as u8)
    }
    #[doc = "OPAx Operation Mode."]
    #[inline(always)]
    pub const fn set_drivestrength(&mut self, val: super::vals::OpaCtrlDrivestrength) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "OPAx Unity Gain Bandwidth Scale."]
    #[must_use]
    #[inline(always)]
    pub const fn incbw(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx Unity Gain Bandwidth Scale."]
    #[inline(always)]
    pub const fn set_incbw(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "High Common Mode Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn hcmdis(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "High Common Mode Disable."]
    #[inline(always)]
    pub const fn set_hcmdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Scale OPAx Output Driving Strength."]
    #[must_use]
    #[inline(always)]
    pub const fn outscale(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Scale OPAx Output Driving Strength."]
    #[inline(always)]
    pub const fn set_outscale(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "OPAx PRS Trigger Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn prsen(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx PRS Trigger Enable."]
    #[inline(always)]
    pub const fn set_prsen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "OPAx PRS Trigger Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn prsmode(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx PRS Trigger Mode."]
    #[inline(always)]
    pub const fn set_prsmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "OPAx PRS Trigger Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prssel(&self) -> super::vals::OpaCtrlPrssel {
        let val = (self.0 >> 10usize) & 0x0f;
        super::vals::OpaCtrlPrssel::from_bits(val as u8)
    }
    #[doc = "OPAx PRS Trigger Select."]
    #[inline(always)]
    pub const fn set_prssel(&mut self, val: super::vals::OpaCtrlPrssel) {
        self.0 = (self.0 & !(0x0f << 10usize)) | (((val.to_bits() as u32) & 0x0f) << 10usize);
    }
    #[doc = "OPAx PRS Output Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prsoutmode(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx PRS Output Select."]
    #[inline(always)]
    pub const fn set_prsoutmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "APORT Bus Master Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn aportxmasterdis(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "APORT Bus Master Disable."]
    #[inline(always)]
    pub const fn set_aportxmasterdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "APORT Bus Master Disable."]
    #[must_use]
    #[inline(always)]
    pub const fn aportymasterdis(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "APORT Bus Master Disable."]
    #[inline(always)]
    pub const fn set_aportymasterdis(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
}
impl Default for OpaCtrl {
    #[inline(always)]
    fn default() -> OpaCtrl {
        OpaCtrl(0)
    }
}
impl core::fmt::Debug for OpaCtrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OpaCtrl")
            .field("drivestrength", &self.drivestrength())
            .field("incbw", &self.incbw())
            .field("hcmdis", &self.hcmdis())
            .field("outscale", &self.outscale())
            .field("prsen", &self.prsen())
            .field("prsmode", &self.prsmode())
            .field("prssel", &self.prssel())
            .field("prsoutmode", &self.prsoutmode())
            .field("aportxmasterdis", &self.aportxmasterdis())
            .field("aportymasterdis", &self.aportymasterdis())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OpaCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "OpaCtrl {{ drivestrength: {:?}, incbw: {=bool:?}, hcmdis: {=bool:?}, outscale: {=bool:?}, prsen: {=bool:?}, prsmode: {=bool:?}, prssel: {:?}, prsoutmode: {=bool:?}, aportxmasterdis: {=bool:?}, aportymasterdis: {=bool:?} }}",
            self.drivestrength(),
            self.incbw(),
            self.hcmdis(),
            self.outscale(),
            self.prsen(),
            self.prsmode(),
            self.prssel(),
            self.prsoutmode(),
            self.aportxmasterdis(),
            self.aportymasterdis()
        )
    }
}
#[doc = "Operational Amplifier Mux Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OpaMux(pub u32);
impl OpaMux {
    #[doc = "OPAx Non-inverting Input Mux."]
    #[must_use]
    #[inline(always)]
    pub const fn possel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "OPAx Non-inverting Input Mux."]
    #[inline(always)]
    pub const fn set_possel(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "OPAx Inverting Input Mux."]
    #[must_use]
    #[inline(always)]
    pub const fn negsel(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "OPAx Inverting Input Mux."]
    #[inline(always)]
    pub const fn set_negsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "OPAx Resistor Ladder Input Mux."]
    #[must_use]
    #[inline(always)]
    pub const fn resinmux(&self) -> super::vals::OpaMuxResinmux {
        let val = (self.0 >> 16usize) & 0x07;
        super::vals::OpaMuxResinmux::from_bits(val as u8)
    }
    #[doc = "OPAx Resistor Ladder Input Mux."]
    #[inline(always)]
    pub const fn set_resinmux(&mut self, val: super::vals::OpaMuxResinmux) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
    }
    #[doc = "OPAx Dedicated 3x Gain Resistor Ladder."]
    #[must_use]
    #[inline(always)]
    pub const fn gain3x(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx Dedicated 3x Gain Resistor Ladder."]
    #[inline(always)]
    pub const fn set_gain3x(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "OPAx Resistor Ladder Select."]
    #[must_use]
    #[inline(always)]
    pub const fn ressel(&self) -> super::vals::OpaMuxRessel {
        let val = (self.0 >> 24usize) & 0x07;
        super::vals::OpaMuxRessel::from_bits(val as u8)
    }
    #[doc = "OPAx Resistor Ladder Select."]
    #[inline(always)]
    pub const fn set_ressel(&mut self, val: super::vals::OpaMuxRessel) {
        self.0 = (self.0 & !(0x07 << 24usize)) | (((val.to_bits() as u32) & 0x07) << 24usize);
    }
}
impl Default for OpaMux {
    #[inline(always)]
    fn default() -> OpaMux {
        OpaMux(0)
    }
}
impl core::fmt::Debug for OpaMux {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OpaMux")
            .field("possel", &self.possel())
            .field("negsel", &self.negsel())
            .field("resinmux", &self.resinmux())
            .field("gain3x", &self.gain3x())
            .field("ressel", &self.ressel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OpaMux {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "OpaMux {{ possel: {=u8:?}, negsel: {=u8:?}, resinmux: {:?}, gain3x: {=bool:?}, ressel: {:?} }}",
            self.possel(),
            self.negsel(),
            self.resinmux(),
            self.gain3x(),
            self.ressel()
        )
    }
}
#[doc = "Operational Amplifier Output Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OpaOut(pub u32);
impl OpaOut {
    #[doc = "OPAx Main Output Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn mainouten(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx Main Output Enable."]
    #[inline(always)]
    pub const fn set_mainouten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "OPAx Alternative Output Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn altouten(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx Alternative Output Enable."]
    #[inline(always)]
    pub const fn set_altouten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "OPAx Aport Output Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn aportouten(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx Aport Output Enable."]
    #[inline(always)]
    pub const fn set_aportouten(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "OPAx Main and Alternative Output Short."]
    #[must_use]
    #[inline(always)]
    pub const fn short(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "OPAx Main and Alternative Output Short."]
    #[inline(always)]
    pub const fn set_short(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "OPAx Output Enable Value."]
    #[must_use]
    #[inline(always)]
    pub const fn altoutpaden(&self) -> super::vals::OpaOutAltoutpaden {
        let val = (self.0 >> 4usize) & 0x1f;
        super::vals::OpaOutAltoutpaden::from_bits(val as u8)
    }
    #[doc = "OPAx Output Enable Value."]
    #[inline(always)]
    pub const fn set_altoutpaden(&mut self, val: super::vals::OpaOutAltoutpaden) {
        self.0 = (self.0 & !(0x1f << 4usize)) | (((val.to_bits() as u32) & 0x1f) << 4usize);
    }
    #[doc = "OPAx APORT Output."]
    #[must_use]
    #[inline(always)]
    pub const fn aportoutsel(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0xff;
        val as u8
    }
    #[doc = "OPAx APORT Output."]
    #[inline(always)]
    pub const fn set_aportoutsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
    }
}
impl Default for OpaOut {
    #[inline(always)]
    fn default() -> OpaOut {
        OpaOut(0)
    }
}
impl core::fmt::Debug for OpaOut {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OpaOut")
            .field("mainouten", &self.mainouten())
            .field("altouten", &self.altouten())
            .field("aportouten", &self.aportouten())
            .field("short", &self.short())
            .field("altoutpaden", &self.altoutpaden())
            .field("aportoutsel", &self.aportoutsel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OpaOut {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "OpaOut {{ mainouten: {=bool:?}, altouten: {=bool:?}, aportouten: {=bool:?}, short: {=bool:?}, altoutpaden: {:?}, aportoutsel: {=u8:?} }}",
            self.mainouten(),
            self.altouten(),
            self.aportouten(),
            self.short(),
            self.altoutpaden(),
            self.aportoutsel()
        )
    }
}
#[doc = "Operational Amplifier Timer Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OpaTimer(pub u32);
impl OpaTimer {
    #[doc = "OPAx Startup Delay Count Value."]
    #[must_use]
    #[inline(always)]
    pub const fn startupdly(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "OPAx Startup Delay Count Value."]
    #[inline(always)]
    pub const fn set_startupdly(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
    #[doc = "OPAx Warmup Time Count Value."]
    #[must_use]
    #[inline(always)]
    pub const fn warmuptime(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x7f;
        val as u8
    }
    #[doc = "OPAx Warmup Time Count Value."]
    #[inline(always)]
    pub const fn set_warmuptime(&mut self, val: u8) {
        self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
    }
    #[doc = "OPAx Output Settling Timeout Value."]
    #[must_use]
    #[inline(always)]
    pub const fn settletime(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0x03ff;
        val as u16
    }
    #[doc = "OPAx Output Settling Timeout Value."]
    #[inline(always)]
    pub const fn set_settletime(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
    }
}
impl Default for OpaTimer {
    #[inline(always)]
    fn default() -> OpaTimer {
        OpaTimer(0)
    }
}
impl core::fmt::Debug for OpaTimer {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("OpaTimer")
            .field("startupdly", &self.startupdly())
            .field("warmuptime", &self.warmuptime())
            .field("settletime", &self.settletime())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for OpaTimer {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "OpaTimer {{ startupdly: {=u8:?}, warmuptime: {=u8:?}, settletime: {=u16:?} }}",
            self.startupdly(),
            self.warmuptime(),
            self.settletime()
        )
    }
}
#[doc = "Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status(pub u32);
impl Status {
    #[doc = "Channel 0 Enabled Status."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_ens(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Enabled Status."]
    #[inline(always)]
    pub const fn set_ch_ens(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Channel 0 Buffer Level."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_bl(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Buffer Level."]
    #[inline(always)]
    pub const fn set_ch_bl(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Channel 0 Warm."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_warm(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Channel 0 Warm."]
    #[inline(always)]
    pub const fn set_ch_warm(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 Bus Conflict Output."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_aportconflict(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Bus Conflict Output."]
    #[inline(always)]
    pub const fn set_opa_aportconflict(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 Enabled Status."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_ens(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Enabled Status."]
    #[inline(always)]
    pub const fn set_opa_ens(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 20usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 Warm Status."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_warm(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 24usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Warm Status."]
    #[inline(always)]
    pub const fn set_opa_warm(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 24usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "OPA0 Output Valid Status."]
    #[must_use]
    #[inline(always)]
    pub const fn opa_outvalid(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "OPA0 Output Valid Status."]
    #[inline(always)]
    pub const fn set_opa_outvalid(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Status {
    #[inline(always)]
    fn default() -> Status {
        Status(0)
    }
}
impl core::fmt::Debug for Status {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Status")
            .field("ch_ens[0]", &self.ch_ens(0usize))
            .field("ch_ens[1]", &self.ch_ens(1usize))
            .field("ch_bl[0]", &self.ch_bl(0usize))
            .field("ch_bl[1]", &self.ch_bl(1usize))
            .field("ch_warm[0]", &self.ch_warm(0usize))
            .field("ch_warm[1]", &self.ch_warm(1usize))
            .field("opa_aportconflict[0]", &self.opa_aportconflict(0usize))
            .field("opa_aportconflict[1]", &self.opa_aportconflict(1usize))
            .field("opa_aportconflict[2]", &self.opa_aportconflict(2usize))
            .field("opa_aportconflict[3]", &self.opa_aportconflict(3usize))
            .field("opa_ens[0]", &self.opa_ens(0usize))
            .field("opa_ens[1]", &self.opa_ens(1usize))
            .field("opa_ens[2]", &self.opa_ens(2usize))
            .field("opa_ens[3]", &self.opa_ens(3usize))
            .field("opa_warm[0]", &self.opa_warm(0usize))
            .field("opa_warm[1]", &self.opa_warm(1usize))
            .field("opa_warm[2]", &self.opa_warm(2usize))
            .field("opa_warm[3]", &self.opa_warm(3usize))
            .field("opa_outvalid[0]", &self.opa_outvalid(0usize))
            .field("opa_outvalid[1]", &self.opa_outvalid(1usize))
            .field("opa_outvalid[2]", &self.opa_outvalid(2usize))
            .field("opa_outvalid[3]", &self.opa_outvalid(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Status {{ ch_ens[0]: {=bool:?}, ch_ens[1]: {=bool:?}, ch_bl[0]: {=bool:?}, ch_bl[1]: {=bool:?}, ch_warm[0]: {=bool:?}, ch_warm[1]: {=bool:?}, opa_aportconflict[0]: {=bool:?}, opa_aportconflict[1]: {=bool:?}, opa_aportconflict[2]: {=bool:?}, opa_aportconflict[3]: {=bool:?}, opa_ens[0]: {=bool:?}, opa_ens[1]: {=bool:?}, opa_ens[2]: {=bool:?}, opa_ens[3]: {=bool:?}, opa_warm[0]: {=bool:?}, opa_warm[1]: {=bool:?}, opa_warm[2]: {=bool:?}, opa_warm[3]: {=bool:?}, opa_outvalid[0]: {=bool:?}, opa_outvalid[1]: {=bool:?}, opa_outvalid[2]: {=bool:?}, opa_outvalid[3]: {=bool:?} }}",
            self.ch_ens(0usize),
            self.ch_ens(1usize),
            self.ch_bl(0usize),
            self.ch_bl(1usize),
            self.ch_warm(0usize),
            self.ch_warm(1usize),
            self.opa_aportconflict(0usize),
            self.opa_aportconflict(1usize),
            self.opa_aportconflict(2usize),
            self.opa_aportconflict(3usize),
            self.opa_ens(0usize),
            self.opa_ens(1usize),
            self.opa_ens(2usize),
            self.opa_ens(3usize),
            self.opa_warm(0usize),
            self.opa_warm(1usize),
            self.opa_warm(2usize),
            self.opa_warm(3usize),
            self.opa_outvalid(0usize),
            self.opa_outvalid(1usize),
            self.opa_outvalid(2usize),
            self.opa_outvalid(3usize)
        )
    }
}
