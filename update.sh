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

CHIPS="efm32pg1b efm32jg1b efm32pg12b efm32jg12b efm32gg11 efm32gg12b"

# Generates the code of one chip. It only writes to its own folders, so this can run for all of the chips at the same time
generate() {
    local chip=$1
    local out=target/generate/$chip
    local transforms=(--transform svd/common.yaml)
    if [ -f "svd/$chip.yaml" ]; then
        transforms=(--transform "svd/$chip.yaml" "${transforms[@]}")
    fi

    rm -rf "$out" "src/$chip"
    mkdir -p "$out"
    chiptool generate --debug-ir-output "target/ir_$chip.yaml" --svd "svd/$chip.svd" "${transforms[@]}" \
        --common-module crate::common --output "$out"
    rustfmt "$out/lib.rs"
    sed -i '/#!\[no_std\]/d' "$out/lib.rs"
    form -i "$out/lib.rs" -o "src/$chip"
    mv "src/$chip/lib.rs" "src/$chip/mod.rs"
}

mkdir -p target

# Shared common module (Reg wrapper, access traits)
chiptool gen-common --output src/common.rs

rm -rf src/efm32*

pids=()
for chip in $CHIPS; do
    generate "$chip" &
    pids+=($!)
done
for pid in "${pids[@]}"; do
    wait "$pid"
done

# Check that nothing of the SVD files got lost, and update svd/differences.txt
python3 svd/check.py

cargo fmt
for chip in $CHIPS; do
    cargo check --no-default-features --features "rt,$chip"
done
