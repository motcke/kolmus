#!/bin/bash
# Builds build/Kolmus.apk on Ubuntu 24.04 (also in WSL) without the Android SDK or NDK. Once:
#   sudo apt install aapt apksigner zipalign dalvik-exchange android-framework-res libandroid-23-java clang lld zip git \
#     rustc-1.97 cargo-1.97 rust-1.97-src openjdk-21-jdk python3
# then:
#   KEYSTORE=kolmus.p12 KEYPASS=... ./build.sh
# PLAY=1 builds build/play.zip instead, the version for Google Play: without the internet permission, and so without
# looking for updates, which the store does. The store also downloads the languages, with Google's library (play/fetch.sh),
# from asset packs that are in the App Bundle, and no language is inside the app. With BUNDLETOOL (Google's bundletool.jar) also
# build/Kolmus.aab, signed: 1.3 GB, of which a phone first gets only the app, 7 MB, and then the languages that its user asks for.
# FDROID=1 builds build/Kolmus-unsigned.apk, the version for F-Droid: also without the internet permission, without a key,
# and the same bytes from the same source. It runs on F-Droid's server, with Debian's packages and the SDK: see fdroid/.
# KEYSTORE is the signing key, which is not in this repository: Android installs an update over the app only when it is
# signed with the same one. TINYASR (optional): a checkout of the engine, patched; without it, ../engine.sh fetches it.
set -euo pipefail
cd "$(dirname "$0")"; export JAVA_TOOL_OPTIONS=
CARGO=cargo-1.97; RUSTC=/usr/bin/rustc-1.97; DX=dalvik-exchange; JAR=/usr/lib/android-sdk/platforms/android-23/android.jar
if [ -n "${FDROID:-}" ]; then
  # Debian 13 has neither dalvik-exchange nor libandroid-23-java. The SDK has both; dx until build-tools 30
  CARGO=/usr/bin/cargo; RUSTC=/usr/bin/rustc; DX=$ANDROID_HOME/build-tools/30.0.3/dx; JAR=$ANDROID_HOME/platforms/android-23/android.jar
  export TZ=UTC RUSTFLAGS="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo"   # the same bytes on any computer
else : "${KEYSTORE:?}" "${KEYPASS:?}"; fi
TINYASR=${TINYASR:-$PWD/../engine}
[ "$TINYASR" != "$PWD/../engine" ] || ../engine.sh
T=aarch64-linux-android; B=$PWD/build; mkdir -p "$B/native"; export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$B/cargo}
(cd "$TINYASR" && RUSTC=$RUSTC RUSTC_BOOTSTRAP=1 $CARGO build -q --release --features c-api --target $T -Zbuild-std=std,panic_abort)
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
if [ -z "${PLAY:-}" ]; then cp "$TINYASR/models/he.tzf.gz" build/apk/assets/he.bin; cp "$TINYASR/models/en-ru-uk.tzf.gz" build/apk/assets/en.bin; fi
cp "$TINYASR/models/silero_vad.onnx.gz" build/apk/assets/vad.bin; cp "$TINYASR/models/tinylid.bin.gz" build/apk/assets/lid.bin; cp ../THIRD-PARTY.txt build/apk/assets/licenses.txt
cp build/native/libkolmus.so build/apk/root/lib/arm64-v8a/
FRAMEWORK=/usr/share/android-framework-res/framework-res.apk
MANIFEST=AndroidManifest.xml
if [ -n "${PLAY:-}${FDROID:-}" ]; then MANIFEST=build/apk/AndroidManifest.xml; grep -v 'android.permission.INTERNET' AndroidManifest.xml > $MANIFEST; fi
SOURCE=src-web; LIB=
if [ -n "${PLAY:-}" ]; then
  SOURCE=src-play; play/fetch.sh lib
  for l in build/play/lib/*.aar; do unzip -q -o "$l" classes.jar -d "build/apk/lib-$(basename "$l" .aar)"; done
  LIB=$(echo build/apk/lib-*/classes.jar | tr ' ' :)
  part() { sed -n "/^<$1>/,/^<\/$1>/p" play/library.xml | sed '1d;$d'; }
  part permissions > build/apk/permissions.xml; part application > build/apk/application.xml
  sed -i -e '/"android.permission.RECORD_AUDIO"/r build/apk/permissions.xml' -e '/^        <\/service>/r build/apk/application.xml' $MANIFEST
  cp -r res build/apk/res
  unzip -q -p build/play/lib/core-common.aar res/values/values.xml > build/apk/res/values/playcore.xml
  { cat ../THIRD-PARTY.txt; printf '\n%s\n' "$(printf '=%.0s' {1..100})"; cat play/licenses.txt; unzip -q -p build/play/lib/asset-delivery.aar LICENSE; } > build/apk/assets/licenses.txt
  sed -i 's/"play">false</"play">true</' build/apk/res/values/play.xml; grep -q '>true<' build/apk/res/values/play.xml
  # what flags.py does for aapt; aapt2 knows the name
  sed -i 's/"flagRetrieveInteractiveWindows"/"flagRetrieveInteractiveWindows|flagInputMethodEditor"/' build/apk/res/xml/service.xml; grep -q '|flagInputMethodEditor"' build/apk/res/xml/service.xml
  aapt2 compile --dir build/apk/res -o build/apk/res.zip
  aapt2 link --proto-format --auto-add-overlay -I $FRAMEWORK --manifest $MANIFEST --java build/apk/gen -o build/apk/base.zip build/apk/res.zip
