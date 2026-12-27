# efm32-s1-pac

`no_std` peripheral access crate (PAC) for the Series 1 of the Silicon Labs EFM32 Gecko microcontrollers: typed register
definitions, generated from the vendor's SVD files with [chiptool](https://github.com/embassy-rs/chiptool). Its main user is
[`efm32-s1-hal`](https://github.com/BogdanOlar/efm32-s1-hal). To write an application, start with the HAL, and use this
crate for what the HAL doesn't cover (it re-exports it as `efm32_s1_hal::pac`).

This file is for people and agents who use the crate or work on it.

**Status:** under development, and names still change between versions.

| Chip feature | Device | State |
|---|---|---|
| `efm32pg1b` | Pearl Gecko, Cortex-M4F | The reference for how the API should look |
| `efm32jg1b` | Jade Gecko, Cortex-M3 | The PG1B without the FPU. Not tested on hardware |
| `efm32pg12b` | Pearl Gecko, Cortex-M4F | Has more peripherals than PG1B. Not tested on hardware |
| `efm32jg12b` | Jade Gecko, Cortex-M3 | The PG12B without the FPU. Not tested on hardware |
| `efm32gg11` | Giant Gecko, Cortex-M4F | The one with the most peripherals. Not tested on hardware |
| `efm32gg12b` | Giant Gecko, Cortex-M4F | A smaller GG11 without Ethernet, but with a PDM. Not tested on hardware |

The names and shapes are the same on all of them.

## Using the crate

### Setup

Enable exactly one chip feature. There is no default chip, and without one, or with more than one, the build stops with a
`compile_error!`:

```toml
[dependencies]
efm32-s1-pac = { version = "0.3", features = ["efm32gg11"] }
```

A library shouldn't choose the chip, but forward its own chip features to the ones of the PAC. Cargo combines the features of
everything in a build, so a chip which a library enables can't be turned off again. This is also why there is no default chip,
and why `--all-features` doesn't work. The target is `thumbv7em-none-eabihf`, and `thumbv7m-none-eabi` for the Cortex-M3 chips.

| Feature | Effect |
|---|---|
| `rt` (default) | Interrupt vector table, `device.x` for the linker, and the `interrupt` attribute, through `cortex-m-rt` |
| `defmt` | `defmt::Format` for the register and enum types |

### Example

The same code works on all of the chips:

```rust
use efm32_s1_pac::{self as pac, interrupt};

pub fn toggle_led() {
    use pac::gpio::vals::Mode;

    pac::CMU.hfbusclken0().modify(|w| w.set_gpio(true));

    let port_f = pac::GPIO.port(5);
    port_f.model().modify(|w| w.set_mode(4, Mode::Pushpull));
    port_f.douttgl().write(|w| w.set_douttgl(1 << 4));
}

#[interrupt]
fn GPIO_EVEN() {
    let flags = pac::GPIO.if_().read();
    pac::GPIO.ifc().write_value(pac::gpio::regs::Ifs(flags.0));
}
```

### Concepts

- Each peripheral has a constant (`pac::TIMER0`), a block type with a method for each register (`pac::timer::Timer`), and
  the modules `regs` (register values, with a getter and a setter for each field) and `vals` (field enums).
- Instances of the same peripheral share one block type: `TIMER0` and `TIMER1` are both `pac::timer::Timer`. The block has
  what the largest instance has: only `TIMER1` and `WTIMER1` have a fourth channel, `cc(3)`, but the others don't panic.
- Repeated registers and fields are arrays, where the transforms make them so: `GPIO.port(n)`, `TIMER0.cc(n)`,
  `LDMA.ch(n)`, `set_mode(n, ..)`.
- Array indices start at 0, also where the numbers in the manual start at 1: `USB.dieptxf(0)` is `USB_DIEPTXF1`,
  `ETH.specaddr(0)` is `ETH_SPECADDR1`, and `ETH.spectype(0)` is `ETH_SPECTYPE1`. If the fields are in more than one register,
  they start at 0 in each of them: pin 8 is `modeh()` and `set_mode(0, ..)`, and PRS channel 5 is `PRS.routeloc(1)` and
  `set_ch_loc(1, ..)`.
- `USB.diep(n)` and `USB.doep(n)` have the number of the endpoint, same as the bits in `DAINT`. The manual is different: its
  `USB_DIEP0_CTL` is endpoint 1, and only `USB_DIEP0CTL` is endpoint 0. The `mps` field of endpoint 0 isn't in bytes, it has
  the values of `usb::vals::Ep0Mps`.
- Names which are Rust keywords get an underscore: `if_()`, `loop_()`.
- The CRYPTO of the PG1B is `CRYPTO0`, although its reference manual has no number: other chips of the series have two.
- Register access is `read()`, `write(|w| ..)`, `write_value(v)` and `modify(|w| ..)`. The raw value is the public field
  `.0`.

### Pitfalls

- **`write()` starts from zero, not from the reset value.** Many registers don't reset to zero (`GPIO_Px_CTRL` resets to
  `0x00500050`), so use `modify()`, or set every field. This is different from `svd2rust`.
