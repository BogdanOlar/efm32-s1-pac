# Changelog

## v0.4.1 - 2026-12-28

* Only the documentation changed, the code is the same as in 0.4.0. In the README, each chip links to its own page or datasheet
  at Silicon Labs, and it doesn't list anymore which chips were tested on hardware, since this crate has no tests.

## v0.4.0 - 2026-12-28

* **Breaking:** there is no default chip anymore. `efm32pg1b` was a default feature, so code for this chip has to enable it
  now, with `features = ["efm32pg1b"]`. The other chips don't need `default-features = false` anymore, but nothing changes for
  code which has it. `rt` is still a default feature.

## v0.3.1 - 2026-12-27

* Added the EFM32GG12B, with the feature `efm32gg12b`. It has the same names as the other chips, and is checked against the
  SVD file, but wasn't tested on hardware yet. Nothing changes for the other chips.

## v0.3.0 - 2026-12-27

* Added the EFM32JG1B, EFM32PG12B and EFM32JG12B, with the features `efm32jg1b`, `efm32pg12b` and `efm32jg12b`. They have the
  same names as the other chips, and are checked against the SVD files, but weren't tested on hardware yet.
* **Breaking:** the CRYPTO peripheral of the EFM32PG1B and the EFM32GG11 is now `CRYPTO0`, since other chips of the series
  have two of them:
  * EFM32PG1B: `CRYPTO`, `Interrupt::CRYPTO` and `ldma::vals::ChReqselSourcesel::Crypto` are now `CRYPTO0`, `CRYPTO0` and
    `Crypto0`
  * EFM32GG11: `CRYPTO` is now `CRYPTO0`. The interrupt and the DMA source already had this name
  * Both: the clock enable in `cmu::regs::Hfbusclken0` is an array, `crypto(n)`
* **Breaking:** the PRS channels as a source in `prs::vals::ChCtrlSourcesel` are named after their numbers: `Prsch0to7`,
  `Prsch8to15` and `Prsch16to23`. Before, `Prsh` was channels 8 to 15 on the EFM32PG1B, but 16 to 23 on the EFM32GG11, so
  the same code selected another channel there. The old names are:
  * EFM32PG1B: `Prsl` and `Prsh`
  * EFM32GG11: `Prsl`, `Prs` and `Prsh`
* **Breaking:** EFM32GG11: the peripherals which the EFM32PG1B doesn't have also use arrays and shared types now, instead of
  a copy for each number. The EFM32PG12B and EFM32JG12B have the same ones:
  * CAN: `mir(n)`, with `data(n)` for the bytes, and `transreq()` is a plain `u32`
  * CSEN: `scanmask(n)`, and `scaninputsel(n)` with `inputsel(n)`
  * EBI: `bank(n)` for the timing and polarity registers, and the fields for each bank, such as `mode(n)` and `bank_en(n)`
  * ETH: `specaddr(n)`, `spectype(n)`
  * LCD: `segd_l(n)`, `segd_h(n)`
  * LESENSE: `ch(n)`, `st(n)`, `buf(n)`, and the fields for the channels, such as `ch(n)` and `ch_pen(n)`
  * QSPI and SDIO: `cs_pen(n)`, `dq_pen(n)` and `d_pen(n)`, and `resp(n)` for the response registers of the SDIO
  * RTC and TRNG: `comp(n)`, `key(n)`
  * SMU: the fields of numbered peripherals, such as `timer(n)`, same as the clock enables in the CMU
  * USB: `diep(n)`, `doep(n)`, `dieptxf(n)`, `hc(n)`, and the fields in `Daint` and `Daintmsk`. The index of `diep` and
    `doep` is the number of the endpoint: before, `diep0ctl()` was endpoint 0, but `diep0_ctl()` endpoint 1
  * VDAC: `ch_ctrl(n)`, `ch_data(n)`, `opa(n)`, and the fields for them, such as `ch_en(n)` and `opa_en(n)`
