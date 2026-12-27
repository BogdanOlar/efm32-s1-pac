#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChCfgArbslots {
    #[doc = "One arbitration slot selected."]
    One = 0x0,
    #[doc = "Two arbitration slots selected."]
    Two = 0x01,
    #[doc = "Four arbitration slots selected."]
    Four = 0x02,
    #[doc = "Eight arbitration slots selected."]
    Eight = 0x03,
}
impl ChCfgArbslots {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChCfgArbslots {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChCfgArbslots {
    #[inline(always)]
    fn from(val: u8) -> ChCfgArbslots {
        ChCfgArbslots::from_bits(val)
    }
}
impl From<ChCfgArbslots> for u8 {
    #[inline(always)]
    fn from(val: ChCfgArbslots) -> u8 {
        ChCfgArbslots::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChCtrlBlocksize {
    #[doc = "One unit transfer per arbitration."]
    Unit1 = 0x0,
    #[doc = "Two unit transfers per arbitration."]
    Unit2 = 0x01,
    #[doc = "Three unit transfers per arbitration."]
    Unit3 = 0x02,
    #[doc = "Four unit transfers per arbitration."]
    Unit4 = 0x03,
    #[doc = "Six unit transfers per arbitration."]
    Unit6 = 0x04,
    #[doc = "Eight unit transfers per arbitration."]
    Unit8 = 0x05,
    _RESERVED_6 = 0x06,
    #[doc = "Sixteen unit transfers per arbitration."]
    Unit16 = 0x07,
    _RESERVED_8 = 0x08,
    #[doc = "32 unit transfers per arbitration."]
    Unit32 = 0x09,
    #[doc = "64 unit transfers per arbitration."]
    Unit64 = 0x0a,
    #[doc = "128 unit transfers per arbitration."]
    Unit128 = 0x0b,
    #[doc = "256 unit transfers per arbitration."]
    Unit256 = 0x0c,
    #[doc = "512 unit transfers per arbitration."]
    Unit512 = 0x0d,
    #[doc = "1024 unit transfers per arbitration."]
    Unit1024 = 0x0e,
    #[doc = "Transfer all units as specified by the XFRCNT field."]
    All = 0x0f,
}
impl ChCtrlBlocksize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChCtrlBlocksize {
        unsafe { core::mem::transmute(val & 0x0f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChCtrlBlocksize {
    #[inline(always)]
    fn from(val: u8) -> ChCtrlBlocksize {
        ChCtrlBlocksize::from_bits(val)
    }
}
impl From<ChCtrlBlocksize> for u8 {
    #[inline(always)]
    fn from(val: ChCtrlBlocksize) -> u8 {
        ChCtrlBlocksize::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChCtrlDstinc {
    #[doc = "Increment destination address by one unit data size after each write."]
    One = 0x0,
    #[doc = "Increment destination address by two unit data sizes after each write."]
    Two = 0x01,
    #[doc = "Increment destination address by four unit data sizes after each write."]
    Four = 0x02,
    #[doc = "Do not increment the destination address. Writes are made to a fixed destination address, for example writing to a FIFO."]
    None = 0x03,
}
impl ChCtrlDstinc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChCtrlDstinc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChCtrlDstinc {
    #[inline(always)]
    fn from(val: u8) -> ChCtrlDstinc {
        ChCtrlDstinc::from_bits(val)
    }
}
impl From<ChCtrlDstinc> for u8 {
    #[inline(always)]
    fn from(val: ChCtrlDstinc) -> u8 {
        ChCtrlDstinc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChCtrlSize {
    #[doc = "Each unit transfer is a byte."]
    Byte = 0x0,
    #[doc = "Each unit transfer is a half-word."]
    Halfword = 0x01,
    #[doc = "Each unit transfer is a word."]
    Word = 0x02,
    _RESERVED_3 = 0x03,
}
impl ChCtrlSize {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChCtrlSize {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChCtrlSize {
    #[inline(always)]
    fn from(val: u8) -> ChCtrlSize {
        ChCtrlSize::from_bits(val)
    }
}
impl From<ChCtrlSize> for u8 {
    #[inline(always)]
    fn from(val: ChCtrlSize) -> u8 {
        ChCtrlSize::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChCtrlSrcinc {
    #[doc = "Increment source address by one unit data size after each read."]
    One = 0x0,
    #[doc = "Increment source address by two unit data sizes after each read."]
    Two = 0x01,
    #[doc = "Increment source address by four unit data sizes after each read."]
    Four = 0x02,
    #[doc = "Do not increment the source address. In this mode reads are made from a fixed source address, for example reading FIFO."]
    None = 0x03,
}
impl ChCtrlSrcinc {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChCtrlSrcinc {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChCtrlSrcinc {
    #[inline(always)]
    fn from(val: u8) -> ChCtrlSrcinc {
        ChCtrlSrcinc::from_bits(val)
    }
}
impl From<ChCtrlSrcinc> for u8 {
    #[inline(always)]
    fn from(val: ChCtrlSrcinc) -> u8 {
        ChCtrlSrcinc::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChCtrlStructtype {
    #[doc = "DMA transfer structure type selected."]
    Transfer = 0x0,
    #[doc = "Synchronization structure type selected."]
    Synchronize = 0x01,
    #[doc = "Write immediate value structure type selected."]
    Write = 0x02,
    _RESERVED_3 = 0x03,
}
impl ChCtrlStructtype {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChCtrlStructtype {
        unsafe { core::mem::transmute(val & 0x03) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChCtrlStructtype {
    #[inline(always)]
    fn from(val: u8) -> ChCtrlStructtype {
        ChCtrlStructtype::from_bits(val)
    }
}
impl From<ChCtrlStructtype> for u8 {
    #[inline(always)]
    fn from(val: ChCtrlStructtype) -> u8 {
        ChCtrlStructtype::to_bits(val)
    }
}
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum ChReqselSourcesel {
    #[doc = "No source selected."]
    None = 0x0,
    #[doc = "Peripheral Reflex System."]
    Prs = 0x01,
    _RESERVED_2 = 0x02,
    _RESERVED_3 = 0x03,
    _RESERVED_4 = 0x04,
    _RESERVED_5 = 0x05,
    _RESERVED_6 = 0x06,
    _RESERVED_7 = 0x07,
    #[doc = "Analog to Digital Converter 0."]
    Adc0 = 0x08,
    #[doc = "Analog to Digital Converter 0."]
    Adc1 = 0x09,
    #[doc = "Digital to Analog Converter 0."]
    Vdac0 = 0x0a,
    _RESERVED_b = 0x0b,
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 0."]
    Usart0 = 0x0c,
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 1."]
    Usart1 = 0x0d,
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 2."]
    Usart2 = 0x0e,
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 3."]
    Usart3 = 0x0f,
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 4."]
    Usart4 = 0x10,
    #[doc = "Universal Synchronous/Asynchronous Receiver/Transmitter 5."]
    Usart5 = 0x11,
    #[doc = "Universal Asynchronous Receiver/Transmitter 0."]
    Uart0 = 0x12,
    #[doc = "Universal Asynchronous Receiver/Transmitter 1."]
    Uart1 = 0x13,
    #[doc = "Low Energy UART 0."]
    Leuart0 = 0x14,
    #[doc = "Low Energy UART 1."]
    Leuart1 = 0x15,
    #[doc = "I2C 0."]
    I2c0 = 0x16,
    #[doc = "I2C 1."]
    I2c1 = 0x17,
    #[doc = "I2C 2."]
    I2c2 = 0x18,
    #[doc = "Timer 0."]
    Timer0 = 0x19,
    #[doc = "Timer 1."]
    Timer1 = 0x1a,
    #[doc = "Timer 2."]
    Timer2 = 0x1b,
    #[doc = "Timer 3."]
    Timer3 = 0x1c,
    #[doc = "Timer 4."]
    Timer4 = 0x1d,
    #[doc = "Timer 5."]
    Timer5 = 0x1e,
    #[doc = "Timer 6."]
    Timer6 = 0x1f,
    #[doc = "Wide Timer 0."]
    Wtimer0 = 0x20,
    #[doc = "Wide Timer 0."]
    Wtimer1 = 0x21,
    #[doc = "Wide Timer 2."]
    Wtimer2 = 0x22,
    #[doc = "Wide Timer 3."]
    Wtimer3 = 0x23,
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
    #[doc = "Memory System Controller."]
    Msc = 0x30,
    #[doc = "Advanced Encryption Standard Accelerator."]
    Crypto0 = 0x31,
    #[doc = "External Bus Interface."]
    Ebi = 0x32,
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
    #[doc = "Capacitive touch sense module."]
    Csen = 0x3d,
    #[doc = "Low Energy Sensor Interface."]
    Lesense = 0x3e,
    _RESERVED_3f = 0x3f,
}
impl ChReqselSourcesel {
    #[inline(always)]
    pub const fn from_bits(val: u8) -> ChReqselSourcesel {
        unsafe { core::mem::transmute(val & 0x3f) }
    }
    #[inline(always)]
    pub const fn to_bits(self) -> u8 {
        unsafe { core::mem::transmute(self) }
    }
}
impl From<u8> for ChReqselSourcesel {
    #[inline(always)]
    fn from(val: u8) -> ChReqselSourcesel {
        ChReqselSourcesel::from_bits(val)
    }
}
impl From<ChReqselSourcesel> for u8 {
    #[inline(always)]
    fn from(val: ChReqselSourcesel) -> u8 {
        ChReqselSourcesel::to_bits(val)
    }
}
