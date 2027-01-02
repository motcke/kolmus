<!-- Title: New app: Kolmus
     From motcke/fdroiddata, branch dev.mordechai.kolmus, to fdroid/fdroiddata, branch master. Squash commits: on.
     Tick "All pipelines should pass" only once the pipeline of the fork is green. Add the screenshots before sending. -->

## Abstract for new app inclusion

### Please introduce the functions and usage of your app in summary, and also attach some screenshots.

Kolmus is offline dictation that works above any keyboard. A small bubble appears when a keyboard is open. Tap it and talk, and the text is written into the field while you speak. It recognises Hebrew, English, Russian and Ukrainian.

Recording and recognition happen entirely on the phone. The models are inside the app, and this version does not ask for the internet permission. An accessibility service is used to know that a keyboard is open, to show the bubble and to write into the field. The app explains this at the first launch, and the bubble does not appear until the user agrees. It does not appear in password fields.

<!-- SCREENSHOTS HERE -->

### Please elaborate why you wrote this app. Please highlight the unique functions it provides over other similar apps in F-Droid.

People like the keyboard they already have, so this is not another keyboard: it works above the one that was chosen. Hebrew and English are recognised together, in the same dictation. The recognition is [TinyASR](https://github.com/dkaraush/tinyasr) (Apache 2.0), and the whole app, models included, is under free licenses.

## Things to know before the review

* **The app does not meet the six months rule.** The repository has been public only since 31 December 2026, and I cannot claim one of the exceptions. I would be glad to know whether you are willing to review it now or prefer that I come back later.
* **AI:** much of the code was written with the help of an AI assistant (Claude).
* **Models:** `engine/models` holds trained models that cannot be rebuilt from source, so they are in `scanignore`. Those of TinyASR are under Apache 2.0, and Silero VAD is under MIT.
* **Prebuild:** the engine is fetched from a pinned commit. Its WebAssembly files are deleted and not used.

## Checklist

### Policy

* [ ] The app complies with the inclusion policy, **except for the six months in public**, see above.
* [x] The original app author has been notified (and does not oppose the inclusion). I am the author.
* [x] The upstream app source code repo contains the app metadata in a Fastlane folder structure, including `en-US`.

### Docs

* [x] The contributing guide, the templates, the Build Metadata Reference and the Quick Start Guide were followed.

### Merge Request Setup

* [x] The title follows the "New app: app name" format.
* [x] The fork is public and the branch is not protected.
* [x] No related fdroiddata or RFP issue was found.
* [x] One app in this MR.

### Metadata

* [x] The metadata is in `metadata/<applicationId>.yml`, is valid YAML and uses LF.
* [x] No summary, description, changelog or images were added here.
* [x] Releases are tagged and auto update is enabled.
* [x] There is an issue tracker, contact info and an AuthorName.
* [x] Reproducible build is enabled.
* [x] No ABI split: the app is arm64 only.
* [x] Only the latest version, and no disabled versions.
* [x] The `commit` field is the full hash.
* [x] Exact categories.

### Pipeline

* [ ] All pipelines should pass.

/label ~"New App"
