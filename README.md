# EFM32 Peripheral Access Crate (PAC)

Low-level register mappings for Silicon Labs EFM32 ARM Cortex-M microcontrollers, written in Rust.
The code is generated automatically from vendor-supplied SVD files using [chiptool](https://github.com/embassy-rs/chiptool).

This crate is under development, and not published on crates.io yet. Its main user is
[`efm32-hal`](https://github.com/BogdanOlar/efm32-hal), a hardware abstraction layer which supports the EFM32PG1B so far.

## Supported chips

| Feature       | Device family                                         | Core            |
| ------------- | ----------------------------------------------------- | --------------- |
| `efm32pg1b`   | [EFM32PG1B Pearl Gecko](https://www.silabs.com/mcu/32-bit/efm32-pearl-gecko) | Cortex-M4 |
| `efm32gg11`   | [EFM32GG11 Giant Gecko](https://www.silabs.com/mcu/32-bit/efm32-giant-gecko)   | Cortex-M4 |

Enable exactly one chip feature. The default feature set is `critical-section`, `rt`, and `efm32pg1b`, so use
`default-features = false` for any other chip. Both chips have the same names for the peripherals they share, and
[svd/differences.txt](svd/differences.txt) lists where they are different.

## Usage

```toml
[dependencies.efm32-pac]
git = "https://github.com/BogdanOlar/efm32-pac"
default-features = false
features = ["efm32gg11", "rt"]   # pick your chip
```

Optional features:

- `rt` — interrupt vector table via `cortex-m-rt` (enabled by default)
- `defmt` — `defmt::Format` impls for all registers and enums
- `critical-section` (enabled by default) and `atomics` — only add the `critical-section` and `portable-atomic`
  dependencies, the generated code doesn't use them

[CLAUDE.md](CLAUDE.md) has an example, the pitfalls, and more about working on this crate.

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
and checks that both chip features compile.

## Documentation

Vendor supplied documents:

### EFM32PG1B

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32pg1-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/EFM32PG1-ReferenceManual.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32pg1-errata.pdf)

### EFM32GG11

- [Datasheet](https://www.silabs.com/documents/public/data-sheets/efm32gg11-datasheet.pdf)
- [Reference Manual](https://www.silabs.com/documents/public/reference-manuals/efm32gg11-rm.pdf)
- [Errata](https://www.silabs.com/documents/public/errata/efm32gg11-errata.pdf)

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
