<p align="center"><img src="docs/icon.png" width="96" alt=""></p>

# Kolmus

[עברית](README.md)

Dictation in Hebrew, English, or both in one sentence, for Windows and Android. Also Russian and Ukrainian. Recording and recognition happen entirely on the device: no server, no account, no quota. The interface is in Hebrew.

| | How to dictate | Download |
|---|---|---|
| [Windows](windows/README.md) 10 and 11 | Hold Ctrl+Win and talk. The text is typed where the cursor is, and corrects itself as you go | [Kolmus.exe](https://github.com/motcke/kolmus/releases?q=windows&expanded=true) |
| [Android](android/README.md) 11 and later | Tap the bubble above the keyboard and talk | [Kolmus.apk](https://github.com/motcke/kolmus/releases?q=android&expanded=true) |

<p align="center"><img src="docs/windows-strip.png" width="420" alt="The strip at the bottom of the screen while dictating on Windows"></p>
<p align="center"><img src="docs/windows-settings.png" width="620" alt="The settings window on Windows"></p>

On Windows: Space while holding goes on without holding, and then any key ends it. Esc cancels, and deletes what was written.

## Privacy

- **Sound and text never leave the device.** The model is inside the app.
- **The internet** is only used to look for a newer version, once a day, from GitHub. It is off until you allow it, and sends nothing about you.
- **On Windows** the app listens to the keyboard for its shortcut, and to know that the cursor may have moved. It keeps no keys.
- **On Android** the accessibility permission is used to know that a keyboard is open, to show the bubble, and to write in the field. The bubble does not appear in password fields.
- **The last 20 dictations** are kept on the device as plain text, so that they can be copied again. This can be turned off.

## Known limits

- When Hebrew turns to English with hardly a pause, the engine sometimes loses the first English words.
- A pause in the middle of a sentence may become a full stop.
- Detection among many languages makes more mistakes. It is better to choose only the ones you speak.

## Building

**Windows:** with [Rust](https://rustup.rs) and Git, in Git Bash: `./engine.sh && cd windows && cargo build --release`.

**Android:** on Ubuntu 24.04 or WSL, without the Android SDK. The packages and the command are at the top of [android/build.sh](android/build.sh). You need a signing key of your own.

The code comments are in English. The rules for languages, cleaning and the dictionary are written twice, in Java and in Rust, so a change in one belongs in the other: `Lang`, `Text`, `Speech`, `Update`. Issues and pull requests are welcome.

## License

[Apache 2.0](LICENSE). The engine and models are Telegram's [TinyASR](https://github.com/dkaraush/tinyasr) (Apache 2.0) and [Silero VAD](https://github.com/snakers4/silero-vad) (MIT). The rest is in [THIRD-PARTY.txt](THIRD-PARTY.txt). This project is not affiliated with Telegram.
