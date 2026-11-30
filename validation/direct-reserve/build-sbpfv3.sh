#!/usr/bin/env bash
# Rebuild the isolated Testnet candidate with Anza platform-tools v1.54.
set -euo pipefail
repo=$(cd -- "$(dirname -- "$0")/../.." && pwd)
out=$(realpath -m "${1:?supply a build output directory}")
kit=$(realpath "${PIV1_PLATFORM_TOOLS:?supply the v1.54 platform-tools directory}")
mkdir -p "$out"
cd "$repo"
export LC_ALL=C NO_DNA=1
export RUSTC="$kit/rust/bin/rustc" RUSTDOC="$kit/rust/bin/rustdoc"
export CC="$kit/llvm/bin/clang" AR="$kit/llvm/bin/llvm-ar"
export CARGO_TARGET_SBPFV3_SOLANA_SOLANA_RUSTFLAGS="-Zremap-cwd-prefix= -C linker=$kit/rust/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
"$kit/rust/bin/cargo" build --manifest-path programs/piv1/Cargo.toml --package piv1 --lib --release \
    --target sbpfv3-solana-solana --locked --offline --jobs 1 --target-dir "$out/target" \
    --no-default-features --features testnet-bounded-recovery,testnet-direct-reserve-prototype
"$kit/llvm/bin/llvm-objcopy" --strip-all "$out/target/sbpfv3-solana-solana/release/piv1.so" "$out/reserve.so"
sha256sum "$out/reserve.so"
