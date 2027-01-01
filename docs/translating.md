# תרגום הממשק

[English](#translating-the-interface)

הטקסטים של קולמוס ל-Windows, למק וללינוקס נמצאים ב-[core/lang](../core/lang), קובץ לכל שפה, ונכנסים לתוכנה בבנייה. שפת הממשק היא שפת המערכת, או אחרת שבוחרים בהגדרות. מה שאין לו קובץ מוצג באנגלית.

זה לא קשור לשפות שמדברים בהן: אותן קובע המנוע.

## להוסיף שפה בקובץ

1. מעתיקים את `core/lang/en.properties` לקובץ עם קוד השפה: `fr.properties`, `ar.properties`, `pt_BR.properties`.
2. מתרגמים את מה שאחרי ה-`=`. בשורה `language` כותבים את שם השפה, בשפה עצמה.
   - שורות שמתחילות ב-`#` הן הערות למתרגם.
   - מה שבסוגריים מסולסלים, כמו `{name}`, נשאר כמו שהוא. אפשר להזיז אותו במשפט.
   - הסימון `\n` הוא שורה חדשה.
   - כדאי לשמור על אורך דומה לאנגלית. המקום בחלון מוגבל.
3. בודקים: `./engine.sh && cd core && cargo test ui`. הבדיקה נכשלת אם חסר טקסט, אם יש מיותר, או אם `{name}` השתנה.

אין מה לשנות בקוד. השפה מופיעה לבד בהגדרות. שפה שנכתבת מימין לשמאל צריכה להיות ברשימה `RIGHT` שב-`core/src/ui.rs`: ערבית, פרסית, אורדו, יידיש ועוד כמה כבר שם.

**טקסט חדש בקוד:** מוסיפים שורה לכל הקבצים שב-`core/lang`, וקוראים לו עם `t("key")`, או עם `fill("key", &[("name", value)])`.

## רישום ב-Hosted Weblate

ב-[Hosted Weblate](https://hosted.weblate.org) מתנדבים מתרגמים בדפדפן, והתרגומים מגיעים ל-GitHub כ-pull request.

**התוכנית החינמית** (Libre) נותנת עד 160,000 מחרוזות, כשכל טקסט נספר פעם אחת לכל שפה. לקולמוס יש כ-430 טקסטים, 250 מהם באנדרואיד. התנאים, נכון ל-1 בינואר 2027:

- פרויקט ציבורי, קוד ותרגומים ברישיון חופשי, והתרגומים באותו מאגר. מתקיים: Apache 2.0.
- כתובת אתר לפרויקט, ואזכור של Weblate ב-README.
- **פיתוח פעיל של שלושה חודשים לפחות**, וכמות סבירה של תרומות. המאגר נפתח ב-31 בדצמבר 2026, ולכן כדאי להגיש מסוף מרץ 2027.
- מרגע ההתחלה יש 14 יום להגדיר את הפרויקט ולבקש אישור. פרויקט שלא אושר נמחק.

**הצעדים:**

1. מוודאים שהתרגומים כבר נמצאים ב-`master`.
2. נרשמים ב-[hosted.weblate.org](https://hosted.weblate.org), הכי פשוט עם חשבון GitHub.
3. פותחים את [hosted.weblate.org/hosting](https://hosted.weblate.org/hosting/) ולוחצים Get started.
4. יוצרים פרויקט: שם `Kolmus`, אתר `https://github.com/motcke/kolmus`, גישה Public.
5. לוחצים Connect GitHub account, מתקינים את Hosted Weblate app, ונותנים לה גישה רק למאגר `motcke/kolmus`.
6. מייבאים ממנו רכיב (component) וממלאים:

   | שדה | ערך |
   |---|---|
   | Component name | `Windows and Mac` |
   | Repository branch | `master` |
   | Source language | English |
   | File format | Java Properties, בקידוד UTF-8 |
   | File mask | `core/lang/*.properties` |
   | Monolingual base language file | `core/lang/en.properties` |
   | Edit base file | כבוי |
   | Template for new translations | ריק |
   | Adding new translation | Create new language file |
   | Translation license | Apache License 2.0 |
   | Translation flags | `placeholders:r"\{\w+\}", ignore-java-format` |

   שפת המקור היא אנגלית, כי רוב המתנדבים לא קוראים עברית. השדה האחרון בודק שהסוגריים נשארו, ומכבה בדיקה של Java שלא מתאימה כאן.
7. מוסיפים ל-README משפט עם קישור לפרויקט ב-Weblate.
8. בדף Billing של Weblate עוברים על הרשימה, ולוחצים Request approval for Libre hosting.

**אחר כך:** ממזגים pull request של Weblate. גם שפה חלקית עוברת, ומה שחסר בה מופיע באנגלית. עברית ואנגלית חייבות להיות מלאות, אחרת הבדיקות נכשלות. תרגום מגיע למשתמשים בגרסה הבאה.

## אנדרואיד

הממשק באנדרואיד כבר בתשע שפות, בקבצים משלו: `android/res/values*/strings.xml`. הקובץ באנגלית הוא המקור, עם הערות למתרגמים. התרגומים נכתבו קודם ב-AI, ותיקונים של דוברי השפה יתקבלו בשמחה.

כדי להוסיף שפה:

1. מעתיקים את `values/strings.xml` אל `values-<שפה>/strings.xml`, ומתרגמים את כולו.
2. מציירים את תמונות המדריך: `python3 android/guide/pictures.py <folder> <language>`.
3. בודקים עם `android/test/run.sh`. כאן, שלא כמו ב-Windows ובמק, שפה חלקית נכשלת.

הכללים המלאים וההגדרות לרכיב השני ב-Weblate נמצאים [בחלק באנגלית](#android).

---

# Translating the interface

The texts of Kolmus for Windows, Mac and Linux are in [core/lang](../core/lang), a file for each language, and are built into the program. The interface is in the system's language, or in another that is chosen in the settings. A language that has no file gets English.

This has nothing to do with the languages that are spoken: those depend on the engine.

## Adding a language by file

1. Copy `core/lang/en.properties` to a file named by the code of the language: `fr.properties`, `ar.properties`, `pt_BR.properties`.
2. Translate what comes after each `=`. In the line `language`, write the name of the language in the language itself.
   - Lines that start with `#` are notes for translators.
   - What is in braces, such as `{name}`, stays as it is. It may move within the sentence.
   - `\n` is a new line.
   - Keep to about the length of the English. There is little room in the window.
3. Check: `./engine.sh && cd core && cargo test ui`. It fails when a text is missing, when there is one too many, or when a `{name}` was changed.

Nothing changes in the code, and the language shows up in the settings by itself. One that is written from right to left has to be in the list `RIGHT` in `core/src/ui.rs`. Arabic, Persian, Urdu, Yiddish and a few others are there.

**A new text in the code:** add a line to every file in `core/lang`, and use it with `t("key")`, or with `fill("key", &[("name", value)])`.

## Registering on Hosted Weblate

On [Hosted Weblate](https://hosted.weblate.org) volunteers translate in the browser, and the translations come to GitHub as a pull request.

**The free plan** (Libre) has room for 160,000 strings, where each text counts once for every language. Kolmus has about 430 texts, 250 of them on Android. The conditions, as of 1 January 2027:

- A public project, with code and translations under a libre license, in the same repository. This is so: Apache 2.0.
- A website for the project, and a mention of Weblate in the README.
- **At least three months of active development**, and a reasonable number of contributions. The repository began on 31 December 2026, so it is better to apply from the end of March 2027.
- Once started, there are 14 days to set the project up and ask for approval. Projects that are not approved are removed.

**The steps:**

1. Make sure that the translations are already in `master`.
2. Sign up on [hosted.weblate.org](https://hosted.weblate.org). A GitHub account is the simplest way.
3. Open [hosted.weblate.org/hosting](https://hosted.weblate.org/hosting/) and press Get started.
4. Create a project: name `Kolmus`, website `https://github.com/motcke/kolmus`, access Public.
5. Press Connect GitHub account, install the Hosted Weblate app, and give it only the repository `motcke/kolmus`.
6. Import a component from it, and fill in:

   | Field | Value |
   |---|---|
   | Component name | `Windows and Mac` |
   | Repository branch | `master` |
   | Source language | English |
   | File format | Java Properties, encoded in UTF-8 |
   | File mask | `core/lang/*.properties` |
   | Monolingual base language file | `core/lang/en.properties` |
   | Edit base file | off |
   | Template for new translations | empty |
   | Adding new translation | Create new language file |
   | Translation license | Apache License 2.0 |
   | Translation flags | `placeholders:r"\{\w+\}", ignore-java-format` |

   The source is English since most volunteers do not read Hebrew. The last field checks that the braces stay, and turns off a check for Java that does not fit here.
7. Add a sentence to the README, with a link to the project on Weblate.
8. On Weblate's Billing page, go over the list and press Request approval for Libre hosting.

**From then on:** merge Weblate's pull request. A partial language passes too, and what it lacks shows in English. Hebrew and English must be whole, or the tests fail. Translations reach users with the next version.

## Android

The interface on Android is in nine languages, in files of its own, in `android/res`:

| File | What |
|---|---|
| `values/strings.xml` | English: the source, with comments for translators. Phones in a language that is not here show it |
| `values-iw/strings.xml`, `values-ru/strings.xml`... | One file for each language, named as Android does: `iw` is Hebrew, `in` is Indonesian, `pt-rBR` is Portuguese of Brazil |
| `values/app.xml` | The name of the app, which is not translated: קולמוס in Hebrew, Kolmus everywhere else |

The translations were first written by AI. Corrections by people who speak the language are welcome.

**Rules:**

- `%1$s` and `%2$s` are filled in by the app. Keep them, in any order. A percent sign next to them is written `%%`.
- `*Stars*` make bold. Keep as many as in English.
- An apostrophe is written `\'`, or better `’`. A new line is `\n`.
- The names that begin with `ui_` and `pic_` are what Android itself shows. Write them exactly as a phone in that language does.
- `why_title` to `why_refuse` are the disclosure that Google Play requires. They have to say exactly what the English says: what is read, that it is not stored or sent, and the words "AccessibilityService API".
- Direction follows by itself: if `why_title` begins with a letter of a right-to-left writing, so does the whole app.

**Adding a language:**

1. Copy `values/strings.xml` to `values-<language>/strings.xml`, and translate all of it.
2. Draw the pictures of the guide: `python3 android/guide/pictures.py <folder> <language>` (what it needs is written at its top; a new writing may need one more font in `RANGES`). Without them the guide shows the English pictures.
3. Run `android/test/run.sh`. It checks that no text is missing, and that the `%1$s`, stars and plurals match. `GuideTest <language>` prints the pages of the guide.

**On Weblate** it is a second component of the same project:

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

Here, unlike on Windows and Mac, an unfinished language fails the test, on purpose: a language goes in when it is complete. So have Weblate open pull requests, and not push to `master`. Weblate does not draw the pictures of the guide.

**Sources, checked on 1 January 2027 / מקורות, נבדקו ב-1 בינואר 2027:** [plans](https://weblate.org/en/hosting/), [GitHub app](https://docs.weblate.org/en/latest/admin/code-hosting.html), [component settings](https://docs.weblate.org/en/latest/admin/projects.html), [Java properties](https://docs.weblate.org/en/latest/formats/java.html). The conditions for approval are what Weblate's own [source code](https://github.com/WeblateOrg/weblate/blob/main/weblate/templates/snippets/libre-basic.html) shows on the sign-up page.
