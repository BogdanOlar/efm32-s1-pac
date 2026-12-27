#[doc = "PDM Core Configuration Register0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg0(pub u32);
impl Cfg0 {
    #[doc = "Filter order."]
    #[must_use]
    #[inline(always)]
    pub const fn forder(&self) -> super::vals::Forder {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Forder::from_bits(val as u8)
    }
    #[doc = "Filter order."]
    #[inline(always)]
    pub const fn set_forder(&mut self, val: super::vals::Forder) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Number of Channels."]
    #[must_use]
    #[inline(always)]
    pub const fn numch(&self) -> super::vals::Numch {
        let val = (self.0 >> 4usize) & 0x03;
        super::vals::Numch::from_bits(val as u8)
    }
    #[doc = "Number of Channels."]
    #[inline(always)]
    pub const fn set_numch(&mut self, val: super::vals::Numch) {
        self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
    }
    #[doc = "Filter output format."]
    #[must_use]
    #[inline(always)]
    pub const fn dataformat(&self) -> super::vals::Dataformat {
        let val = (self.0 >> 8usize) & 0x07;
        super::vals::Dataformat::from_bits(val as u8)
    }
    #[doc = "Filter output format."]
    #[inline(always)]
    pub const fn set_dataformat(&mut self, val: super::vals::Dataformat) {
        self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
    }
    #[doc = "Data Valid level in FIFO."]
    #[must_use]
    #[inline(always)]
    pub const fn fifodvl(&self) -> super::vals::Fifodvl {
        let val = (self.0 >> 12usize) & 0x03;
        super::vals::Fifodvl::from_bits(val as u8)
    }
    #[doc = "Data Valid level in FIFO."]
    #[inline(always)]
    pub const fn set_fifodvl(&mut self, val: super::vals::Fifodvl) {
        self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
    }
    #[doc = "Stereo mode CH01."]
    #[must_use]
    #[inline(always)]
    pub const fn stereomodech01(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Stereo mode CH01."]
    #[inline(always)]
    pub const fn set_stereomodech01(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Stereo mode CH23."]
    #[must_use]
    #[inline(always)]
    pub const fn stereomodech23(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Stereo mode CH23."]
    #[inline(always)]
    pub const fn set_stereomodech23(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "CH0 CLK Polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_clkpol(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 24usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0 CLK Polarity."]
    #[inline(always)]
    pub const fn set_ch_clkpol(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 24usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Cfg0 {
    #[inline(always)]
    fn default() -> Cfg0 {
        Cfg0(0)
    }
}
impl core::fmt::Debug for Cfg0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cfg0")
            .field("forder", &self.forder())
            .field("numch", &self.numch())
            .field("dataformat", &self.dataformat())
            .field("fifodvl", &self.fifodvl())
            .field("stereomodech01", &self.stereomodech01())
            .field("stereomodech23", &self.stereomodech23())
            .field("ch_clkpol[0]", &self.ch_clkpol(0usize))
            .field("ch_clkpol[1]", &self.ch_clkpol(1usize))
            .field("ch_clkpol[2]", &self.ch_clkpol(2usize))
            .field("ch_clkpol[3]", &self.ch_clkpol(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cfg0 {{ forder: {:?}, numch: {:?}, dataformat: {:?}, fifodvl: {:?}, stereomodech01: {=bool:?}, stereomodech23: {=bool:?}, ch_clkpol[0]: {=bool:?}, ch_clkpol[1]: {=bool:?}, ch_clkpol[2]: {=bool:?}, ch_clkpol[3]: {=bool:?} }}",
            self.forder(),
            self.numch(),
            self.dataformat(),
            self.fifodvl(),
            self.stereomodech01(),
            self.stereomodech23(),
            self.ch_clkpol(0usize),
            self.ch_clkpol(1usize),
            self.ch_clkpol(2usize),
            self.ch_clkpol(3usize)
        )
    }
}
#[doc = "PDM Core Configuration Register1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cfg1(pub u32);
impl Cfg1 {
    #[doc = "Prescalar Setting for PDM sample."]
    #[must_use]
    #[inline(always)]
    pub const fn presc(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x03ff;
        val as u16
    }
    #[doc = "Prescalar Setting for PDM sample."]
    #[inline(always)]
    pub const fn set_presc(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 0usize)) | (((val as u32) & 0x03ff) << 0usize);
    }
}
impl Default for Cfg1 {
    #[inline(always)]
    fn default() -> Cfg1 {
        Cfg1(0)
    }
}
impl core::fmt::Debug for Cfg1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cfg1")
            .field("presc", &self.presc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cfg1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cfg1 {{ presc: {=u16:?} }}", self.presc())
    }
}
#[doc = "PDM Core Command Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd(pub u32);
impl Cmd {
    #[doc = "Start DCF."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Start DCF."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Stop DCF."]
    #[must_use]
    #[inline(always)]
    pub const fn stop(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Stop DCF."]
    #[inline(always)]
    pub const fn set_stop(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Clear DCF."]
    #[must_use]
    #[inline(always)]
    pub const fn clear(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Clear DCF."]
    #[inline(always)]
    pub const fn set_clear(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "FIFO Flush."]
    #[must_use]
    #[inline(always)]
    pub const fn fifofl(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO Flush."]
    #[inline(always)]
    pub const fn set_fifofl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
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
            .field("start", &self.start())
            .field("stop", &self.stop())
            .field("clear", &self.clear())
            .field("fifofl", &self.fifofl())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cmd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cmd {{ start: {=bool:?}, stop: {=bool:?}, clear: {=bool:?}, fifofl: {=bool:?} }}",
            self.start(),
            self.stop(),
            self.clear(),
            self.fifofl()
        )
    }
}
#[doc = "PDM Core Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Selects Gain factor of DCF."]
    #[must_use]
    #[inline(always)]
    pub const fn gain(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Selects Gain factor of DCF."]
    #[inline(always)]
    pub const fn set_gain(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Down sampling rate of Decimation filter."]
    #[must_use]
    #[inline(always)]
    pub const fn dsr(&self) -> u16 {
        let val = (self.0 >> 8usize) & 0x0fff;
        val as u16
    }
    #[doc = "Down sampling rate of Decimation filter."]
    #[inline(always)]
    pub const fn set_dsr(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 8usize)) | (((val as u32) & 0x0fff) << 8usize);
    }
    #[doc = "PDM Clock enable."]
    #[must_use]
    #[inline(always)]
    pub const fn outclken(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "PDM Clock enable."]
    #[inline(always)]
    pub const fn set_outclken(&mut self, val: bool) {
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
            .field("gain", &self.gain())
            .field("dsr", &self.dsr())
            .field("outclken", &self.outclken())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ gain: {=u8:?}, dsr: {=u16:?}, outclken: {=bool:?} }}",
            self.gain(),
            self.dsr(),
            self.outclken()
        )
    }
}
#[doc = "PDM Module enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct En(pub u32);
impl En {
    #[doc = "Module enable."]
    #[must_use]
    #[inline(always)]
    pub const fn en(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Module enable."]
    #[inline(always)]
    pub const fn set_en(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for En {
    #[inline(always)]
    fn default() -> En {
        En(0)
    }
}
impl core::fmt::Debug for En {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("En").field("en", &self.en()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for En {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "En {{ en: {=bool:?} }}", self.en())
    }
}
#[doc = "Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ien(pub u32);
impl Ien {
    #[doc = "DV Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dv(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "DV Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "DVL Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dvl(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "DVL Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "OF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn of(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "OF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_of(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "UF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn uf(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "UF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_uf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
            .field("dv", &self.dv())
            .field("dvl", &self.dvl())
            .field("of", &self.of())
            .field("uf", &self.uf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ien {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ien {{ dv: {=bool:?}, dvl: {=bool:?}, of: {=bool:?}, uf: {=bool:?} }}",
            self.dv(),
            self.dvl(),
            self.of(),
            self.uf()
        )
    }
}
#[doc = "Interrupt Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct If(pub u32);
impl If {
    #[doc = "Data Valid Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dv(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Data Valid Interrupt Flag."]
    #[inline(always)]
    pub const fn set_dv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Data Valid Level Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dvl(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Data Valid Level Interrupt Flag."]
    #[inline(always)]
    pub const fn set_dvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "FIFO Overflow Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn of(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO Overflow Interrupt Flag."]
    #[inline(always)]
    pub const fn set_of(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "FIFO Undeflow Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn uf(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO Undeflow Interrupt Flag."]
    #[inline(always)]
    pub const fn set_uf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
            .field("dv", &self.dv())
            .field("dvl", &self.dvl())
            .field("of", &self.of())
            .field("uf", &self.uf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for If {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "If {{ dv: {=bool:?}, dvl: {=bool:?}, of: {=bool:?}, uf: {=bool:?} }}",
            self.dv(),
            self.dvl(),
            self.of(),
            self.uf()
        )
    }
}
#[doc = "Interrupt Flag Set Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ifs(pub u32);
impl Ifs {
    #[doc = "Set DV Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dv(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Set DV Interrupt Flag."]
    #[inline(always)]
    pub const fn set_dv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Set DVL Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dvl(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Set DVL Interrupt Flag."]
    #[inline(always)]
    pub const fn set_dvl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Set OF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn of(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Set OF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_of(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Set UF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn uf(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Set UF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_uf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
            .field("dv", &self.dv())
            .field("dvl", &self.dvl())
            .field("of", &self.of())
            .field("uf", &self.uf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ifs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ifs {{ dv: {=bool:?}, dvl: {=bool:?}, of: {=bool:?}, uf: {=bool:?} }}",
            self.dv(),
            self.dvl(),
            self.of(),
            self.uf()
        )
    }
}
#[doc = "I/O LOCATION Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Routeloc0(pub u32);
impl Routeloc0 {
    #[doc = "I/O Location for DAT0 pins."]
    #[must_use]
    #[inline(always)]
    pub const fn dat_loc(&self, n: usize) -> super::vals::DatLoc {
        assert!(n < 4usize);
        let offs = 0usize + n * 8usize;
        let val = (self.0 >> offs) & 0x3f;
        super::vals::DatLoc::from_bits(val as u8)
    }
    #[doc = "I/O Location for DAT0 pins."]
    #[inline(always)]
    pub const fn set_dat_loc(&mut self, n: usize, val: super::vals::DatLoc) {
        assert!(n < 4usize);
        let offs = 0usize + n * 8usize;
        self.0 = (self.0 & !(0x3f << offs)) | (((val.to_bits() as u32) & 0x3f) << offs);
    }
}
impl Default for Routeloc0 {
    #[inline(always)]
    fn default() -> Routeloc0 {
        Routeloc0(0)
    }
}
impl core::fmt::Debug for Routeloc0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Routeloc0")
            .field("dat_loc[0]", &self.dat_loc(0usize))
            .field("dat_loc[1]", &self.dat_loc(1usize))
            .field("dat_loc[2]", &self.dat_loc(2usize))
            .field("dat_loc[3]", &self.dat_loc(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Routeloc0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Routeloc0 {{ dat_loc[0]: {:?}, dat_loc[1]: {:?}, dat_loc[2]: {:?}, dat_loc[3]: {:?} }}",
            self.dat_loc(0usize),
            self.dat_loc(1usize),
            self.dat_loc(2usize),
            self.dat_loc(3usize)
        )
    }
}
#[doc = "I/O LOCATION Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Routeloc1(pub u32);
impl Routeloc1 {
    #[doc = "I/O Location for CLK pin."]
    #[must_use]
    #[inline(always)]
    pub const fn clkloc(&self) -> super::vals::Clkloc {
        let val = (self.0 >> 0usize) & 0x3f;
        super::vals::Clkloc::from_bits(val as u8)
    }
    #[doc = "I/O Location for CLK pin."]
    #[inline(always)]
    pub const fn set_clkloc(&mut self, val: super::vals::Clkloc) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val.to_bits() as u32) & 0x3f) << 0usize);
    }
}
impl Default for Routeloc1 {
    #[inline(always)]
    fn default() -> Routeloc1 {
        Routeloc1(0)
    }
}
impl core::fmt::Debug for Routeloc1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Routeloc1")
            .field("clkloc", &self.clkloc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Routeloc1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Routeloc1 {{ clkloc: {:?} }}", self.clkloc())
    }
}
#[doc = "I/O LOCATION Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Routepen(pub u32);
impl Routepen {
    #[doc = "DAT0 I/O Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dat_pen(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "DAT0 I/O Enable."]
    #[inline(always)]
    pub const fn set_dat_pen(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "CLK I/O Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn clkpen(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "CLK I/O Enable."]
    #[inline(always)]
    pub const fn set_clkpen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
}
impl Default for Routepen {
    #[inline(always)]
    fn default() -> Routepen {
        Routepen(0)
    }
}
impl core::fmt::Debug for Routepen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Routepen")
            .field("dat_pen[0]", &self.dat_pen(0usize))
            .field("dat_pen[1]", &self.dat_pen(1usize))
            .field("dat_pen[2]", &self.dat_pen(2usize))
            .field("dat_pen[3]", &self.dat_pen(3usize))
            .field("clkpen", &self.clkpen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Routepen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Routepen {{ dat_pen[0]: {=bool:?}, dat_pen[1]: {=bool:?}, dat_pen[2]: {=bool:?}, dat_pen[3]: {=bool:?}, clkpen: {=bool:?} }}",
            self.dat_pen(0usize),
            self.dat_pen(1usize),
            self.dat_pen(2usize),
            self.dat_pen(3usize),
            self.clkpen()
        )
    }
}
#[doc = "PDM Status register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status(pub u32);
impl Status {
    #[doc = "PDM is active."]
    #[must_use]
    #[inline(always)]
    pub const fn act(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PDM is active."]
    #[inline(always)]
    pub const fn set_act(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "FIFO FULL Status."]
    #[must_use]
    #[inline(always)]
    pub const fn full(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO FULL Status."]
    #[inline(always)]
    pub const fn set_full(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "FIFO EMPTY Status."]
    #[must_use]
    #[inline(always)]
    pub const fn empty(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO EMPTY Status."]
    #[inline(always)]
    pub const fn set_empty(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "FIFO CNT."]
    #[must_use]
    #[inline(always)]
    pub const fn fifocnt(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x07;
        val as u8
    }
    #[doc = "FIFO CNT."]
    #[inline(always)]
    pub const fn set_fifocnt(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u32) & 0x07) << 8usize);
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
            .field("act", &self.act())
            .field("full", &self.full())
            .field("empty", &self.empty())
            .field("fifocnt", &self.fifocnt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Status {{ act: {=bool:?}, full: {=bool:?}, empty: {=bool:?}, fifocnt: {=u8:?} }}",
            self.act(),
            self.full(),
            self.empty(),
            self.fifocnt()
        )
    }
}
#[doc = "Synchronization Busy Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syncbusy(pub u32);
impl Syncbusy {
    #[doc = "START sync busy."]
    #[must_use]
    #[inline(always)]
    pub const fn startbusy(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "START sync busy."]
    #[inline(always)]
    pub const fn set_startbusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "STOP sync busy."]
    #[must_use]
    #[inline(always)]
    pub const fn stopbusy(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "STOP sync busy."]
    #[inline(always)]
    pub const fn set_stopbusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "CLEAR sync busy."]
    #[must_use]
    #[inline(always)]
    pub const fn clearbusy(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "CLEAR sync busy."]
    #[inline(always)]
    pub const fn set_clearbusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "FIFO Flush Sync busy."]
    #[must_use]
    #[inline(always)]
    pub const fn fifoflbusy(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "FIFO Flush Sync busy."]
    #[inline(always)]
    pub const fn set_fifoflbusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "PRESC Sync busy."]
    #[must_use]
    #[inline(always)]
    pub const fn prescbusy(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "PRESC Sync busy."]
    #[inline(always)]
    pub const fn set_prescbusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "CTRLREGBUSY busy."]
    #[must_use]
    #[inline(always)]
    pub const fn ctrlregbusy(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "CTRLREGBUSY busy."]
    #[inline(always)]
    pub const fn set_ctrlregbusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
}
impl Default for Syncbusy {
    #[inline(always)]
    fn default() -> Syncbusy {
        Syncbusy(0)
    }
}
impl core::fmt::Debug for Syncbusy {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Syncbusy")
            .field("startbusy", &self.startbusy())
            .field("stopbusy", &self.stopbusy())
            .field("clearbusy", &self.clearbusy())
            .field("fifoflbusy", &self.fifoflbusy())
            .field("prescbusy", &self.prescbusy())
            .field("ctrlregbusy", &self.ctrlregbusy())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syncbusy {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Syncbusy {{ startbusy: {=bool:?}, stopbusy: {=bool:?}, clearbusy: {=bool:?}, fifoflbusy: {=bool:?}, prescbusy: {=bool:?}, ctrlregbusy: {=bool:?} }}",
            self.startbusy(),
            self.stopbusy(),
            self.clearbusy(),
            self.fifoflbusy(),
            self.prescbusy(),
            self.ctrlregbusy()
        )
    }
}
