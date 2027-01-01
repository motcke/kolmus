<p align="center"><img src="docs/icon.png" width="96" alt=""></p>

# Kolmus

[עברית](README.md)

Dictation in Hebrew, English, or both in one sentence, for Windows, Mac and Android. Also Russian and Ukrainian, and on Android about 70 more languages to download. Recording and recognition happen entirely on the device: no server, no account, no quota. The interface is in Hebrew.

| | How to dictate | Download |
|---|---|---|
| [Windows](windows/README.md) 10 and 11 | Hold Ctrl+Win and talk. The text is typed where the cursor is, and corrects itself as you go | [Kolmus.exe](https://github.com/motcke/kolmus/releases?q=windows&expanded=true) |
| [Mac](mac/README.md) with macOS 12 or later | Hold Control+Command and talk. The text is typed where the cursor is, and corrects itself as you go | [Kolmus.dmg](https://github.com/motcke/kolmus/releases?q=mac&expanded=true) |
| [Android](android/README.md) 11 and later | Tap the bubble above the keyboard and talk | [Kolmus.apk](https://github.com/motcke/kolmus/releases?q=android&expanded=true) |

<p align="center"><img src="docs/windows-strip.png" width="420" alt="The strip at the bottom of the screen while dictating on Windows"></p>
<p align="center"><img src="docs/windows-settings.png" width="620" alt="The settings window on Windows"></p>
<p align="center"><img src="docs/mac-settings.png" width="620" alt="The settings window on a Mac"></p>

On Windows and Mac: Space while holding goes on without holding, and then any key ends it. Esc cancels, and deletes what was written. The microphone is the one the system is set to, or another that you choose and try in the settings.

**First launch on a Mac:** drag Kolmus from the DMG to Applications and open it from there. It is not signed with an Apple developer account, so macOS blocks it: go to System Settings, Privacy & Security, scroll down and click Open Anyway. Kolmus then shows what else to allow, Accessibility (for the shortcut and for typing) and the microphone. After an update, remove Kolmus from the Accessibility list and allow it again.

## Privacy

- **Sound and text never leave the device.** The model is on the device.
- **The internet** is used to look for a newer version, once a day, from GitHub. It is off until you allow it. On Android it is also used to download another language from GitHub, only when you ask for it. There is no other use, and nothing about you is sent.
- **On Windows and Mac** the app listens to the keyboard for its shortcut, and to know that the cursor may have moved. It keeps no keys.
- **On Android** the accessibility permission is used to know that a keyboard is open, to show the bubble, and to write in the field. The bubble does not appear in password fields.
- **The last 20 dictations** are kept on the device as plain text, so that they can be copied again. This can be turned off.

## Known limits

- When Hebrew turns to English with hardly a pause, the engine sometimes loses the first English words.
- A pause in the middle of a sentence may become a full stop.
- Detection among many languages makes more mistakes. It is better to choose only the ones you speak.

## Building

**Windows:** with [Rust](https://rustup.rs) and Git, in Git Bash: `./engine.sh && cd windows && cargo build --release`.

**Mac:** with Rust and the command line tools (`xcode-select --install`): `mac/build.sh`. The result is `mac/build/Kolmus.dmg`.

**Android:** on Ubuntu 24.04 or WSL, without the Android SDK. The packages and the command are at the top of [android/build.sh](android/build.sh). You need a signing key of your own.

The code comments are in English. The rules for languages, cleaning and the dictionary are written twice, in Java (`android`) and in Rust (`core`, shared by Windows and Mac), so a change in one belongs in the other: `Lang`, `Text`, `Speech`, `Update`. Issues and pull requests are welcome.

## License

[Apache 2.0](LICENSE). The engine and models are Telegram's [TinyASR](https://github.com/dkaraush/tinyasr) (Apache 2.0) and [Silero VAD](https://github.com/snakers4/silero-vad) (MIT). The rest is in [THIRD-PARTY.txt](THIRD-PARTY.txt). This project is not affiliated with Telegram.
