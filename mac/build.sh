#!/bin/bash
# Builds Kolmus.app and Kolmus.dmg, for both kinds of processors. On a Mac, with Rust and the command line tools
# (xcode-select --install). Fetches the engine the first time.
# SIGN (optional): a "Developer ID Application" identity. Without it the app is signed ad hoc, and macOS asks its user to
# approve it by hand.
set -euo pipefail
cd "$(dirname "$0")"; ../engine.sh
export MACOSX_DEPLOYMENT_TARGET=12.0
rustup target add aarch64-apple-darwin x86_64-apple-darwin
for t in aarch64 x86_64; do cargo build --release --locked --target $t-apple-darwin; done
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rm -rf build; A=build/dmg/Kolmus.app/Contents; mkdir -p $A/MacOS $A/Resources
lipo -create -output $A/MacOS/kolmus target/{aarch64,x86_64}-apple-darwin/release/kolmus
sed "s/VERSION/$V/" Info.plist > $A/Info.plist
for f in ../core/lang/*.properties; do   # what macOS itself shows, in the language that it is in
  text() { sed -n "s/^$1=//p" "$f" | sed 's/"/\\"/g'; }
  L=$(basename "$f" .properties); mkdir "$A/Resources/${L/_/-}.lproj"
  printf '%s = "%s";\n' CFBundleDisplayName "$(text "app")" NSMicrophoneUsageDescription "$(text "mac.microphone.why")" > "$A/Resources/${L/_/-}.lproj/InfoPlist.strings"
done
cp kolmus.icns ../THIRD-PARTY.txt ../engine/models/{he.tzf,en-ru-uk.tzf,silero_vad.onnx,tinylid.bin}.gz $A/Resources/
codesign --force --sign "${SIGN:--}" ${SIGN:+--options runtime --timestamp} build/dmg/Kolmus.app
codesign --verify --strict --verbose=2 build/dmg/Kolmus.app
ln -s /Applications build/dmg/Applications
hdiutil create -quiet -volname Kolmus -srcfolder build/dmg -format UDZO build/Kolmus.dmg
ls -l build/Kolmus.dmg; lipo -archs $A/MacOS/kolmus
