#[doc = "Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ien(pub u32);
impl Ien {
    #[doc = "PPUPRIV Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ppupriv(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PPUPRIV Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ppupriv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            .field("ppupriv", &self.ppupriv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ien {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ien {{ ppupriv: {=bool:?} }}", self.ppupriv())
    }
}
#[doc = "Interrupt Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct If(pub u32);
impl If {
    #[doc = "PPU Privilege Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ppupriv(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "PPU Privilege Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ppupriv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            .field("ppupriv", &self.ppupriv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for If {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "If {{ ppupriv: {=bool:?} }}", self.ppupriv())
    }
}
#[doc = "Interrupt Flag Set Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ifs(pub u32);
impl Ifs {
    #[doc = "Set PPUPRIV Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ppupriv(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Set PPUPRIV Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ppupriv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            .field("ppupriv", &self.ppupriv())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ifs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ifs {{ ppupriv: {=bool:?} }}", self.ppupriv())
    }
}
#[doc = "PPU Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ppuctrl(pub u32);
impl Ppuctrl {
    #[must_use]
    #[inline(always)]
    pub const fn enable(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[inline(always)]
    pub const fn set_enable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
}
impl Default for Ppuctrl {
    #[inline(always)]
    fn default() -> Ppuctrl {
        Ppuctrl(0)
    }
}
impl core::fmt::Debug for Ppuctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ppuctrl")
            .field("enable", &self.enable())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ppuctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ppuctrl {{ enable: {=bool:?} }}", self.enable())
    }
}
#[doc = "PPU Fault Status."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ppufs(pub u32);
impl Ppufs {
    #[must_use]
    #[inline(always)]
    pub const fn periphid(&self) -> super::vals::Periphid {
        let val = (self.0 >> 0usize) & 0x7f;
        super::vals::Periphid::from_bits(val as u8)
    }
    #[inline(always)]
    pub const fn set_periphid(&mut self, val: super::vals::Periphid) {
        self.0 = (self.0 & !(0x7f << 0usize)) | (((val.to_bits() as u32) & 0x7f) << 0usize);
    }
}
impl Default for Ppufs {
    #[inline(always)]
    fn default() -> Ppufs {
        Ppufs(0)
    }
}
impl core::fmt::Debug for Ppufs {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ppufs")
            .field("periphid", &self.periphid())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ppufs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Ppufs {{ periphid: {:?} }}", self.periphid())
    }
}
#[doc = "PPU Privilege Access Type Descriptor 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ppupatd0(pub u32);
impl Ppupatd0 {
    #[doc = "Analog Comparator 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn acmp0(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Analog Comparator 0 access control bit."]
    #[inline(always)]
    pub const fn set_acmp0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Analog Comparator 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn acmp1(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Analog Comparator 1 access control bit."]
    #[inline(always)]
    pub const fn set_acmp1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Analog to Digital Converter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn adc0(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Analog to Digital Converter 0 access control bit."]
    #[inline(always)]
    pub const fn set_adc0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Clock Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn cmu(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_cmu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "CRYOTIMER access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn cryotimer(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "CRYOTIMER access control bit."]
    #[inline(always)]
    pub const fn set_cryotimer(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Advanced Encryption Standard Accelerator 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn crypto0(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Advanced Encryption Standard Accelerator 0 access control bit."]
    #[inline(always)]
    pub const fn set_crypto0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Advanced Encryption Standard Accelerator 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn crypto1(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Advanced Encryption Standard Accelerator 1 access control bit."]
    #[inline(always)]
    pub const fn set_crypto1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Capacitive touch sense module access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn csen(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Capacitive touch sense module access control bit."]
    #[inline(always)]
    pub const fn set_csen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Digital to Analog Converter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn vdac0(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Digital to Analog Converter 0 access control bit."]
    #[inline(always)]
    pub const fn set_vdac0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Peripheral Reflex System access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn prs(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Peripheral Reflex System access control bit."]
    #[inline(always)]
    pub const fn set_prs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Energy Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn emu(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Energy Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_emu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "FPU Exception Handler access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn fpueh(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "FPU Exception Handler access control bit."]
    #[inline(always)]
    pub const fn set_fpueh(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "General Purpose CRC access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn gpcrc(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "General Purpose CRC access control bit."]
    #[inline(always)]
    pub const fn set_gpcrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "General purpose Input/Output access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "General purpose Input/Output access control bit."]
    #[inline(always)]
    pub const fn set_gpio(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "I2C 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn i2c0(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "I2C 0 access control bit."]
    #[inline(always)]
    pub const fn set_i2c0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "I2C 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn i2c1(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "I2C 1 access control bit."]
    #[inline(always)]
    pub const fn set_i2c1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Current Digital to Analog Converter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn idac0(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Current Digital to Analog Converter 0 access control bit."]
    #[inline(always)]
    pub const fn set_idac0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Memory System Controller access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn msc(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Memory System Controller access control bit."]
    #[inline(always)]
    pub const fn set_msc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Linked Direct Memory Access Controller access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn ldma(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Linked Direct Memory Access Controller access control bit."]
    #[inline(always)]
    pub const fn set_ldma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Low Energy Sensor Interface access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn lesense(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Low Energy Sensor Interface access control bit."]
    #[inline(always)]
    pub const fn set_lesense(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Low Energy Timer 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn letimer0(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Low Energy Timer 0 access control bit."]
    #[inline(always)]
    pub const fn set_letimer0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Low Energy UART 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn leuart0(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Low Energy UART 0 access control bit."]
    #[inline(always)]
    pub const fn set_leuart0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Pulse Counter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pcnt0(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Pulse Counter 0 access control bit."]
    #[inline(always)]
    pub const fn set_pcnt0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Pulse Counter 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pcnt1(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "Pulse Counter 1 access control bit."]
    #[inline(always)]
    pub const fn set_pcnt1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
    #[doc = "Pulse Counter 2 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pcnt2(&self) -> bool {
        let val = (self.0 >> 29usize) & 0x01;
        val != 0
    }
    #[doc = "Pulse Counter 2 access control bit."]
    #[inline(always)]
    pub const fn set_pcnt2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
    }
}
impl Default for Ppupatd0 {
    #[inline(always)]
    fn default() -> Ppupatd0 {
        Ppupatd0(0)
    }
}
impl core::fmt::Debug for Ppupatd0 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ppupatd0")
            .field("acmp0", &self.acmp0())
            .field("acmp1", &self.acmp1())
            .field("adc0", &self.adc0())
            .field("cmu", &self.cmu())
            .field("cryotimer", &self.cryotimer())
            .field("crypto0", &self.crypto0())
            .field("crypto1", &self.crypto1())
            .field("csen", &self.csen())
            .field("vdac0", &self.vdac0())
            .field("prs", &self.prs())
            .field("emu", &self.emu())
            .field("fpueh", &self.fpueh())
            .field("gpcrc", &self.gpcrc())
            .field("gpio", &self.gpio())
            .field("i2c0", &self.i2c0())
            .field("i2c1", &self.i2c1())
            .field("idac0", &self.idac0())
            .field("msc", &self.msc())
            .field("ldma", &self.ldma())
            .field("lesense", &self.lesense())
            .field("letimer0", &self.letimer0())
            .field("leuart0", &self.leuart0())
            .field("pcnt0", &self.pcnt0())
            .field("pcnt1", &self.pcnt1())
            .field("pcnt2", &self.pcnt2())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ppupatd0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ppupatd0 {{ acmp0: {=bool:?}, acmp1: {=bool:?}, adc0: {=bool:?}, cmu: {=bool:?}, cryotimer: {=bool:?}, crypto0: {=bool:?}, crypto1: {=bool:?}, csen: {=bool:?}, vdac0: {=bool:?}, prs: {=bool:?}, emu: {=bool:?}, fpueh: {=bool:?}, gpcrc: {=bool:?}, gpio: {=bool:?}, i2c0: {=bool:?}, i2c1: {=bool:?}, idac0: {=bool:?}, msc: {=bool:?}, ldma: {=bool:?}, lesense: {=bool:?}, letimer0: {=bool:?}, leuart0: {=bool:?}, pcnt0: {=bool:?}, pcnt1: {=bool:?}, pcnt2: {=bool:?} }}",
            self.acmp0(),
            self.acmp1(),
            self.adc0(),
            self.cmu(),
            self.cryotimer(),
            self.crypto0(),
            self.crypto1(),
            self.csen(),
            self.vdac0(),
            self.prs(),
            self.emu(),
            self.fpueh(),
            self.gpcrc(),
            self.gpio(),
            self.i2c0(),
            self.i2c1(),
            self.idac0(),
            self.msc(),
            self.ldma(),
            self.lesense(),
            self.letimer0(),
            self.leuart0(),
            self.pcnt0(),
            self.pcnt1(),
            self.pcnt2()
        )
    }
}
#[doc = "PPU Privilege Access Type Descriptor 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ppupatd1(pub u32);
impl Ppupatd1 {
    #[doc = "Reset Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn rmu(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Reset Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_rmu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Real-Time Counter and Calendar access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn rtcc(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Real-Time Counter and Calendar access control bit."]
    #[inline(always)]
    pub const fn set_rtcc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Security Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn smu(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Security Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_smu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Timer 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn timer0(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Timer 0 access control bit."]
    #[inline(always)]
    pub const fn set_timer0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Timer 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn timer1(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Timer 1 access control bit."]
    #[inline(always)]
    pub const fn set_timer1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "True Random Number Generator 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "True Random Number Generator 0 access control bit."]
    #[inline(always)]
    pub const fn set_trng0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn usart0(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0 access control bit."]
    #[inline(always)]
    pub const fn set_usart0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn usart1(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1 access control bit."]
    #[inline(always)]
    pub const fn set_usart1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn usart2(&self) -> bool {
        let val = (self.0 >> 10usize) & 0x01;
        val != 0
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2 access control bit."]
    #[inline(always)]
    pub const fn set_usart2(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 3 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn usart3(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 3 access control bit."]
    #[inline(always)]
    pub const fn set_usart3(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Watchdog 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn wdog0(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog 0 access control bit."]
    #[inline(always)]
    pub const fn set_wdog0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
    }
    #[doc = "Watchdog 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn wdog1(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Watchdog 1 access control bit."]
    #[inline(always)]
    pub const fn set_wdog1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Wide Timer 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn wtimer0(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Wide Timer 0 access control bit."]
    #[inline(always)]
    pub const fn set_wtimer0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Wide Timer 1 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn wtimer1(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Wide Timer 1 access control bit."]
    #[inline(always)]
    pub const fn set_wtimer1(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
}
impl Default for Ppupatd1 {
    #[inline(always)]
    fn default() -> Ppupatd1 {
        Ppupatd1(0)
    }
}
impl core::fmt::Debug for Ppupatd1 {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ppupatd1")
            .field("rmu", &self.rmu())
            .field("rtcc", &self.rtcc())
            .field("smu", &self.smu())
            .field("timer0", &self.timer0())
            .field("timer1", &self.timer1())
            .field("trng0", &self.trng0())
            .field("usart0", &self.usart0())
            .field("usart1", &self.usart1())
            .field("usart2", &self.usart2())
            .field("usart3", &self.usart3())
            .field("wdog0", &self.wdog0())
            .field("wdog1", &self.wdog1())
            .field("wtimer0", &self.wtimer0())
            .field("wtimer1", &self.wtimer1())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ppupatd1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ppupatd1 {{ rmu: {=bool:?}, rtcc: {=bool:?}, smu: {=bool:?}, timer0: {=bool:?}, timer1: {=bool:?}, trng0: {=bool:?}, usart0: {=bool:?}, usart1: {=bool:?}, usart2: {=bool:?}, usart3: {=bool:?}, wdog0: {=bool:?}, wdog1: {=bool:?}, wtimer0: {=bool:?}, wtimer1: {=bool:?} }}",
            self.rmu(),
            self.rtcc(),
            self.smu(),
            self.timer0(),
            self.timer1(),
            self.trng0(),
            self.usart0(),
            self.usart1(),
            self.usart2(),
            self.usart3(),
            self.wdog0(),
            self.wdog1(),
            self.wtimer0(),
            self.wtimer1()
        )
    }
}
