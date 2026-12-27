//! Used if no chip feature is enabled, so that this is the only error

compile_error!(
    "Enable a chip feature: `efm32pg1b`, `efm32jg1b`, `efm32pg12b`, `efm32jg12b`, `efm32gg11` or `efm32gg12b`."
);