else
  aapt package -f -m -J build/apk/gen -M $MANIFEST -S res -A build/apk/assets -0 bin -I $FRAMEWORK -F build/apk/raw.apk
  python3 flags.py build/apk/raw.apk build/apk/base.apk
fi
J="javac -nowarn -Xlint:-options -source 8 -target 8 -bootclasspath $JAR -encoding UTF-8"
$J -d build/apk/stubs $(find stubs -name '*.java')
$J -cp "build/apk/stubs:$LIB" -d build/apk/classes $(find src $SOURCE build/apk/gen -name '*.java')
$DX --dex --min-sdk-version=26 --output=build/apk/root/classes.dex build/apk/classes ${LIB//:/ }
if [ -n "${PLAY:-}" ]; then
  # the layout of an App Bundle's module: developer.android.com/build/building-cmdline
  M=build/apk/module; rm -rf $M; mkdir -p $M/{manifest,dex}
  unzip -q build/apk/base.zip -d $M; mv $M/AndroidManifest.xml $M/manifest/
  cp build/apk/root/classes.dex $M/dex/; cp -r build/apk/assets build/apk/root/lib $M/
  rm -f build/play.zip; (cd $M && zip -q -r -D -X ../../play.zip .); ls -la build/play.zip
  [ -n "${BUNDLETOOL:-}" ] || exit 0
  play/fetch.sh; rm -rf build/play/{packs,base}; mkdir -p build/play/base
  # the two that are inside the other versions (Pack.BASE)
  cp "$TINYASR/models/he.tzf.gz" build/play/base/; cp "$TINYASR/models/en-ru-uk.tzf.gz" build/play/base/en.tzf.gz
  for f in build/play/base/*; do grep -q "$(sha256sum "$f" | cut -c-64)" src/dev/mordechai/kolmus/Pack.java || { echo "Pack.BASE is not of $f"; exit 1; }; done
  for d in base languages; do python3 play/packs.py build/play/$d build/play/packs $FRAMEWORK; done
  rm -f build/Kolmus.aab; java -jar "$BUNDLETOOL" build-bundle --modules="build/play.zip,$(echo build/play/packs/*.zip | tr ' ' ,)" --output=build/Kolmus.aab
  KEYPASS="$KEYPASS" jarsigner -keystore "$KEYSTORE" -storepass:env KEYPASS build/Kolmus.aab "$(keytool -list -keystore "$KEYSTORE" -storepass:env KEYPASS | sed -n 's/^\([^,]*\),.*PrivateKeyEntry.*/\1/p' | head -1)"
  ls -la build/Kolmus.aab; exit 0
fi
[ -z "${FDROID:-}" ] || find build/apk/root -exec touch -d '1980-01-01' {} +   # the zip keeps the times
(cd build/apk/root && zip -q -r -D -X ../base.apk classes.dex lib)
zipalign -f -p 4 build/apk/base.apk build/apk/aligned.apk
if [ -n "${FDROID:-}" ]; then mv build/apk/aligned.apk build/Kolmus-unsigned.apk; ls -la build/Kolmus-unsigned.apk; exit 0; fi
KEYPASS="$KEYPASS" apksigner sign --ks "$KEYSTORE" --ks-pass env:KEYPASS --min-sdk-version 30 --out build/Kolmus.apk build/apk/aligned.apk
apksigner verify --min-sdk-version 30 -v build/Kolmus.apk | head -5; ls -la build/Kolmus.apk build/native/libkolmus.so
