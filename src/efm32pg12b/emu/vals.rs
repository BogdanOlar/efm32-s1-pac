#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Dcdcmode {
    #[doc = "DCDC regulator is operating in bypass mode. Prior to configuring DCDCMODE=BYPASS, software must set EMU_DCDCCLIMCTRL.BYPLIMEN=1 to prevent excessive current between VREGVDD and DVDD supplies."]
    Bypass = 0x0,
    #[doc = "DCDC regulator is operating in low noise mode."]
    Lownoise = 0x01,
    #[doc = "DCDC regulator is operating in low power mode."]
    Lowpower = 0x02,
    #[doc = "DCDC regulator is off and the bypass switch is off. Note: DVDD must be supplied externally."]
    Off = 0x03,
}
impl Dcdcmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Dcdcmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Dcdcmode {
    #[inline(always)]
    fn from(val: u8) -> Dcdcmode {
        Dcdcmode::from_bits(val)
    }
}
impl From<Dcdcmode> for u8 {
    #[inline(always)]
    fn from(val: Dcdcmode) -> u8 {
        Dcdcmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Em23vscale {
    #[doc = "Voltage Scale Level 2."]
    Vscale2 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Voltage Scale Level 0."]
    Vscale0 = 0x02,
    #[doc = "RESV."]
    Resv = 0x03,
}
impl Em23vscale {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Em23vscale {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Em23vscale {
    #[inline(always)]
    fn from(val: u8) -> Em23vscale {
        Em23vscale::from_bits(val)
    }
}
impl From<Em23vscale> for u8 {
    #[inline(always)]
    fn from(val: Em23vscale) -> u8 {
        Em23vscale::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Em4hvscale {
    #[doc = "Voltage Scale Level 2."]
    Vscale2 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Voltage Scale Level 0."]
    Vscale0 = 0x02,
    #[doc = "RESV."]
    Resv = 0x03,
}
impl Em4hvscale {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Em4hvscale {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Em4hvscale {
    #[inline(always)]
    fn from(val: u8) -> Em4hvscale {
        Em4hvscale::from_bits(val)
    }
}
impl From<Em4hvscale> for u8 {
    #[inline(always)]
    fn from(val: Em4hvscale) -> u8 {
        Em4hvscale::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Em4ioretmode {
    #[doc = "No Retention: Pads enter reset state when entering EM4."]
    Disable = 0x0,
    #[doc = "Retention through EM4: Pads enter reset state when exiting EM4."]
    Em4exit = 0x01,
    #[doc = "Retention through EM4 and Wakeup: software writes UNLATCH register to remove retention."]
    Swunlatch = 0x02,
    _RESERVED_3 = 0x03,
}
impl Em4ioretmode {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Em4ioretmode {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Em4ioretmode {
    #[inline(always)]
    fn from(val: u8) -> Em4ioretmode {
        Em4ioretmode::from_bits(val)
    }
}
impl From<Em4ioretmode> for u8 {
    #[inline(always)]
    fn from(val: Em4ioretmode) -> u8 {
        Em4ioretmode::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lpcmpbiasem01 {
    #[doc = "Maximum load current less than 75uA."]
    Bias0 = 0x0,
    #[doc = "Maximum load current less than 500uA."]
    Bias1 = 0x01,
    #[doc = "Maximum load current less than 2.5mA."]
    Bias2 = 0x02,
    #[doc = "Maximum load current less than 10mA."]
    Bias3 = 0x03,
}
impl Lpcmpbiasem01 {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lpcmpbiasem01 {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lpcmpbiasem01 {
    #[inline(always)]
    fn from(val: u8) -> Lpcmpbiasem01 {
        Lpcmpbiasem01::from_bits(val)
    }
}
impl From<Lpcmpbiasem01> for u8 {
    #[inline(always)]
    fn from(val: Lpcmpbiasem01) -> u8 {
        Lpcmpbiasem01::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Lpcmpbiasem234h {
    #[doc = "Maximum load current less than 75uA."]
    Bias0 = 0x0,
    #[doc = "Maximum load current less than 500uA."]
    Bias1 = 0x01,
    #[doc = "Maximum load current less than 2.5mA."]
    Bias2 = 0x02,
    #[doc = "Maximum load current less than 10mA."]
    Bias3 = 0x03,
}
impl Lpcmpbiasem234h {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Lpcmpbiasem234h {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Lpcmpbiasem234h {
    #[inline(always)]
    fn from(val: u8) -> Lpcmpbiasem234h {
        Lpcmpbiasem234h::from_bits(val)
    }
}
impl From<Lpcmpbiasem234h> for u8 {
    #[inline(always)]
    fn from(val: Lpcmpbiasem234h) -> u8 {
        Lpcmpbiasem234h::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Pwrcfg {
    #[doc = "Power up configuration. Works with any external configuration."]
    Unconfigured = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Configured: DCDC control logic is enabled."]
    Dcdctodvdd = 0x02,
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
}
impl Pwrcfg {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Pwrcfg {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Pwrcfg {
    #[inline(always)]
    fn from(val: u8) -> Pwrcfg {
        Pwrcfg::from_bits(val)
    }
}
impl From<Pwrcfg> for u8 {
    #[inline(always)]
    fn from(val: Pwrcfg) -> u8 {
        Pwrcfg::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ram0ctrlRampowerdown {
    #[doc = "None of the RAM blocks powered down."]
    None = 0x0,
    _RESERVED_1 = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    #[doc = "Power down RAM blocks 4 and above."]
    Blk4 = 0x08,
    _RESERVED_9 = 0x09,
    _RESERVED_a = 0x0a,
    _RESERVED_b = 0x0b,
    #[doc = "Power down RAM blocks 3 and above."]
    Blk3to4 = 0x0c,
    _RESERVED_d = 0x0d,
    #[doc = "Power down RAM blocks 2 and above."]
    Blk2to4 = 0x0e,
    #[doc = "Power down RAM blocks 1 and above."]
    Blk1to4 = 0x0f,
}
impl Ram0ctrlRampowerdown {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ram0ctrlRampowerdown {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ram0ctrlRampowerdown {
    #[inline(always)]
    fn from(val: u8) -> Ram0ctrlRampowerdown {
        Ram0ctrlRampowerdown::from_bits(val)
    }
}
impl From<Ram0ctrlRampowerdown> for u8 {
    #[inline(always)]
    fn from(val: Ram0ctrlRampowerdown) -> u8 {
        Ram0ctrlRampowerdown::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ram1ctrlRampowerdown {
    #[doc = "None of the RAM blocks powered down."]
    None = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Power down RAM block 1 (address range 0x20030000-0x2003FFFF)."]
    Blk1 = 0x02,
    #[doc = "Power down RAM blocks 0-1 (address range 0x20020000-0x2003FFFF)."]
    Blk0to1 = 0x03,
}
impl Ram1ctrlRampowerdown {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ram1ctrlRampowerdown {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ram1ctrlRampowerdown {
    #[inline(always)]
    fn from(val: u8) -> Ram1ctrlRampowerdown {
        Ram1ctrlRampowerdown::from_bits(val)
    }
}
impl From<Ram1ctrlRampowerdown> for u8 {
    #[inline(always)]
    fn from(val: Ram1ctrlRampowerdown) -> u8 {
        Ram1ctrlRampowerdown::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Ram2ctrlRampowerdown {
    #[doc = "None of the RAM blocks powered down."]
    None = 0x0,
    #[doc = "Power down RAM blocks 0-3."]
    Blk = 0x01,
}
impl Ram2ctrlRampowerdown {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Ram2ctrlRampowerdown {
        unsafe { core::mem::transmute(val & 0x01) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Ram2ctrlRampowerdown {
    #[inline(always)]
    fn from(val: u8) -> Ram2ctrlRampowerdown {
        Ram2ctrlRampowerdown::from_bits(val)
    }
}
impl From<Ram2ctrlRampowerdown> for u8 {
    #[inline(always)]
    fn from(val: Ram2ctrlRampowerdown) -> u8 {
        Ram2ctrlRampowerdown::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Vscale {
    #[doc = "Voltage Scale Level 2."]
    Vscale2 = 0x0,
    _RESERVED_1 = 0x01,
    #[doc = "Voltage Scale Level 0."]
    Vscale0 = 0x02,
    #[doc = "RESV."]
    Resv = 0x03,
}
impl Vscale {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> Vscale {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for Vscale {
    #[inline(always)]
    fn from(val: u8) -> Vscale {
        Vscale::from_bits(val)
    }
}
impl From<Vscale> for u8 {
    #[inline(always)]
    fn from(val: Vscale) -> u8 {
        Vscale::to_bits(val)
    }
}
