#[doc = "CC Channel Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CcCcv(pub u32);
impl CcCcv {
    #[doc = "CC Channel Value."]
    #[must_use]
    #[inline(always)]
    pub const fn ccv(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CC Channel Value."]
    #[inline(always)]
    pub const fn set_ccv(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for CcCcv {
    #[inline(always)]
    fn default() -> CcCcv {
        CcCcv(0)
    }
}
impl core::fmt::Debug for CcCcv {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CcCcv").field("ccv", &self.ccv()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for CcCcv {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "CcCcv {{ ccv: {=u32:?} }}", self.ccv())
    }
}
#[doc = "CC Channel Buffer Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CcCcvb(pub u32);
impl CcCcvb {
    #[doc = "CC Channel Value Buffer."]
    #[must_use]
    #[inline(always)]
    pub const fn ccvb(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CC Channel Value Buffer."]
    #[inline(always)]
    pub const fn set_ccvb(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for CcCcvb {
    #[inline(always)]
    fn default() -> CcCcvb {
        CcCcvb(0)
    }
}
impl core::fmt::Debug for CcCcvb {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CcCcvb")
            .field("ccvb", &self.ccvb())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for CcCcvb {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "CcCcvb {{ ccvb: {=u32:?} }}", self.ccvb())
    }
}
#[doc = "CC Channel Value Peek Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct CcCcvp(pub u32);
impl CcCcvp {
    #[doc = "CC Channel Value Peek."]
    #[must_use]
    #[inline(always)]
    pub const fn ccvp(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "CC Channel Value Peek."]
    #[inline(always)]
    pub const fn set_ccvp(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for CcCcvp {
    #[inline(always)]
    fn default() -> CcCcvp {
        CcCcvp(0)
    }
}
impl core::fmt::Debug for CcCcvp {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CcCcvp")
            .field("ccvp", &self.ccvp())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for CcCcvp {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "CcCcvp {{ ccvp: {=u32:?} }}", self.ccvp())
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
    pub const fn cnt(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Counter Value."]
    #[inline(always)]
    pub const fn set_cnt(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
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
        defmt::write!(f, "Cnt {{ cnt: {=u32:?} }}", self.cnt())
    }
}
#[doc = "Counter Top Value Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Top(pub u32);
impl Top {
    #[doc = "Counter Top Value."]
    #[must_use]
    #[inline(always)]
    pub const fn top(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Counter Top Value."]
    #[inline(always)]
    pub const fn set_top(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Top {
    #[inline(always)]
    fn default() -> Top {
        Top(0)
    }
}
impl core::fmt::Debug for Top {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Top").field("top", &self.top()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Top {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Top {{ top: {=u32:?} }}", self.top())
    }
}
#[doc = "Counter Top Value Buffer Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Topb(pub u32);
impl Topb {
    #[doc = "Counter Top Value Buffer."]
    #[must_use]
    #[inline(always)]
    pub const fn topb(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0xffff_ffff;
        val as u32
    }
    #[doc = "Counter Top Value Buffer."]
    #[inline(always)]
    pub const fn set_topb(&mut self, val: u32) {
        self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
    }
}
impl Default for Topb {
    #[inline(always)]
    fn default() -> Topb {
        Topb(0)
    }
}
impl core::fmt::Debug for Topb {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Topb").field("topb", &self.topb()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Topb {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Topb {{ topb: {=u32:?} }}", self.topb())
    }
}
