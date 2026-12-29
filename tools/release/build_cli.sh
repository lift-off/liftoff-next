#!/usr/bin/env bash
# Builds the command line that ships inside the desktop app and puts it where Tauri expects it. Run it before
# "tauri build --config src-tauri/tauri.cli.conf.json".
#
#   tools/release/build_cli.sh                           # for this computer
#   tools/release/build_cli.sh universal-apple-darwin    # for Apple and Intel processors
#
# The normal configuration does not name the command line, so that the app can be built from the source without it.
set -euo pipefail
cd "$(dirname "$0")/../.."

TARGET="${1:-$(rustc -vV | sed -n 's/^host: //p')}"
OUT=apps/desktop/src-tauri/binaries
EXE=""
[[ "$TARGET" != *windows* ]] || EXE=.exe
mkdir -p "$OUT"

build() {
  cargo build --release --locked -p liftoff-cli --target "$1"
  cp "target/$1/release/liftoff$EXE" "$OUT/liftoff-$1$EXE"
}

if [[ "$TARGET" == universal-apple-darwin ]]; then
  # Tauri builds the app once for each processor and wants the command line of each too.
  build aarch64-apple-darwin
  build x86_64-apple-darwin
  lipo -create -output "$OUT/liftoff-$TARGET" "$OUT/liftoff-aarch64-apple-darwin" "$OUT/liftoff-x86_64-apple-darwin"
else
  build "$TARGET"
fi
