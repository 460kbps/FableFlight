#!/usr/bin/env bash
# Builds a sideloadable FableFlight APK for arm64 phones.
#
#   ANDROID_HOME=/path/to/sdk NDK_HOME=/path/to/ndk ./android/build-apk.sh
#
# Needs: Rust (with the aarch64-linux-android target), cargo-ndk, the Android
# SDK build-tools (aapt2, zipalign, apksigner) and JDK 17 (keytool). The debug
# key below is generated on the first run; it is not a Play Store key.
set -euo pipefail

ROOT=$(cd "$(dirname "$0")/.." && pwd)
OUT=${FABLE_OUT:-"$ROOT/android/build"}
API=${FABLE_API:-26}
TARGET=aarch64-linux-android
PKG=org.fableflight.mobile
VERSION_CODE=${FABLE_VERSION_CODE:-120}
VERSION_NAME=${FABLE_VERSION_NAME:-1.2.0}

: "${ANDROID_HOME:?set ANDROID_HOME to the Android SDK}"
if [ -z "${NDK_HOME:-}" ]; then
    NDK_HOME="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
fi
: "${NDK_HOME:?set NDK_HOME (or ANDROID_NDK_HOME) to the Android NDK (r27 or newer)}"
export NDK_HOME
# cargo-ndk warns when the SDK's NDK variables point at a different install.
export ANDROID_NDK_HOME="$NDK_HOME"
export ANDROID_NDK_ROOT="$NDK_HOME"
export ANDROID_NDK="$NDK_HOME"

if ! command -v cargo-ndk >/dev/null 2>&1; then
    echo "cargo-ndk is not installed: cargo install cargo-ndk" >&2
    exit 1
fi
if [ ! -d "$ANDROID_HOME/platforms/android-34" ]; then
    echo "missing Android SDK platform 34 (sdkmanager 'platforms;android-34')" >&2
    exit 1
fi

BUILD_TOOLS=$(find "$ANDROID_HOME/build-tools" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort -V | tail -1)
if [ -z "$BUILD_TOOLS" ]; then
    echo "missing Android build-tools (sdkmanager 'build-tools;34.0.0')" >&2
    exit 1
fi

mkdir -p "$OUT"
echo "== cargo ndk: arm64-v8a, API $API =="
# The game's assets are compiled into the .so with include_bytes!, so this is
# the long step: expect a ~200 MB library and several minutes.
cargo ndk -t arm64-v8a --platform "$API" -o "$OUT/jniLibs" build --profile android --lib

SO="$OUT/jniLibs/arm64-v8a/libfablegame.so"
[ -f "$SO" ] || { echo "no $SO; cargo-ndk did not produce the library" >&2; exit 1; }
ls -lh "$SO"

echo "== aapt2: manifest and resources =="
"$BUILD_TOOLS/aapt2" link \
    -o "$OUT/base.apk" \
    -I "$ANDROID_HOME/platforms/android-34/android.jar" \
    --manifest "$ROOT/android/AndroidManifest.xml" \
    --min-sdk-version "$API" \
    --target-sdk-version 34 \
    --version-code "$VERSION_CODE" \
    --version-name "$VERSION_NAME" \
    --auto-add-overlay

echo "== packaging libfablegame.so =="
rm -rf "$OUT/pack"
mkdir -p "$OUT/pack/lib/arm64-v8a"
cp "$SO" "$OUT/pack/lib/arm64-v8a/libfablegame.so"
(cd "$OUT/pack" && zip -q -r "$OUT/base.apk" lib)

echo "== zipalign and sign =="
"$BUILD_TOOLS/zipalign" -f 4 "$OUT/base.apk" "$OUT/aligned.apk"
KS=${FABLE_KEYSTORE:-"$OUT/debug.keystore"}
if [ ! -f "$KS" ]; then
    keytool -genkeypair -v \
        -keystore "$KS" -storepass android -alias androiddebugkey -keypass android \
        -keyalg RSA -keysize 2048 -validity 10000 \
        -dname "CN=Android Debug,O=Android,C=US" >/dev/null
fi
STORE_PASS=${FABLE_STORE_PASS:-android}
KEY_PASS=${FABLE_KEY_PASS:-android}
KEY_ALIAS=${FABLE_KEY_ALIAS:-androiddebugkey}
"$BUILD_TOOLS/apksigner" sign \
    --ks "$KS" --ks-pass "pass:$STORE_PASS" --key-pass "pass:$KEY_PASS" --ks-key-alias "$KEY_ALIAS" \
    --out "$OUT/FableFlight.apk" "$OUT/aligned.apk"
"$BUILD_TOOLS/apksigner" verify --print-certs "$OUT/FableFlight.apk" | head -5

ls -lh "$OUT/FableFlight.apk"
echo
echo "Installed with: adb install -r $OUT/FableFlight.apk"
