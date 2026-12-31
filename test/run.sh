#!/bin/bash
# Runs the text rules and the recording engine on this computer, with recordings in place of the microphone.
# Needs what build.sh needs, plus: apt install libandroid-json-java ffmpeg; a rustup or apt cargo for this computer.
# CLIPS: a folder with saspeech-375.pcm, hebrew_speech_kan-383.pcm, ivrit_ai_eval_whatsapp-7.pcm (from
# github.com/ofirkris/hebrew-asr-bench, site/samples), jfk.pcm (github.com/openai/whisper, tests/jfk.flac) and mix1.pcm
# (kan-383, jfk and saspeech-375 with quarter-second gaps), all 16 kHz mono s16le: ffmpeg -i x -ac 1 -ar 16000 -f s16le x.pcm
set -euo pipefail
cd "$(dirname "$0")/.."; : "${CLIPS:?}"; TINYASR=${TINYASR:-$PWD/../tinyasr}; H=build/host; mkdir -p $H/classes
(cd "$TINYASR" && cargo build -q --release --features c-api --target-dir "$OLDPWD/$H/cargo")
JNI=$(dirname "$(find -L /usr/lib/jvm -name jni.h | head -1)"); JSON=$(dpkg -L libandroid-json-java | grep jar$ | head -1)
clang -O2 -fPIC -shared -Ijni/shim -I"$JNI" -I"$JNI/linux" -I"$TINYASR/include" jni/kolmus.c -o $H/libkolmus.so \
  -Wl,--whole-archive $H/cargo/release/libtinyasr.a -Wl,--no-whole-archive -lm -ldl -lpthread
mkdir -p build/apk/assets; cp "$TINYASR/models/he.tzf.gz" build/apk/assets/he.bin; cp "$TINYASR/models/en-ru-uk.tzf.gz" build/apk/assets/en.bin; cp "$TINYASR/models/silero_vad.onnx.gz" build/apk/assets/vad.bin
[ "$CLIPS" -ef $H ] || cp "$CLIPS"/*.pcm $H/
javac -encoding UTF-8 -cp "$JSON" -d $H/classes $(find test/fake -name '*.java') src/il/kolmus/{Native,Text,Lang,Engine}.java test/*.java
for t in TextTest EngineTest; do java -Dstdout.encoding=UTF-8 -Djava.library.path=$H -cp $H/classes:"$JSON" il.kolmus.$t; done
