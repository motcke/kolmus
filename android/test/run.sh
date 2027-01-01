#!/bin/bash
# Runs the text rules, the translations, the setup guide, the dragging of rows and the download of languages on this computer (needs: apt install libandroid-json-java), and with CLIPS also the recording
# engine, with recordings in place of the microphone (needs what build.sh needs, and a cargo for this computer).
# CLIPS: a folder that ../clips.sh filled. The test of the languages then downloads the real files of some, 135 MB, into
# build/host/packs, and with PACKS=all every one of them, 1.3 GB.
set -euo pipefail
cd "$(dirname "$0")/.."; TINYASR=${TINYASR:-$PWD/../engine}; H=build/host; mkdir -p $H/classes $H/gen
JSON=$(dpkg -L libandroid-json-java | grep jar$ | head -1)
# the numbers of the texts, which aapt gives in the real build
(echo 'package il.kolmus; public final class R { public static final class string {'; grep -ohP '<string name="\K\w+' res/values/*.xml | awk '{ print "public static final int " $0 " = " NR ";" }'; echo '} }') > $H/gen/R.java
javac -encoding UTF-8 -cp "$JSON" -d $H/classes $(find test/fake -name '*.java') $H/gen/R.java src/il/kolmus/{Native,Text,Lang,Speech,Engine,Update,Guide,Pack,Download,Place}.java test/*.java
java -Dstdout.encoding=UTF-8 -cp $H/classes:"$JSON" il.kolmus.TextTest
java -Dstdout.encoding=UTF-8 -cp $H/classes il.kolmus.TranslationsTest
java -Dstdout.encoding=UTF-8 -cp $H/classes il.kolmus.GuideTest
java -Dstdout.encoding=UTF-8 -cp $H/classes il.kolmus.PlaceTest
java -Dstdout.encoding=UTF-8 -cp $H/classes:"$JSON" il.kolmus.PackTest
[ -n "${CLIPS:-}" ] || exit 0
(cd "$TINYASR" && cargo build -q --release --features c-api --target-dir "$OLDPWD/$H/cargo")
JNI=$(dirname "$(find -L /usr/lib/jvm -name jni.h | head -1)")
clang -O2 -fPIC -shared -Ijni/shim -I"$JNI" -I"$JNI/linux" -I"$TINYASR/include" jni/kolmus.c -o $H/libkolmus.so \
  -Wl,--whole-archive $H/cargo/release/libtinyasr.a -Wl,--no-whole-archive -lm -ldl -lpthread
mkdir -p build/apk/assets; cp "$TINYASR/models/he.tzf.gz" build/apk/assets/he.bin; cp "$TINYASR/models/en-ru-uk.tzf.gz" build/apk/assets/en.bin; cp "$TINYASR/models/silero_vad.onnx.gz" build/apk/assets/vad.bin; cp "$TINYASR/models/tinylid.bin.gz" build/apk/assets/lid.bin
[ "$CLIPS" -ef $H ] || cp "$CLIPS"/*.pcm $H/
java -Dstdout.encoding=UTF-8 -Djava.library.path=$H -cp $H/classes:"$JSON" il.kolmus.EngineTest
mkdir -p $H/packs; java -Dstdout.encoding=UTF-8 -Djava.library.path=$H -cp $H/classes:"$JSON" il.kolmus.LanguagesTest ${PACKS:-}
