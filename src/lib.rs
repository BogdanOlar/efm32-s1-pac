//! Peripheral access crate (PAC) for the Series 1 of the Silicon Labs EFM32 Gecko microcontrollers, generated from the vendor's
//! SVD files with [chiptool](https://github.com/embassy-rs/chiptool).
//!
//! Enable exactly one chip feature: `efm32pg1b` (Pearl Gecko), `efm32jg1b` (Jade Gecko), `efm32pg12b` (Pearl Gecko),
//! `efm32jg12b` (Jade Gecko), `efm32gg11` (Giant Gecko) or `efm32gg12b` (Giant Gecko). This documentation only shows the chip
//! which it was built for.
//!
//! See the [README](https://github.com/BogdanOlar/efm32-s1-pac) for the features and versions, and
//! [CLAUDE.md](https://github.com/BogdanOlar/efm32-s1-pac/blob/main/CLAUDE.md) for an example and the pitfalls.

#![no_std]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

#[cfg(any(
    all(
        feature = "efm32pg1b",
        any(
            feature = "efm32jg1b",
            feature = "efm32pg12b",
            feature = "efm32jg12b",
            feature = "efm32gg11",
            feature = "efm32gg12b"
        )
    ),
    all(
        feature = "efm32jg1b",
        any(
            feature = "efm32pg12b",
            feature = "efm32jg12b",
            feature = "efm32gg11",
            feature = "efm32gg12b"
        )
    ),
    all(
        feature = "efm32pg12b",
        any(feature = "efm32jg12b", feature = "efm32gg11", feature = "efm32gg12b")
    ),
    all(
        feature = "efm32jg12b",
        any(feature = "efm32gg11", feature = "efm32gg12b")
    ),
    all(feature = "efm32gg11", feature = "efm32gg12b"),
))]
compile_error!(
    "More than one chip feature is enabled, but only one is possible. `cargo tree -e features -i efm32-s1-pac` shows where \
     they come from."
);

pub mod common;

#[cfg_attr(feature = "efm32pg1b", path = "./efm32pg1b/mod.rs")]
#[cfg_attr(feature = "efm32jg1b", path = "./efm32jg1b/mod.rs")]
#[cfg_attr(feature = "efm32pg12b", path = "./efm32pg12b/mod.rs")]
#[cfg_attr(feature = "efm32jg12b", path = "./efm32jg12b/mod.rs")]
#[cfg_attr(feature = "efm32gg11", path = "./efm32gg11/mod.rs")]
#[cfg_attr(feature = "efm32gg12b", path = "./efm32gg12b/mod.rs")]
#[cfg_attr(
    not(any(
        feature = "efm32pg1b",
        feature = "efm32jg1b",
        feature = "efm32pg12b",
        feature = "efm32jg12b",
        feature = "efm32gg11",
        feature = "efm32gg12b"
    )),
    path = "./no_chip.rs"
)]
mod inner;
pub use inner::*;
