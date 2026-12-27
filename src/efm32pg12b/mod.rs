#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![doc = "Peripheral access API (generated using chiptool v0.1.0 (bcf538a 2026-05-18))"]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Interrupt {
    #[doc = "0 - EMU"]
    EMU = 0,
    #[doc = "2 - WDOG0"]
    WDOG0 = 2,
    #[doc = "3 - WDOG1"]
    WDOG1 = 3,
    #[doc = "9 - LDMA"]
    LDMA = 9,
    #[doc = "10 - GPIO_EVEN"]
    GPIO_EVEN = 10,
    #[doc = "11 - TIMER0"]
    TIMER0 = 11,
    #[doc = "12 - USART0_RX"]
    USART0_RX = 12,
    #[doc = "13 - USART0_TX"]
    USART0_TX = 13,
    #[doc = "14 - ACMP0"]
    ACMP0 = 14,
    #[doc = "15 - ADC0"]
    ADC0 = 15,
    #[doc = "16 - IDAC0"]
    IDAC0 = 16,
    #[doc = "17 - I2C0"]
    I2C0 = 17,
    #[doc = "18 - GPIO_ODD"]
    GPIO_ODD = 18,
    #[doc = "19 - TIMER1"]
    TIMER1 = 19,
    #[doc = "20 - USART1_RX"]
    USART1_RX = 20,
    #[doc = "21 - USART1_TX"]
    USART1_TX = 21,
    #[doc = "22 - LEUART0"]
    LEUART0 = 22,
    #[doc = "23 - PCNT0"]
    PCNT0 = 23,
    #[doc = "24 - CMU"]
    CMU = 24,
    #[doc = "25 - MSC"]
    MSC = 25,
    #[doc = "26 - CRYPTO0"]
    CRYPTO0 = 26,
    #[doc = "27 - LETIMER0"]
    LETIMER0 = 27,
    #[doc = "30 - RTCC"]
    RTCC = 30,
    #[doc = "32 - CRYOTIMER"]
    CRYOTIMER = 32,
    #[doc = "34 - FPUEH"]
    FPUEH = 34,
    #[doc = "35 - SMU"]
    SMU = 35,
    #[doc = "36 - WTIMER0"]
    WTIMER0 = 36,
    #[doc = "37 - WTIMER1"]
    WTIMER1 = 37,
    #[doc = "38 - PCNT1"]
    PCNT1 = 38,
    #[doc = "39 - PCNT2"]
    PCNT2 = 39,
    #[doc = "40 - USART2_RX"]
    USART2_RX = 40,
    #[doc = "41 - USART2_TX"]
    USART2_TX = 41,
    #[doc = "42 - I2C1"]
    I2C1 = 42,
    #[doc = "43 - USART3_RX"]
    USART3_RX = 43,
    #[doc = "44 - USART3_TX"]
    USART3_TX = 44,
    #[doc = "45 - VDAC0"]
    VDAC0 = 45,
    #[doc = "46 - CSEN"]
    CSEN = 46,
    #[doc = "47 - LESENSE"]
    LESENSE = 47,
    #[doc = "48 - CRYPTO1"]
    CRYPTO1 = 48,
    #[doc = "49 - TRNG0"]
    TRNG0 = 49,
}
unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}
#[cfg(feature = "rt")]
mod _vectors;
#[doc = "ACMP0"]
pub const ACMP0: acmp::Acmp = unsafe { acmp::Acmp::from_ptr(0x4000_0000usize as _) };
#[doc = "ACMP1"]
pub const ACMP1: acmp::Acmp = unsafe { acmp::Acmp::from_ptr(0x4000_0400usize as _) };
#[doc = "ADC0"]
pub const ADC0: adc::Adc = unsafe { adc::Adc::from_ptr(0x4000_2000usize as _) };
#[doc = "IDAC0"]
pub const IDAC0: idac::Idac = unsafe { idac::Idac::from_ptr(0x4000_6000usize as _) };
#[doc = "VDAC0"]
pub const VDAC0: vdac::Vdac = unsafe { vdac::Vdac::from_ptr(0x4000_8000usize as _) };
#[doc = "GPIO"]
pub const GPIO: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x4000_a000usize as _) };
#[doc = "I2C0"]
pub const I2C0: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4000_c000usize as _) };
#[doc = "I2C1"]
pub const I2C1: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4000_c400usize as _) };
#[doc = "USART0"]
pub const USART0: usart::Usart = unsafe { usart::Usart::from_ptr(0x4001_0000usize as _) };
#[doc = "USART1"]
pub const USART1: usart::Usart = unsafe { usart::Usart::from_ptr(0x4001_0400usize as _) };
#[doc = "USART2"]
pub const USART2: usart::Usart = unsafe { usart::Usart::from_ptr(0x4001_0800usize as _) };
#[doc = "USART3"]
pub const USART3: usart::Usart = unsafe { usart::Usart::from_ptr(0x4001_0c00usize as _) };
#[doc = "TIMER0"]
pub const TIMER0: timer::Timer = unsafe { timer::Timer::from_ptr(0x4001_8000usize as _) };
#[doc = "TIMER1"]
pub const TIMER1: timer::Timer = unsafe { timer::Timer::from_ptr(0x4001_8400usize as _) };
#[doc = "WTIMER0"]
pub const WTIMER0: wtimer::Wtimer = unsafe { wtimer::Wtimer::from_ptr(0x4001_a000usize as _) };
#[doc = "WTIMER1"]
pub const WTIMER1: wtimer::Wtimer = unsafe { wtimer::Wtimer::from_ptr(0x4001_a400usize as _) };
#[doc = "GPCRC"]
pub const GPCRC: gpcrc::Gpcrc = unsafe { gpcrc::Gpcrc::from_ptr(0x4001_c000usize as _) };
#[doc = "TRNG0"]
pub const TRNG0: trng::Trng = unsafe { trng::Trng::from_ptr(0x4001_d000usize as _) };
#[doc = "CRYOTIMER"]
pub const CRYOTIMER: cryotimer::Cryotimer =
    unsafe { cryotimer::Cryotimer::from_ptr(0x4001_e000usize as _) };
