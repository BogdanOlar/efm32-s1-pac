//! Peripheral access crate (PAC) for the Series 1 of the Silicon Labs EFM32 Gecko microcontrollers, generated from the vendor's
//! SVD files with [chiptool](https://github.com/embassy-rs/chiptool).
//!
//! Enable exactly one chip feature: `efm32pg1b` (Pearl Gecko, the default) or `efm32gg11` (Giant Gecko). This documentation
//! only shows the chip which it was built for.
//!
//! See the [README](https://github.com/BogdanOlar/efm32-s1-pac) for the features and versions, and
//! [CLAUDE.md](https://github.com/BogdanOlar/efm32-s1-pac/blob/main/CLAUDE.md) for an example and the pitfalls.

#![no_std]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]

#[cfg(all(feature = "efm32pg1b", feature = "efm32gg11"))]
compile_error!("You must not enable both the `efm32pg1b` and `efm32gg11` Cargo features.");
#[cfg(not(any(feature = "efm32pg1b", feature = "efm32gg11")))]
compile_error!("You must enable either the `efm32pg1b` or `efm32gg11` Cargo feature.");

pub mod common;

#[cfg_attr(feature = "efm32pg1b", path = "./efm32pg1b/mod.rs")]
#[cfg_attr(feature = "efm32gg11", path = "./efm32gg11/mod.rs")]
mod inner;
pub use inner::*;
