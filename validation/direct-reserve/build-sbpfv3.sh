#!/usr/bin/env bash
# Build the shared release image with Anza platform-tools v1.54.
set -euo pipefail
# Bindings are validated separately. The network cannot change program logic.
if [[ $# != 2 || ( "$1" != testnet && "$1" != production-offline ) ]]; then
    echo "usage: $0 testnet|production-offline NEW_OUTPUT_DIRECTORY" >&2
    exit 2
fi
repo=$(cd -- "$(dirname -- "$0")/../.." && pwd)
out=$(realpath -m "${2:?supply a new build output directory}")
kit=$(realpath "${PIV1_PLATFORM_TOOLS:?supply the v1.54 platform-tools directory}")
test ! -e "$out" || { echo "use an empty new build path" >&2; exit 2; }
mkdir -p "$out"
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER
cd "$repo"
export LC_ALL=C NO_DNA=1
export RUSTC="$kit/rust/bin/rustc" RUSTDOC="$kit/rust/bin/rustdoc"
export CC="$kit/llvm/bin/clang" AR="$kit/llvm/bin/llvm-ar"
export CARGO_TARGET_SBPFV3_SOLANA_SOLANA_RUSTFLAGS="-Zremap-cwd-prefix= -C linker=$kit/rust/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
"$kit/rust/bin/cargo" build --manifest-path programs/piv1/Cargo.toml --package piv1 --lib --release \
    --target sbpfv3-solana-solana --locked --offline --jobs 1 --target-dir "$out/target"
python3 - "$out/target" "$1" <<'PYTHON'
import json, pathlib, sys
files = list(pathlib.Path(sys.argv[1]).glob("sbpfv3-solana-solana/release/.fingerprint/piv1-*/lib-piv1.json"))
if len(files) != 1 or json.loads(json.loads(files[0].read_text())["features"]) != ["default"]:
    raise SystemExit("unexpected release features")
print("release", sys.argv[2], "default only")
PYTHON
"$kit/llvm/bin/llvm-objcopy" --strip-all "$out/target/sbpfv3-solana-solana/release/piv1.so" "$out/reserve.so"
sha256sum "$out/reserve.so"
