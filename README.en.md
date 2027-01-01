<p align="center"><a href="https://kolmus.mordechai.dev/en/"><img src="docs/try-en.png" width="760" alt="Say it, and it’s written. Try it now, in your browser"></a></p>

# Kolmus

[עברית](README.md) · [Website](https://kolmus.mordechai.dev/en/)

Dictation in Hebrew, English, or both in one sentence, for Android, Windows, Mac and Linux. Also Russian and Ukrainian, and about 70 more languages to download (from version 1.5 on Android, 1.3 on Windows and 1.2 on Mac). Everything happens on your device: no server, no account, no quota. The interface is in Hebrew; from version 1.5 on Android it is in nine languages, and from version 1.3 on Windows and 1.2 on Mac also in English.

**[Try it now, in your browser](https://kolmus.mordechai.dev/en/)**, with nothing to install and no sign-up. The model is downloaded to the browser, about 40 MB, and then you click and talk. There too, your voice is not sent anywhere.

## Download

The app itself writes right where you are writing: a message, an email or a document.

<p align="center">
<a href="https://github.com/motcke/kolmus/releases/latest/download/Kolmus.apk"><img src="docs/download-android-en.png" width="250" alt="Download for Android"></a>
<a href="https://github.com/motcke/kolmus/releases/download/windows-v1.3.2/Kolmus.exe"><img src="docs/download-windows-en.png" width="250" alt="Download for Windows"></a>
<a href="https://github.com/motcke/kolmus/releases/download/mac-v1.2.2/Kolmus.dmg"><img src="docs/download-mac-en.png" width="250" alt="Download for Mac"></a>
</p>

<p align="center">For Linux: <a href="https://github.com/motcke/kolmus/releases/download/linux-v1.0.0/kolmus-amd64.deb">download for Ubuntu, Debian and Mint</a>, or <a href="https://github.com/motcke/kolmus/releases/download/linux-v1.0.0/kolmus-x86_64.rpm">download for Fedora</a></p>

<p align="center">A click downloads the file right away. There is no version for iPhone, but you can try it <a href="https://kolmus.mordechai.dev/en/">in the browser</a>.</p>

## After the download

Kolmus does not come from a store, so your device warns or blocks at first. That happens to any such app, and this is how to get past it. If you download [from the website](https://kolmus.mordechai.dev/en/), the same steps open there by themselves after the download.

<details>
<summary><b>On Android</b></summary>

1. Open the downloaded `Kolmus.apk`, and let the browser install apps if the phone asks.
2. On a Samsung phone, if Auto Blocker stops the installation: turn it off in the settings, under Security and privacy, and turn it on again after installing.
3. If Google Play Protect warns: tap More details, and then Install anyway. If there is no such choice, turn off scanning in the Play Store (profile picture, Play Protect, the gear), install, and turn it on again right after.
4. Open Kolmus and do what the screen says. In the accessibility list, tap Kolmus even if it is grey: without that tap, the three dots of the next step will not appear. Android will probably block the first try. Close the message:<br><img src="docs/android-1-en.png" width="300" alt="The message: App was denied access, with the Close button">
5. Open the app info of Kolmus, tap the three dots at the top, and choose Allow restricted settings. Then turn it on in Accessibility again:<br><img src="docs/android-2-en.png" width="300" alt="App info: the three dots, and then Allow restricted settings">

</details>

<details>
<summary><b>On Windows</b></summary>

`Kolmus.exe` is the app itself, with no installer. Put it in a folder where it can stay, and open it.

1. When the blue screen appears, click More info:<br><img src="docs/windows-1-en.png" width="400" alt="Windows protected your PC, with the More info link">
2. Click Run anyway:<br><img src="docs/windows-2-en.png" width="400" alt="The Run anyway button">

Kolmus then sits by the clock. If the browser itself says that the file is not commonly downloaded, choose to keep it.

</details>

<details>
<summary><b>On a Mac</b></summary>

1. Open `Kolmus.dmg`, drag Kolmus to Applications, and open it from there.
2. The Mac will block it. Click Done, not Move to Trash:<br><img src="docs/mac-1-en.png" width="260" alt="Kolmus Not Opened, with the Done button">
3. Open System Settings, Privacy & Security, scroll down, and click Open Anyway:<br><img src="docs/mac-2-en.png" width="400" alt="Privacy & Security, with the Open Anyway button">
4. Confirm with the Mac's password. Kolmus opens and shows what else to allow: Accessibility (for the shortcut and for typing) and the microphone.

Every new version needs this again, and in Accessibility Kolmus has to be removed from the list and allowed anew.

</details>

<details>
<summary><b>On Linux</b></summary>

1. Open a terminal in the folder of your downloads, and install. On Ubuntu, Debian and Mint: `sudo apt install ./kolmus-amd64.deb`. On Fedora: `sudo dnf install ./kolmus-x86_64.rpm`.
2. Open Kolmus from the list of apps.

The packages for ARM computers are in [Releases](https://github.com/motcke/kolmus/releases?q=linux&expanded=true). On Wayland, only the group `input` may read the keyboard. The package gives that group to one small program, `kolmus-keys`, and not to you or to Kolmus itself. It tells Kolmus only when to start and when to stop, and never which key was pressed.

</details>

## How to dictate

| Where | How |
|---|---|
| [Android](android/README.md) 11 and later | Tap the bubble above the keyboard and talk |
| [Windows](windows/README.md) 10 and 11 | Hold Ctrl+Win and talk. The text is typed where the cursor is, and corrects itself as you go |
| [Mac](mac/README.md) with macOS 12 or later | Hold Control+Command and talk. The text is typed where the cursor is, and corrects itself as you go |
| [Linux](linux/README.md), X11 or Wayland | Hold Ctrl+Super and talk, in the same way. On KDE with Wayland the text goes in at the end |

On a computer, Kolmus starts by itself at every login and runs in the background, without opening a window. You can turn that off in the settings.

<p align="center"><img src="docs/windows-strip.png" width="420" alt="The strip at the bottom of the screen while dictating on Windows"></p>
<p align="center"><img src="docs/windows-settings-en.png" width="620" alt="The settings window on Windows"></p>
<p align="center"><img src="docs/mac-settings-en.png" width="620" alt="The settings window on a Mac"></p>

On Windows, Mac and Linux: Space while holding goes on without holding, and then any key ends it. Esc cancels, and deletes what was written. The microphone is the one the system is set to, or another that you choose and try in the settings.

## Privacy

- **Sound and text never leave the device.** The model is on the device. You can check it yourself [on the website](https://kolmus.mordechai.dev/en/): once the model is in the browser, go offline, and the words keep being written.
- **The internet** is used to look for a newer version, once a day, from GitHub. It is off until you allow it. It is also used to download another language from GitHub, only when you ask for it. There is no other use, and nothing about you is sent.
- **On Windows, Mac and Linux** the app listens to the keyboard for its shortcut, and to know that the cursor may have moved. It keeps no keys.
- **On Android** the accessibility permission is used to know that a keyboard is open, to show the bubble, and to write in the field. The bubble does not appear in password fields.
- **The last 20 dictations** are kept on the device as plain text, so that they can be copied again. This can be turned off.

## Known limits

To find out how it does with your own voice, [try it in the browser](https://kolmus.mordechai.dev/en/) before you download. It is the same model for Hebrew and English.

- When Hebrew turns to English with hardly a pause, the engine sometimes loses the first English words.
- A pause in the middle of a sentence may become a full stop.
- Detection among many languages makes more mistakes. It is better to choose only the ones you speak.
- One dictation lasts up to 15 minutes. Then it stops, and what was said is written.

## Building

**Windows:** with [Rust](https://rustup.rs) and Git, in Git Bash: `./engine.sh && cd windows && cargo build --release`.

**Mac:** with Rust and the command line tools (`xcode-select --install`): `mac/build.sh`. The result is `mac/build/Kolmus.dmg`.

**Android:** on Ubuntu 24.04 or WSL, without the Android SDK. The packages and the command are at the top of [android/build.sh](android/build.sh). You need a signing key of your own.

[The website](https://kolmus.mordechai.dev/en/), with the demo that runs in the browser (`site/try`), is in the folder `site`. The code comments are in English. The rules for languages, cleaning and the dictionary are written twice, in Java (`android`) and in Rust (`core`, shared by Windows, Mac and Linux), so a change in one belongs in the other: `Lang`, `Text`, `Speech`, `Update`. Issues and pull requests are welcome, and so are [translations of the interface](docs/translating.md#translating-the-interface).

## License

[Apache 2.0](LICENSE). The engine and models are Telegram's [TinyASR](https://github.com/dkaraush/tinyasr) (Apache 2.0) and [Silero VAD](https://github.com/snakers4/silero-vad) (MIT). The rest is in [THIRD-PARTY.txt](THIRD-PARTY.txt). This project is not affiliated with Telegram.