* **Breaking:** all of the chips: the same for the other peripherals. The number moves from the name to the first argument, for
  example `set_out0loc(Out0loc::Loc1)` is now `set_out_loc(0, OutLoc::Loc1)`. In each register, the index starts at 0:
  * ACMP: `hysteresis(n)`
  * ADC: `inputsel(n)`, and the enums `Inputsel`, `Input0to7negsel` and `Input8to15negsel`. The single and the scan mode share
    `At`, `Ref`, `Repdelay` and `Res`
  * CMU: `adc_clksel(n)`, `adc_clkinv(n)`, `adc_clkdiv(n)`, `pcnt_clken(n)`, `pcnt_clksel(n)`, `clkout_loc(n)`,
    `clkout_pen(n)`, and `letimer(n)` and `leuart(n)` for the prescalers. The registers `hfperprescb()` and `hfperprescc()`
    have the types of `hfperpresc()`
  * CRYPTO: `data(n)`, `ddata(n)`, `qdata(n)`, `data_byte(n)`, `ddata_byte(n)`, `qdata_byte(n)`, `seq(n)` with `instr(n)`, and
    the fields `v(n)`, `dma_mode(n)`, `dma_skip(n)`, `dma_presa(n)` and `dma_presb(n)`
  * EMU: `vmonio_ctrl(n)`, `vmonio(n)`, `vmonio_fall(n)`, `vmonio_rise(n)`, and the fields of the `em23pernoretain` registers,
    such as `acmp_unlock(n)`. There, `dac0` is now `vdac`, and `lesense0` is `lesense`
  * GPIO: `extipsel(n)`, `extipinsel0to3(n)` to `extipinsel12to15(n)`, `etmtd_pen(n)` and `etmtd_loc(n)`
  * I2C: `rxdata(n)`, `rxdatap(n)` and `txdata(n)` in the double registers
  * LETIMER: the registers `comp(n)` and `rep(n)` with the fields `comp` and `rep`, and the fields `ufoa(n)`, `opol(n)`,
    `cto(n)`, `out_loc(n)` and `out_pen(n)`
  * MSC: `erasemain(n)`, `stdly(n)`, and the settings for each RAM, such as `ram_wsen(n)`: `ramwsen` is now 0
  * PCNT: `s_prssel(n)`, `s_prsen(n)`, `s_inloc(n)`
  * PRS: `dmareq(n)`, and `routeloc(n)` with `ch_loc(n)`: channel 5 is `routeloc(1)` and `ch_loc(1)`. All of the channels use
    `ChLoc`, which has the locations of the channel with the most of them
  * RTCC: `cc(n)` for the interrupts
  * TIMER and WTIMER: `ccvbv(n)`, `icv(n)`, `ccpol(n)`, `dtprs_fsel(n)`, `dtprs_fen(n)`, `dtprs_f(n)`, `dtprs_fc(n)`,
    `dtogcc_en(n)`, `dtogcdti_en(n)`, and the enum `CdtiLoc`
  * USART: `timecmp(n)`, `tcmp(n)`, `txarx_en(n)`, `rxatx_en(n)`, and the fields of the double registers, such as
    `rxdata(n)`. In `TimecmpTstop`, `Tcmp0`, `Tcmp1` and `Tcmp2` are now `Tcmp`
  * WDOG: `pch_prsctrl(n)`, `pem(n)`
* **Breaking:** EFM32PG1B: `emu::vals::Rampowerdown` is now `emu::vals::Ram0ctrlRampowerdown`, same as on the EFM32GG11.

## v0.2.0 - 2026-12-27

The first version on crates.io under the name `efm32-s1-pac`.

Versions of `efm32-s1-hal` (then `efm32-hal`) from before its Embassy style peripherals don't compile with this version. The
last of them, its commit `5e7d222`, works with the tag `hal-pre-embassy` of this repository.

The PG1B part is used by the on-device tests of the HAL. The GG11 part compiles, and is checked against the SVD file, but
wasn't tested on hardware yet.

* **Breaking:** renamed the crate from `efm32xg-pac` to `efm32-s1-pac`, for the EFM32 Series 1. In between, it was called
  `efm32-pac`.
* Edition 2024, and `defmt` 1.2.
* **Breaking:** repeated registers and fields are arrays, and their types and enums are merged:
  * GPIO: `port(n)`, and `mode(n)` in `Model` and `Modeh`
  * TIMER and RTCC: `cc(n)`, `ret(n)`, and the fields for the CC and DTI channels
  * PRS: `ch_ctrl(n)`, and the fields for the channels
  * LDMA: `ch(n)`
  * CMU: the clock enables of numbered peripherals, such as `timer(n)` and `adc(n)`
* **Breaking:** the PRS channel selection has an enum for each use again, instead of a shared `prs::vals::Prssel`.
* **Breaking:** the external interrupt pin selection has an enum per group of 4 interrupts (`gpio::vals::Extipinsel0to3`,
  `Extipinsel4to7`, `Extipinsel8to11`, `Extipinsel12to15`), instead of one per interrupt.
* **Breaking:** the EFM32GG11 has the same names as the EFM32PG1B for the peripherals which both of them have. The TIMERs
  have 16 bit counter fields, and IDAC, VDAC, QSPI and TRNG are now `IDAC0`, `VDAC0`, `QSPI0` and `TRNG0`.
* **Breaking:** the UARTs of the EFM32GG11 have the types of the USARTs, `usart::Usart`, and the `uart` module is gone. The
  WTIMERs use the types of the TIMERs, except for the registers with counter values, which are 32 bits wide.
* **Breaking:** removed the features `critical-section` and `atomics`, and their dependencies. The generated code didn't use
  them.
* `update.sh` checks that the transforms don't lose anything of the SVD files, and writes the differences between the chips
  to `svd/differences.txt`.

## v0.1.0 - 2026-09-06

First release of `efm32xg-pac`, the multi-chip peripheral access crate for
Silicon Labs EFM32 microcontrollers, generated with
[chiptool](https://github.com/embassy-rs/chiptool).

This crate continues and supersedes `efm32pg1b-pac` (which used svd2rust and
covered only EFM32PG1B).  Notable changes from the last `efm32pg1b-pac`
release:

* Switched code generator from svd2rust to chiptool.
* Added EFM32GG11 (Giant Gecko) as a second supported chip, selected via the
  `efm32gg11` feature.
* Per-chip SVD transforms (instance block merging, register clustering,
  fieldset/enum dedup, PRSSEL/LOCKKEY enum merging, GPIO port clustering,
  LDMA/TIMER/USB/LESENSE/VDAC register clusters, readable field renames).
* `defmt` and `atomics` features made explicit via `dep:` syntax.
* Dependency floors bumped: critical-section 1.2, cortex-m 0.7.9,
  cortex-m-rt 0.7.6, defmt 1.1, portable-atomic 1.15.
