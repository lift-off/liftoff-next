#!/bin/sh
# Builds the Rust code for the app and writes its Swift interface. Xcode runs this in every build.
set -eu

cd "$SRCROOT/../.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/opt/rustup/bin:/usr/local/opt/rustup/bin:$PATH"
# Rust code that runs on the Mac must not see the iOS SDK of Xcode.
unset SDKROOT

case "$PLATFORM_NAME" in
    iphoneos) target=aarch64-apple-ios ;;
    iphonesimulator) target=aarch64-apple-ios-sim ;;
    *) echo "error: no Rust target for $PLATFORM_NAME" && exit 1 ;;
esac

rustup target add "$target" 2>/dev/null
# Always optimized, because the test flight and the airfoil analysis are too slow without.
cargo build --locked --release --package liftoff-mobile --lib --target "$target"

library="target/$target/release/libliftoff_mobile.a"
generated="$SRCROOT/Generated"
if [ ! -f "$generated/liftoff_mobile.swift" ] || [ "$library" -nt "$generated/liftoff_mobile.swift" ]; then
    # The interface is the same for every target.
    cargo run --locked --quiet --package liftoff-mobile --features bindgen --bin uniffi-bindgen-swift -- \
        --swift-sources --headers --modulemap --module-name liftoff_mobileFFI --modulemap-filename module.modulemap \
        "$library" "$generated"
    touch "$generated/liftoff_mobile.swift"
fi
