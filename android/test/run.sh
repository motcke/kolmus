#!/bin/bash
# Runs the text rules, the translations, the setup guide, the dragging of rows, the choice of a microphone and the download of languages, from GitHub and from Google Play, on this computer (needs: apt install libandroid-json-java libandroid-23-java unzip), and with CLIPS also the recording
# engine, with recordings in place of the microphone (needs what build.sh needs, and a cargo for this computer).
# CLIPS: a folder that ../clips.sh filled. The test of the languages then downloads the real files of some, 135 MB, into
# build/host/packs, and with PACKS=all every one of them, 1.3 GB.
set -euo pipefail
cd "$(dirname "$0")/.."; TINYASR=${TINYASR:-$PWD/../engine}; H=build/host; mkdir -p $H/classes $H/gen
JSON=$(dpkg -L libandroid-json-java | grep jar$ | head -1)
# the numbers of the texts, which aapt gives in the real build
(echo 'package dev.mordechai.kolmus; public final class R { public static final class string {'; grep -ohP '<string name="\K\w+' res/values/*.xml | awk '{ print "public static final int " $0 " = " NR ";" }'; echo '} }') > $H/gen/R.java
javac -encoding UTF-8 -cp "$JSON" -d $H/classes $(find test/fake -name '*.java') $H/gen/R.java src/dev/mordechai/kolmus/{Native,Text,Lang,Speech,Engine,Update,Guide,Pack,Download,Place,Mic}.java src-web/dev/mordechai/kolmus/Inside.java test/*.java
java -Dstdout.encoding=UTF-8 -cp $H/classes:"$JSON" dev.mordechai.kolmus.TextTest
java -Dstdout.encoding=UTF-8 -cp $H/classes dev.mordechai.kolmus.TranslationsTest
java -Dstdout.encoding=UTF-8 -cp $H/classes dev.mordechai.kolmus.GuideTest
java -Dstdout.encoding=UTF-8 -cp $H/classes dev.mordechai.kolmus.PlaceTest
for sdk in 30 35; do java -Dsdk=$sdk -Dstdout.encoding=UTF-8 -cp $H/classes dev.mordechai.kolmus.MicTest; done
java -Dstdout.encoding=UTF-8 -cp $H/classes:"$JSON" dev.mordechai.kolmus.PackTest
# the same download, from Google Play: its library is the real one, and the store behind it is not
play/fetch.sh lib; mkdir -p $H/play; for l in build/play/lib/*.aar; do unzip -q -o "$l" classes.jar -d "$H/play/$(basename "$l" .aar)"; done
PLAY=$(echo $H/play/*/classes.jar | tr ' ' :):$(ls /usr/lib/android-sdk/platforms/android-23/android.jar)
mkdir -p $H/stubs $H/play/classes; javac -nowarn -d $H/stubs $(find stubs/androidx -name '*.java')
javac -encoding UTF-8 -cp $H/classes:$H/stubs:"$PLAY" -d $H/play/classes src-play/dev/mordechai/kolmus/{PlayDownload,Inside}.java src/dev/mordechai/kolmus/{Pack,Lang}.java test/play/*.java
java -Dstdout.encoding=UTF-8 -cp $H/play/classes:$H/classes:$H/stubs:"$PLAY" dev.mordechai.kolmus.PlayTest
[ -n "${CLIPS:-}" ] || exit 0
(cd "$TINYASR" && cargo build -q --release --features c-api --target-dir "$OLDPWD/$H/cargo")
JNI=$(dirname "$(find -L /usr/lib/jvm -name jni.h | head -1)")
clang -O2 -fPIC -shared -Ijni/shim -I"$JNI" -I"$JNI/linux" -I"$TINYASR/include" jni/kolmus.c -o $H/libkolmus.so \
  -Wl,--whole-archive $H/cargo/release/libtinyasr.a -Wl,--no-whole-archive -lm -ldl -lpthread
mkdir -p build/apk/assets; cp "$TINYASR/models/he.tzf.gz" build/apk/assets/he.bin; cp "$TINYASR/models/en-ru-uk.tzf.gz" build/apk/assets/en.bin; cp "$TINYASR/models/silero_vad.onnx.gz" build/apk/assets/vad.bin; cp "$TINYASR/models/tinylid.bin.gz" build/apk/assets/lid.bin
[ "$CLIPS" -ef $H ] || cp "$CLIPS"/*.pcm $H/
java -Dstdout.encoding=UTF-8 -Djava.library.path=$H -cp $H/classes:"$JSON" dev.mordechai.kolmus.EngineTest
mkdir -p $H/packs; java -Dstdout.encoding=UTF-8 -Djava.library.path=$H -cp $H/classes:"$JSON" dev.mordechai.kolmus.LanguagesTest ${PACKS:-}
