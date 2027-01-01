#!/bin/bash
# Fetches the recordings for the tests of the apps, public ones, into the folder given: 16 kHz mono s16le. Needs ffmpeg.
set -euo pipefail
mkdir -p "$1"; cd "$1"
get() { curl -sSfL --retry 3 -o "$1.in" "https://raw.githubusercontent.com/$2"; ffmpeg -loglevel error -y -i "$1.in" -ac 1 -ar 16000 -f s16le "$1.pcm"; rm "$1.in"; }
for c in ivrit_ai_eval_whatsapp-7 ivrit_ai_eval_whatsapp-39 hebrew_speech_kan-383 saspeech-375; do
  get $c ofirkris/hebrew-asr-bench/63dda76059820ae8a045b81725cab969ad8c4828/site/samples/$c.mp3
done
get jfk openai/whisper/86098128c0b4f24f0e2aa2994de830614b474227/tests/jfk.flac
get ru mozilla/DeepSpeech/6913ae817bc09159c64def7f130708682c197ba3/data/smoke_test/russian_sample_data/ru.wav
for l in es it pt fr de ja ko; do get $l Picovoice/leopard/9b52f9e977c9bde2018e3f22b53308842e00f97b/resources/audio_samples/test_$l.wav; done
quiet() { head -c $((32 * $1)) /dev/zero; }   # so many ms
quiet 4000 > silence.pcm
{ cat hebrew_speech_kan-383.pcm; quiet 250; cat jfk.pcm; quiet 250; cat saspeech-375.pcm; } > mix1.pcm
{ cat ru.pcm; quiet 1000; cat jfk.pcm; } > rujfk.pcm
{ cat saspeech-375.pcm; quiet 1000; cat ru.pcm; quiet 1000; cat jfk.pcm; quiet 1000; cat hebrew_speech_kan-383.pcm; } > mix3.pcm
ls -l
