#!/bin/bash
set -euxo pipefail

# The revision which the committed code was generated with
CHIPTOOL_REV=bcf538a2e7b8584ae874ee9ab72efb1576fc6152

if ! command -v chiptool &> /dev/null; then
    echo "chiptool not found. Install with:"
    echo "    cargo install --git https://github.com/embassy-rs/chiptool --rev $CHIPTOOL_REV --locked"
    exit 1
fi

if ! command -v form &> /dev/null; then
    echo "form not found. Install with:"
    echo "    cargo install form"
    exit 1
fi

# Used by svd/check.py
if ! python3 -c "import yaml" &> /dev/null; then
    echo "Python 3 with PyYAML not found. Install the package python3-pyyaml or python3-yaml, or use:"
    echo "    pip install pyyaml"
    exit 1
fi

# For the debug IR output, it doesn't exist yet in a new clone
mkdir -p target

# Shared common module (Reg wrapper, access traits)
chiptool gen-common --output src/common.rs

rm -rf src/efm32*

for chip in efm32pg1b efm32gg11; do
    chiptool generate --debug-ir-output ./target/ir_$chip.yaml --svd svd/$chip.svd --transform svd/$chip.yaml --common-module crate::common
    rustfmt lib.rs
    sed -i '/#!\[no_std\]/d' lib.rs
    form -i lib.rs -o src/$chip
    mv src/$chip/lib.rs src/$chip/mod.rs
    rm lib.rs
    rm -f device.x
done

# Check that nothing of the SVD files got lost, and update svd/differences.txt
python3 svd/check.py

cargo fmt
cargo check --features efm32pg1b
cargo check --no-default-features --features efm32gg11
