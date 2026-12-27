#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ahbthrratio {
    #[doc = "AHB threshold = MAC threshold."]
    Div1 = 0x0,
    #[doc = "AHB threshold = MAC threshold / 2."]
    Div2 = 0x01,
    #[doc = "AHB threshold = MAC threshold / 4."]
    Div4 = 0x02,
    #[doc = "AHB threshold = MAC threshold / 8."]
    Div8 = 0x03,
}
impl Ahbthrratio {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ahbthrratio {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ahbthrratio {
    #[inline(always)]
    fn from(val: u8) -> Ahbthrratio {
        Ahbthrratio::from_bits(val)
    }
}
impl From<Ahbthrratio> for u8 {
    #[inline(always)]
    fn from(val: Ahbthrratio) -> u8 {
        Ahbthrratio::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dcden {
    #[doc = "DCD is disabled."]
    Disabled = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Only DCD timeout will be initiated."]
    Timeout = 0x02,
    #[doc = "Full DCD operation (physical contact and timeout) will be initiated."]
    Enabled = 0x03,
}
impl Dcden {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dcden {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dcden {
    #[inline(always)]
    fn from(val: u8) -> Dcden {
        Dcden::from_bits(val)
    }
}
impl From<Dcden> for u8 {
    #[inline(always)]
    fn from(val: Dcden) -> u8 {
        Dcden::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Devspd {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Low speed (PHY clock is 6 MHz). If you select 6 MHz LS mode, you must do a soft reset."]
    Ls = 0x02,
    #[doc = "Full speed (PHY clock is 48 MHz)."]
    Fs = 0x03,
}
impl Devspd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Devspd {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Devspd {
    #[inline(always)]
    fn from(val: u8) -> Devspd {
        Devspd::from_bits(val)
    }
}
impl From<Devspd> for u8 {
    #[inline(always)]
    fn from(val: Devspd) -> u8 {
        Devspd::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DoepTsizRxdpidsupcnt {
    #[doc = "DATA0 PID."]
    Data0 = 0x0,
    #[doc = "DATA2 PID / 1 Packet."]
    Data2 = 0x01,
    #[doc = "DATA1 PID / 2 Packets."]
    Data1 = 0x02,
    #[doc = "MDATA PID / 3 Packets."]
    Mdata = 0x03,
}
impl DoepTsizRxdpidsupcnt {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> DoepTsizRxdpidsupcnt {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for DoepTsizRxdpidsupcnt {
    #[inline(always)]
    fn from(val: u8) -> DoepTsizRxdpidsupcnt {
        DoepTsizRxdpidsupcnt::from_bits(val)
    }
}
impl From<DoepTsizRxdpidsupcnt> for u8 {
    #[inline(always)]
    fn from(val: DoepTsizRxdpidsupcnt) -> u8 {
        DoepTsizRxdpidsupcnt::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Enumspd {
    _RESERVED_0 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Low speed (PHY clock is running at 6 MHz)."]
    Ls = 0x02,
    #[doc = "Full speed (PHY clock is running at 48 MHz)."]
    Fs = 0x03,
}
impl Enumspd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Enumspd {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Enumspd {
    #[inline(always)]
    fn from(val: u8) -> Enumspd {
        Enumspd::from_bits(val)
    }
}
impl From<Enumspd> for u8 {
    #[inline(always)]
    fn from(val: Enumspd) -> u8 {
        Enumspd::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ep0Mps {
    #[doc = "64 bytes."]
    _64b = 0x0,
    #[doc = "32 bytes."]
    _32b = 0x01,
    #[doc = "16 bytes."]
    _16b = 0x02,
    #[doc = "8 bytes."]
    _8b = 0x03,
}
impl Ep0Mps {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ep0Mps {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ep0Mps {
    #[inline(always)]
    fn from(val: u8) -> Ep0Mps {
        Ep0Mps::from_bits(val)
    }
}
impl From<Ep0Mps> for u8 {
    #[inline(always)]
    fn from(val: Ep0Mps) -> u8 {
        Ep0Mps::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Eptype {
    #[doc = "Control Endpoint."]
    Control = 0x0,
    #[doc = "Isochronous Endpoint."]
    Iso = 0x01,
    #[doc = "Bulk Endpoint."]
    Bulk = 0x02,
    #[doc = "Interrupt Endpoint."]
    Int = 0x03,
}
impl Eptype {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Eptype {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Eptype {
    #[inline(always)]
    fn from(val: u8) -> Eptype {
        Eptype::from_bits(val)
    }
}
impl From<Eptype> for u8 {
    #[inline(always)]
    fn from(val: Eptype) -> u8 {
        Eptype::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Fslspclksel {
    _RESERVED_0 = 0x0,
    #[doc = "Internal PHY clock is running at 48 MHz (undivided)."]
    Div1 = 0x01,
    #[doc = "Internal PHY clock is running at 6 MHz (48 MHz divided by 8)."]
    Div8 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Fslspclksel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Fslspclksel {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Fslspclksel {
    #[inline(always)]
    fn from(val: u8) -> Fslspclksel {
        Fslspclksel::from_bits(val)
    }
}
impl From<Fslspclksel> for u8 {
    #[inline(always)]
    fn from(val: Fslspclksel) -> u8 {
        Fslspclksel::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum GrxstsDpid {
    #[doc = "DATA0 PID."]
    Data0 = 0x0,
    #[doc = "DATA1 PID."]
    Data1 = 0x01,
    #[doc = "DATA2 PID."]
    Data2 = 0x02,
    #[doc = "MDATA PID."]
    Mdata = 0x03,
}
impl GrxstsDpid {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> GrxstsDpid {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for GrxstsDpid {
    #[inline(always)]
    fn from(val: u8) -> GrxstsDpid {
        GrxstsDpid::from_bits(val)
    }
}
impl From<GrxstsDpid> for u8 {
    #[inline(always)]
    fn from(val: GrxstsDpid) -> u8 {
        GrxstsDpid::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum GrxstsPktsts {
    _RESERVED_0 = 0x0,
    #[doc = "Device mode: Global OUT NAK (triggers an interrupt)."]
    Goutnak = 0x01,
    #[doc = "Host mode: IN data packet received. Device mode: OUT data packet received."]
    Pktrcv = 0x02,
    #[doc = "Host mode: IN transfer completed (triggers an interrupt). Device mode: OUT transfer completed (triggers an interrupt)."]
    Xfercompl = 0x03,
    #[doc = "Device mode: SETUP transaction completed (triggers an interrupt)."]
    Setupcompl = 0x04,
    #[doc = "Host mode: Data toggle error (triggers an interrupt)."]
    Tglerr = 0x05,
    #[doc = "Device mode: SETUP data packet received."]
    Setuprcv = 0x06,
    #[doc = "Host mode: Channel halted (triggers an interrupt)."]
    Chlt = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl GrxstsPktsts {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> GrxstsPktsts {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for GrxstsPktsts {
    #[inline(always)]
    fn from(val: u8) -> GrxstsPktsts {
        GrxstsPktsts::from_bits(val)
    }
}
impl From<GrxstsPktsts> for u8 {
    #[inline(always)]
    fn from(val: GrxstsPktsts) -> u8 {
        GrxstsPktsts::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Hbstlen {
    #[doc = "Single transfer."]
    Single = 0x0,
    #[doc = "Incrementing burst of unspecified length."]
    Incr = 0x01,
    _RESERVED_2 = 0x02,
    #[doc = "4-beat incrementing burst."]
    Incr4 = 0x03,
    _RESERVED_4 = 0x04,
    #[doc = "8-beat incrementing burst."]
    Incr8 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "16-beat incrementing burst."]
    Incr16 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Hbstlen {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Hbstlen {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Hbstlen {
    #[inline(always)]
    fn from(val: u8) -> Hbstlen {
        Hbstlen::from_bits(val)
    }
}
impl From<Hbstlen> for u8 {
    #[inline(always)]
    fn from(val: Hbstlen) -> u8 {
        Hbstlen::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum HcTsizPid {
    #[doc = "DATA0 PID."]
    Data0 = 0x0,
    #[doc = "DATA2 PID."]
    Data2 = 0x01,
    #[doc = "DATA1 PID."]
    Data1 = 0x02,
    #[doc = "MDATA (non-control) / SETUP (control) PID."]
    Mdata = 0x03,
}
impl HcTsizPid {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> HcTsizPid {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for HcTsizPid {
    #[inline(always)]
    fn from(val: u8) -> HcTsizPid {
        HcTsizPid::from_bits(val)
    }
}
impl From<HcTsizPid> for u8 {
    #[inline(always)]
    fn from(val: HcTsizPid) -> u8 {
        HcTsizPid::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lemoscctrl {
    #[doc = "Low Energy Mode has no effect on neither USBC or USHFRCO."]
    None = 0x0,
    #[doc = "The USBC clock is gated when Low Energy Mode is active."]
    Gate = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
}
impl Lemoscctrl {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lemoscctrl {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lemoscctrl {
    #[inline(always)]
    fn from(val: u8) -> Lemoscctrl {
        Lemoscctrl::from_bits(val)
    }
}
impl From<Lemoscctrl> for u8 {
    #[inline(always)]
    fn from(val: Lemoscctrl) -> u8 {
        Lemoscctrl::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Perfrint {
    #[doc = "80% of the frame interval."]
    _80pcnt = 0x0,
    #[doc = "85% of the frame interval."]
    _85pcnt = 0x01,
    #[doc = "90% of the frame interval."]
    _90pcnt = 0x02,
    #[doc = "95% of the frame interval."]
    _95pcnt = 0x03,
}
impl Perfrint {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Perfrint {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Perfrint {
    #[inline(always)]
    fn from(val: u8) -> Perfrint {
        Perfrint::from_bits(val)
    }
}
impl From<Perfrint> for u8 {
    #[inline(always)]
    fn from(val: Perfrint) -> u8 {
        Perfrint::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Prtspd {
    _RESERVED_0 = 0x0,
    #[doc = "Full speed."]
    Fs = 0x01,
    #[doc = "Low speed."]
    Ls = 0x02,
    _RESERVED_3 = 0x03,
}
impl Prtspd {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Prtspd {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Prtspd {
    #[inline(always)]
    fn from(val: u8) -> Prtspd {
        Prtspd::from_bits(val)
    }
}
impl From<Prtspd> for u8 {
    #[inline(always)]
    fn from(val: Prtspd) -> u8 {
        Prtspd::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Prttstctl {
    #[doc = "Test mode disabled."]
    Disable = 0x0,
    #[doc = "Test_J mode."]
    J = 0x01,
    #[doc = "Test_K mode."]
    K = 0x02,
    #[doc = "Test_SE0_NAK mode."]
    Se0nak = 0x03,
    #[doc = "Test_Packet mode."]
    Packet = 0x04,
    #[doc = "Test_Force_Enable."]
    Force = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
}
impl Prttstctl {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Prttstctl {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Prttstctl {
    #[inline(always)]
    fn from(val: u8) -> Prttstctl {
        Prttstctl::from_bits(val)
    }
}
impl From<Prttstctl> for u8 {
    #[inline(always)]
    fn from(val: Prttstctl) -> u8 {
        Prttstctl::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Tstctl {
    #[doc = "Test mode disabled."]
    Disable = 0x0,
    #[doc = "Test_J mode."]
    J = 0x01,
    #[doc = "Test_K mode."]
    K = 0x02,
    #[doc = "Test_SE0_NAK mode."]
    Se0nak = 0x03,
    #[doc = "Test_Packet mode."]
    Packet = 0x04,
    #[doc = "Test_Force_Enable."]
    Force = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
}
impl Tstctl {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Tstctl {
        unsafe { core::mem::transmute(val & 0x07) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Tstctl {
    #[inline(always)]
    fn from(val: u8) -> Tstctl {
        Tstctl::from_bits(val)
    }
}
impl From<Tstctl> for u8 {
    #[inline(always)]
    fn from(val: Tstctl) -> u8 {
        Tstctl::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Txfnum {
    #[doc = "Host mode: Non-periodic TxFIFO flush. Device: Tx FIFO 0 flush."]
    F0 = 0x0,
    #[doc = "Host mode: Periodic TxFIFO flush. Device: TXFIFO 1 flush."]
    F1 = 0x01,
    #[doc = "Device mode: TXFIFO 2 flush."]
    F2 = 0x02,
    #[doc = "Device mode: TXFIFO 3 flush."]
    F3 = 0x03,
    #[doc = "Device mode: TXFIFO 4 flush."]
    F4 = 0x04,
    #[doc = "Device mode: TXFIFO 5 flush."]
    F5 = 0x05,
    #[doc = "Device mode: TXFIFO 6 flush."]
    F6 = 0x06,
    _RESERVED_7 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
    #[doc = "Flush all the transmit FIFOs in device or host mode."]
    Fall = 0x10,
    _RESERVED_11 = 0x11,
    _RESERVED_12 = 0x12,
    _RESERVED_13 = 0x13,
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
impl Txfnum {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Txfnum {
        unsafe { core::mem::transmute(val & 0x1f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Txfnum {
    #[inline(always)]
    fn from(val: u8) -> Txfnum {
        Txfnum::from_bits(val)
    }
}
impl From<Txfnum> for u8 {
    #[inline(always)]
    fn from(val: Txfnum) -> u8 {
        Txfnum::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Vbusenpenloc {
    #[doc = "Location 0."]
    Loc0 = 0x0,
    #[doc = "Location 1."]
    Loc1 = 0x01,
    #[doc = "Location 2."]
    Loc2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    _RESERVED_8 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    _RESERVED_c = 0x0c,
    _RESERVED_d = 0x0d,
    _RESERVED_e = 0x0e,
    _RESERVED_f = 0x0f,
    _RESERVED_10 = 0x10,
    _RESERVED_11 = 0x11,
    _RESERVED_12 = 0x12,
    _RESERVED_13 = 0x13,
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
    _RESERVED_20 = 0x20,
    _RESERVED_21 = 0x21,
    _RESERVED_22 = 0x22,
    _RESERVED_23 = 0x23,
    _RESERVED_24 = 0x24,
    _RESERVED_25 = 0x25,
    _RESERVED_26 = 0x26,
    _RESERVED_27 = 0x27,
    _RESERVED_28 = 0x28,
    _RESERVED_29 = 0x29,
    _RESERVED_2a = 0x2a,
    _RESERVED_2b = 0x2b,
    _RESERVED_2c = 0x2c,
    _RESERVED_2d = 0x2d,
    _RESERVED_2e = 0x2e,
    _RESERVED_2f = 0x2f,
    _RESERVED_30 = 0x30,
    _RESERVED_31 = 0x31,
    _RESERVED_32 = 0x32,
    _RESERVED_33 = 0x33,
    _RESERVED_34 = 0x34,
    _RESERVED_35 = 0x35,
    _RESERVED_36 = 0x36,
    _RESERVED_37 = 0x37,
    _RESERVED_38 = 0x38,
    _RESERVED_39 = 0x39,
    _RESERVED_3a = 0x3a,
    _RESERVED_3b = 0x3b,
    _RESERVED_3c = 0x3c,
    _RESERVED_3d = 0x3d,
    _RESERVED_3e = 0x3e,
    _RESERVED_3f = 0x3f,
}
impl Vbusenpenloc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Vbusenpenloc {
        unsafe { core::mem::transmute(val & 0x3f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Vbusenpenloc {
    #[inline(always)]
    fn from(val: u8) -> Vbusenpenloc {
        Vbusenpenloc::from_bits(val)
    }
}
impl From<Vbusenpenloc> for u8 {
    #[inline(always)]
    fn from(val: Vbusenpenloc) -> u8 {
        Vbusenpenloc::to_bits(val)
    }
}
