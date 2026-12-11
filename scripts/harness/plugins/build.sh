#!/usr/bin/env bash
# Builds the two fake plugins into scripts/harness/.build/*.oxid, with the toolchain of
# docs/PLUGINS_GUIDE.md ("Compiling the Example Plugin (Rust + Docker)"): rust:1.85-slim + wasm32.
# Needs docker and network access (for the crates). Safe to run again.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../../.." && pwd)"
OUT="$HERE/../.build"
mkdir -p "$OUT"

command -v docker >/dev/null || { echo "build.sh: docker not found" >&2; exit 2; }

for name in harness-payment harness-shipping; do
  dir="$ROOT/examples/plugin-$name"
  crate="plugin_${name//-/_}"
  target="$OUT/target-$name"
  mkdir -p "$target"
  echo "building $name ..."
  docker run --rm \
    -v "$dir:/work" -v "$target:/out" -e CARGO_TARGET_DIR=/out -w /work \
    rust:1.85-slim bash -c "
      rustup target add wasm32-unknown-unknown >/dev/null 2>&1 &&
      cargo build --release --target wasm32-unknown-unknown --quiet &&
      chown -R $(id -u):$(id -g) /out /work/Cargo.lock"
  python3 - "$dir/manifest.json" "$target/wasm32-unknown-unknown/release/$crate.wasm" "$OUT/$name.oxid" <<'PY'
import sys, zipfile
manifest, wasm, out = sys.argv[1:4]
with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
    z.write(manifest, "manifest.json")
    z.write(wasm, "plugin.wasm")
PY
  echo "  -> $OUT/$name.oxid"
done
