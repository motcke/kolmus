# Translating Kolmus

This is about the Android app. Its texts are in `android/res`:

| File | What |
|---|---|
| `values/strings.xml` | English: the source, with comments for translators. Phones in a language that is not here show it |
| `values-iw/strings.xml`, `values-ru/strings.xml`... | One file for each language, named as Android does: `iw` is Hebrew, `in` is Indonesian, `pt-rBR` is Portuguese of Brazil |
| `values/app.xml` | The name of the app, which is not translated: קולמוס in Hebrew, Kolmus everywhere else |

The translations were first written by AI. Corrections by people who speak the language are welcome.

## Rules

- `%1$s` and `%2$s` are filled in by the app. Keep them, in any order. A percent sign next to them is written `%%`.
- `*Stars*` make bold. Keep as many as in English.
- An apostrophe is written `\'`, or better `’`. A new line is `\n`.
- The names that begin with `ui_` and `pic_` are what Android itself shows. Write them exactly as a phone in that language does.
- `why_title` to `why_refuse` are the disclosure that Google Play requires. They have to say exactly what the English says: what is read, that it is not stored or sent, and the words "AccessibilityService API".
- Direction follows by itself: if `why_title` begins with a letter of a right-to-left writing, so does the whole app.

## Adding a language

1. Copy `values/strings.xml` to `values-<language>/strings.xml`, and translate all of it.
2. Draw the pictures of the guide: `python3 android/guide/pictures.py <folder> <language>` (what it needs is written at its top; a new writing may need one more font in `RANGES`). Without them the guide shows the English pictures.
3. Run `android/test/run.sh`. It checks that no text is missing, and that the `%1$s`, stars and plurals match. `GuideTest <language>` prints the pages of the guide.

## Hosted Weblate

[Hosted Weblate](https://hosted.weblate.org) lets people translate in the browser, and sends the result to GitHub. Settings of the component:

| Setting | Value |
|---|---|
| Source code repository | `https://github.com/motcke/kolmus` |
| Repository branch | `master` |
| File format | Android String Resource |
| File mask | `android/res/values-*/strings.xml` |
| Monolingual base language file | `android/res/values/strings.xml` |
| Template for new translations | empty |
| Language code style | Android style |
| Source language | English |
| Translation license | Apache License 2.0 |
| Version control system | GitHub (via Weblate GitHub app): chosen by itself when the component is made from the app, see below |

A file with an unfinished language fails the test, on purpose: a language goes in when it is complete. So have Weblate open pull requests, and not push to `master`. Weblate does not draw the pictures of the guide.

### Asking for the free plan

Checked on 1 January 2027, on [weblate.org/hosting](https://weblate.org/en/hosting/) and in [Weblate's source](https://github.com/WeblateOrg/weblate) (`billing/models.py`, `accounts/hosting.html`). The Libre plan is free, only for public projects with a free license, and has the limits of the 160k plan: 160,000 hosted strings. Kolmus has 250 texts, so 2,500 with 9 languages by Weblate's count.

1. Merge the translations into `master` first, because Weblate reads the repository.
2. Create an account at [hosted.weblate.org](https://hosted.weblate.org), best by signing in with GitHub.
3. Open [hosted.weblate.org/hosting](https://hosted.weblate.org/hosting/), and choose to set up a libre project. From then there are 14 days to finish the setup.
4. Create **one** project, public, with the address of its website (the repository's address will do), and in it a component with the settings above. For the repository choose **Connect GitHub account**, and give the Weblate app access to this repository only ([how it works](https://docs.weblate.org/en/latest/admin/code-hosting.html)).
5. On the billing page see that nothing on the list is marked as a problem, and press **Request approval for Libre hosting**. Somebody at Weblate approves it. Projects that were not approved are removed.

Problems that stay unsolved, such as a repository that Weblate cannot update, can end the free plan, after a warning.