- There is no ownership: the constants are `Copy`, and usable from anywhere. Exclusive access is up to the caller, or the
  HAL.
- `modify()` isn't atomic. Use a critical section, or the bit set (`address + 0x0600_0000`) and bit clear
  (`address + 0x0400_0000`) aliases of the register. Some peripherals don't have these aliases (reference manuals,
  table 4.1): EMU, RMU and CRYOTIMER on all of the chips, TRNG on all except PG1B and JG1B, and ETH, SDIO, CAN, QSPI and USB
  on GG11 and GG12B. On PG1B and JG1B they also don't work for WDOG, PCNT, LEUART, LETIMER and RTCC (errata EFR_E201).
- Array indices are checked with `assert!`: an index out of range panics.
- Enums have `_RESERVED_x` variants for the values which the SVD doesn't define, so a `match` has to handle them.
- The external interrupt pin selection has an enum per group of 4 interrupts (`gpio::vals::Extipinsel4to7`), since the same
  value selects another pin in each group.

### Differences between the chips

These come from the hardware, so code for more than one chip has to handle them. `svd/differences.txt` has the complete list,
these are the most important ones. JG1B and JG12B aren't mentioned, since they are the same as PG1B and PG12B, except for the
missing `FPUEH` with its interrupt. What this section says about GG11 also holds for GG12B, unless it says something else.
The first group gives compile errors:

- Enums can have other variants: `cmu::vals::Hfclklepresc` has more on GG11, and the pin locations have less (`Loc0` to
  `Loc7` for the timers, instead of `Loc0` to `Loc31`).
- The channel masks of the LDMA are `u8` on PG1B and PG12B (8 channels), `u32` on GG11 (24 channels), and `u16` on GG12B (12
  channels).
- The clock enables of WTIMER, VDAC and CSEN are in `CMU_HFPERCLKEN0` on PG12B, and in `CMU_HFPERCLKEN1` on GG11.
- GG12B has fewer instances than GG11, for example no `TIMER4` and no `I2C2`, and 16 PRS channels instead of 24. The smaller
  parts of the GG12B family don't have all of its peripherals: only the B4x0 and B8x0 have a USB and an SDIO.
- Only GG12B has the PDM, the reset pins of the QSPI (`rst_pen(n)`), and more than one pin location for `USB_VBUSEN`
  (`USB.routeloc0()`). GG11 has it only at location 0.

The second group **compiles on all of the chips, but does something else**:

- The same pin location is another pin on GG11. PG12B has the same pins as PG1B, and more signals. GG12B has the same pins as
  GG11, for the signals which it has.
- Fields can be at other bit positions, for example in `CMU_HFBUSCLKEN0` and `CMU_HFPERCLKEN0`, so use the setters instead of
  raw masks.
- Enum variants can have other values, for example the sources in `prs::vals::ChCtrlSourcesel` and
  `ldma::vals::ChReqselSourcesel`, so use the names instead of raw numbers.
- The number of instances, channels, GPIO ports and PRS channels: an index which is too high panics.

Some peripherals which PG1B doesn't have share the types of others, so that one driver can support both:

- The `WTIMER`s (PG12B and GG11) are 32 bits wide, and the `TIMER`s 16 bits, on all of the chips. `wtimer::Wtimer` has the
  same names as `timer::Timer`, and uses its types. Only the registers with counter values have their own types in
  `wtimer::regs`, with `u32` fields instead of `u16`: `Cnt`, `Top`, `Topb`, `CcCcv`, `CcCcvp` and `CcCcvb`.
- `UART0` and `UART1` (GG11) are `pac::usart::Usart`, but they are only asynchronous: the fields for SPI, the chip select,
  the bit order, SmartCard and IrDA always stay 0 (reference manual, table 20.1).

