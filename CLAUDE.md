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
| `efm32gg11` | Giant Gecko, Cortex-M4F | Same names and shapes as PG1B. The peripherals which PG1B doesn't have are less refined |

## Using the crate

### Setup

Enable exactly one chip feature. `efm32pg1b` is a default feature, so any other chip needs `default-features = false`,
otherwise the build stops with a `compile_error!`:

```toml
[dependencies]
efm32-s1-pac = { version = "0.2", default-features = false, features = ["efm32gg11", "rt"] }
```

A library should always use `default-features = false`, and forward its own chip features to the ones of the PAC. For the
same reason, never build this crate with `--all-features`. The target is `thumbv7em-none-eabihf`.

| Feature | Effect |
|---|---|
| `rt` (default) | Interrupt vector table, `device.x` for the linker, and the `interrupt` attribute, through `cortex-m-rt` |
| `defmt` | `defmt::Format` for the register and enum types |

### Example

The same code works on both chips:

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
  table 4.1). PG1B: EMU, RMU, CRYOTIMER. GG11: also ETH, SDIO, CAN, QSPI, USB, TRNG.
- Array indices are checked with `assert!`: an index out of range panics.
- Enums have `_RESERVED_x` variants for the values which the SVD doesn't define, so a `match` has to handle them.
- The external interrupt pin selection has an enum per group of 4 interrupts (`gpio::vals::Extipinsel4to7`), since the same
  value selects another pin in each group.

### Differences between the chips

These come from the hardware, so code for both chips has to handle them. `svd/differences.txt` has the complete list, these
are the most important ones. The first group gives compile errors:

- Enums can have other variants: `cmu::vals::Hfclklepresc` has more on GG11, and the pin locations have less (`Loc0` to
  `Loc7` for the timers, instead of `Loc0` to `Loc31`).
- The channel masks of the LDMA are `u8` on PG1B (8 channels), and `u32` on GG11 (24 channels).

The second group **compiles on both chips, but does something else**:

- The same pin location is another pin.
- Fields can be at other bit positions, for example in `CMU_HFBUSCLKEN0` and `CMU_HFPERCLKEN0`, so use the setters instead of
  raw masks.
- Enum variants can have other values, for example the sources in `prs::vals::ChCtrlSourcesel` and
  `ldma::vals::ChReqselSourcesel`, so use the names instead of raw numbers.
- The number of instances, channels, GPIO ports and PRS channels: an index which is too high panics.

GG11 also has peripherals which share the types of others, so that one driver can support both:

- The timers `WTIMER0` to `WTIMER3` are 32 bits wide, and the `TIMER`s 16 bits, on both chips. `wtimer::Wtimer` has the same
  names as `timer::Timer`, and uses its types. Only the registers with counter values have their own types in `wtimer::regs`,
  with `u32` fields instead of `u16`: `Cnt`, `Top`, `Topb`, `CcCcv`, `CcCcvp` and `CcCcvb`.
- `UART0` and `UART1` are `pac::usart::Usart`, but they are only asynchronous: the fields for SPI, the chip select, the bit
  order, SmartCard and IrDA always stay 0 (reference manual, table 20.1).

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
| `src/lib.rs`, `build.rs` | Hand written: chip selection, and `device.x` for the linker |
| `device-<chip>.x` | Hand maintained list of default interrupt handlers |

### Commands

```sh
# Tools. The committed code was generated with this chiptool revision, others can give a different result
cargo install --git https://github.com/embassy-rs/chiptool --rev bcf538a2e7b8584ae874ee9ab72efb1576fc6152 --locked
cargo install form
# And Python 3 with PyYAML, for svd/check.py

# Generate both chips again, check that nothing got lost, format, and check that they compile
./update.sh

# Check without generating
cargo check --target thumbv7em-none-eabihf --no-default-features --features rt,defmt,efm32pg1b
cargo check --target thumbv7em-none-eabihf --no-default-features --features rt,defmt,efm32gg11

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
  values in common, don't merge them.
- Fieldsets and blocks need `check: NoCheck`, because the types inside of them have different names until they are merged too.
  Compare them in the SVD files first.
- After a `MergeBlocks`, `Rename` and `Delete`, look for modules which were left behind (such as `timer2`). `Delete` also
  removes the peripherals which use a deleted block, without any error.
- `svd/check.py` finds what got lost, and enums which got other names or values, but not bad names. If a field has to be
  different from the SVD file, add it to `INTENDED` in the script, with the reason. Interrupts and enum values with another
  name go in `RENAMED`.
- Look at the diff of `svd/differences.txt`: a new line has to be a difference of the hardware.
- Look at the diff of the generated code, not only at whether it compiles. `target/ir_<chip>.yaml` has chiptool's
  intermediate representation, for when a transform doesn't do what you expect.
- If the interrupts change, update `device-<chip>.x` by hand. chiptool writes its own one to `target/generate/<chip>/`.
- Commit the transforms together with the generated code.

### Releases

A release is a version on crates.io, and a tag `v<version>` on the same commit. Cargo treats `0.2` and `0.3` as
incompatible, so a breaking change needs a new minor version. Change the version in `Cargo.toml`, the dependency lines in
`README.md` and in this file, and the title in `CHANGELOG.md`. A version on crates.io can't be changed or deleted, so check
`cargo publish --dry-run` first. The files for generating the code aren't part of the package (`exclude` in `Cargo.toml`).

The tag `hal-pre-embassy` is the last commit which works with the HAL from before its Embassy style peripherals (`5e7d222`).

### What the HAL depends on

A change to any of these needs a change in `efm32-s1-hal`:

- The names of blocks, registers, fields and enums. A rename is a breaking change.
- `common::Reg` and `common::Access`, with `Reg::as_ptr()`: the HAL implements bit set and bit clear access with them.
- The `Interrupt` enum and the `interrupt` attribute, for its `bind_interrupts!`.
- `NVIC_PRIO_BITS`, which is 3 on both chips. The HAL has this number in its `Cargo.toml` (`prio-bits-3`).
- The names of the chip features.

### Adding a chip

This crate targets the EFM32 Gecko Series 1: EFM32PG1B, JG1B, PG12B, JG12B, GG11B and GG12B. The families of Series 0 (such
as the EFM32GG, without a number) and Series 2 (such as the EFM32PG22) don't fit: they select pins in another way, and need
other drivers. The EFM32TG11B is in Series 1, but out of scope too: it has a Cortex-M0+, without the atomic operations which
the HAL needs, 2 interrupt priority bits instead of 3, and one interrupt for each USART instead of two.

Add `svd/<chip>.svd` and `device-<chip>.x`, then the chip's name to: `Cargo.toml` (feature), `src/lib.rs` (`cfg`s and
`compile_error!`s), `build.rs`, `update.sh` (`CHIPS`), `svd/check.py`, and the tables in `README.md` and in this file.
