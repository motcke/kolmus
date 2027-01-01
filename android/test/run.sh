#!/bin/bash
# Runs the text rules and the setup guide on this computer (needs: apt install libandroid-json-java), and with CLIPS also the recording
# engine, with recordings in place of the microphone (needs what build.sh needs, and a cargo for this computer).
# CLIPS: a folder that ../clips.sh filled.
set -euo pipefail
cd "$(dirname "$0")/.."; TINYASR=${TINYASR:-$PWD/../engine}; H=build/host; mkdir -p $H/classes
JSON=$(dpkg -L libandroid-json-java | grep jar$ | head -1)
javac -encoding UTF-8 -cp "$JSON" -d $H/classes $(find test/fake -name '*.java') src/il/kolmus/{Native,Text,Lang,Speech,Engine,Update,Guide}.java test/*.java
java -Dstdout.encoding=UTF-8 -cp $H/classes:"$JSON" il.kolmus.TextTest
java -Dstdout.encoding=UTF-8 -cp $H/classes il.kolmus.GuideTest
[ -n "${CLIPS:-}" ] || exit 0
(cd "$TINYASR" && cargo build -q --release --features c-api --target-dir "$OLDPWD/$H/cargo")
JNI=$(dirname "$(find -L /usr/lib/jvm -name jni.h | head -1)")
clang -O2 -fPIC -shared -Ijni/shim -I"$JNI" -I"$JNI/linux" -I"$TINYASR/include" jni/kolmus.c -o $H/libkolmus.so \
  -Wl,--whole-archive $H/cargo/release/libtinyasr.a -Wl,--no-whole-archive -lm -ldl -lpthread
mkdir -p build/apk/assets; cp "$TINYASR/models/he.tzf.gz" build/apk/assets/he.bin; cp "$TINYASR/models/en-ru-uk.tzf.gz" build/apk/assets/en.bin; cp "$TINYASR/models/silero_vad.onnx.gz" build/apk/assets/vad.bin; cp "$TINYASR/models/tinylid.bin.gz" build/apk/assets/lid.bin
[ "$CLIPS" -ef $H ] || cp "$CLIPS"/*.pcm $H/
java -Dstdout.encoding=UTF-8 -Djava.library.path=$H -cp $H/classes:"$JSON" il.kolmus.EngineTest
