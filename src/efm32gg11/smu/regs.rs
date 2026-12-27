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
    pub const fn acmp(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Analog Comparator 0 access control bit."]
    #[inline(always)]
    pub const fn set_acmp(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Analog to Digital Converter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn adc(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Analog to Digital Converter 0 access control bit."]
    #[inline(always)]
    pub const fn set_adc(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 4usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "CAN 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn can(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CAN 0 access control bit."]
    #[inline(always)]
    pub const fn set_can(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Clock Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn cmu(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Clock Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_cmu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "CRYOTIMER access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn cryotimer(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "CRYOTIMER access control bit."]
    #[inline(always)]
    pub const fn set_cryotimer(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Advanced Encryption Standard Accelerator access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn crypto(&self, n: usize) -> bool {
        assert!(n < 1usize);
        let offs = 10usize + n * 0usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Advanced Encryption Standard Accelerator access control bit."]
    #[inline(always)]
    pub const fn set_crypto(&mut self, n: usize, val: bool) {
        assert!(n < 1usize);
        let offs = 10usize + n * 0usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Capacitive touch sense module access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn csen(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Capacitive touch sense module access control bit."]
    #[inline(always)]
    pub const fn set_csen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Digital to Analog Converter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn vdac(&self, n: usize) -> bool {
        assert!(n < 1usize);
        let offs = 12usize + n * 0usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Digital to Analog Converter 0 access control bit."]
    #[inline(always)]
    pub const fn set_vdac(&mut self, n: usize, val: bool) {
        assert!(n < 1usize);
        let offs = 12usize + n * 0usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Peripheral Reflex System access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn prs(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Peripheral Reflex System access control bit."]
    #[inline(always)]
    pub const fn set_prs(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "External Bus Interface access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn ebi(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "External Bus Interface access control bit."]
    #[inline(always)]
    pub const fn set_ebi(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Energy Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn emu(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Energy Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_emu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Ethernet Controller access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn eth(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Ethernet Controller access control bit."]
    #[inline(always)]
    pub const fn set_eth(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "FPU Exception Handler access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn fpueh(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "FPU Exception Handler access control bit."]
    #[inline(always)]
    pub const fn set_fpueh(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "General Purpose CRC access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn gpcrc(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "General Purpose CRC access control bit."]
    #[inline(always)]
    pub const fn set_gpcrc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "General purpose Input/Output access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn gpio(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "General purpose Input/Output access control bit."]
    #[inline(always)]
    pub const fn set_gpio(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "I2C 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn i2c(&self, n: usize) -> bool {
        assert!(n < 3usize);
        let offs = 20usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "I2C 0 access control bit."]
    #[inline(always)]
    pub const fn set_i2c(&mut self, n: usize, val: bool) {
        assert!(n < 3usize);
        let offs = 20usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Current Digital to Analog Converter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn idac(&self, n: usize) -> bool {
        assert!(n < 1usize);
        let offs = 23usize + n * 0usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Current Digital to Analog Converter 0 access control bit."]
    #[inline(always)]
    pub const fn set_idac(&mut self, n: usize, val: bool) {
        assert!(n < 1usize);
        let offs = 23usize + n * 0usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Memory System Controller access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn msc(&self) -> bool {
        let val = (self.0 >> 24usize) & 0x01;
        val != 0
    }
    #[doc = "Memory System Controller access control bit."]
    #[inline(always)]
    pub const fn set_msc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
    }
    #[doc = "Liquid Crystal Display Controller access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn lcd(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Liquid Crystal Display Controller access control bit."]
    #[inline(always)]
    pub const fn set_lcd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Linked Direct Memory Access Controller access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn ldma(&self) -> bool {
        let val = (self.0 >> 26usize) & 0x01;
        val != 0
    }
    #[doc = "Linked Direct Memory Access Controller access control bit."]
    #[inline(always)]
    pub const fn set_ldma(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
    }
    #[doc = "Low Energy Sensor Interface access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn lesense(&self) -> bool {
        let val = (self.0 >> 27usize) & 0x01;
        val != 0
    }
    #[doc = "Low Energy Sensor Interface access control bit."]
    #[inline(always)]
    pub const fn set_lesense(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
    }
    #[doc = "Low Energy Timer 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn letimer(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 28usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Low Energy Timer 0 access control bit."]
    #[inline(always)]
    pub const fn set_letimer(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 28usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Low Energy UART 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn leuart(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 30usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Low Energy UART 0 access control bit."]
    #[inline(always)]
    pub const fn set_leuart(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 30usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
            .field("acmp[0]", &self.acmp(0usize))
            .field("acmp[1]", &self.acmp(1usize))
            .field("acmp[2]", &self.acmp(2usize))
            .field("acmp[3]", &self.acmp(3usize))
            .field("adc[0]", &self.adc(0usize))
            .field("adc[1]", &self.adc(1usize))
            .field("can[0]", &self.can(0usize))
            .field("can[1]", &self.can(1usize))
            .field("cmu", &self.cmu())
            .field("cryotimer", &self.cryotimer())
            .field("crypto[0]", &self.crypto(0usize))
            .field("csen", &self.csen())
            .field("vdac[0]", &self.vdac(0usize))
            .field("prs", &self.prs())
            .field("ebi", &self.ebi())
            .field("emu", &self.emu())
            .field("eth", &self.eth())
            .field("fpueh", &self.fpueh())
            .field("gpcrc", &self.gpcrc())
            .field("gpio", &self.gpio())
            .field("i2c[0]", &self.i2c(0usize))
            .field("i2c[1]", &self.i2c(1usize))
            .field("i2c[2]", &self.i2c(2usize))
            .field("idac[0]", &self.idac(0usize))
            .field("msc", &self.msc())
            .field("lcd", &self.lcd())
            .field("ldma", &self.ldma())
            .field("lesense", &self.lesense())
            .field("letimer[0]", &self.letimer(0usize))
            .field("letimer[1]", &self.letimer(1usize))
            .field("leuart[0]", &self.leuart(0usize))
            .field("leuart[1]", &self.leuart(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ppupatd0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ppupatd0 {{ acmp[0]: {=bool:?}, acmp[1]: {=bool:?}, acmp[2]: {=bool:?}, acmp[3]: {=bool:?}, adc[0]: {=bool:?}, adc[1]: {=bool:?}, can[0]: {=bool:?}, can[1]: {=bool:?}, cmu: {=bool:?}, cryotimer: {=bool:?}, crypto[0]: {=bool:?}, csen: {=bool:?}, vdac[0]: {=bool:?}, prs: {=bool:?}, ebi: {=bool:?}, emu: {=bool:?}, eth: {=bool:?}, fpueh: {=bool:?}, gpcrc: {=bool:?}, gpio: {=bool:?}, i2c[0]: {=bool:?}, i2c[1]: {=bool:?}, i2c[2]: {=bool:?}, idac[0]: {=bool:?}, msc: {=bool:?}, lcd: {=bool:?}, ldma: {=bool:?}, lesense: {=bool:?}, letimer[0]: {=bool:?}, letimer[1]: {=bool:?}, leuart[0]: {=bool:?}, leuart[1]: {=bool:?} }}",
            self.acmp(0usize),
            self.acmp(1usize),
            self.acmp(2usize),
            self.acmp(3usize),
            self.adc(0usize),
            self.adc(1usize),
            self.can(0usize),
            self.can(1usize),
            self.cmu(),
            self.cryotimer(),
            self.crypto(0usize),
            self.csen(),
            self.vdac(0usize),
            self.prs(),
            self.ebi(),
            self.emu(),
            self.eth(),
            self.fpueh(),
            self.gpcrc(),
            self.gpio(),
            self.i2c(0usize),
            self.i2c(1usize),
            self.i2c(2usize),
            self.idac(0usize),
            self.msc(),
            self.lcd(),
            self.ldma(),
            self.lesense(),
            self.letimer(0usize),
            self.letimer(1usize),
            self.leuart(0usize),
            self.leuart(1usize)
        )
    }
}
#[doc = "PPU Privilege Access Type Descriptor 1."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ppupatd1(pub u32);
impl Ppupatd1 {
    #[doc = "Pulse Counter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn pcnt(&self, n: usize) -> bool {
        assert!(n < 3usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Pulse Counter 0 access control bit."]
    #[inline(always)]
    pub const fn set_pcnt(&mut self, n: usize, val: bool) {
        assert!(n < 3usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Quad-SPI access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn qspi0(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Quad-SPI access control bit."]
    #[inline(always)]
    pub const fn set_qspi0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "Reset Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn rmu(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "Reset Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_rmu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "Real-Time Counter access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn rtc(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "Real-Time Counter access control bit."]
    #[inline(always)]
    pub const fn set_rtc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
    }
    #[doc = "Real-Time Counter and Calendar access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn rtcc(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Real-Time Counter and Calendar access control bit."]
    #[inline(always)]
    pub const fn set_rtcc(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "SDIO Controller access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn sdio(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "SDIO Controller access control bit."]
    #[inline(always)]
    pub const fn set_sdio(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "Security Management Unit access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn smu(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Security Management Unit access control bit."]
    #[inline(always)]
    pub const fn set_smu(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Timer 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn timer(&self, n: usize) -> bool {
        assert!(n < 7usize);
        let offs = 9usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Timer 0 access control bit."]
    #[inline(always)]
    pub const fn set_timer(&mut self, n: usize, val: bool) {
        assert!(n < 7usize);
        let offs = 9usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "True Random Number Generator 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn trng0(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "True Random Number Generator 0 access control bit."]
    #[inline(always)]
    pub const fn set_trng0(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Universal Asynchronous Receiver/Transmitter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn uart(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 17usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Universal Asynchronous Receiver/Transmitter 0 access control bit."]
    #[inline(always)]
    pub const fn set_uart(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 17usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn usart(&self, n: usize) -> bool {
        assert!(n < 6usize);
        let offs = 19usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0 access control bit."]
    #[inline(always)]
    pub const fn set_usart(&mut self, n: usize, val: bool) {
        assert!(n < 6usize);
        let offs = 19usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Universal Serial Bus Interface access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn usb(&self) -> bool {
        let val = (self.0 >> 25usize) & 0x01;
        val != 0
    }
    #[doc = "Universal Serial Bus Interface access control bit."]
    #[inline(always)]
    pub const fn set_usb(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
    }
    #[doc = "Watchdog access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn wdog(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 26usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Watchdog access control bit."]
    #[inline(always)]
    pub const fn set_wdog(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 26usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Wide Timer 0 access control bit."]
    #[must_use]
    #[inline(always)]
    pub const fn wtimer(&self, n: usize) -> bool {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Wide Timer 0 access control bit."]
    #[inline(always)]
    pub const fn set_wtimer(&mut self, n: usize, val: bool) {
        assert!(n < 4usize);
        let offs = 28usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
            .field("pcnt[0]", &self.pcnt(0usize))
            .field("pcnt[1]", &self.pcnt(1usize))
            .field("pcnt[2]", &self.pcnt(2usize))
            .field("qspi0", &self.qspi0())
            .field("rmu", &self.rmu())
            .field("rtc", &self.rtc())
            .field("rtcc", &self.rtcc())
            .field("sdio", &self.sdio())
            .field("smu", &self.smu())
            .field("timer[0]", &self.timer(0usize))
            .field("timer[1]", &self.timer(1usize))
            .field("timer[2]", &self.timer(2usize))
            .field("timer[3]", &self.timer(3usize))
            .field("timer[4]", &self.timer(4usize))
            .field("timer[5]", &self.timer(5usize))
            .field("timer[6]", &self.timer(6usize))
            .field("trng0", &self.trng0())
            .field("uart[0]", &self.uart(0usize))
            .field("uart[1]", &self.uart(1usize))
            .field("usart[0]", &self.usart(0usize))
            .field("usart[1]", &self.usart(1usize))
            .field("usart[2]", &self.usart(2usize))
            .field("usart[3]", &self.usart(3usize))
            .field("usart[4]", &self.usart(4usize))
            .field("usart[5]", &self.usart(5usize))
            .field("usb", &self.usb())
            .field("wdog[0]", &self.wdog(0usize))
            .field("wdog[1]", &self.wdog(1usize))
            .field("wtimer[0]", &self.wtimer(0usize))
            .field("wtimer[1]", &self.wtimer(1usize))
            .field("wtimer[2]", &self.wtimer(2usize))
            .field("wtimer[3]", &self.wtimer(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ppupatd1 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ppupatd1 {{ pcnt[0]: {=bool:?}, pcnt[1]: {=bool:?}, pcnt[2]: {=bool:?}, qspi0: {=bool:?}, rmu: {=bool:?}, rtc: {=bool:?}, rtcc: {=bool:?}, sdio: {=bool:?}, smu: {=bool:?}, timer[0]: {=bool:?}, timer[1]: {=bool:?}, timer[2]: {=bool:?}, timer[3]: {=bool:?}, timer[4]: {=bool:?}, timer[5]: {=bool:?}, timer[6]: {=bool:?}, trng0: {=bool:?}, uart[0]: {=bool:?}, uart[1]: {=bool:?}, usart[0]: {=bool:?}, usart[1]: {=bool:?}, usart[2]: {=bool:?}, usart[3]: {=bool:?}, usart[4]: {=bool:?}, usart[5]: {=bool:?}, usb: {=bool:?}, wdog[0]: {=bool:?}, wdog[1]: {=bool:?}, wtimer[0]: {=bool:?}, wtimer[1]: {=bool:?}, wtimer[2]: {=bool:?}, wtimer[3]: {=bool:?} }}",
            self.pcnt(0usize),
            self.pcnt(1usize),
            self.pcnt(2usize),
            self.qspi0(),
            self.rmu(),
            self.rtc(),
            self.rtcc(),
            self.sdio(),
            self.smu(),
            self.timer(0usize),
            self.timer(1usize),
            self.timer(2usize),
            self.timer(3usize),
            self.timer(4usize),
            self.timer(5usize),
            self.timer(6usize),
            self.trng0(),
            self.uart(0usize),
            self.uart(1usize),
            self.usart(0usize),
            self.usart(1usize),
            self.usart(2usize),
            self.usart(3usize),
            self.usart(4usize),
            self.usart(5usize),
            self.usb(),
            self.wdog(0usize),
            self.wdog(1usize),
            self.wtimer(0usize),
            self.wtimer(1usize),
            self.wtimer(2usize),
            self.wtimer(3usize)
        )
    }
}