## Working on the crate

### Layout

| Path | Contents |
|---|---|
| `svd/<chip>.svd` | Vendor register descriptions. Keep them as they are, and fix problems in the transforms |
| `svd/common.yaml` | chiptool transforms for all of the chips. **This is where the API is shaped** |
| `svd/<chip>.yaml` | Transforms which only this chip needs, if any. They run before the common ones |
| `svd/check.py` | Checks that nothing of the SVD files got lost, and writes `svd/differences.txt`. Part of `update.sh` |
| `svd/differences.txt` | Generated: what is different between the chips. Useful for code which supports both |
| `src/<chip>/`, `src/common.rs` | **Generated: never edit by hand**, `update.sh` deletes or overwrites them |
| `src/lib.rs`, `src/no_chip.rs`, `build.rs` | Hand written: chip selection with its errors, and `device.x` for the linker |
| `device-<chip>.x` | Hand maintained list of default interrupt handlers |
| `.github/` | The workflow which makes the releases on GitHub, and its script for the text |
| `.vscode/` | The chip for the Rust extension of VS Code, since there is no default one |

### Commands

```sh
# Tools. The committed code was generated with this chiptool revision, others can give a different result
cargo install --git https://github.com/embassy-rs/chiptool --rev bcf538a2e7b8584ae874ee9ab72efb1576fc6152 --locked
cargo install form
# And Python 3 with PyYAML, for svd/check.py

# Generate all of the chips again, check that nothing got lost, format, and check that they compile
./update.sh

# Check without generating
for chip in efm32pg1b efm32jg1b efm32pg12b efm32jg12b efm32gg11 efm32gg12b; do
    cargo check --target thumbv7em-none-eabihf --features defmt,$chip
done

# Check the HAL, with both repositories next to each other. It uses this crate from crates.io, so without the patch it
# wouldn't see local changes. The output must have a line with the local path of `efm32-s1-pac`
cd ../efm32-s1-hal
P='patch.crates-io.efm32-s1-pac.path="../efm32-s1-pac"'
cargo check --config "$P" --features efm32pg1b,defmt,qfn48
cargo check --config "$P" --features efm32-s1-pac/efm32gg11,defmt    # fails: the HAL doesn't support this chip yet
```

There are no tests. Running `./update.sh` without changes to `svd/` must leave `git diff` empty. `rustfmt` warns about
`normalize_doc_attributes` on stable, which is harmless. `cargo clippy` isn't useful here: it reports thousands of warnings,
and some errors (`erasing_op`), about generated code which is correct.

### Changing the transforms

- The same peripheral must have the **same names and shape on all of the chips**, so that a HAL driver can support them. Make
  changes in `common.yaml`. A transform which doesn't match anything on a chip is fine there. Only use the file of a chip when
  the same pattern needs something else for it.
- A peripheral has a number if any chip of the series has more than one of them, even where the SVD file doesn't have it
  (`CRYPTO0`). This is also for its interrupt and its DMA source, and its clock enable is an array.
- Write patterns which don't depend on the number of instances: `timer\d+`, not `timer[01]`. They match the whole path, so
  `timer\d+::Timer\d+` doesn't match `wtimer0::Wtimer0`.
- An enum value with the same name must also mean the same on all of the chips. In the SVD files, `PRSH` as a PRS source is
  channels 8 to 15 on PG1B, but 16 to 23 on GG11, so the PAC has `Prsch8to15` and `Prsch16to23` instead.
- The order matters: a transform sees the names which the ones above it produced.
- Merge enums with `check: Names`, which fails if the names or values of the variants are different. If they only have the
  values in common, don't merge them. The only exceptions are pin locations: some channels of the PRS (`ChLoc`) and of the
  GG12B's timers (`CcLoc`) have fewer of them, but a location is only a number in a table. Values with a meaning of their own
  stay separate, such as the clocks in `Clkoutsel2`.
- The index of an array has to be the same number everywhere, on all of the chips. This is why `aport0xreq` and `em4wu0`
  aren't arrays: the IDAC starts with `aport1xreq`, and the EFM32PG1B has no `em4wu2`. If all of the numbers are there, but
  not evenly spaced, use `mode: Cursed`.
- Merge the enums first, then the fieldsets which use them, also with `check: Names`, and make the arrays at the end. Blocks
  need `check: NoCheck`, because the types inside of them have different names until they are merged too, and so do fieldsets
  if their enums aren't merged before. Compare them in the SVD files first.
