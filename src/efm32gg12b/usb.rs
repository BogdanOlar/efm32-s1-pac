#[derive(Copy, Clone, Eq, PartialEq)]
pub struct HostChannel {
    ptr: *mut u8,
}
unsafe impl Send for HostChannel {}
unsafe impl Sync for HostChannel {}
impl HostChannel {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Host Channel x Characteristics Register."]
    #[inline(always)]
    pub const fn char(self) -> crate::common::Reg<regs::HcChar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Host Channel x Split Control Register."]
    #[inline(always)]
    pub const fn splt(self) -> crate::common::Reg<regs::HcSplt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Register."]
    #[inline(always)]
    pub const fn int(self) -> crate::common::Reg<regs::HcInt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Host Channel x Interrupt Mask Register."]
    #[inline(always)]
    pub const fn intmsk(self) -> crate::common::Reg<regs::HcIntmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Host Channel x Transfer Size Register."]
    #[inline(always)]
    pub const fn tsiz(self) -> crate::common::Reg<regs::HcTsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Host Channel x DMA Address Register."]
    #[inline(always)]
    pub const fn dmaaddr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct InEndpoint {
    ptr: *mut u8,
}
unsafe impl Send for InEndpoint {}
unsafe impl Sync for InEndpoint {}
impl InEndpoint {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Device Control IN Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn ctl(self) -> crate::common::Reg<regs::DiepCtl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn int(self) -> crate::common::Reg<regs::DiepInt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn tsiz(self) -> crate::common::Reg<regs::DiepTsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Device IN Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn dmaaddr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO Status Register 1."]
    #[inline(always)]
    pub const fn dtxfsts(self) -> crate::common::Reg<regs::DiepDtxfsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct OutEndpoint {
    ptr: *mut u8,
}
unsafe impl Send for OutEndpoint {}
unsafe impl Sync for OutEndpoint {}
impl OutEndpoint {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Device Control OUT Endpoint x+1 Control Register."]
    #[inline(always)]
    pub const fn ctl(self) -> crate::common::Reg<regs::DoepCtl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Interrupt Register."]
    #[inline(always)]
    pub const fn int(self) -> crate::common::Reg<regs::DoepInt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 Transfer Size Register."]
    #[inline(always)]
    pub const fn tsiz(self) -> crate::common::Reg<regs::DoepTsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Device OUT Endpoint x+1 DMA Address Register."]
    #[inline(always)]
    pub const fn dmaaddr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
}
#[doc = "USB."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usb {
    ptr: *mut u8,
}
unsafe impl Send for Usb {}
unsafe impl Sync for Usb {}
impl Usb {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "System Control Register."]
    #[inline(always)]
    pub const fn ctrl(self) -> crate::common::Reg<regs::Ctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "System Status Register."]
    #[inline(always)]
    pub const fn status(self) -> crate::common::Reg<regs::Status, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Interrupt Flag Register."]
    #[inline(always)]
    pub const fn if_(self) -> crate::common::Reg<regs::If, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Interrupt Flag Set Register."]
    #[inline(always)]
    pub const fn ifs(self) -> crate::common::Reg<regs::Ifs, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Interrupt Flag Clear Register."]
    #[inline(always)]
    pub const fn ifc(self) -> crate::common::Reg<regs::Ifs, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Interrupt Enable Register."]
    #[inline(always)]
    pub const fn ien(self) -> crate::common::Reg<regs::Ien, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "I/O Routing Register."]
    #[inline(always)]
    pub const fn route(self) -> crate::common::Reg<regs::Route, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Charger Detect Configuration Register."]
    #[inline(always)]
    pub const fn cdconf(self) -> crate::common::Reg<regs::Cdconf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "Command Register."]
    #[inline(always)]
    pub const fn cmd(self) -> crate::common::Reg<regs::Cmd, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Data TRIM 1 Values for USB DP and DM."]
    #[inline(always)]
    pub const fn dattrim1(self) -> crate::common::Reg<regs::Dattrim1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "USB LEM Control Register."]
    #[inline(always)]
    pub const fn lemctrl(self) -> crate::common::Reg<regs::Lemctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "I/O Routing Location Register."]
    #[inline(always)]
    pub const fn routeloc0(self) -> crate::common::Reg<regs::Routeloc0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "OTG Control and Status Register."]
    #[inline(always)]
    pub const fn gotgctl(self) -> crate::common::Reg<regs::Gotgctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e000usize) as _) }
    }
    #[doc = "OTG Interrupt Register."]
    #[inline(always)]
    pub const fn gotgint(self) -> crate::common::Reg<regs::Gotgint, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e004usize) as _) }
    }
    #[doc = "AHB Configuration Register."]
    #[inline(always)]
    pub const fn gahbcfg(self) -> crate::common::Reg<regs::Gahbcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e008usize) as _) }
    }
    #[doc = "USB Configuration Register."]
    #[inline(always)]
    pub const fn gusbcfg(self) -> crate::common::Reg<regs::Gusbcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e00cusize) as _) }
    }
    #[doc = "Reset Register."]
    #[inline(always)]
    pub const fn grstctl(self) -> crate::common::Reg<regs::Grstctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e010usize) as _) }
    }
    #[doc = "Interrupt Register."]
    #[inline(always)]
    pub const fn gintsts(self) -> crate::common::Reg<regs::Gintsts, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e014usize) as _) }
    }
    #[doc = "Interrupt Mask Register."]
    #[inline(always)]
    pub const fn gintmsk(self) -> crate::common::Reg<regs::Gintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e018usize) as _) }
    }
    #[doc = "Receive Status Debug Read Register."]
    #[inline(always)]
    pub const fn grxstsr(self) -> crate::common::Reg<regs::Grxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e01cusize) as _) }
    }
    #[doc = "Receive Status Read /Pop Register."]
    #[inline(always)]
    pub const fn grxstsp(self) -> crate::common::Reg<regs::Grxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e020usize) as _) }
    }
    #[doc = "Receive FIFO Size Register."]
    #[inline(always)]
    pub const fn grxfsiz(self) -> crate::common::Reg<regs::Grxfsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e024usize) as _) }
    }
    #[doc = "Non-periodic Transmit FIFO Size Register."]
    #[inline(always)]
    pub const fn gnptxfsiz(self) -> crate::common::Reg<regs::Gnptxfsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e028usize) as _) }
    }
    #[doc = "Non-periodic Transmit FIFO/Queue Status Register."]
    #[inline(always)]
    pub const fn gnptxsts(self) -> crate::common::Reg<regs::Gnptxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e02cusize) as _) }
    }
    #[doc = "Synopsys ID Register."]
    #[inline(always)]
    pub const fn gsnpsid(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e040usize) as _) }
    }
    #[doc = "Global DFIFO Configuration Register."]
    #[inline(always)]
    pub const fn gdfifocfg(self) -> crate::common::Reg<regs::Gdfifocfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e05cusize) as _) }
    }
    #[doc = "Host Periodic Transmit FIFO Size Register."]
    #[inline(always)]
    pub const fn hptxfsiz(self) -> crate::common::Reg<regs::Hptxfsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e100usize) as _) }
    }
    #[doc = "Device IN Endpoint Transmit FIFO Size Register 1."]
    #[inline(always)]
    pub const fn dieptxf(self, n: usize) -> crate::common::Reg<regs::Dieptxf, crate::common::RW> {
        assert!(n < 6usize);
        unsafe {
            crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e104usize + n * 4usize) as _)
        }
    }
    #[doc = "Host Configuration Register."]
    #[inline(always)]
    pub const fn hcfg(self) -> crate::common::Reg<regs::Hcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e400usize) as _) }
    }
    #[doc = "Host Frame Interval Register."]
    #[inline(always)]
    pub const fn hfir(self) -> crate::common::Reg<regs::Hfir, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e404usize) as _) }
    }
    #[doc = "Host Frame Number/Frame Time Remaining Register."]
    #[inline(always)]
    pub const fn hfnum(self) -> crate::common::Reg<regs::Hfnum, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e408usize) as _) }
    }
    #[doc = "Host Periodic Transmit FIFO/Queue Status Register."]
    #[inline(always)]
    pub const fn hptxsts(self) -> crate::common::Reg<regs::Hptxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e410usize) as _) }
    }
    #[doc = "Host All Channels Interrupt Register."]
    #[inline(always)]
    pub const fn haint(self) -> crate::common::Reg<regs::Haint, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e414usize) as _) }
    }
    #[doc = "Host All Channels Interrupt Mask Register."]
    #[inline(always)]
    pub const fn haintmsk(self) -> crate::common::Reg<regs::Haintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e418usize) as _) }
    }
    #[doc = "Host Port Control and Status Register."]
    #[inline(always)]
    pub const fn hprt(self) -> crate::common::Reg<regs::Hprt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e440usize) as _) }
    }
    #[inline(always)]
    pub const fn hc(self, n: usize) -> HostChannel {
        assert!(n < 14usize);
        unsafe { HostChannel::from_ptr(self.ptr.wrapping_add(0x000d_e500usize + n * 32usize) as _) }
    }
    #[doc = "Device Configuration Register."]
    #[inline(always)]
    pub const fn dcfg(self) -> crate::common::Reg<regs::Dcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e800usize) as _) }
    }
    #[doc = "Device Control Register."]
    #[inline(always)]
    pub const fn dctl(self) -> crate::common::Reg<regs::Dctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e804usize) as _) }
    }
    #[doc = "Device Status Register."]
    #[inline(always)]
    pub const fn dsts(self) -> crate::common::Reg<regs::Dsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e808usize) as _) }
    }
    #[doc = "Device IN Endpoint Common Interrupt Mask Register."]
    #[inline(always)]
    pub const fn diepmsk(self) -> crate::common::Reg<regs::Diepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e810usize) as _) }
    }
    #[doc = "Device OUT Endpoint Common Interrupt Mask Register."]
    #[inline(always)]
    pub const fn doepmsk(self) -> crate::common::Reg<regs::Doepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e814usize) as _) }
    }
    #[doc = "Device All Endpoints Interrupt Register."]
    #[inline(always)]
    pub const fn daint(self) -> crate::common::Reg<regs::Daint, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e818usize) as _) }
    }
    #[doc = "Device All Endpoints Interrupt Mask Register."]
    #[inline(always)]
    pub const fn daintmsk(self) -> crate::common::Reg<regs::Daintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e81cusize) as _) }
    }
    #[doc = "Device VBUS Discharge Time Register."]
    #[inline(always)]
    pub const fn dvbusdis(self) -> crate::common::Reg<regs::Dvbusdis, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e828usize) as _) }
    }
    #[doc = "Device VBUS Pulsing Time Register."]
    #[inline(always)]
    pub const fn dvbuspulse(self) -> crate::common::Reg<regs::Dvbuspulse, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e82cusize) as _) }
    }
    #[doc = "Device Threshold Control Register."]
    #[inline(always)]
    pub const fn dthrctl(self) -> crate::common::Reg<regs::Dthrctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e830usize) as _) }
    }
    #[doc = "Device IN Endpoint FIFO Empty Interrupt Mask Register."]
    #[inline(always)]
    pub const fn diepempmsk(self) -> crate::common::Reg<regs::Diepempmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_e834usize) as _) }
    }
    #[inline(always)]
    pub const fn diep(self, n: usize) -> InEndpoint {
        assert!(n < 7usize);
        unsafe { InEndpoint::from_ptr(self.ptr.wrapping_add(0x000d_e900usize + n * 32usize) as _) }
    }
    #[inline(always)]
    pub const fn doep(self, n: usize) -> OutEndpoint {
        assert!(n < 7usize);
        unsafe { OutEndpoint::from_ptr(self.ptr.wrapping_add(0x000d_eb00usize + n * 32usize) as _) }
    }
    #[doc = "Power and Clock Gating Control Register."]
    #[inline(always)]
    pub const fn pcgcctl(self) -> crate::common::Reg<regs::Pcgcctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x000d_ee00usize) as _) }
    }
}
pub mod regs;
pub mod vals;
