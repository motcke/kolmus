#!/bin/bash
# Builds build/Kolmus.apk on Ubuntu 24.04 (also in WSL) without the Android SDK or NDK. Once:
#   sudo apt install aapt apksigner zipalign dalvik-exchange android-framework-res libandroid-23-java clang lld zip git \
#     rustc-1.97 cargo-1.97 rust-1.97-src openjdk-21-jdk python3
# then:
#   KEYSTORE=kolmus.p12 KEYPASS=... ./build.sh
# KEYSTORE is the signing key, which is not in this repository: Android installs an update over the app only when it is
# signed with the same one. TINYASR (optional): a checkout of the engine; without it, it is fetched next to this folder
# (only the models in the app, about 75 MB).
set -euo pipefail
cd "$(dirname "$0")"; : "${KEYSTORE:?}" "${KEYPASS:?}"; export JAVA_TOOL_OPTIONS=
COMMIT=c2e03f26442ab2e4b9e14c3919a85eede2f86d84
TINYASR=${TINYASR:-$PWD/../tinyasr}
if [ ! -d "$TINYASR" ]; then
  git init -q "$TINYASR"
  git -C "$TINYASR" remote add origin https://github.com/dkaraush/tinyasr
  git -C "$TINYASR" sparse-checkout set --no-cone '/*' '!/models/*' /models/he.tzf.gz /models/en-ru-uk.tzf.gz /models/silero_vad.onnx.gz /models/tinylid.bin.gz
  git -C "$TINYASR" fetch -q --depth 1 --filter=blob:none origin $COMMIT
  git -C "$TINYASR" checkout -q FETCH_HEAD
fi
P=$PWD/patches/hebrew-only.patch   # applied once
if git -C "$TINYASR" apply --check "$P" 2>/dev/null; then git -C "$TINYASR" apply "$P"; else git -C "$TINYASR" apply --check -R "$P"; fi
T=aarch64-linux-android; B=$PWD/build; mkdir -p "$B/native"; export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$B/cargo}
(cd "$TINYASR" && RUSTC=/usr/bin/rustc-1.97 RUSTC_BOOTSTRAP=1 cargo-1.97 build -q --release --features c-api --target $T -Zbuild-std=std,panic_abort)
JNI=$(dirname "$(find -L /usr/lib/jvm -name jni.h | head -1)")
CC="clang --target=${T}30 -O2 -fPIC -ffreestanding -fvisibility=hidden -Wall -Wno-unused-parameter"
$CC -Ijni/shim -I"$JNI" -I"$JNI/linux" -I"$TINYASR/include" -c jni/kolmus.c -o build/native/kolmus.o
$CC -c jni/unwind.c -o build/native/unwind.o
# the phone has the real libc, libm and libdl; here empty ones give the linker their names
echo > build/native/none.c; $CC -c build/native/none.c -o build/native/none.o
for l in c m dl; do ld.lld -m aarch64linux -shared -soname lib$l.so -o build/native/lib$l.so build/native/none.o; done
ld.lld -m aarch64linux -shared -soname libkolmus.so -z max-page-size=16384 -z relro -z now --hash-style=gnu --gc-sections --strip-all \
  --exclude-libs ALL --no-as-needed --unresolved-symbols=ignore-all -o build/native/libkolmus.so build/native/kolmus.o build/native/unwind.o \
  "$CARGO_TARGET_DIR/$T/release/libtinyasr.a" -Lbuild/native -lc -lm -ldl
rm -rf build/apk; mkdir -p build/apk/{gen,stubs,classes,assets,root/lib/arm64-v8a}
cp "$TINYASR/models/he.tzf.gz" build/apk/assets/he.bin; cp "$TINYASR/models/en-ru-uk.tzf.gz" build/apk/assets/en.bin
cp "$TINYASR/models/silero_vad.onnx.gz" build/apk/assets/vad.bin; cp "$TINYASR/models/tinylid.bin.gz" build/apk/assets/lid.bin; cp "$TINYASR/LICENSE" build/apk/assets/TinyASR-LICENSE.txt
cp build/native/libkolmus.so build/apk/root/lib/arm64-v8a/
JAR=/usr/lib/android-sdk/platforms/android-23/android.jar
aapt package -f -m -J build/apk/gen -M AndroidManifest.xml -S res -A build/apk/assets -0 bin -I /usr/share/android-framework-res/framework-res.apk -F build/apk/raw.apk
python3 flags.py build/apk/raw.apk build/apk/base.apk
J="javac -nowarn -Xlint:-options -source 8 -target 8 -bootclasspath $JAR -encoding UTF-8"
$J -d build/apk/stubs $(find stubs -name '*.java')
$J -cp build/apk/stubs -d build/apk/classes $(find src build/apk/gen -name '*.java')
dalvik-exchange --dex --min-sdk-version=26 --output=build/apk/root/classes.dex build/apk/classes
(cd build/apk/root && zip -q -r -X ../base.apk classes.dex lib)
zipalign -f -p 4 build/apk/base.apk build/apk/aligned.apk
KEYPASS="$KEYPASS" apksigner sign --ks "$KEYSTORE" --ks-pass env:KEYPASS --min-sdk-version 30 --out build/Kolmus.apk build/apk/aligned.apk
apksigner verify --min-sdk-version 30 -v build/Kolmus.apk | head -5; ls -la build/Kolmus.apk build/native/libkolmus.so
