#!/usr/bin/env bash
# Build INKFROUT's Android APK without Gradle:
#   Rust cdylib (NDK clang) + miniquad's Java glue (javac/d8) + aapt2 + apksigner.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ANDROID_HOME="${ANDROID_HOME:-$HOME/android-toolchain/sdk}"
NDK_HOME="${NDK_HOME:-$ANDROID_HOME/ndk/27.2.12479018}"
JAVA_HOME="${JAVA_HOME:-$HOME/android-toolchain/jdk}"
SDK_VERSION="${SDK_VERSION:-34.0.0}"
API_LEVEL="${API_LEVEL:-34}"
BUILD_TOOLS="$ANDROID_HOME/build-tools/$SDK_VERSION"
ANDROID_JAR="$ANDROID_HOME/platforms/android-$API_LEVEL/android.jar"
MIN_API=24
TARGETS="${TARGETS:-aarch64-linux-android armv7-linux-androideabi}"
OUT="$ROOT/build/android"
DIST="$ROOT/dist"
KEYSTORE="${INKFRONT_KEYSTORE:-$HOME/android-toolchain/inkfront.keystore}"
KS_PASS="${INKFRONT_KEYSTORE_PASS:-inkfront}"
KEY_ALIAS="inkfront"

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$JAVA_HOME/bin:$PATH"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android$MIN_API-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/armv7a-linux-androideabi$MIN_API-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/x86_64-linux-android$MIN_API-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_AR="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_AR="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar"
export CARGO_TARGET_X86_64_LINUX_ANDROID_AR="$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-ar"

# 16 KiB page-size alignment so the APK also runs on Android 15+ devices with 16 KB pages.
export RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-z,max-page-size=16384"

cd "$ROOT"
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/res" "$OUT/apk" "$DIST"

echo "== [1/6] Rust cdylib"
for t in $TARGETS; do
  echo "   building $t"
  cargo build --release --lib --target "$t" --features "${FEATURES:-audio}" 2>&1 | grep -E "^(error|warning: unused)" -A 6 || true
done

# --- native libs
for t in $TARGETS; do
  case "$t" in
    aarch64-linux-android) ABI=arm64-v8a ;;
    armv7-linux-androideabi) ABI=armeabi-v7a ;;
    x86_64-linux-android) ABI=x86_64 ;;
    i686-linux-android) ABI=x86 ;;
  esac
  mkdir -p "$OUT/apk/lib/$ABI"
  cp "target/$t/release/libinkfront.so" "$OUT/apk/lib/$ABI/libmain.so"
  "$NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip" --strip-unneeded "$OUT/apk/lib/$ABI/libmain.so"
done

echo "== [2/6] Java glue (miniquad)"
MINIQUAD_DIR=$(ls -d "$HOME/.cargo/registry/src"/*/miniquad-0.4.11 | head -1)
mkdir -p "$OUT/java/id/izzudd/inkfront" "$OUT/java/quad_native"
sed -e 's/TARGET_PACKAGE_NAME/id.izzudd.inkfront/g' \
    -e 's/LIBRARY_NAME/main/g' \
    -e 's#^\s*//%.*$##' \
    -e 's/QuadNative.activityOnCreate(this);/QuadNative.activityOnCreate(this);\n        InkBridge.attach(this);/' \
    "$MINIQUAD_DIR/java/MainActivity.java" > "$OUT/java/id/izzudd/inkfront/MainActivity.java"
cp "$MINIQUAD_DIR/java/QuadNative.java" "$OUT/java/quad_native/QuadNative.java"
cp "$ROOT/android/java/id/izzudd/inkfront/InkBridge.java" "$OUT/java/id/izzudd/inkfront/InkBridge.java"
"$JAVA_HOME/bin/javac" -nowarn -source 8 -target 8 -bootclasspath "$ANDROID_JAR" -classpath "$ANDROID_JAR" \
    -d "$OUT/classes" "$OUT/java/id/izzudd/inkfront/MainActivity.java" "$OUT/java/id/izzudd/inkfront/InkBridge.java" "$OUT/java/quad_native/QuadNative.java" 2>&1 | grep -v "warning" || true
"$BUILD_TOOLS/d8" --release --lib "$ANDROID_JAR" --output "$OUT/apk" $(find "$OUT/classes" -name '*.class')

echo "== [3/6] resources"
"$BUILD_TOOLS/aapt2" compile --dir "$ROOT/android/res" -o "$OUT/res.zip"
"$BUILD_TOOLS/aapt2" link -o "$OUT/base.apk" -I "$ANDROID_JAR" --manifest "$ROOT/android/AndroidManifest.xml" -R "$OUT/res.zip" --auto-add-overlay --min-sdk-version $MIN_API --target-sdk-version $API_LEVEL

echo "== [4/6] package"
python3 - "$OUT/base.apk" "$OUT/apk" "$OUT/unsigned.apk" <<'PY'
import sys, zipfile, os
base, extra_dir, out = sys.argv[1], sys.argv[2], sys.argv[3]
with zipfile.ZipFile(base) as zin, zipfile.ZipFile(out, "w") as zout:
    for item in zin.infolist():
        zout.writestr(item, zin.read(item.filename))
    for root, _dirs, files in os.walk(extra_dir):
        for f in sorted(files):
            full = os.path.join(root, f)
            rel = os.path.relpath(full, extra_dir).replace(os.sep, "/")
            if rel in ("resources.arsc",):
                continue
            comp = zipfile.ZIP_STORED if rel.endswith(".so") or rel.endswith(".dex") or rel == "resources.arsc" else zipfile.ZIP_DEFLATED
            zout.write(full, rel, compress_type=comp)
PY
"$BUILD_TOOLS/zipalign" -f -p 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"

echo "== [5/6] keystore + sign"
if [ ! -f "$KEYSTORE" ]; then
  "$JAVA_HOME/bin/keytool" -genkeypair -keystore "$KEYSTORE" -alias "$KEY_ALIAS" -keyalg RSA -keysize 2048 -validity 10000 \
      -storepass "$KS_PASS" -keypass "$KS_PASS" -dname "CN=INKFRONT, OU=Doodle Wars, O=Izzudd, L=Malang, C=ID" >/dev/null 2>&1
fi
"$BUILD_TOOLS/apksigner" sign --ks "$KEYSTORE" --ks-key-alias "$KEY_ALIAS" --ks-pass "pass:$KS_PASS" --key-pass "pass:$KS_PASS" \
    --min-sdk-version $MIN_API --out "$DIST/inkfront-1.0.0.apk" "$OUT/aligned.apk"
"$BUILD_TOOLS/apksigner" verify --print-certs "$DIST/inkfront-1.0.0.apk" | head -4

echo "== [6/6] verify"
"$BUILD_TOOLS/aapt2" dump badging "$DIST/inkfront-1.0.0.apk" | grep -E "^(package|application-label|launchable-activity|sdkVersion|targetSdkVersion|native-code)" || true
ls -la "$DIST/inkfront-1.0.0.apk"
echo "APK OK"
