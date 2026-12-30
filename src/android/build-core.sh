#!/bin/sh
# Builds the Rust code for the app. Gradle runs this.
#
#   build-core.sh library arm64-v8a,x86_64 <folder>   # needs ANDROID_NDK and MIN_SDK
#   build-core.sh bindings <folder>                   # the Kotlin interface
set -eu

cd "$(dirname "$0")/../.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/opt/rustup/bin:/usr/local/opt/rustup/bin:$PATH"

case "$1" in
    library)
        output="$3"
        tools=$(ls -d "$ANDROID_NDK"/toolchains/llvm/prebuilt/*/bin)
        for abi in $(echo "$2" | tr ',' ' '); do
            case "$abi" in
                arm64-v8a) target=aarch64-linux-android clang=aarch64-linux-android ;;
                armeabi-v7a) target=armv7-linux-androideabi clang=armv7a-linux-androideabi ;;
                x86_64) target=x86_64-linux-android clang=x86_64-linux-android ;;
                *) echo "error: no Rust target for $abi" && exit 1 ;;
            esac
            rustup target list --installed | grep -qx "$target" || { echo "error: run 'rustup target add $target' first" && exit 1; }
            linker="CARGO_TARGET_$(echo "$target" | tr 'a-z-' 'A-Z_')_LINKER"
            export "$linker=$tools/$clang$MIN_SDK-clang"
            # Google Play needs libraries that also load with memory pages of 16 KB.
            cargo rustc --locked --release --package liftoff-mobile --lib --crate-type cdylib --target "$target" -- \
                -C link-arg=-Wl,-z,max-page-size=16384 -C strip=symbols
            mkdir -p "$output/$abi"
            cp "target/$target/release/libliftoff_mobile.so" "$output/$abi/"
        done
        ;;
    bindings)
        cargo rustc --locked --release --package liftoff-mobile --lib --crate-type cdylib
        library=$(ls target/release/libliftoff_mobile.dylib target/release/libliftoff_mobile.so 2>/dev/null | head -1)
        cargo run --locked --quiet --package liftoff-mobile --features bindgen --bin uniffi-bindgen -- \
            generate "$library" --config src/android/uniffi.toml --language kotlin --no-format --out-dir "$2"
        ;;
esac
