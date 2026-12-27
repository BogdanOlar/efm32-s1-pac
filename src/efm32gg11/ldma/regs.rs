#[doc = "Channel Configuration Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChCfg(pub u32);
impl ChCfg {
    #[doc = "Arbitration Slot Number Select."]
    #[must_use]
    #[inline(always)]
    pub const fn arbslots(&self) -> super::vals::ChCfgArbslots {
        let val = (self.0 >> 16usize) & 0x03;
        super::vals::ChCfgArbslots::from_bits(val as u8)
    }
    #[doc = "Arbitration Slot Number Select."]
    #[inline(always)]
    pub const fn set_arbslots(&mut self, val: super::vals::ChCfgArbslots) {
        self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
    }
    #[doc = "Source Address Increment Sign."]
    #[must_use]
    #[inline(always)]
    pub const fn srcincsign(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Source Address Increment Sign."]
    #[inline(always)]
    pub const fn set_srcincsign(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Destination Address Increment Sign."]
    #[must_use]
    #[inline(always)]
    pub const fn dstincsign(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Destination Address Increment Sign."]
    #[inline(always)]
    pub const fn set_dstincsign(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
}
impl Default for ChCfg {
    #[inline(always)]
    fn default() -> ChCfg {
        ChCfg(0)
    }
}
impl core::fmt::Debug for ChCfg {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChCfg")
            .field("arbslots", &self.arbslots())
            .field("srcincsign", &self.srcincsign())
            .field("dstincsign", &self.dstincsign())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChCfg {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChCfg {{ arbslots: {:?}, srcincsign: {=bool:?}, dstincsign: {=bool:?} }}",
            self.arbslots(),
            self.srcincsign(),
            self.dstincsign()
        )
    }
}
#[doc = "Channel Descriptor Control Word Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChCtrl(pub u32);
impl ChCtrl {
    #[doc = "DMA Structure Type."]
    #[must_use]
    #[inline(always)]
    pub const fn structtype(&self) -> super::vals::ChCtrlStructtype {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::ChCtrlStructtype::from_bits(val as u8)
    }
    #[doc = "DMA Structure Type."]
    #[inline(always)]
    pub const fn set_structtype(&mut self, val: super::vals::ChCtrlStructtype) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Structure DMA Transfer Request."]
    #[must_use]
    #[inline(always)]
    pub const fn structreq(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Structure DMA Transfer Request."]
    #[inline(always)]
    pub const fn set_structreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "DMA Unit Data Transfer Count."]
    #[must_use]
    #[inline(always)]
    pub const fn xfercnt(&self) -> u16 {
        let val = (self.0 >> 4usize) & 0x07ff;
        val as u16
    }
    #[doc = "DMA Unit Data Transfer Count."]
    #[inline(always)]
    pub const fn set_xfercnt(&mut self, val: u16) {
        self.0 = (self.0 & !(0x07ff << 4usize)) | (((val as u32) & 0x07ff) << 4usize);
    }
    #[doc = "Endian Byte Swap."]
    #[must_use]
    #[inline(always)]
    pub const fn byteswap(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Endian Byte Swap."]
    #[inline(always)]
    pub const fn set_byteswap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Block Transfer Size."]
    #[must_use]
    #[inline(always)]
    pub const fn blocksize(&self) -> super::vals::ChCtrlBlocksize {
        let val = (self.0 >> 16usize) & 0x0f;
        super::vals::ChCtrlBlocksize::from_bits(val as u8)
    }
    #[doc = "Block Transfer Size."]
    #[inline(always)]
    pub const fn set_blocksize(&mut self, val: super::vals::ChCtrlBlocksize) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
    }
    #[doc = "DMA Operation Done Interrupt Flag Set Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn doneifsen(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Operation Done Interrupt Flag Set Enable."]
    #[inline(always)]
    pub const fn set_doneifsen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "DMA Request Transfer Mode Select."]
    #[must_use]
    #[inline(always)]
    pub const fn reqmode(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "DMA Request Transfer Mode Select."]
    #[inline(always)]
    pub const fn set_reqmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Decrement Loop Count."]
    #[must_use]
    #[inline(always)]
    pub const fn decloopcnt(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Decrement Loop Count."]
    #[inline(always)]
    pub const fn set_decloopcnt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
    }
    #[doc = "Ignore Sreq."]
    #[must_use]
    #[inline(always)]
    pub const fn ignoresreq(&self) -> bool {
        let val = (self.0 >> 23usize) & 0x01;
        val != 0
    }
    #[doc = "Ignore Sreq."]
    #[inline(always)]
    pub const fn set_ignoresreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
    }
    #[doc = "Source Address Increment Size."]
    #[must_use]
    #[inline(always)]
    pub const fn srcinc(&self) -> super::vals::ChCtrlSrcinc {
        let val = (self.0 >> 24usize) & 0x03;
        super::vals::ChCtrlSrcinc::from_bits(val as u8)
    }
    #[doc = "Source Address Increment Size."]
    #[inline(always)]
    pub const fn set_srcinc(&mut self, val: super::vals::ChCtrlSrcinc) {
        self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
    }
    #[doc = "Unit Data Transfer Size."]
    #[must_use]
    #[inline(always)]
    pub const fn size(&self) -> super::vals::ChCtrlSize {
        let val = (self.0 >> 26usize) & 0x03;
        super::vals::ChCtrlSize::from_bits(val as u8)
    }
    #[doc = "Unit Data Transfer Size."]
    #[inline(always)]
    pub const fn set_size(&mut self, val: super::vals::ChCtrlSize) {
        self.0 = (self.0 & !(0x03 << 26usize)) | (((val.to_bits() as u32) & 0x03) << 26usize);
    }
    #[doc = "Destination Address Increment Size."]
    #[must_use]
    #[inline(always)]
    pub const fn dstinc(&self) -> super::vals::ChCtrlDstinc {
        let val = (self.0 >> 28usize) & 0x03;
        super::vals::ChCtrlDstinc::from_bits(val as u8)
    }
    #[doc = "Destination Address Increment Size."]
    #[inline(always)]
    pub const fn set_dstinc(&mut self, val: super::vals::ChCtrlDstinc) {
        self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
    }
    #[doc = "Source Addressing Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn srcmode(&self) -> bool {
        let val = (self.0 >> 30usize) & 0x01;
        val != 0
    }
    #[doc = "Source Addressing Mode."]
    #[inline(always)]
    pub const fn set_srcmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
    }
    #[doc = "Destination Addressing Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dstmode(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Destination Addressing Mode."]
    #[inline(always)]
    pub const fn set_dstmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("structtype", &self.structtype())
            .field("structreq", &self.structreq())
            .field("xfercnt", &self.xfercnt())
            .field("byteswap", &self.byteswap())
            .field("blocksize", &self.blocksize())
            .field("doneifsen", &self.doneifsen())
            .field("reqmode", &self.reqmode())
            .field("decloopcnt", &self.decloopcnt())
            .field("ignoresreq", &self.ignoresreq())
            .field("srcinc", &self.srcinc())
            .field("size", &self.size())
            .field("dstinc", &self.dstinc())
            .field("srcmode", &self.srcmode())
            .field("dstmode", &self.dstmode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChCtrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChCtrl {{ structtype: {:?}, structreq: {=bool:?}, xfercnt: {=u16:?}, byteswap: {=bool:?}, blocksize: {:?}, doneifsen: {=bool:?}, reqmode: {=bool:?}, decloopcnt: {=bool:?}, ignoresreq: {=bool:?}, srcinc: {:?}, size: {:?}, dstinc: {:?}, srcmode: {=bool:?}, dstmode: {=bool:?} }}",
            self.structtype(),
            self.structreq(),
            self.xfercnt(),
            self.byteswap(),
            self.blocksize(),
            self.doneifsen(),
            self.reqmode(),
            self.decloopcnt(),
            self.ignoresreq(),
            self.srcinc(),
            self.size(),
            self.dstinc(),
            self.srcmode(),
            self.dstmode()
        )
    }
}
#[doc = "Channel Descriptor Link Structure Address Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChLink(pub u32);
impl ChLink {
    #[doc = "Link Structure Addressing Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn linkmode(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Link Structure Addressing Mode."]
    #[inline(always)]
    pub const fn set_linkmode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Link Next Structure."]
    #[must_use]
    #[inline(always)]
    pub const fn link(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Link Next Structure."]
    #[inline(always)]
    pub const fn set_link(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Link Structure Address."]
    #[must_use]
    #[inline(always)]
    pub const fn linkaddr(&self) -> u32 {
        let val = (self.0 >> 2usize) & 0x3fff_ffff;
        val as u32
    }
    #[doc = "Link Structure Address."]
    #[inline(always)]
    pub const fn set_linkaddr(&mut self, val: u32) {
        self.0 = (self.0 & !(0x3fff_ffff << 2usize)) | (((val as u32) & 0x3fff_ffff) << 2usize);
    }
}
impl Default for ChLink {
    #[inline(always)]
    fn default() -> ChLink {
        ChLink(0)
    }
}
impl core::fmt::Debug for ChLink {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChLink")
            .field("linkmode", &self.linkmode())
            .field("link", &self.link())
            .field("linkaddr", &self.linkaddr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChLink {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChLink {{ linkmode: {=bool:?}, link: {=bool:?}, linkaddr: {=u32:?} }}",
            self.linkmode(),
            self.link(),
            self.linkaddr()
        )
    }
}
#[doc = "Channel Loop Counter Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChLoop(pub u32);
impl ChLoop {
    #[doc = "Linked Structure Sequence Loop Counter."]
    #[must_use]
    #[inline(always)]
    pub const fn loopcnt(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Linked Structure Sequence Loop Counter."]
    #[inline(always)]
    pub const fn set_loopcnt(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for ChLoop {
    #[inline(always)]
    fn default() -> ChLoop {
        ChLoop(0)
    }
}
impl core::fmt::Debug for ChLoop {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChLoop")
            .field("loopcnt", &self.loopcnt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChLoop {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "ChLoop {{ loopcnt: {=u8:?} }}", self.loopcnt())
    }
}
#[doc = "Channel Peripheral Request Select Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChReqsel(pub u32);
impl ChReqsel {
    #[doc = "Signal Select."]
    #[must_use]
    #[inline(always)]
    pub const fn sigsel(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Signal Select."]
    #[inline(always)]
    pub const fn set_sigsel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Source Select."]
    #[must_use]
    #[inline(always)]
    pub const fn sourcesel(&self) -> super::vals::ChReqselSourcesel {
        let val = (self.0 >> 16usize) & 0x3f;
        super::vals::ChReqselSourcesel::from_bits(val as u8)
    }
    #[doc = "Source Select."]
    #[inline(always)]
    pub const fn set_sourcesel(&mut self, val: super::vals::ChReqselSourcesel) {
        self.0 = (self.0 & !(0x3f << 16usize)) | (((val.to_bits() as u32) & 0x3f) << 16usize);
    }
}
impl Default for ChReqsel {
    #[inline(always)]
    fn default() -> ChReqsel {
        ChReqsel(0)
    }
}
impl core::fmt::Debug for ChReqsel {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChReqsel")
            .field("sigsel", &self.sigsel())
            .field("sourcesel", &self.sourcesel())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChReqsel {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChReqsel {{ sigsel: {=u8:?}, sourcesel: {:?} }}",
            self.sigsel(),
            self.sourcesel()
        )
    }
}
#[doc = "DMA Channel Busy Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Chbusy(pub u32);
impl Chbusy {
    #[doc = "Channels Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn busy(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Channels Busy."]
    #[inline(always)]
    pub const fn set_busy(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Chbusy {
    #[inline(always)]
    fn default() -> Chbusy {
        Chbusy(0)
    }
}
impl core::fmt::Debug for Chbusy {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Chbusy")
            .field("busy", &self.busy())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Chbusy {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Chbusy {{ busy: {=u32:?} }}", self.busy())
    }
}
#[doc = "DMA Channel Linking Done Register (Single-Cycle RMW)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Chdone(pub u32);
impl Chdone {
    #[doc = "DMA Channel Linking or Done."]
    #[must_use]
    #[inline(always)]
    pub const fn chdone(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DMA Channel Linking or Done."]
    #[inline(always)]
    pub const fn set_chdone(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Chdone {
    #[inline(always)]
    fn default() -> Chdone {
        Chdone(0)
    }
}
impl core::fmt::Debug for Chdone {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Chdone")
            .field("chdone", &self.chdone())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Chdone {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Chdone {{ chdone: {=u32:?} }}", self.chdone())
    }
}
#[doc = "DMA Channel Enable Register (Single-Cycle RMW)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Chen(pub u32);
impl Chen {
    #[doc = "Channel Enables."]
    #[must_use]
    #[inline(always)]
    pub const fn chen(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Channel Enables."]
    #[inline(always)]
    pub const fn set_chen(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Chen {
    #[inline(always)]
    fn default() -> Chen {
        Chen(0)
    }
}
impl core::fmt::Debug for Chen {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Chen").field("chen", &self.chen()).finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Chen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Chen {{ chen: {=u32:?} }}", self.chen())
    }
}
#[doc = "DMA Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Synchronization PRS Set Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn syncprsseten(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Synchronization PRS Set Enable."]
    #[inline(always)]
    pub const fn set_syncprsseten(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
    #[doc = "Synchronization PRS Clear Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn syncprsclren(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0xff;
        val as u8
    }
    #[doc = "Synchronization PRS Clear Enable."]
    #[inline(always)]
    pub const fn set_syncprsclren(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
    }
    #[doc = "Number of Fixed Priority Channels."]
    #[must_use]
    #[inline(always)]
    pub const fn numfixed(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x1f;
        val as u8
    }
    #[doc = "Number of Fixed Priority Channels."]
    #[inline(always)]
    pub const fn set_numfixed(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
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
            .field("syncprsseten", &self.syncprsseten())
            .field("syncprsclren", &self.syncprsclren())
            .field("numfixed", &self.numfixed())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ syncprsseten: {=u8:?}, syncprsclren: {=u8:?}, numfixed: {=u8:?} }}",
            self.syncprsseten(),
            self.syncprsclren(),
            self.numfixed()
        )
    }
}
#[doc = "DMA Channel Debug Halt Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dbghalt(pub u32);
impl Dbghalt {
    #[doc = "DMA Debug Halt."]
    #[must_use]
    #[inline(always)]
    pub const fn dbghalt(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DMA Debug Halt."]
    #[inline(always)]
    pub const fn set_dbghalt(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Dbghalt {
    #[inline(always)]
    fn default() -> Dbghalt {
        Dbghalt(0)
    }
}
impl core::fmt::Debug for Dbghalt {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Dbghalt")
            .field("dbghalt", &self.dbghalt())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Dbghalt {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Dbghalt {{ dbghalt: {=u32:?} }}", self.dbghalt())
    }
}
#[doc = "Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ien(pub u32);
impl Ien {
    #[doc = "DONE Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn done(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DONE Interrupt Enable."]
    #[inline(always)]
    pub const fn set_done(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
    #[doc = "ERROR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn error(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "ERROR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_error(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("done", &self.done())
            .field("error", &self.error())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ien {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ien {{ done: {=u32:?}, error: {=bool:?} }}",
            self.done(),
            self.error()
        )
    }
}
#[doc = "Interrupt Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct If(pub u32);
impl If {
    #[doc = "DMA Structure Operation Done Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn done(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DMA Structure Operation Done Interrupt Flag."]
    #[inline(always)]
    pub const fn set_done(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
    #[doc = "Transfer Error Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn error(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Transfer Error Interrupt Flag."]
    #[inline(always)]
    pub const fn set_error(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("done", &self.done())
            .field("error", &self.error())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for If {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "If {{ done: {=u32:?}, error: {=bool:?} }}",
            self.done(),
            self.error()
        )
    }
}
#[doc = "Interrupt Flag Set Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ifs(pub u32);
impl Ifs {
    #[doc = "Set DONE Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn done(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Set DONE Interrupt Flag."]
    #[inline(always)]
    pub const fn set_done(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
    #[doc = "Set ERROR Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn error(&self) -> bool {
        let val = (self.0 >> 31usize) & 0x01;
        val != 0
    }
    #[doc = "Set ERROR Interrupt Flag."]
    #[inline(always)]
    pub const fn set_error(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
            .field("done", &self.done())
            .field("error", &self.error())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ifs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ifs {{ done: {=u32:?}, error: {=bool:?} }}",
            self.done(),
            self.error()
        )
    }
}
#[doc = "DMA Channel Link Load Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Linkload(pub u32);
impl Linkload {
    #[doc = "DMA Link Loads."]
    #[must_use]
    #[inline(always)]
    pub const fn linkload(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DMA Link Loads."]
    #[inline(always)]
    pub const fn set_linkload(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Linkload {
    #[inline(always)]
    fn default() -> Linkload {
        Linkload(0)
    }
}
impl core::fmt::Debug for Linkload {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Linkload")
            .field("linkload", &self.linkload())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Linkload {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Linkload {{ linkload: {=u32:?} }}", self.linkload())
    }
}
#[doc = "DMA Channel Request Clear Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Reqclear(pub u32);
impl Reqclear {
    #[doc = "DMA Request Clear."]
    #[must_use]
    #[inline(always)]
    pub const fn reqclear(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DMA Request Clear."]
    #[inline(always)]
    pub const fn set_reqclear(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Reqclear {
    #[inline(always)]
    fn default() -> Reqclear {
        Reqclear(0)
    }
}
impl core::fmt::Debug for Reqclear {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Reqclear")
            .field("reqclear", &self.reqclear())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Reqclear {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Reqclear {{ reqclear: {=u32:?} }}", self.reqclear())
    }
}
#[doc = "DMA Channel Request Disable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Reqdis(pub u32);
impl Reqdis {
    #[doc = "DMA Request Disables."]
    #[must_use]
    #[inline(always)]
    pub const fn reqdis(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DMA Request Disables."]
    #[inline(always)]
    pub const fn set_reqdis(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Reqdis {
    #[inline(always)]
    fn default() -> Reqdis {
        Reqdis(0)
    }
}
impl core::fmt::Debug for Reqdis {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Reqdis")
            .field("reqdis", &self.reqdis())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Reqdis {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Reqdis {{ reqdis: {=u32:?} }}", self.reqdis())
    }
}
#[doc = "DMA Channel Requests Pending Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Reqpend(pub u32);
impl Reqpend {
    #[doc = "DMA Requests Pending."]
    #[must_use]
    #[inline(always)]
    pub const fn reqpend(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "DMA Requests Pending."]
    #[inline(always)]
    pub const fn set_reqpend(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Reqpend {
    #[inline(always)]
    fn default() -> Reqpend {
        Reqpend(0)
    }
}
impl core::fmt::Debug for Reqpend {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Reqpend")
            .field("reqpend", &self.reqpend())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Reqpend {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Reqpend {{ reqpend: {=u32:?} }}", self.reqpend())
    }
}
#[doc = "DMA Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status(pub u32);
impl Status {
    #[doc = "Any DMA Channel Busy."]
    #[must_use]
    #[inline(always)]
    pub const fn anybusy(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Any DMA Channel Busy."]
    #[inline(always)]
    pub const fn set_anybusy(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Any DMA Channel Request Pending."]
    #[must_use]
    #[inline(always)]
    pub const fn anyreq(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Any DMA Channel Request Pending."]
    #[inline(always)]
    pub const fn set_anyreq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Granted Channel Number."]
    #[must_use]
    #[inline(always)]
    pub const fn chgrant(&self) -> u8 {
        let val = (self.0 >> 3usize) & 0x1f;
        val as u8
    }
    #[doc = "Granted Channel Number."]
    #[inline(always)]
    pub const fn set_chgrant(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 3usize)) | (((val as u32) & 0x1f) << 3usize);
    }
    #[doc = "Errant Channel Number."]
    #[must_use]
    #[inline(always)]
    pub const fn cherror(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "Errant Channel Number."]
    #[inline(always)]
    pub const fn set_cherror(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
    #[doc = "FIFO Level."]
    #[must_use]
    #[inline(always)]
    pub const fn fifolevel(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x1f;
        val as u8
    }
    #[doc = "FIFO Level."]
    #[inline(always)]
    pub const fn set_fifolevel(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
    }
    #[doc = "Number of Channels."]
    #[must_use]
    #[inline(always)]
    pub const fn chnum(&self) -> u8 {
        let val = (self.0 >> 24usize) & 0x1f;
        val as u8
    }
    #[doc = "Number of Channels."]
    #[inline(always)]
    pub const fn set_chnum(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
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
            .field("anybusy", &self.anybusy())
            .field("anyreq", &self.anyreq())
            .field("chgrant", &self.chgrant())
            .field("cherror", &self.cherror())
            .field("fifolevel", &self.fifolevel())
            .field("chnum", &self.chnum())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Status {{ anybusy: {=bool:?}, anyreq: {=bool:?}, chgrant: {=u8:?}, cherror: {=u8:?}, fifolevel: {=u8:?}, chnum: {=u8:?} }}",
            self.anybusy(),
            self.anyreq(),
            self.chgrant(),
            self.cherror(),
            self.fifolevel(),
            self.chnum()
        )
    }
}
#[doc = "DMA Channel Software Transfer Request Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Swreq(pub u32);
impl Swreq {
    #[doc = "Software Transfer Requests."]
    #[must_use]
    #[inline(always)]
    pub const fn swreq(&self) -> u32 {
        let val = (self.0 >> 0usize) & 0x00ff_ffff;
        val as u32
    }
    #[doc = "Software Transfer Requests."]
    #[inline(always)]
    pub const fn set_swreq(&mut self, val: u32) {
        self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
    }
}
impl Default for Swreq {
    #[inline(always)]
    fn default() -> Swreq {
        Swreq(0)
    }
}
impl core::fmt::Debug for Swreq {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Swreq")
            .field("swreq", &self.swreq())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Swreq {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Swreq {{ swreq: {=u32:?} }}", self.swreq())
    }
}
#[doc = "DMA Synchronization Trigger Register (Single-Cycle RMW)."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sync(pub u32);
impl Sync {
    #[doc = "Synchronization Trigger."]
    #[must_use]
    #[inline(always)]
    pub const fn synctrig(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0xff;
        val as u8
    }
    #[doc = "Synchronization Trigger."]
    #[inline(always)]
    pub const fn set_synctrig(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
    }
}
impl Default for Sync {
    #[inline(always)]
    fn default() -> Sync {
        Sync(0)
    }
}
impl core::fmt::Debug for Sync {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sync")
            .field("synctrig", &self.synctrig())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sync {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Sync {{ synctrig: {=u8:?} }}", self.synctrig())
    }
}
