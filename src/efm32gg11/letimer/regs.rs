#[doc = "Command Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd(pub u32);
impl Cmd {
    #[doc = "Start LETIMER."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Start LETIMER."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Stop LETIMER."]
    #[must_use]
    #[inline(always)]
    pub const fn stop(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Stop LETIMER."]
    #[inline(always)]
    pub const fn set_stop(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Clear LETIMER."]
    #[must_use]
    #[inline(always)]
    pub const fn clear(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Clear LETIMER."]
    #[inline(always)]
    pub const fn set_clear(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Clear Toggle Output 0."]
    #[must_use]
    #[inline(always)]
    pub const fn cto(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Clear Toggle Output 0."]
    #[inline(always)]
    pub const fn set_cto(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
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
            .field("start", &self.start())
            .field("stop", &self.stop())
            .field("clear", &self.clear())
            .field("cto[0]", &self.cto(0usize))
            .field("cto[1]", &self.cto(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cmd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cmd {{ start: {=bool:?}, stop: {=bool:?}, clear: {=bool:?}, cto[0]: {=bool:?}, cto[1]: {=bool:?} }}",
            self.start(),
            self.stop(),
            self.clear(),
            self.cto(0usize),
            self.cto(1usize)
        )
    }
}
#[doc = "Counter Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cnt(pub u32);
impl Cnt {
    #[doc = "Counter Value."]
    #[must_use]
    #[inline(always)]
    pub const fn cnt(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Counter Value."]
    #[inline(always)]
    pub const fn set_cnt(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Cnt {
    #[inline(always)]
    fn default() -> Cnt {
        Cnt(0)
    }
}
impl core::fmt::Debug for Cnt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Cnt").field("cnt", &self.cnt()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cnt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Cnt {{ cnt: {=u16:?} }}", self.cnt())
    }
}
#[doc = "Compare Value Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Comp(pub u32);
impl Comp {
    #[doc = "Compare Value 0."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Compare Value 0."]
    #[inline(always)]
    pub const fn set_comp(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Comp {
    #[inline(always)]
    fn default() -> Comp {
        Comp(0)
    }
}
impl core::fmt::Debug for Comp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Comp").field("comp", &self.comp()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Comp {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Comp {{ comp: {=u16:?} }}", self.comp())
    }
}
#[doc = "Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Repeat Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn repmode(&self) -> super::vals::Repmode {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Repmode::from_bits(val as u8)
    }
    #[doc = "Repeat Mode."]
    #[inline(always)]
    pub const fn set_repmode(&mut self, val: super::vals::Repmode) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Underflow Output Action 0."]
    #[must_use]
    #[inline(always)]
    pub const fn ufoa(&self, n: usize) -> super::vals::Ufoa {
        assert!(n < 2usize);
        let offs = 2usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::Ufoa::from_bits(val as u8)
    }
    #[doc = "Underflow Output Action 0."]
    #[inline(always)]
    pub const fn set_ufoa(&mut self, n: usize, val: super::vals::Ufoa) {
        assert!(n < 2usize);
        let offs = 2usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
    }
    #[doc = "Output 0 Polarity."]
    #[must_use]
    #[inline(always)]
    pub const fn opol(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Output 0 Polarity."]
    #[inline(always)]
    pub const fn set_opol(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 6usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Buffered Top."]
    #[must_use]
    #[inline(always)]
    pub const fn buftop(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "Buffered Top."]
    #[inline(always)]
    pub const fn set_buftop(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "Compare Value 0 is Top Value."]
    #[must_use]
    #[inline(always)]
    pub const fn comp0top(&self) -> bool {
        let val = (self.0 >> 9usize) & 0x01;
        val != 0
    }
    #[doc = "Compare Value 0 is Top Value."]
    #[inline(always)]
    pub const fn set_comp0top(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
    }
    #[doc = "Debug Mode Run Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn debugrun(&self) -> bool {
        let val = (self.0 >> 12usize) & 0x01;
        val != 0
    }
    #[doc = "Debug Mode Run Enable."]
    #[inline(always)]
    pub const fn set_debugrun(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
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
            .field("repmode", &self.repmode())
            .field("ufoa[0]", &self.ufoa(0usize))
            .field("ufoa[1]", &self.ufoa(1usize))
            .field("opol[0]", &self.opol(0usize))
            .field("opol[1]", &self.opol(1usize))
            .field("buftop", &self.buftop())
            .field("comp0top", &self.comp0top())
            .field("debugrun", &self.debugrun())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ repmode: {:?}, ufoa[0]: {:?}, ufoa[1]: {:?}, opol[0]: {=bool:?}, opol[1]: {=bool:?}, buftop: {=bool:?}, comp0top: {=bool:?}, debugrun: {=bool:?} }}",
            self.repmode(),
            self.ufoa(0usize),
            self.ufoa(1usize),
            self.opol(0usize),
            self.opol(1usize),
            self.buftop(),
            self.comp0top(),
            self.debugrun()
        )
    }
}
#[doc = "Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ien(pub u32);
impl Ien {
    #[doc = "COMP0 Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "COMP0 Interrupt Enable."]
    #[inline(always)]
    pub const fn set_comp(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "UF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn uf(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "UF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_uf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "REP0 Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn rep(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "REP0 Interrupt Enable."]
    #[inline(always)]
    pub const fn set_rep(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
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
            .field("comp[0]", &self.comp(0usize))
            .field("comp[1]", &self.comp(1usize))
            .field("uf", &self.uf())
            .field("rep[0]", &self.rep(0usize))
            .field("rep[1]", &self.rep(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ien {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ien {{ comp[0]: {=bool:?}, comp[1]: {=bool:?}, uf: {=bool:?}, rep[0]: {=bool:?}, rep[1]: {=bool:?} }}",
            self.comp(0usize),
            self.comp(1usize),
            self.uf(),
            self.rep(0usize),
            self.rep(1usize)
        )
    }
}
#[doc = "Interrupt Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct If(pub u32);
impl If {
    #[doc = "Compare Match 0 Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Compare Match 0 Interrupt Flag."]
    #[inline(always)]
    pub const fn set_comp(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Underflow Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn uf(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Underflow Interrupt Flag."]
    #[inline(always)]
    pub const fn set_uf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Repeat Counter 0 Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rep(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Repeat Counter 0 Interrupt Flag."]
    #[inline(always)]
    pub const fn set_rep(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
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
            .field("comp[0]", &self.comp(0usize))
            .field("comp[1]", &self.comp(1usize))
            .field("uf", &self.uf())
            .field("rep[0]", &self.rep(0usize))
            .field("rep[1]", &self.rep(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for If {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "If {{ comp[0]: {=bool:?}, comp[1]: {=bool:?}, uf: {=bool:?}, rep[0]: {=bool:?}, rep[1]: {=bool:?} }}",
            self.comp(0usize),
            self.comp(1usize),
            self.uf(),
            self.rep(0usize),
            self.rep(1usize)
        )
    }
}
#[doc = "Interrupt Flag Set Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ifs(pub u32);
impl Ifs {
    #[doc = "Set COMP0 Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set COMP0 Interrupt Flag."]
    #[inline(always)]
    pub const fn set_comp(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set UF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn uf(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Set UF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_uf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Set REP0 Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn rep(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set REP0 Interrupt Flag."]
    #[inline(always)]
    pub const fn set_rep(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 3usize + n * 1usize;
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
            .field("comp[0]", &self.comp(0usize))
            .field("comp[1]", &self.comp(1usize))
            .field("uf", &self.uf())
            .field("rep[0]", &self.rep(0usize))
            .field("rep[1]", &self.rep(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ifs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ifs {{ comp[0]: {=bool:?}, comp[1]: {=bool:?}, uf: {=bool:?}, rep[0]: {=bool:?}, rep[1]: {=bool:?} }}",
            self.comp(0usize),
            self.comp(1usize),
            self.uf(),
            self.rep(0usize),
            self.rep(1usize)
        )
    }
}
#[doc = "PRS Input Select Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Prssel(pub u32);
impl Prssel {
    #[doc = "PRS Start Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prsstartsel(&self) -> super::vals::Prsstartsel {
        let val = (self.0 >> 0usize) & 0x1f;
        super::vals::Prsstartsel::from_bits(val as u8)
    }
    #[doc = "PRS Start Select."]
    #[inline(always)]
    pub const fn set_prsstartsel(&mut self, val: super::vals::Prsstartsel) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val.to_bits() as u32) & 0x1f) << 0usize);
    }
    #[doc = "PRS Stop Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prsstopsel(&self) -> super::vals::Prsstopsel {
        let val = (self.0 >> 6usize) & 0x1f;
        super::vals::Prsstopsel::from_bits(val as u8)
    }
    #[doc = "PRS Stop Select."]
    #[inline(always)]
    pub const fn set_prsstopsel(&mut self, val: super::vals::Prsstopsel) {
        self.0 = (self.0 & !(0x1f << 6usize)) | (((val.to_bits() as u32) & 0x1f) << 6usize);
    }
    #[doc = "PRS Clear Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prsclearsel(&self) -> super::vals::Prsclearsel {
        let val = (self.0 >> 12usize) & 0x1f;
        super::vals::Prsclearsel::from_bits(val as u8)
    }
    #[doc = "PRS Clear Select."]
    #[inline(always)]
    pub const fn set_prsclearsel(&mut self, val: super::vals::Prsclearsel) {
        self.0 = (self.0 & !(0x1f << 12usize)) | (((val.to_bits() as u32) & 0x1f) << 12usize);
    }
    #[doc = "PRS Start Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn prsstartmode(&self) -> super::vals::Prsstartmode {
        let val = (self.0 >> 18usize) & 0x03;
        super::vals::Prsstartmode::from_bits(val as u8)
    }
    #[doc = "PRS Start Mode."]
    #[inline(always)]
    pub const fn set_prsstartmode(&mut self, val: super::vals::Prsstartmode) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
    }
    #[doc = "PRS Stop Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn prsstopmode(&self) -> super::vals::Prsstopmode {
        let val = (self.0 >> 22usize) & 0x03;
        super::vals::Prsstopmode::from_bits(val as u8)
    }
    #[doc = "PRS Stop Mode."]
    #[inline(always)]
    pub const fn set_prsstopmode(&mut self, val: super::vals::Prsstopmode) {
        self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
    }
    #[doc = "PRS Clear Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn prsclearmode(&self) -> super::vals::Prsclearmode {
        let val = (self.0 >> 26usize) & 0x03;
        super::vals::Prsclearmode::from_bits(val as u8)
    }
    #[doc = "PRS Clear Mode."]
    #[inline(always)]
    pub const fn set_prsclearmode(&mut self, val: super::vals::Prsclearmode) {
        self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
    }
}
impl Default for Prssel {
    #[inline(always)]
    fn default() -> Prssel {
        Prssel(0)
    }
}
impl core::fmt::Debug for Prssel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Prssel")
            .field("prsstartsel", &self.prsstartsel())
            .field("prsstopsel", &self.prsstopsel())
            .field("prsclearsel", &self.prsclearsel())
            .field("prsstartmode", &self.prsstartmode())
            .field("prsstopmode", &self.prsstopmode())
            .field("prsclearmode", &self.prsclearmode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Prssel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Prssel {{ prsstartsel: {:?}, prsstopsel: {:?}, prsclearsel: {:?}, prsstartmode: {:?}, prsstopmode: {:?}, prsclearmode: {:?} }}",
            self.prsstartsel(),
            self.prsstopsel(),
            self.prsclearsel(),
            self.prsstartmode(),
            self.prsstopmode(),
            self.prsclearmode()
        )
    }
}
#[doc = "Repeat Counter Register 0."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rep(pub u32);
impl Rep {
    #[doc = "Repeat Counter 0."]
    #[must_use]
    #[inline(always)]
    pub const fn rep(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Repeat Counter 0."]
    #[inline(always)]
    pub const fn set_rep(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Rep {
    #[inline(always)]
    fn default() -> Rep {
        Rep(0)
    }
}
impl core::fmt::Debug for Rep {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Rep").field("rep", &self.rep()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Rep {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Rep {{ rep: {=u8:?} }}", self.rep())
    }
}
#[doc = "I/O Routing Location Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Routeloc0(pub u32);
impl Routeloc0 {
    #[doc = "I/O Location."]
    #[must_use]
    #[inline(always)]
    pub const fn out_loc(&self, n: usize) -> super::vals::OutLoc {
        assert!(n < 2usize);
        let offs = 0usize + n * 8usize;
        let val = (self.0 >> offs) & 0x3f;
        super::vals::OutLoc::from_bits(val as u8)
    }
    #[doc = "I/O Location."]
    #[inline(always)]
    pub const fn set_out_loc(&mut self, n: usize, val: super::vals::OutLoc) {
        assert!(n < 2usize);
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
            .field("out_loc[0]", &self.out_loc(0usize))
            .field("out_loc[1]", &self.out_loc(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Routeloc0 {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Routeloc0 {{ out_loc[0]: {:?}, out_loc[1]: {:?} }}",
            self.out_loc(0usize),
            self.out_loc(1usize)
        )
    }
}
#[doc = "I/O Routing Pin Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Routepen(pub u32);
impl Routepen {
    #[doc = "Output 0 Pin Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn out_pen(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Output 0 Pin Enable."]
    #[inline(always)]
    pub const fn set_out_pen(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
            .field("out_pen[0]", &self.out_pen(0usize))
            .field("out_pen[1]", &self.out_pen(1usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Routepen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Routepen {{ out_pen[0]: {=bool:?}, out_pen[1]: {=bool:?} }}",
            self.out_pen(0usize),
            self.out_pen(1usize)
        )
    }
}
#[doc = "Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status(pub u32);
impl Status {
    #[doc = "LETIMER Running."]
    #[must_use]
    #[inline(always)]
    pub const fn running(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "LETIMER Running."]
    #[inline(always)]
    pub const fn set_running(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            .field("running", &self.running())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Status {{ running: {=bool:?} }}", self.running())
    }
}
#[doc = "Synchronization Busy Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syncbusy(pub u32);
impl Syncbusy {
    #[doc = "CMD Register Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn cmd(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "CMD Register Busy."]
    #[inline(always)]
    pub const fn set_cmd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
            .field("cmd", &self.cmd())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Syncbusy {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Syncbusy {{ cmd: {=bool:?} }}", self.cmd())
    }
}
