# EFM32 Gecko Series 1 Peripheral Access Crate (PAC)

[![crates.io](https://img.shields.io/crates/v/efm32-s1-pac.svg)](https://crates.io/crates/efm32-s1-pac)
[![docs.rs](https://docs.rs/efm32-s1-pac/badge.svg)](https://docs.rs/efm32-s1-pac)
[![license](https://img.shields.io/crates/l/efm32-s1-pac.svg)](#license)

Low-level register mappings for the Series 1 of the Silicon Labs EFM32 Gecko microcontrollers (ARM Cortex-M), written in
Rust. The code is generated automatically from vendor-supplied SVD files using [chiptool](https://github.com/embassy-rs/chiptool).

This crate is under development, and names still change between versions. Its main user is
[`efm32-s1-hal`](https://github.com/BogdanOlar/efm32-s1-hal), a hardware abstraction layer which supports the EFM32PG1B so far.
Only the EFM32PG1B part was tested on hardware so far.

## Supported chips

| Feature       | Device family                                         | Core            |
| ------------- | ----------------------------------------------------- | --------------- |
| `efm32pg1b`   | [EFM32PG1B Pearl Gecko](https://www.silabs.com/mcu/32-bit/efm32-pearl-gecko) | Cortex-M4 |
| `efm32jg1b`   | EFM32JG1B Jade Gecko                                  | Cortex-M3 |
| `efm32pg12b`  | [EFM32PG12B Pearl Gecko](https://www.silabs.com/mcu/32-bit/efm32-pearl-gecko) | Cortex-M4 |
| `efm32jg12b`  | EFM32JG12B Jade Gecko                                 | Cortex-M3 |
| `efm32gg11`   | [EFM32GG11 Giant Gecko](https://www.silabs.com/mcu/32-bit/efm32-giant-gecko)   | Cortex-M4 |
| `efm32gg12b`  | [EFM32GG12B Giant Gecko](https://www.silabs.com/mcu/32-bit/efm32-giant-gecko) | Cortex-M4 |

The target is `thumbv7em-none-eabihf` for a Cortex-M4, and `thumbv7m-none-eabi` for a Cortex-M3.

### Series 1

Silicon Labs groups the Gecko microcontrollers into series. The families of one series have mostly the same peripherals, and
select the pins of their signals in the same way, so one crate and one HAL can support them. This crate targets these EFM32
families of Series 1:

| Family                               | State                         |
| ------------------------------------ | ----------------------------- |
| EFM32PG1B Pearl Gecko                | Supported, tested on hardware |
| EFM32GG11B Giant Gecko               | Supported, not tested yet     |
| EFM32JG1B, EFM32JG12B Jade Gecko     | Supported, not tested yet     |
| EFM32PG12B Pearl Gecko               | Supported, not tested yet     |
| EFM32GG12B Giant Gecko               | Supported, not tested yet     |

Watch the names: the same Gecko can be in more than one series. The older Giant Gecko (EFM32GG, without a number) is in
Series 0, and the EFM32PG22 Pearl Gecko in Series 2. Both series are out of scope, and so are the EFR32 wireless chips.

The EFM32TG11B Tiny Gecko is in Series 1, but out of scope too, because it's too different from the others. For example, it
has a Cortex-M0+ core instead of a Cortex-M3 or M4, and one interrupt for each USART instead of two.

### Chip features

Enable exactly one chip feature. The default feature set is `rt` and `efm32pg1b`, so use `default-features = false` for any
other chip. The chips have the same names for the peripherals they share, and
[svd/differences.txt](svd/differences.txt) lists where they are different.

## Usage

```toml
[dependencies.efm32-s1-pac]
version = "0.3"
default-features = false
features = ["efm32gg11", "rt"]   # pick your chip
```

Optional features:

- `rt` — interrupt vector table via `cortex-m-rt` (enabled by default)
- `defmt` — `defmt::Format` impls for all registers and enums

The documentation on docs.rs shows the EFM32PG1B. For another chip, build it with its feature, for example
`cargo doc --no-default-features --features rt,efm32gg11`.

[CLAUDE.md](CLAUDE.md) has an example, the pitfalls, and more about working on this crate.

## Versions

[CHANGELOG.md](CHANGELOG.md) lists the changes. Before version 1.0, a new minor version (such as 0.3) can break code which
uses the crate.

`efm32-s1-hal` selects the version it needs by itself. Only older versions, from when it was called `efm32-hal`, expect
this repository in a folder `efm32-pac` next to them, and need a matching version of it. The last one from before the
Embassy style peripherals, its commit `5e7d222`, works with the tag `hal-pre-embassy`.

## Regenerating the PAC

The SVD files and chiptool transform pipelines live under `svd/`. To regenerate
the Rust source, install [`chiptool`](https://github.com/embassy-rs/chiptool),
[`form`](https://crates.io/crates/form), and Python 3 with [PyYAML](https://pypi.org/project/PyYAML/):

```sh
# The revision which the committed code was generated with
cargo install --git https://github.com/embassy-rs/chiptool --rev bcf538a2e7b8584ae874ee9ab72efb1576fc6152 --locked
cargo install form
```

Then run:

```sh
./update.sh
```

This regenerates `src/common.rs` and the per-chip modules under `src/efm32*/`,
checks that nothing of the SVD files got lost, updates `svd/differences.txt`,
and checks that all of the chip features compile.

## Documentation

Vendor supplied documents:

### EFM32PG1B

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32pg1-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/EFM32PG1-ReferenceManual.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32pg1-errata.pdf)

### EFM32JG1B

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32jg1-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/efm32jg1-rm.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32jg1-errata.pdf)

### EFM32PG12B

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32pg12-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/efm32pg12-rm.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32pg12-errata.pdf)

### EFM32JG12B

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32jg12-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/efm32jg12-rm.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32jg12-errata.pdf)

### EFM32GG11

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32gg11-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/efm32gg11-rm.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32gg11-errata.pdf)

### EFM32GG12B

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32gg12-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/efm32gg12-rm.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32gg12-errata.pdf)

# License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://www.apache.org/licenses/LICENSE-2.0)

- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