- In a replacement, write `${1}_pen`. `$1_pen` is the group with the name `1_pen`, which doesn't exist, so it gives an empty
  name.
- After a `MergeBlocks`, `Rename` and `Delete`, look for modules which were left behind (such as `timer2`). `Delete` also
  removes the peripherals which use a deleted block, without any error.
- `svd/check.py` finds what got lost, and enums which got other names or values, but not bad names. If something has to
  be different from the SVD file, add it to a list in the script, with the reason: `INTENDED` for fields, `WIDER` for registers
  with the type of a larger one, `MORE_VARIANTS` for enums of a larger one, `WITHOUT_ENUM`, and `RENAMED` for interrupts and
  enum values.
- Look at the diff of `svd/differences.txt`: a new line has to be a difference of the hardware.
- Look at the diff of the generated code, not only at whether it compiles. `target/ir_<chip>.yaml` has chiptool's
  intermediate representation, for when a transform doesn't do what you expect.
- If the interrupts change, update `device-<chip>.x` by hand. chiptool writes its own one to `target/generate/<chip>/`.
- Commit the transforms together with the generated code.

### Releases

A release is a version on crates.io, and a tag `v<version>` on the same commit. Cargo treats `0.2` and `0.3` as
incompatible, so a breaking change needs a new minor version. Change the version in `Cargo.toml`, the dependency lines in
`README.md` and in this file, and the title in `CHANGELOG.md`. A version on crates.io can't be changed or deleted, so check
`cargo publish --dry-run --features efm32pg1b` first: it also compiles the crate, so it needs a chip. The files for generating
the code aren't part of the package (`exclude` in `Cargo.toml`).

The version change is the last commit before the release. Publish that commit, then push its tag:

```sh
cargo publish --features efm32pg1b
git tag -a v<version> -m "efm32-s1-pac <version>" -m "See CHANGELOG.md for the changes."
git push origin main v<version>
```

The tag starts `.github/workflows/release.yml`, which makes the release on GitHub, with the section of the version in
`CHANGELOG.md` as its text. It fails if the tag isn't the version in `Cargo.toml`. To see the text before, run
`.github/release_notes.py v<version>`.

The tag `hal-pre-embassy` is the last commit which works with the HAL from before its Embassy style peripherals (`5e7d222`).

### What the HAL depends on

A change to any of these needs a change in `efm32-s1-hal`:

- The names of blocks, registers, fields and enums. A rename is a breaking change.
- `common::Reg` and `common::Access`, with `Reg::as_ptr()`: the HAL implements bit set and bit clear access with them.
- The `Interrupt` enum and the `interrupt` attribute, for its `bind_interrupts!`.
- `NVIC_PRIO_BITS`, which is 3 on all of the chips. The HAL has this number in its `Cargo.toml` (`prio-bits-3`).
- The names of the chip features.

### Adding a chip

This crate targets the EFM32 Gecko Series 1: EFM32PG1B, JG1B, PG12B, JG12B, GG11B and GG12B. The families of Series 0 (such
as the EFM32GG, without a number) and Series 2 (such as the EFM32PG22) don't fit: they select pins in another way, and need
other drivers. The EFM32TG11B is in Series 1, but out of scope too: it has a Cortex-M0+, without the atomic operations which
the HAL needs, 2 interrupt priority bits instead of 3, and one interrupt for each USART instead of two.

1. Add `svd/<chip>.svd`. The SVD files are in the CMSIS packs of Silicon Labs (`SiliconLabs.GeckoPlatform_EFM32<family>_DFP`,
   listed in <https://www.keil.com/pack/index.pidx>). There is one for each part number: check that the registers are the same
   in all of them, otherwise take the largest part.
2. Add the chip's name to `Cargo.toml` (feature), `src/lib.rs` (`cfg`s), `src/no_chip.rs`, `build.rs`, `update.sh`
   (`CHIPS`), `svd/check.py` (`CHIPS`, `COMPARED`, and the lists of exceptions), and the tables in `README.md` and in this
   file.
3. Run `update.sh`. The first time, it fails without a `device-<chip>.x`: use the `device.x` in `target/generate/<chip>/`.
4. Look at the new parts of `svd/differences.txt`. What isn't a difference of the hardware needs a transform. Also look for
   fields and modules with a number at the end, which should be arrays or merged.
