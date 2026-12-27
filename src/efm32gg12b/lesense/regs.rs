#[doc = "Alternative Excite Pin Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Altexconf(pub u32);
impl Altexconf {
    #[doc = "ALTEX0 Idle Phase Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn idleconf(&self, n: usize) -> super::vals::AltexconfIdleconf {
        assert!(n < 8usize);
        let offs = 0usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::AltexconfIdleconf::from_bits(val as u8)
    }
    #[doc = "ALTEX0 Idle Phase Configuration."]
    #[inline(always)]
    pub const fn set_idleconf(&mut self, n: usize, val: super::vals::AltexconfIdleconf) {
        assert!(n < 8usize);
        let offs = 0usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
    }
    #[doc = "ALTEX0 Always Excite Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn aex(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "ALTEX0 Always Excite Enable."]
    #[inline(always)]
    pub const fn set_aex(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 16usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
}
impl Default for Altexconf {
    #[inline(always)]
    fn default() -> Altexconf {
        Altexconf(0)
    }
}
impl core::fmt::Debug for Altexconf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Altexconf")
            .field("idleconf[0]", &self.idleconf(0usize))
            .field("idleconf[1]", &self.idleconf(1usize))
            .field("idleconf[2]", &self.idleconf(2usize))
            .field("idleconf[3]", &self.idleconf(3usize))
            .field("idleconf[4]", &self.idleconf(4usize))
            .field("idleconf[5]", &self.idleconf(5usize))
            .field("idleconf[6]", &self.idleconf(6usize))
            .field("idleconf[7]", &self.idleconf(7usize))
            .field("aex[0]", &self.aex(0usize))
            .field("aex[1]", &self.aex(1usize))
            .field("aex[2]", &self.aex(2usize))
            .field("aex[3]", &self.aex(3usize))
            .field("aex[4]", &self.aex(4usize))
            .field("aex[5]", &self.aex(5usize))
            .field("aex[6]", &self.aex(6usize))
            .field("aex[7]", &self.aex(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Altexconf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Altexconf {{ idleconf[0]: {:?}, idleconf[1]: {:?}, idleconf[2]: {:?}, idleconf[3]: {:?}, idleconf[4]: {:?}, idleconf[5]: {:?}, idleconf[6]: {:?}, idleconf[7]: {:?}, aex[0]: {=bool:?}, aex[1]: {=bool:?}, aex[2]: {=bool:?}, aex[3]: {=bool:?}, aex[4]: {=bool:?}, aex[5]: {=bool:?}, aex[6]: {=bool:?}, aex[7]: {=bool:?} }}",
            self.idleconf(0usize),
            self.idleconf(1usize),
            self.idleconf(2usize),
            self.idleconf(3usize),
            self.idleconf(4usize),
            self.idleconf(5usize),
            self.idleconf(6usize),
            self.idleconf(7usize),
            self.aex(0usize),
            self.aex(1usize),
            self.aex(2usize),
            self.aex(3usize),
            self.aex(4usize),
            self.aex(5usize),
            self.aex(6usize),
            self.aex(7usize)
        )
    }
}
#[doc = "Bias Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Biasctrl(pub u32);
impl Biasctrl {
    #[doc = "Select Bias Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn biasmode(&self) -> super::vals::Biasmode {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Biasmode::from_bits(val as u8)
    }
    #[doc = "Select Bias Mode."]
    #[inline(always)]
    pub const fn set_biasmode(&mut self, val: super::vals::Biasmode) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
}
impl Default for Biasctrl {
    #[inline(always)]
    fn default() -> Biasctrl {
        Biasctrl(0)
    }
}
impl core::fmt::Debug for Biasctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Biasctrl")
            .field("biasmode", &self.biasmode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Biasctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Biasctrl {{ biasmode: {:?} }}", self.biasmode())
    }
}
#[doc = "Scan Results."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Buf(pub u32);
impl Buf {
    #[doc = "Scan Result Buffer."]
    #[must_use]
    #[inline(always)]
    pub const fn data(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Scan Result Buffer."]
    #[inline(always)]
    pub const fn set_data(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Result Data Source."]
    #[must_use]
    #[inline(always)]
    pub const fn datasrc(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "Result Data Source."]
    #[inline(always)]
    pub const fn set_datasrc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
}
impl Default for Buf {
    #[inline(always)]
    fn default() -> Buf {
        Buf(0)
    }
}
impl core::fmt::Debug for Buf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Buf")
            .field("data", &self.data())
            .field("datasrc", &self.datasrc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Buf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Buf {{ data: {=u16:?}, datasrc: {=u8:?} }}",
            self.data(),
            self.datasrc()
        )
    }
}
#[doc = "Result Buffer Data Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bufdata(pub u32);
impl Bufdata {
    #[doc = "Result Data."]
    #[must_use]
    #[inline(always)]
    pub const fn bufdata(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Result Data."]
    #[inline(always)]
    pub const fn set_bufdata(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Result Data Source."]
    #[must_use]
    #[inline(always)]
    pub const fn bufdatasrc(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x0f;
        val as u8
    }
    #[doc = "Result Data Source."]
    #[inline(always)]
    pub const fn set_bufdatasrc(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
    }
}
impl Default for Bufdata {
    #[inline(always)]
    fn default() -> Bufdata {
        Bufdata(0)
    }
}
impl core::fmt::Debug for Bufdata {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Bufdata")
            .field("bufdata", &self.bufdata())
            .field("bufdatasrc", &self.bufdatasrc())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Bufdata {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Bufdata {{ bufdata: {=u16:?}, bufdatasrc: {=u8:?} }}",
            self.bufdata(),
            self.bufdatasrc()
        )
    }
}
#[doc = "Scan Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChEval(pub u32);
impl ChEval {
    #[doc = "Decision Threshold for Sensor Data."]
    #[must_use]
    #[inline(always)]
    pub const fn compthres(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Decision Threshold for Sensor Data."]
    #[inline(always)]
    pub const fn set_compthres(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Select Mode for Threshold Comparison."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Select Mode for Threshold Comparison."]
    #[inline(always)]
    pub const fn set_comp(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Send Result to Decoder."]
    #[must_use]
    #[inline(always)]
    pub const fn decode(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Send Result to Decoder."]
    #[inline(always)]
    pub const fn set_decode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Enable Storing of Sensor Sample in Result Buffer."]
    #[must_use]
    #[inline(always)]
    pub const fn strsample(&self) -> super::vals::ChEvalStrsample {
        let val = (self.0 >> 18usize) & 0x03;
        super::vals::ChEvalStrsample::from_bits(val as u8)
    }
    #[doc = "Enable Storing of Sensor Sample in Result Buffer."]
    #[inline(always)]
    pub const fn set_strsample(&mut self, val: super::vals::ChEvalStrsample) {
        self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
    }
    #[doc = "Enable Inversion of Result."]
    #[must_use]
    #[inline(always)]
    pub const fn scanresinv(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Inversion of Result."]
    #[inline(always)]
    pub const fn set_scanresinv(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Configure Evaluation Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn mode(&self) -> super::vals::ChEvalMode {
        let val = (self.0 >> 21usize) & 0x03;
        super::vals::ChEvalMode::from_bits(val as u8)
    }
    #[doc = "Configure Evaluation Mode."]
    #[inline(always)]
    pub const fn set_mode(&mut self, val: super::vals::ChEvalMode) {
        self.0 = (self.0 & !(0x03 << 21usize)) | (((val.to_bits() as u32) & 0x03) << 21usize);
    }
}
impl Default for ChEval {
    #[inline(always)]
    fn default() -> ChEval {
        ChEval(0)
    }
}
impl core::fmt::Debug for ChEval {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChEval")
            .field("compthres", &self.compthres())
            .field("comp", &self.comp())
            .field("decode", &self.decode())
            .field("strsample", &self.strsample())
            .field("scanresinv", &self.scanresinv())
            .field("mode", &self.mode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChEval {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChEval {{ compthres: {=u16:?}, comp: {=bool:?}, decode: {=bool:?}, strsample: {:?}, scanresinv: {=bool:?}, mode: {:?} }}",
            self.compthres(),
            self.comp(),
            self.decode(),
            self.strsample(),
            self.scanresinv(),
            self.mode()
        )
    }
}
#[doc = "Scan Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChInteract(pub u32);
impl ChInteract {
    #[doc = "ACMP Threshold or VDAC Data."]
    #[must_use]
    #[inline(always)]
    pub const fn thres(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0x0fff;
        val as u16
    }
    #[doc = "ACMP Threshold or VDAC Data."]
    #[inline(always)]
    pub const fn set_thres(&mut self, val: u16) {
        self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
    }
    #[doc = "Select Sample Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn sample(&self) -> super::vals::ChInteractSample {
        let val = (self.0 >> 12usize) & 0x03;
        super::vals::ChInteractSample::from_bits(val as u8)
    }
    #[doc = "Select Sample Mode."]
    #[inline(always)]
    pub const fn set_sample(&mut self, val: super::vals::ChInteractSample) {
        self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
    }
    #[doc = "Enable Interrupt Generation."]
    #[must_use]
    #[inline(always)]
    pub const fn setif(&self) -> super::vals::ChInteractSetif {
        let val = (self.0 >> 14usize) & 0x07;
        super::vals::ChInteractSetif::from_bits(val as u8)
    }
    #[doc = "Enable Interrupt Generation."]
    #[inline(always)]
    pub const fn set_setif(&mut self, val: super::vals::ChInteractSetif) {
        self.0 = (self.0 & !(0x07 << 14usize)) | (((val.to_bits() as u32) & 0x07) << 14usize);
    }
    #[doc = "Set GPIO Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn exmode(&self) -> super::vals::ChInteractExmode {
        let val = (self.0 >> 17usize) & 0x03;
        super::vals::ChInteractExmode::from_bits(val as u8)
    }
    #[doc = "Set GPIO Mode."]
    #[inline(always)]
    pub const fn set_exmode(&mut self, val: super::vals::ChInteractExmode) {
        self.0 = (self.0 & !(0x03 << 17usize)) | (((val.to_bits() as u32) & 0x03) << 17usize);
    }
    #[doc = "Select Clock Used for Excitation Timing."]
    #[must_use]
    #[inline(always)]
    pub const fn exclk(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Select Clock Used for Excitation Timing."]
    #[inline(always)]
    pub const fn set_exclk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Select Clock Used for Timing of Sample Delay."]
    #[must_use]
    #[inline(always)]
    pub const fn sampleclk(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Select Clock Used for Timing of Sample Delay."]
    #[inline(always)]
    pub const fn set_sampleclk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Use Alternative Excite Pin."]
    #[must_use]
    #[inline(always)]
    pub const fn altex(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Use Alternative Excite Pin."]
    #[inline(always)]
    pub const fn set_altex(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
}
impl Default for ChInteract {
    #[inline(always)]
    fn default() -> ChInteract {
        ChInteract(0)
    }
}
impl core::fmt::Debug for ChInteract {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChInteract")
            .field("thres", &self.thres())
            .field("sample", &self.sample())
            .field("setif", &self.setif())
            .field("exmode", &self.exmode())
            .field("exclk", &self.exclk())
            .field("sampleclk", &self.sampleclk())
            .field("altex", &self.altex())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChInteract {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChInteract {{ thres: {=u16:?}, sample: {:?}, setif: {:?}, exmode: {:?}, exclk: {=bool:?}, sampleclk: {=bool:?}, altex: {=bool:?} }}",
            self.thres(),
            self.sample(),
            self.setif(),
            self.exmode(),
            self.exclk(),
            self.sampleclk(),
            self.altex()
        )
    }
}
#[doc = "Scan Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct ChTiming(pub u32);
impl ChTiming {
    #[doc = "Set Excitation Time."]
    #[must_use]
    #[inline(always)]
    pub const fn extime(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x3f;
        val as u8
    }
    #[doc = "Set Excitation Time."]
    #[inline(always)]
    pub const fn set_extime(&mut self, val: u8) {
        self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
    }
    #[doc = "Set Sample Delay."]
    #[must_use]
    #[inline(always)]
    pub const fn sampledly(&self) -> u8 {
        let val = (self.0 >> 6usize) & 0xff;
        val as u8
    }
    #[doc = "Set Sample Delay."]
    #[inline(always)]
    pub const fn set_sampledly(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 6usize)) | (((val as u32) & 0xff) << 6usize);
    }
    #[doc = "Set Measure Delay."]
    #[must_use]
    #[inline(always)]
    pub const fn measuredly(&self) -> u16 {
        let val = (self.0 >> 14usize) & 0x03ff;
        val as u16
    }
    #[doc = "Set Measure Delay."]
    #[inline(always)]
    pub const fn set_measuredly(&mut self, val: u16) {
        self.0 = (self.0 & !(0x03ff << 14usize)) | (((val as u32) & 0x03ff) << 14usize);
    }
}
impl Default for ChTiming {
    #[inline(always)]
    fn default() -> ChTiming {
        ChTiming(0)
    }
}
impl core::fmt::Debug for ChTiming {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("ChTiming")
            .field("extime", &self.extime())
            .field("sampledly", &self.sampledly())
            .field("measuredly", &self.measuredly())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for ChTiming {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "ChTiming {{ extime: {=u8:?}, sampledly: {=u8:?}, measuredly: {=u16:?} }}",
            self.extime(),
            self.sampledly(),
            self.measuredly()
        )
    }
}
#[doc = "Channel Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Chen(pub u32);
impl Chen {
    #[doc = "Enable Scan Channel."]
    #[must_use]
    #[inline(always)]
    pub const fn chen(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Enable Scan Channel."]
    #[inline(always)]
    pub const fn set_chen(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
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
        defmt::write!(f, "Chen {{ chen: {=u16:?} }}", self.chen())
    }
}
#[doc = "Command Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cmd(pub u32);
impl Cmd {
    #[doc = "Start Scanning of Sensors."]
    #[must_use]
    #[inline(always)]
    pub const fn start(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Start Scanning of Sensors."]
    #[inline(always)]
    pub const fn set_start(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Stop Scanning of Sensors."]
    #[must_use]
    #[inline(always)]
    pub const fn stop(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Stop Scanning of Sensors."]
    #[inline(always)]
    pub const fn set_stop(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Start Decoder."]
    #[must_use]
    #[inline(always)]
    pub const fn decode(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Start Decoder."]
    #[inline(always)]
    pub const fn set_decode(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Clear Result Buffer."]
    #[must_use]
    #[inline(always)]
    pub const fn clearbuf(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "Clear Result Buffer."]
    #[inline(always)]
    pub const fn set_clearbuf(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
            .field("decode", &self.decode())
            .field("clearbuf", &self.clearbuf())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Cmd {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Cmd {{ start: {=bool:?}, stop: {=bool:?}, decode: {=bool:?}, clearbuf: {=bool:?} }}",
            self.start(),
            self.stop(),
            self.decode(),
            self.clearbuf()
        )
    }
}
#[doc = "Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ctrl(pub u32);
impl Ctrl {
    #[doc = "Configure Scan Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn scanmode(&self) -> super::vals::Scanmode {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Scanmode::from_bits(val as u8)
    }
    #[doc = "Configure Scan Mode."]
    #[inline(always)]
    pub const fn set_scanmode(&mut self, val: super::vals::Scanmode) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Scan Start PRS Select."]
    #[must_use]
    #[inline(always)]
    pub const fn prssel(&self) -> super::vals::Prssel {
        let val = (self.0 >> 2usize) & 0x0f;
        super::vals::Prssel::from_bits(val as u8)
    }
    #[doc = "Scan Start PRS Select."]
    #[inline(always)]
    pub const fn set_prssel(&mut self, val: super::vals::Prssel) {
        self.0 = (self.0 & !(0x0f << 2usize)) | (((val.to_bits() as u32) & 0x0f) << 2usize);
    }
    #[doc = "Select Scan Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn scanconf(&self) -> super::vals::Scanconf {
        let val = (self.0 >> 7usize) & 0x03;
        super::vals::Scanconf::from_bits(val as u8)
    }
    #[doc = "Select Scan Configuration."]
    #[inline(always)]
    pub const fn set_scanconf(&mut self, val: super::vals::Scanconf) {
        self.0 = (self.0 & !(0x03 << 7usize)) | (((val.to_bits() as u32) & 0x03) << 7usize);
    }
    #[doc = "Alternative Excitation Map."]
    #[must_use]
    #[inline(always)]
    pub const fn altexmap(&self) -> bool {
        let val = (self.0 >> 11usize) & 0x01;
        val != 0
    }
    #[doc = "Alternative Excitation Map."]
    #[inline(always)]
    pub const fn set_altexmap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
    }
    #[doc = "Enable Dual Sample Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn dualsample(&self) -> bool {
        let val = (self.0 >> 13usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Dual Sample Mode."]
    #[inline(always)]
    pub const fn set_dualsample(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
    }
    #[doc = "Result Buffer Overwrite."]
    #[must_use]
    #[inline(always)]
    pub const fn bufow(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Result Buffer Overwrite."]
    #[inline(always)]
    pub const fn set_bufow(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Enable Storing of SCANRES."]
    #[must_use]
    #[inline(always)]
    pub const fn strscanres(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Storing of SCANRES."]
    #[inline(always)]
    pub const fn set_strscanres(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Result Buffer Interrupt and DMA Trigger Level."]
    #[must_use]
    #[inline(always)]
    pub const fn bufidl(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Result Buffer Interrupt and DMA Trigger Level."]
    #[inline(always)]
    pub const fn set_bufidl(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "DMA Wake-up From EM2."]
    #[must_use]
    #[inline(always)]
    pub const fn dmawu(&self) -> super::vals::Dmawu {
        let val = (self.0 >> 20usize) & 0x03;
        super::vals::Dmawu::from_bits(val as u8)
    }
    #[doc = "DMA Wake-up From EM2."]
    #[inline(always)]
    pub const fn set_dmawu(&mut self, val: super::vals::Dmawu) {
        self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
    }
    #[doc = "Debug Mode Run Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn debugrun(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Debug Mode Run Enable."]
    #[inline(always)]
    pub const fn set_debugrun(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
            .field("scanmode", &self.scanmode())
            .field("prssel", &self.prssel())
            .field("scanconf", &self.scanconf())
            .field("altexmap", &self.altexmap())
            .field("dualsample", &self.dualsample())
            .field("bufow", &self.bufow())
            .field("strscanres", &self.strscanres())
            .field("bufidl", &self.bufidl())
            .field("dmawu", &self.dmawu())
            .field("debugrun", &self.debugrun())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ctrl {{ scanmode: {:?}, prssel: {:?}, scanconf: {:?}, altexmap: {=bool:?}, dualsample: {=bool:?}, bufow: {=bool:?}, strscanres: {=bool:?}, bufidl: {=bool:?}, dmawu: {:?}, debugrun: {=bool:?} }}",
            self.scanmode(),
            self.prssel(),
            self.scanconf(),
            self.altexmap(),
            self.dualsample(),
            self.bufow(),
            self.strscanres(),
            self.bufidl(),
            self.dmawu(),
            self.debugrun()
        )
    }
}
#[doc = "Current Channel Index."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Curch(pub u32);
impl Curch {
    #[doc = "Current Channel Index."]
    #[must_use]
    #[inline(always)]
    pub const fn curch(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Current Channel Index."]
    #[inline(always)]
    pub const fn set_curch(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Curch {
    #[inline(always)]
    fn default() -> Curch {
        Curch(0)
    }
}
impl core::fmt::Debug for Curch {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Curch")
            .field("curch", &self.curch())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Curch {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Curch {{ curch: {=u8:?} }}", self.curch())
    }
}
#[doc = "Decoder Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Decctrl(pub u32);
impl Decctrl {
    #[doc = "Disable the Decoder."]
    #[must_use]
    #[inline(always)]
    pub const fn disable(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Disable the Decoder."]
    #[inline(always)]
    pub const fn set_disable(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Enable Check of Current State."]
    #[must_use]
    #[inline(always)]
    pub const fn errchk(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Check of Current State."]
    #[inline(always)]
    pub const fn set_errchk(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Enable Decoder to Channel Interrupt Mapping."]
    #[must_use]
    #[inline(always)]
    pub const fn intmap(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Decoder to Channel Interrupt Mapping."]
    #[inline(always)]
    pub const fn set_intmap(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "Enable Decoder Hysteresis on PRS0 Output."]
    #[must_use]
    #[inline(always)]
    pub const fn hystprs(&self, n: usize) -> bool {
        assert!(n < 3usize);
        let offs = 3usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Enable Decoder Hysteresis on PRS0 Output."]
    #[inline(always)]
    pub const fn set_hystprs(&mut self, n: usize, val: bool) {
        assert!(n < 3usize);
        let offs = 3usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Enable Decoder Hysteresis on Interrupt Requests."]
    #[must_use]
    #[inline(always)]
    pub const fn hystirq(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Decoder Hysteresis on Interrupt Requests."]
    #[inline(always)]
    pub const fn set_hystirq(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "Enable Count Mode on Decoder PRS Channels 0 and 1."]
    #[must_use]
    #[inline(always)]
    pub const fn prscnt(&self) -> bool {
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "Enable Count Mode on Decoder PRS Channels 0 and 1."]
    #[inline(always)]
    pub const fn set_prscnt(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
    }
    #[doc = "LESENSE Decoder Input Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn input(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "LESENSE Decoder Input Configuration."]
    #[inline(always)]
    pub const fn set_input(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "LESENSE Decoder PRS Input 0 Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn prssel(&self, n: usize) -> super::vals::DecctrlPrssel {
        assert!(n < 4usize);
        let offs = 10usize + n * 5usize;
        let val = (self.0 >> offs) & 0x0f;
        super::vals::DecctrlPrssel::from_bits(val as u8)
    }
    #[doc = "LESENSE Decoder PRS Input 0 Configuration."]
    #[inline(always)]
    pub const fn set_prssel(&mut self, n: usize, val: super::vals::DecctrlPrssel) {
        assert!(n < 4usize);
        let offs = 10usize + n * 5usize;
        self.0 = (self.0 & !(0x0f << offs)) | (((val.to_bits() as u32) & 0x0f) << offs);
    }
}
impl Default for Decctrl {
    #[inline(always)]
    fn default() -> Decctrl {
        Decctrl(0)
    }
}
impl core::fmt::Debug for Decctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Decctrl")
            .field("disable", &self.disable())
            .field("errchk", &self.errchk())
            .field("intmap", &self.intmap())
            .field("hystprs[0]", &self.hystprs(0usize))
            .field("hystprs[1]", &self.hystprs(1usize))
            .field("hystprs[2]", &self.hystprs(2usize))
            .field("hystirq", &self.hystirq())
            .field("prscnt", &self.prscnt())
            .field("input", &self.input())
            .field("prssel[0]", &self.prssel(0usize))
            .field("prssel[1]", &self.prssel(1usize))
            .field("prssel[2]", &self.prssel(2usize))
            .field("prssel[3]", &self.prssel(3usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Decctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Decctrl {{ disable: {=bool:?}, errchk: {=bool:?}, intmap: {=bool:?}, hystprs[0]: {=bool:?}, hystprs[1]: {=bool:?}, hystprs[2]: {=bool:?}, hystirq: {=bool:?}, prscnt: {=bool:?}, input: {=bool:?}, prssel[0]: {:?}, prssel[1]: {:?}, prssel[2]: {:?}, prssel[3]: {:?} }}",
            self.disable(),
            self.errchk(),
            self.intmap(),
            self.hystprs(0usize),
            self.hystprs(1usize),
            self.hystprs(2usize),
            self.hystirq(),
            self.prscnt(),
            self.input(),
            self.prssel(0usize),
            self.prssel(1usize),
            self.prssel(2usize),
            self.prssel(3usize)
        )
    }
}
#[doc = "Current Decoder State."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Decstate(pub u32);
impl Decstate {
    #[doc = "Current Decoder State."]
    #[must_use]
    #[inline(always)]
    pub const fn decstate(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Current Decoder State."]
    #[inline(always)]
    pub const fn set_decstate(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
}
impl Default for Decstate {
    #[inline(always)]
    fn default() -> Decstate {
        Decstate(0)
    }
}
impl core::fmt::Debug for Decstate {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Decstate")
            .field("decstate", &self.decstate())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Decstate {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Decstate {{ decstate: {=u8:?} }}", self.decstate())
    }
}
#[doc = "LESENSE Evaluation Control."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Evalctrl(pub u32);
impl Evalctrl {
    #[doc = "Sliding Window and Step Detection Size."]
    #[must_use]
    #[inline(always)]
    pub const fn winsize(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Sliding Window and Step Detection Size."]
    #[inline(always)]
    pub const fn set_winsize(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
}
impl Default for Evalctrl {
    #[inline(always)]
    fn default() -> Evalctrl {
        Evalctrl(0)
    }
}
impl core::fmt::Debug for Evalctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Evalctrl")
            .field("winsize", &self.winsize())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Evalctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(f, "Evalctrl {{ winsize: {=u16:?} }}", self.winsize())
    }
}
#[doc = "GPIO Idle Phase Configuration."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Idleconf(pub u32);
impl Idleconf {
    #[doc = "Channel 0 Idle Phase Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn ch(&self, n: usize) -> super::vals::IdleconfCh {
        assert!(n < 16usize);
        let offs = 0usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::IdleconfCh::from_bits(val as u8)
    }
    #[doc = "Channel 0 Idle Phase Configuration."]
    #[inline(always)]
    pub const fn set_ch(&mut self, n: usize, val: super::vals::IdleconfCh) {
        assert!(n < 16usize);
        let offs = 0usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
    }
}
impl Default for Idleconf {
    #[inline(always)]
    fn default() -> Idleconf {
        Idleconf(0)
    }
}
impl core::fmt::Debug for Idleconf {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Idleconf")
            .field("ch[0]", &self.ch(0usize))
            .field("ch[1]", &self.ch(1usize))
            .field("ch[2]", &self.ch(2usize))
            .field("ch[3]", &self.ch(3usize))
            .field("ch[4]", &self.ch(4usize))
            .field("ch[5]", &self.ch(5usize))
            .field("ch[6]", &self.ch(6usize))
            .field("ch[7]", &self.ch(7usize))
            .field("ch[8]", &self.ch(8usize))
            .field("ch[9]", &self.ch(9usize))
            .field("ch[10]", &self.ch(10usize))
            .field("ch[11]", &self.ch(11usize))
            .field("ch[12]", &self.ch(12usize))
            .field("ch[13]", &self.ch(13usize))
            .field("ch[14]", &self.ch(14usize))
            .field("ch[15]", &self.ch(15usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Idleconf {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Idleconf {{ ch[0]: {:?}, ch[1]: {:?}, ch[2]: {:?}, ch[3]: {:?}, ch[4]: {:?}, ch[5]: {:?}, ch[6]: {:?}, ch[7]: {:?}, ch[8]: {:?}, ch[9]: {:?}, ch[10]: {:?}, ch[11]: {:?}, ch[12]: {:?}, ch[13]: {:?}, ch[14]: {:?}, ch[15]: {:?} }}",
            self.ch(0usize),
            self.ch(1usize),
            self.ch(2usize),
            self.ch(3usize),
            self.ch(4usize),
            self.ch(5usize),
            self.ch(6usize),
            self.ch(7usize),
            self.ch(8usize),
            self.ch(9usize),
            self.ch(10usize),
            self.ch(11usize),
            self.ch(12usize),
            self.ch(13usize),
            self.ch(14usize),
            self.ch(15usize)
        )
    }
}
#[doc = "Interrupt Enable Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ien(pub u32);
impl Ien {
    #[doc = "CH0 Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0 Interrupt Enable."]
    #[inline(always)]
    pub const fn set_ch(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "SCANCOMPLETE Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn scancomplete(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "SCANCOMPLETE Interrupt Enable."]
    #[inline(always)]
    pub const fn set_scancomplete(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "DEC Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dec(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "DEC Interrupt Enable."]
    #[inline(always)]
    pub const fn set_dec(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "DECERR Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn decerr(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "DECERR Interrupt Enable."]
    #[inline(always)]
    pub const fn set_decerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "BUFDATAV Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn bufdatav(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "BUFDATAV Interrupt Enable."]
    #[inline(always)]
    pub const fn set_bufdatav(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "BUFLEVEL Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn buflevel(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "BUFLEVEL Interrupt Enable."]
    #[inline(always)]
    pub const fn set_buflevel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "BUFOF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn bufof(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "BUFOF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_bufof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "CNTOF Interrupt Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn cntof(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "CNTOF Interrupt Enable."]
    #[inline(always)]
    pub const fn set_cntof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
            .field("ch[0]", &self.ch(0usize))
            .field("ch[1]", &self.ch(1usize))
            .field("ch[2]", &self.ch(2usize))
            .field("ch[3]", &self.ch(3usize))
            .field("ch[4]", &self.ch(4usize))
            .field("ch[5]", &self.ch(5usize))
            .field("ch[6]", &self.ch(6usize))
            .field("ch[7]", &self.ch(7usize))
            .field("ch[8]", &self.ch(8usize))
            .field("ch[9]", &self.ch(9usize))
            .field("ch[10]", &self.ch(10usize))
            .field("ch[11]", &self.ch(11usize))
            .field("ch[12]", &self.ch(12usize))
            .field("ch[13]", &self.ch(13usize))
            .field("ch[14]", &self.ch(14usize))
            .field("ch[15]", &self.ch(15usize))
            .field("scancomplete", &self.scancomplete())
            .field("dec", &self.dec())
            .field("decerr", &self.decerr())
            .field("bufdatav", &self.bufdatav())
            .field("buflevel", &self.buflevel())
            .field("bufof", &self.bufof())
            .field("cntof", &self.cntof())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ien {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ien {{ ch[0]: {=bool:?}, ch[1]: {=bool:?}, ch[2]: {=bool:?}, ch[3]: {=bool:?}, ch[4]: {=bool:?}, ch[5]: {=bool:?}, ch[6]: {=bool:?}, ch[7]: {=bool:?}, ch[8]: {=bool:?}, ch[9]: {=bool:?}, ch[10]: {=bool:?}, ch[11]: {=bool:?}, ch[12]: {=bool:?}, ch[13]: {=bool:?}, ch[14]: {=bool:?}, ch[15]: {=bool:?}, scancomplete: {=bool:?}, dec: {=bool:?}, decerr: {=bool:?}, bufdatav: {=bool:?}, buflevel: {=bool:?}, bufof: {=bool:?}, cntof: {=bool:?} }}",
            self.ch(0usize),
            self.ch(1usize),
            self.ch(2usize),
            self.ch(3usize),
            self.ch(4usize),
            self.ch(5usize),
            self.ch(6usize),
            self.ch(7usize),
            self.ch(8usize),
            self.ch(9usize),
            self.ch(10usize),
            self.ch(11usize),
            self.ch(12usize),
            self.ch(13usize),
            self.ch(14usize),
            self.ch(15usize),
            self.scancomplete(),
            self.dec(),
            self.decerr(),
            self.bufdatav(),
            self.buflevel(),
            self.bufof(),
            self.cntof()
        )
    }
}
#[doc = "Interrupt Flag Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct If(pub u32);
impl If {
    #[doc = "CH0 Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0 Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "SCANCOMPLETE Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn scancomplete(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "SCANCOMPLETE Interrupt Flag."]
    #[inline(always)]
    pub const fn set_scancomplete(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "DEC Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dec(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "DEC Interrupt Flag."]
    #[inline(always)]
    pub const fn set_dec(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "DECERR Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn decerr(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "DECERR Interrupt Flag."]
    #[inline(always)]
    pub const fn set_decerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "BUFDATAV Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn bufdatav(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "BUFDATAV Interrupt Flag."]
    #[inline(always)]
    pub const fn set_bufdatav(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "BUFLEVEL Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn buflevel(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "BUFLEVEL Interrupt Flag."]
    #[inline(always)]
    pub const fn set_buflevel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "BUFOF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn bufof(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "BUFOF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_bufof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "CNTOF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn cntof(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "CNTOF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_cntof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
            .field("ch[0]", &self.ch(0usize))
            .field("ch[1]", &self.ch(1usize))
            .field("ch[2]", &self.ch(2usize))
            .field("ch[3]", &self.ch(3usize))
            .field("ch[4]", &self.ch(4usize))
            .field("ch[5]", &self.ch(5usize))
            .field("ch[6]", &self.ch(6usize))
            .field("ch[7]", &self.ch(7usize))
            .field("ch[8]", &self.ch(8usize))
            .field("ch[9]", &self.ch(9usize))
            .field("ch[10]", &self.ch(10usize))
            .field("ch[11]", &self.ch(11usize))
            .field("ch[12]", &self.ch(12usize))
            .field("ch[13]", &self.ch(13usize))
            .field("ch[14]", &self.ch(14usize))
            .field("ch[15]", &self.ch(15usize))
            .field("scancomplete", &self.scancomplete())
            .field("dec", &self.dec())
            .field("decerr", &self.decerr())
            .field("bufdatav", &self.bufdatav())
            .field("buflevel", &self.buflevel())
            .field("bufof", &self.bufof())
            .field("cntof", &self.cntof())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for If {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "If {{ ch[0]: {=bool:?}, ch[1]: {=bool:?}, ch[2]: {=bool:?}, ch[3]: {=bool:?}, ch[4]: {=bool:?}, ch[5]: {=bool:?}, ch[6]: {=bool:?}, ch[7]: {=bool:?}, ch[8]: {=bool:?}, ch[9]: {=bool:?}, ch[10]: {=bool:?}, ch[11]: {=bool:?}, ch[12]: {=bool:?}, ch[13]: {=bool:?}, ch[14]: {=bool:?}, ch[15]: {=bool:?}, scancomplete: {=bool:?}, dec: {=bool:?}, decerr: {=bool:?}, bufdatav: {=bool:?}, buflevel: {=bool:?}, bufof: {=bool:?}, cntof: {=bool:?} }}",
            self.ch(0usize),
            self.ch(1usize),
            self.ch(2usize),
            self.ch(3usize),
            self.ch(4usize),
            self.ch(5usize),
            self.ch(6usize),
            self.ch(7usize),
            self.ch(8usize),
            self.ch(9usize),
            self.ch(10usize),
            self.ch(11usize),
            self.ch(12usize),
            self.ch(13usize),
            self.ch(14usize),
            self.ch(15usize),
            self.scancomplete(),
            self.dec(),
            self.decerr(),
            self.bufdatav(),
            self.buflevel(),
            self.bufof(),
            self.cntof()
        )
    }
}
#[doc = "Interrupt Flag Set Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ifs(pub u32);
impl Ifs {
    #[doc = "Set CH0 Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn ch(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Set CH0 Interrupt Flag."]
    #[inline(always)]
    pub const fn set_ch(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "Set SCANCOMPLETE Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn scancomplete(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Set SCANCOMPLETE Interrupt Flag."]
    #[inline(always)]
    pub const fn set_scancomplete(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
    #[doc = "Set DEC Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn dec(&self) -> bool {
        let val = (self.0 >> 17usize) & 0x01;
        val != 0
    }
    #[doc = "Set DEC Interrupt Flag."]
    #[inline(always)]
    pub const fn set_dec(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
    }
    #[doc = "Set DECERR Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn decerr(&self) -> bool {
        let val = (self.0 >> 18usize) & 0x01;
        val != 0
    }
    #[doc = "Set DECERR Interrupt Flag."]
    #[inline(always)]
    pub const fn set_decerr(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
    }
    #[doc = "Set BUFDATAV Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn bufdatav(&self) -> bool {
        let val = (self.0 >> 19usize) & 0x01;
        val != 0
    }
    #[doc = "Set BUFDATAV Interrupt Flag."]
    #[inline(always)]
    pub const fn set_bufdatav(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
    }
    #[doc = "Set BUFLEVEL Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn buflevel(&self) -> bool {
        let val = (self.0 >> 20usize) & 0x01;
        val != 0
    }
    #[doc = "Set BUFLEVEL Interrupt Flag."]
    #[inline(always)]
    pub const fn set_buflevel(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
    }
    #[doc = "Set BUFOF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn bufof(&self) -> bool {
        let val = (self.0 >> 21usize) & 0x01;
        val != 0
    }
    #[doc = "Set BUFOF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_bufof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
    }
    #[doc = "Set CNTOF Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn cntof(&self) -> bool {
        let val = (self.0 >> 22usize) & 0x01;
        val != 0
    }
    #[doc = "Set CNTOF Interrupt Flag."]
    #[inline(always)]
    pub const fn set_cntof(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
            .field("ch[0]", &self.ch(0usize))
            .field("ch[1]", &self.ch(1usize))
            .field("ch[2]", &self.ch(2usize))
            .field("ch[3]", &self.ch(3usize))
            .field("ch[4]", &self.ch(4usize))
            .field("ch[5]", &self.ch(5usize))
            .field("ch[6]", &self.ch(6usize))
            .field("ch[7]", &self.ch(7usize))
            .field("ch[8]", &self.ch(8usize))
            .field("ch[9]", &self.ch(9usize))
            .field("ch[10]", &self.ch(10usize))
            .field("ch[11]", &self.ch(11usize))
            .field("ch[12]", &self.ch(12usize))
            .field("ch[13]", &self.ch(13usize))
            .field("ch[14]", &self.ch(14usize))
            .field("ch[15]", &self.ch(15usize))
            .field("scancomplete", &self.scancomplete())
            .field("dec", &self.dec())
            .field("decerr", &self.decerr())
            .field("bufdatav", &self.bufdatav())
            .field("buflevel", &self.buflevel())
            .field("bufof", &self.bufof())
            .field("cntof", &self.cntof())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ifs {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ifs {{ ch[0]: {=bool:?}, ch[1]: {=bool:?}, ch[2]: {=bool:?}, ch[3]: {=bool:?}, ch[4]: {=bool:?}, ch[5]: {=bool:?}, ch[6]: {=bool:?}, ch[7]: {=bool:?}, ch[8]: {=bool:?}, ch[9]: {=bool:?}, ch[10]: {=bool:?}, ch[11]: {=bool:?}, ch[12]: {=bool:?}, ch[13]: {=bool:?}, ch[14]: {=bool:?}, ch[15]: {=bool:?}, scancomplete: {=bool:?}, dec: {=bool:?}, decerr: {=bool:?}, bufdatav: {=bool:?}, buflevel: {=bool:?}, bufof: {=bool:?}, cntof: {=bool:?} }}",
            self.ch(0usize),
            self.ch(1usize),
            self.ch(2usize),
            self.ch(3usize),
            self.ch(4usize),
            self.ch(5usize),
            self.ch(6usize),
            self.ch(7usize),
            self.ch(8usize),
            self.ch(9usize),
            self.ch(10usize),
            self.ch(11usize),
            self.ch(12usize),
            self.ch(13usize),
            self.ch(14usize),
            self.ch(15usize),
            self.scancomplete(),
            self.dec(),
            self.decerr(),
            self.bufdatav(),
            self.buflevel(),
            self.bufof(),
            self.cntof()
        )
    }
}
#[doc = "Peripheral Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Perctrl(pub u32);
impl Perctrl {
    #[doc = "VDAC CH0 Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn dacch_en(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "VDAC CH0 Enable."]
    #[inline(always)]
    pub const fn set_dacch_en(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "VDAC CH0 Data Selection."]
    #[must_use]
    #[inline(always)]
    pub const fn dacch_data(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "VDAC CH0 Data Selection."]
    #[inline(always)]
    pub const fn set_dacch_data(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 2usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "VDAC Startup Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn dacstartup(&self) -> bool {
        let val = (self.0 >> 6usize) & 0x01;
        val != 0
    }
    #[doc = "VDAC Startup Configuration."]
    #[inline(always)]
    pub const fn set_dacstartup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
    }
    #[doc = "VDAC Conversion Trigger Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn dacconvtrig(&self) -> bool {
        let val = (self.0 >> 8usize) & 0x01;
        val != 0
    }
    #[doc = "VDAC Conversion Trigger Configuration."]
    #[inline(always)]
    pub const fn set_dacconvtrig(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
    }
    #[doc = "ACMP0 Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn acmp_mode(&self, n: usize) -> super::vals::AcmpMode {
        assert!(n < 2usize);
        let offs = 20usize + n * 2usize;
        let val = (self.0 >> offs) & 0x03;
        super::vals::AcmpMode::from_bits(val as u8)
    }
    #[doc = "ACMP0 Mode."]
    #[inline(always)]
    pub const fn set_acmp_mode(&mut self, n: usize, val: super::vals::AcmpMode) {
        assert!(n < 2usize);
        let offs = 20usize + n * 2usize;
        self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
    }
    #[doc = "Invert Analog Comparator 0 Output."]
    #[must_use]
    #[inline(always)]
    pub const fn acmp_inv(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 24usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "Invert Analog Comparator 0 Output."]
    #[inline(always)]
    pub const fn set_acmp_inv(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 24usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "ACMP0 Hysteresis Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn acmp_hysten(&self, n: usize) -> bool {
        assert!(n < 2usize);
        let offs = 26usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "ACMP0 Hysteresis Enable."]
    #[inline(always)]
    pub const fn set_acmp_hysten(&mut self, n: usize, val: bool) {
        assert!(n < 2usize);
        let offs = 26usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "ACMP and VDAC Duty Cycle Mode."]
    #[must_use]
    #[inline(always)]
    pub const fn warmupmode(&self) -> super::vals::Warmupmode {
        let val = (self.0 >> 28usize) & 0x03;
        super::vals::Warmupmode::from_bits(val as u8)
    }
    #[doc = "ACMP and VDAC Duty Cycle Mode."]
    #[inline(always)]
    pub const fn set_warmupmode(&mut self, val: super::vals::Warmupmode) {
        self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
    }
}
impl Default for Perctrl {
    #[inline(always)]
    fn default() -> Perctrl {
        Perctrl(0)
    }
}
impl core::fmt::Debug for Perctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Perctrl")
            .field("dacch_en[0]", &self.dacch_en(0usize))
            .field("dacch_en[1]", &self.dacch_en(1usize))
            .field("dacch_data[0]", &self.dacch_data(0usize))
            .field("dacch_data[1]", &self.dacch_data(1usize))
            .field("dacstartup", &self.dacstartup())
            .field("dacconvtrig", &self.dacconvtrig())
            .field("acmp_mode[0]", &self.acmp_mode(0usize))
            .field("acmp_mode[1]", &self.acmp_mode(1usize))
            .field("acmp_inv[0]", &self.acmp_inv(0usize))
            .field("acmp_inv[1]", &self.acmp_inv(1usize))
            .field("acmp_hysten[0]", &self.acmp_hysten(0usize))
            .field("acmp_hysten[1]", &self.acmp_hysten(1usize))
            .field("warmupmode", &self.warmupmode())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Perctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Perctrl {{ dacch_en[0]: {=bool:?}, dacch_en[1]: {=bool:?}, dacch_data[0]: {=bool:?}, dacch_data[1]: {=bool:?}, dacstartup: {=bool:?}, dacconvtrig: {=bool:?}, acmp_mode[0]: {:?}, acmp_mode[1]: {:?}, acmp_inv[0]: {=bool:?}, acmp_inv[1]: {=bool:?}, acmp_hysten[0]: {=bool:?}, acmp_hysten[1]: {=bool:?}, warmupmode: {:?} }}",
            self.dacch_en(0usize),
            self.dacch_en(1usize),
            self.dacch_data(0usize),
            self.dacch_data(1usize),
            self.dacstartup(),
            self.dacconvtrig(),
            self.acmp_mode(0usize),
            self.acmp_mode(1usize),
            self.acmp_inv(0usize),
            self.acmp_inv(1usize),
            self.acmp_hysten(0usize),
            self.acmp_hysten(1usize),
            self.warmupmode()
        )
    }
}
#[doc = "PRS Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Prsctrl(pub u32);
impl Prsctrl {
    #[doc = "Decoder State Compare Value."]
    #[must_use]
    #[inline(always)]
    pub const fn deccmpval(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x1f;
        val as u8
    }
    #[doc = "Decoder State Compare Value."]
    #[inline(always)]
    pub const fn set_deccmpval(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
    }
    #[doc = "Decoder State Compare Value Mask."]
    #[must_use]
    #[inline(always)]
    pub const fn deccmpmask(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "Decoder State Compare Value Mask."]
    #[inline(always)]
    pub const fn set_deccmpmask(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
    #[doc = "Enable PRS Output DECCMP."]
    #[must_use]
    #[inline(always)]
    pub const fn deccmpen(&self) -> bool {
        let val = (self.0 >> 16usize) & 0x01;
        val != 0
    }
    #[doc = "Enable PRS Output DECCMP."]
    #[inline(always)]
    pub const fn set_deccmpen(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
    }
}
impl Default for Prsctrl {
    #[inline(always)]
    fn default() -> Prsctrl {
        Prsctrl(0)
    }
}
impl core::fmt::Debug for Prsctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Prsctrl")
            .field("deccmpval", &self.deccmpval())
            .field("deccmpmask", &self.deccmpmask())
            .field("deccmpen", &self.deccmpen())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Prsctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Prsctrl {{ deccmpval: {=u8:?}, deccmpmask: {=u8:?}, deccmpen: {=bool:?} }}",
            self.deccmpval(),
            self.deccmpmask(),
            self.deccmpen()
        )
    }
}
#[doc = "Result Buffer Pointers."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ptr(pub u32);
impl Ptr {
    #[doc = "Result Buffer Read Pointer."]
    #[must_use]
    #[inline(always)]
    pub const fn rd(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Result Buffer Read Pointer."]
    #[inline(always)]
    pub const fn set_rd(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Result Buffer Write Pointer."]
    #[must_use]
    #[inline(always)]
    pub const fn wr(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Result Buffer Write Pointer."]
    #[inline(always)]
    pub const fn set_wr(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
}
impl Default for Ptr {
    #[inline(always)]
    fn default() -> Ptr {
        Ptr(0)
    }
}
impl core::fmt::Debug for Ptr {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Ptr")
            .field("rd", &self.rd())
            .field("wr", &self.wr())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Ptr {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Ptr {{ rd: {=u8:?}, wr: {=u8:?} }}",
            self.rd(),
            self.wr()
        )
    }
}
#[doc = "I/O Routing Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Routepen(pub u32);
impl Routepen {
    #[doc = "CH0 Pin Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn ch_pen(&self, n: usize) -> bool {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "CH0 Pin Enable."]
    #[inline(always)]
    pub const fn set_ch_pen(&mut self, n: usize, val: bool) {
        assert!(n < 16usize);
        let offs = 0usize + n * 1usize;
        self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
    }
    #[doc = "ALTEX0 Pin Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn altex_pen(&self, n: usize) -> bool {
        assert!(n < 8usize);
        let offs = 16usize + n * 1usize;
        let val = (self.0 >> offs) & 0x01;
        val != 0
    }
    #[doc = "ALTEX0 Pin Enable."]
    #[inline(always)]
    pub const fn set_altex_pen(&mut self, n: usize, val: bool) {
        assert!(n < 8usize);
        let offs = 16usize + n * 1usize;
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
            .field("ch_pen[0]", &self.ch_pen(0usize))
            .field("ch_pen[1]", &self.ch_pen(1usize))
            .field("ch_pen[2]", &self.ch_pen(2usize))
            .field("ch_pen[3]", &self.ch_pen(3usize))
            .field("ch_pen[4]", &self.ch_pen(4usize))
            .field("ch_pen[5]", &self.ch_pen(5usize))
            .field("ch_pen[6]", &self.ch_pen(6usize))
            .field("ch_pen[7]", &self.ch_pen(7usize))
            .field("ch_pen[8]", &self.ch_pen(8usize))
            .field("ch_pen[9]", &self.ch_pen(9usize))
            .field("ch_pen[10]", &self.ch_pen(10usize))
            .field("ch_pen[11]", &self.ch_pen(11usize))
            .field("ch_pen[12]", &self.ch_pen(12usize))
            .field("ch_pen[13]", &self.ch_pen(13usize))
            .field("ch_pen[14]", &self.ch_pen(14usize))
            .field("ch_pen[15]", &self.ch_pen(15usize))
            .field("altex_pen[0]", &self.altex_pen(0usize))
            .field("altex_pen[1]", &self.altex_pen(1usize))
            .field("altex_pen[2]", &self.altex_pen(2usize))
            .field("altex_pen[3]", &self.altex_pen(3usize))
            .field("altex_pen[4]", &self.altex_pen(4usize))
            .field("altex_pen[5]", &self.altex_pen(5usize))
            .field("altex_pen[6]", &self.altex_pen(6usize))
            .field("altex_pen[7]", &self.altex_pen(7usize))
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Routepen {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Routepen {{ ch_pen[0]: {=bool:?}, ch_pen[1]: {=bool:?}, ch_pen[2]: {=bool:?}, ch_pen[3]: {=bool:?}, ch_pen[4]: {=bool:?}, ch_pen[5]: {=bool:?}, ch_pen[6]: {=bool:?}, ch_pen[7]: {=bool:?}, ch_pen[8]: {=bool:?}, ch_pen[9]: {=bool:?}, ch_pen[10]: {=bool:?}, ch_pen[11]: {=bool:?}, ch_pen[12]: {=bool:?}, ch_pen[13]: {=bool:?}, ch_pen[14]: {=bool:?}, ch_pen[15]: {=bool:?}, altex_pen[0]: {=bool:?}, altex_pen[1]: {=bool:?}, altex_pen[2]: {=bool:?}, altex_pen[3]: {=bool:?}, altex_pen[4]: {=bool:?}, altex_pen[5]: {=bool:?}, altex_pen[6]: {=bool:?}, altex_pen[7]: {=bool:?} }}",
            self.ch_pen(0usize),
            self.ch_pen(1usize),
            self.ch_pen(2usize),
            self.ch_pen(3usize),
            self.ch_pen(4usize),
            self.ch_pen(5usize),
            self.ch_pen(6usize),
            self.ch_pen(7usize),
            self.ch_pen(8usize),
            self.ch_pen(9usize),
            self.ch_pen(10usize),
            self.ch_pen(11usize),
            self.ch_pen(12usize),
            self.ch_pen(13usize),
            self.ch_pen(14usize),
            self.ch_pen(15usize),
            self.altex_pen(0usize),
            self.altex_pen(1usize),
            self.altex_pen(2usize),
            self.altex_pen(3usize),
            self.altex_pen(4usize),
            self.altex_pen(5usize),
            self.altex_pen(6usize),
            self.altex_pen(7usize)
        )
    }
}
#[doc = "Scan Result Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Scanres(pub u32);
impl Scanres {
    #[doc = "Scan Results."]
    #[must_use]
    #[inline(always)]
    pub const fn scanres(&self) -> u16 {
        let val = (self.0 >> 0usize) & 0xffff;
        val as u16
    }
    #[doc = "Scan Results."]
    #[inline(always)]
    pub const fn set_scanres(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
    }
    #[doc = "Direction of Previous Step Detection."]
    #[must_use]
    #[inline(always)]
    pub const fn stepdir(&self) -> u16 {
        let val = (self.0 >> 16usize) & 0xffff;
        val as u16
    }
    #[doc = "Direction of Previous Step Detection."]
    #[inline(always)]
    pub const fn set_stepdir(&mut self, val: u16) {
        self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
    }
}
impl Default for Scanres {
    #[inline(always)]
    fn default() -> Scanres {
        Scanres(0)
    }
}
impl core::fmt::Debug for Scanres {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Scanres")
            .field("scanres", &self.scanres())
            .field("stepdir", &self.stepdir())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Scanres {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Scanres {{ scanres: {=u16:?}, stepdir: {=u16:?} }}",
            self.scanres(),
            self.stepdir()
        )
    }
}
#[doc = "Decoder Input Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sensorstate(pub u32);
impl Sensorstate {
    #[doc = "Decoder Input Register."]
    #[must_use]
    #[inline(always)]
    pub const fn sensorstate(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Decoder Input Register."]
    #[inline(always)]
    pub const fn set_sensorstate(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
}
impl Default for Sensorstate {
    #[inline(always)]
    fn default() -> Sensorstate {
        Sensorstate(0)
    }
}
impl core::fmt::Debug for Sensorstate {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Sensorstate")
            .field("sensorstate", &self.sensorstate())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Sensorstate {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Sensorstate {{ sensorstate: {=u8:?} }}",
            self.sensorstate()
        )
    }
}
#[doc = "State Transition Configuration a."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StTconfa(pub u32);
impl StTconfa {
    #[doc = "Sensor Compare Value."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Sensor Compare Value."]
    #[inline(always)]
    pub const fn set_comp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Sensor Mask."]
    #[must_use]
    #[inline(always)]
    pub const fn mask(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Sensor Mask."]
    #[inline(always)]
    pub const fn set_mask(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "Next State Index."]
    #[must_use]
    #[inline(always)]
    pub const fn nextstate(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "Next State Index."]
    #[inline(always)]
    pub const fn set_nextstate(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
    #[doc = "Enable State Descriptor Chaining."]
    #[must_use]
    #[inline(always)]
    pub const fn chain(&self) -> bool {
        let val = (self.0 >> 14usize) & 0x01;
        val != 0
    }
    #[doc = "Enable State Descriptor Chaining."]
    #[inline(always)]
    pub const fn set_chain(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
    }
    #[doc = "Set Interrupt Flag Enable."]
    #[must_use]
    #[inline(always)]
    pub const fn setif(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Set Interrupt Flag Enable."]
    #[inline(always)]
    pub const fn set_setif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Configure Transition Action."]
    #[must_use]
    #[inline(always)]
    pub const fn prsact(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "Configure Transition Action."]
    #[inline(always)]
    pub const fn set_prsact(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
}
impl Default for StTconfa {
    #[inline(always)]
    fn default() -> StTconfa {
        StTconfa(0)
    }
}
impl core::fmt::Debug for StTconfa {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("StTconfa")
            .field("comp", &self.comp())
            .field("mask", &self.mask())
            .field("nextstate", &self.nextstate())
            .field("chain", &self.chain())
            .field("setif", &self.setif())
            .field("prsact", &self.prsact())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for StTconfa {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "StTconfa {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, chain: {=bool:?}, setif: {=bool:?}, prsact: {=u8:?} }}",
            self.comp(),
            self.mask(),
            self.nextstate(),
            self.chain(),
            self.setif(),
            self.prsact()
        )
    }
}
#[doc = "State Transition Configuration B."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct StTconfb(pub u32);
impl StTconfb {
    #[doc = "Sensor Compare Value."]
    #[must_use]
    #[inline(always)]
    pub const fn comp(&self) -> u8 {
        let val = (self.0 >> 0usize) & 0x0f;
        val as u8
    }
    #[doc = "Sensor Compare Value."]
    #[inline(always)]
    pub const fn set_comp(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
    }
    #[doc = "Sensor Mask."]
    #[must_use]
    #[inline(always)]
    pub const fn mask(&self) -> u8 {
        let val = (self.0 >> 4usize) & 0x0f;
        val as u8
    }
    #[doc = "Sensor Mask."]
    #[inline(always)]
    pub const fn set_mask(&mut self, val: u8) {
        self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
    }
    #[doc = "Next State Index."]
    #[must_use]
    #[inline(always)]
    pub const fn nextstate(&self) -> u8 {
        let val = (self.0 >> 8usize) & 0x1f;
        val as u8
    }
    #[doc = "Next State Index."]
    #[inline(always)]
    pub const fn set_nextstate(&mut self, val: u8) {
        self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
    }
    #[doc = "Set Interrupt Flag."]
    #[must_use]
    #[inline(always)]
    pub const fn setif(&self) -> bool {
        let val = (self.0 >> 15usize) & 0x01;
        val != 0
    }
    #[doc = "Set Interrupt Flag."]
    #[inline(always)]
    pub const fn set_setif(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
    }
    #[doc = "Configure Transition Action."]
    #[must_use]
    #[inline(always)]
    pub const fn prsact(&self) -> u8 {
        let val = (self.0 >> 16usize) & 0x07;
        val as u8
    }
    #[doc = "Configure Transition Action."]
    #[inline(always)]
    pub const fn set_prsact(&mut self, val: u8) {
        self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
    }
}
impl Default for StTconfb {
    #[inline(always)]
    fn default() -> StTconfb {
        StTconfb(0)
    }
}
impl core::fmt::Debug for StTconfb {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("StTconfb")
            .field("comp", &self.comp())
            .field("mask", &self.mask())
            .field("nextstate", &self.nextstate())
            .field("setif", &self.setif())
            .field("prsact", &self.prsact())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for StTconfb {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "StTconfb {{ comp: {=u8:?}, mask: {=u8:?}, nextstate: {=u8:?}, setif: {=bool:?}, prsact: {=u8:?} }}",
            self.comp(),
            self.mask(),
            self.nextstate(),
            self.setif(),
            self.prsact()
        )
    }
}
#[doc = "Status Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Status(pub u32);
impl Status {
    #[doc = "Result Data Valid."]
    #[must_use]
    #[inline(always)]
    pub const fn bufdatav(&self) -> bool {
        let val = (self.0 >> 0usize) & 0x01;
        val != 0
    }
    #[doc = "Result Data Valid."]
    #[inline(always)]
    pub const fn set_bufdatav(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
    }
    #[doc = "Result Buffer Half Full."]
    #[must_use]
    #[inline(always)]
    pub const fn bufhalffull(&self) -> bool {
        let val = (self.0 >> 1usize) & 0x01;
        val != 0
    }
    #[doc = "Result Buffer Half Full."]
    #[inline(always)]
    pub const fn set_bufhalffull(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
    }
    #[doc = "Result Buffer Full."]
    #[must_use]
    #[inline(always)]
    pub const fn buffull(&self) -> bool {
        let val = (self.0 >> 2usize) & 0x01;
        val != 0
    }
    #[doc = "Result Buffer Full."]
    #[inline(always)]
    pub const fn set_buffull(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
    }
    #[doc = "LESENSE Periodic Counter Running."]
    #[must_use]
    #[inline(always)]
    pub const fn running(&self) -> bool {
        let val = (self.0 >> 3usize) & 0x01;
        val != 0
    }
    #[doc = "LESENSE Periodic Counter Running."]
    #[inline(always)]
    pub const fn set_running(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
    }
    #[doc = "LESENSE Scan Active."]
    #[must_use]
    #[inline(always)]
    pub const fn scanactive(&self) -> bool {
        let val = (self.0 >> 4usize) & 0x01;
        val != 0
    }
    #[doc = "LESENSE Scan Active."]
    #[inline(always)]
    pub const fn set_scanactive(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
    }
    #[doc = "LESENSE VDAC Interface is Active."]
    #[must_use]
    #[inline(always)]
    pub const fn dacactive(&self) -> bool {
        let val = (self.0 >> 5usize) & 0x01;
        val != 0
    }
    #[doc = "LESENSE VDAC Interface is Active."]
    #[inline(always)]
    pub const fn set_dacactive(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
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
            .field("bufdatav", &self.bufdatav())
            .field("bufhalffull", &self.bufhalffull())
            .field("buffull", &self.buffull())
            .field("running", &self.running())
            .field("scanactive", &self.scanactive())
            .field("dacactive", &self.dacactive())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Status {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Status {{ bufdatav: {=bool:?}, bufhalffull: {=bool:?}, buffull: {=bool:?}, running: {=bool:?}, scanactive: {=bool:?}, dacactive: {=bool:?} }}",
            self.bufdatav(),
            self.bufhalffull(),
            self.buffull(),
            self.running(),
            self.scanactive(),
            self.dacactive()
        )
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
        let val = (self.0 >> 7usize) & 0x01;
        val != 0
    }
    #[doc = "CMD Register Busy."]
    #[inline(always)]
    pub const fn set_cmd(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
#[doc = "Timing Control Register."]
#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Timctrl(pub u32);
impl Timctrl {
    #[doc = "Prescaling Factor for High Frequency Timer."]
    #[must_use]
    #[inline(always)]
    pub const fn auxpresc(&self) -> super::vals::Auxpresc {
        let val = (self.0 >> 0usize) & 0x03;
        super::vals::Auxpresc::from_bits(val as u8)
    }
    #[doc = "Prescaling Factor for High Frequency Timer."]
    #[inline(always)]
    pub const fn set_auxpresc(&mut self, val: super::vals::Auxpresc) {
        self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
    }
    #[doc = "Prescaling Factor for Low Frequency Timer."]
    #[must_use]
    #[inline(always)]
    pub const fn lfpresc(&self) -> super::vals::Lfpresc {
        let val = (self.0 >> 4usize) & 0x07;
        super::vals::Lfpresc::from_bits(val as u8)
    }
    #[doc = "Prescaling Factor for Low Frequency Timer."]
    #[inline(always)]
    pub const fn set_lfpresc(&mut self, val: super::vals::Lfpresc) {
        self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
    }
    #[doc = "Period Counter Prescaling."]
    #[must_use]
    #[inline(always)]
    pub const fn pcpresc(&self) -> super::vals::Pcpresc {
        let val = (self.0 >> 8usize) & 0x07;
        super::vals::Pcpresc::from_bits(val as u8)
    }
    #[doc = "Period Counter Prescaling."]
    #[inline(always)]
    pub const fn set_pcpresc(&mut self, val: super::vals::Pcpresc) {
        self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
    }
    #[doc = "Period Counter Top Value."]
    #[must_use]
    #[inline(always)]
    pub const fn pctop(&self) -> u8 {
        let val = (self.0 >> 12usize) & 0xff;
        val as u8
    }
    #[doc = "Period Counter Top Value."]
    #[inline(always)]
    pub const fn set_pctop(&mut self, val: u8) {
        self.0 = (self.0 & !(0xff << 12usize)) | (((val as u32) & 0xff) << 12usize);
    }
    #[doc = "Start Delay Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn startdly(&self) -> u8 {
        let val = (self.0 >> 22usize) & 0x03;
        val as u8
    }
    #[doc = "Start Delay Configuration."]
    #[inline(always)]
    pub const fn set_startdly(&mut self, val: u8) {
        self.0 = (self.0 & !(0x03 << 22usize)) | (((val as u32) & 0x03) << 22usize);
    }
    #[doc = "AUXHFRCO Startup Configuration."]
    #[must_use]
    #[inline(always)]
    pub const fn auxstartup(&self) -> bool {
        let val = (self.0 >> 28usize) & 0x01;
        val != 0
    }
    #[doc = "AUXHFRCO Startup Configuration."]
    #[inline(always)]
    pub const fn set_auxstartup(&mut self, val: bool) {
        self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
    }
}
impl Default for Timctrl {
    #[inline(always)]
    fn default() -> Timctrl {
        Timctrl(0)
    }
}
impl core::fmt::Debug for Timctrl {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("Timctrl")
            .field("auxpresc", &self.auxpresc())
            .field("lfpresc", &self.lfpresc())
            .field("pcpresc", &self.pcpresc())
            .field("pctop", &self.pctop())
            .field("startdly", &self.startdly())
            .field("auxstartup", &self.auxstartup())
            .finish()
    }
}
#[cfg(feature = "defmt")]
impl defmt::Format for Timctrl {
    fn format(&self, f: defmt::Formatter) {
        defmt::write!(
            f,
            "Timctrl {{ auxpresc: {:?}, lfpresc: {:?}, pcpresc: {:?}, pctop: {=u8:?}, startdly: {=u8:?}, auxstartup: {=bool:?} }}",
            self.auxpresc(),
            self.lfpresc(),
            self.pcpresc(),
            self.pctop(),
            self.startdly(),
            self.auxstartup()
        )
    }
}