#[doc = "CSEN"]
pub const CSEN: csen::Csen = unsafe { csen::Csen::from_ptr(0x4001_f000usize as _) };
#[doc = "SMU"]
pub const SMU: smu::Smu = unsafe { smu::Smu::from_ptr(0x4002_2000usize as _) };
#[doc = "RTCC"]
pub const RTCC: rtcc::Rtcc = unsafe { rtcc::Rtcc::from_ptr(0x4004_2000usize as _) };
#[doc = "LETIMER0"]
pub const LETIMER0: letimer::LeTimer = unsafe { letimer::LeTimer::from_ptr(0x4004_6000usize as _) };
#[doc = "LEUART0"]
pub const LEUART0: leuart::LeUart = unsafe { leuart::LeUart::from_ptr(0x4004_a000usize as _) };
#[doc = "PCNT0"]
pub const PCNT0: pcnt::Pcnt = unsafe { pcnt::Pcnt::from_ptr(0x4004_e000usize as _) };
#[doc = "PCNT1"]
pub const PCNT1: pcnt::Pcnt = unsafe { pcnt::Pcnt::from_ptr(0x4004_e400usize as _) };
#[doc = "PCNT2"]
pub const PCNT2: pcnt::Pcnt = unsafe { pcnt::Pcnt::from_ptr(0x4004_e800usize as _) };
#[doc = "WDOG0"]
pub const WDOG0: wdog::Wdog = unsafe { wdog::Wdog::from_ptr(0x4005_2000usize as _) };
#[doc = "WDOG1"]
pub const WDOG1: wdog::Wdog = unsafe { wdog::Wdog::from_ptr(0x4005_2400usize as _) };
#[doc = "LESENSE"]
pub const LESENSE: lesense::Lesense = unsafe { lesense::Lesense::from_ptr(0x4005_5000usize as _) };
#[doc = "MSC"]
pub const MSC: msc::Msc = unsafe { msc::Msc::from_ptr(0x400e_0000usize as _) };
#[doc = "FPUEH"]
pub const FPUEH: fpueh::Fpueh = unsafe { fpueh::Fpueh::from_ptr(0x400e_1000usize as _) };
#[doc = "LDMA"]
pub const LDMA: ldma::Ldma = unsafe { ldma::Ldma::from_ptr(0x400e_2000usize as _) };
#[doc = "EMU"]
pub const EMU: emu::Emu = unsafe { emu::Emu::from_ptr(0x400e_3000usize as _) };
#[doc = "CMU"]
pub const CMU: cmu::Cmu = unsafe { cmu::Cmu::from_ptr(0x400e_4000usize as _) };
#[doc = "RMU"]
pub const RMU: rmu::Rmu = unsafe { rmu::Rmu::from_ptr(0x400e_5000usize as _) };
#[doc = "PRS"]
pub const PRS: prs::Prs = unsafe { prs::Prs::from_ptr(0x400e_6000usize as _) };
#[doc = "CRYPTO0"]
pub const CRYPTO0: crypto::Crypto = unsafe { crypto::Crypto::from_ptr(0x400f_0000usize as _) };
#[doc = "CRYPTO1"]
pub const CRYPTO1: crypto::Crypto = unsafe { crypto::Crypto::from_ptr(0x400f_0400usize as _) };
#[doc = "ETM"]
pub const ETM: etm::Etm = unsafe { etm::Etm::from_ptr(0xe004_1000usize as _) };
#[doc = r" Number available in the NVIC for configuring priority"]
#[cfg(feature = "rt")]
pub const NVIC_PRIO_BITS: u8 = 3;
#[cfg(feature = "rt")]
pub use Interrupt as interrupt;
#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
pub mod acmp;
pub mod adc;
pub mod cmu;
pub mod cryotimer;
pub mod crypto;
pub mod csen;
pub mod emu;
pub mod etm;
pub mod fpueh;
pub mod gpcrc;
pub mod gpio;
pub mod i2c;
pub mod idac;
pub mod ldma;
pub mod lesense;
pub mod letimer;
pub mod leuart;
pub mod msc;
pub mod pcnt;
pub mod prs;
pub mod rmu;
pub mod rtcc;
pub mod smu;
pub mod timer;
pub mod trng;
pub mod usart;
pub mod vdac;
pub mod wdog;
pub mod wtimer;
