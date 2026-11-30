#!/bin/sh
set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
: "${PIV1_PLATFORM_TOOLS:?Set PIV1_PLATFORM_TOOLS to the extracted v1.54 platform-tools directory}"
: "${PIV1_TARGET_DIR:=$root/target/v2}"
mkdir -p "$PIV1_TARGET_DIR"
PIV1_TARGET_DIR=$(cd "$PIV1_TARGET_DIR" && pwd)
platform=$(cd "$PIV1_PLATFORM_TOOLS" && pwd)
export LC_ALL=C NO_DNA=1
export RUSTC="$platform/rust/bin/rustc" RUSTDOC="$platform/rust/bin/rustdoc"
export CC="$platform/llvm/bin/clang" AR="$platform/llvm/bin/llvm-ar"
export CARGO_TARGET_SBPF_SOLANA_SOLANA_RUSTFLAGS="-Zremap-cwd-prefix= -C linker=$platform/rust/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
sha256sum --check docs/evidence/piv1-rent-v2/production-sources.sha256
"$platform/rust/bin/cargo" build --manifest-path programs/piv1/Cargo.toml \
    --package piv1 --lib --release --target sbpf-solana-solana --locked --offline \
    --jobs 1 --target-dir "$PIV1_TARGET_DIR" --no-default-features --features testnet-bounded-recovery
"$platform/llvm/bin/llvm-objcopy" --strip-all \
    "$PIV1_TARGET_DIR/sbpf-solana-solana/release/piv1.so" "$PIV1_TARGET_DIR/piv1-rent-v2.so"
(cd "$PIV1_TARGET_DIR" && echo '2ea454e9eac013bab063651c6691bf1cf84fad3e5d3e0b67375f2603e4138109  piv1-rent-v2.so' | sha256sum -c -)
