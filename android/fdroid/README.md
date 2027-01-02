# קולמוס ב-F-Droid

החנות בונה את האפליקציה בעצמה מהקוד שב-GitHub, לפי מתכון שנמצא אצלה. הטיוטה שלו כאן: [`dev.mordechai.kolmus.yml`](dev.mordechai.kolmus.yml). התיאורים, האייקון ו"מה חדש" נלקחים מ-`fastlane/metadata/android` שבשורש הריפו.

הגרסה נבנית עם `FDROID=1 ./build.sh`: בלי הרשאת אינטרנט, ולכן בלי בדיקת גרסאות, ובלי חתימה.

## לפני ההגשה

- **חצי שנה של פיתוח פתוח**: [מדיניות הקבלה](https://f-droid.org/docs/Inclusion_Policy/) מצפה לזה, אלא אם יש כבר משתמשים, או שהמפתח מתחזק שם אפליקציה אחרת. הריפו נפתח ב-31.12.2026, אז כדאי לצרף להגשה ראיה למשתמשים, או לחכות.
- **קוד שנכתב עם AI**: בסוף 2026 לא נמצא כלל שאוסר אפליקציות כאלה. יש [דיון פתוח](https://gitlab.com/fdroid/admin/-/issues/641) על סימון שלהן, ו[הצעה נפרדת](https://gitlab.com/fdroid/admin/-/issues/699) על תרומות לקוד של F-Droid עצמו. בטקסט ההגשה זה כתוב בגלוי.
- **צילומי מסך** מהטלפון: להוסיף ל-`fastlane/metadata/android/iw-IL/images/phoneScreenshots/`, בשמות `1.png`, `2.png`.
- **הקובץ החתום** `Kolmus-fdroid.apk` חייב להיות בדף השחרור, אחרת הבנייה אצלם נכשלת. ל-1.8 מכינים אותו מיד אחרי השחרור, לפי הסעיף הבא.

המתכון נוסה ב-1.1.2027 על 1.6, עם הכלים של F-Droid (`fdroid lint`, `fdroid build`) ובסביבה שלהם: הבדיקות עברו, ושתי בניות נפרדות נתנו את אותו קובץ. גם ההשוואה שלהם לקובץ החתום עברה. בטלפון הגרסה הזאת עוד לא נוסתה. ב-1.8 השתנו במתכון שם החבילה, מספרי הגרסה וה-commit.

## חתימה

אנדרואיד מתקין גרסה מעל גרסה רק אם שתיהן נחתמו באותו מפתח. כדי שגרסת F-Droid תתקין מעל זו מ-GitHub, המתכון מפנה (`Binaries`) לקובץ `Kolmus-fdroid.apk` שבדף השחרור, חתום במפתח של קולמוס. החנות בונה בעצמה, משווה, ואם הכול זהה היא מפיצה את הקובץ החתום.

**המחיר**: צריך להעלות קובץ כזה בכל גרסה, אחרת היא לא תתפרסם ב-F-Droid. כדי לוותר על זה מוחקים מהמתכון את `Binaries` ואת `AllowedAPKSigningKeys`, ואז החנות חותמת במפתח שלה, ומי שהתקין מ-GitHub יצטרך להסיר קודם. מחליטים לפני הפרסום הראשון, כי אחריו החלפת מפתח מחייבת את כל המשתמשים להתקין מחדש.

GitHub מכין את הקובץ: Actions, ואז fdroid, ואז Run workflow מהענף `master`, עם התגית של השחרור (`android-v1.8`) בשדה `tag`. הוא בונה פעמיים, משווה, חותם ומצרף לשחרור. בכל שינוי באפליקציה הוא גם בודק, בלי לחתום, שהבנייה עדיין יוצאת זהה.

אפשר גם ביד. הבנייה חייבת לרוץ בסביבה של F-Droid, כי כלים בגרסה אחרת נותנים קובץ אחר. במחשב עם Docker:

```bash
docker run --rm -it -u root -v "$PWD:/out" --entrypoint /bin/bash registry.gitlab.com/fdroid/fdroidserver:buildserver-trixie
# inside:
. /etc/profile; export ANDROID_HOME=/opt/android-sdk
apt-get update && apt-get install -y --no-install-recommends aapt android-framework-res cargo clang lld rust-src rustc zip zipalign
sdkmanager 'build-tools;30.0.3' 'platforms;android-23'
git clone --branch android-v1.8 https://github.com/motcke/kolmus /tmp/kolmus
FDROID=1 /tmp/kolmus/android/build.sh && cp /tmp/kolmus/android/build/Kolmus-unsigned.apk /out/
```

ואז חותמים באובונטו 24.04, ומעלים. בלי חתימת v1, כי איתה ההשוואה נכשלת. גם `apksigner` מגרסה 35 ומעלה [לא מתאים](https://f-droid.org/docs/Reproducible_Builds/):

```bash
apksigner sign --ks kolmus-release.p12 --v1-signing-enabled false --out Kolmus-fdroid.apk Kolmus-unsigned.apk
gh release upload android-v1.8 Kolmus-fdroid.apk
```

## ההגשה

ב-2.1.2027 הוקמו בחשבון `motcke` ב-GitLab ה-[Fork](https://gitlab.com/motcke/fdroiddata) והענף `dev.mordechai.kolmus`, ובו המתכון. ה-pipeline שלהם רץ בלי אימות נוסף של החשבון, והבנייה עברה על `71ca9a5`. הוא עדיין אדום, כי ההורדה של הקובץ החתום של 1.8 ובדיקת הגרסאות מחכות לשחרור.

אחרי ש-1.8 משוחררת ו-`Kolmus-fdroid.apk` מצורף אליה:

1. לכתוב בשדה `commit`, כאן ובענף ב-GitLab, את הקוד המלא של השחרור: `git rev-parse 'android-v1.8^{commit}'`. שם של תגית הם לא מקבלים.
2. ב-GitLab להחליף את הקובץ דרך Replace, בהעלאה. העורך שלהם בדפדפן ב-Windows שומר סיומות CRLF, והבדיקה `fdroid rewritemeta` נכשלת.
3. לחכות שה-pipeline יהיה ירוק.
4. לפתוח Merge Request אל `fdroid/fdroiddata`, עם הטקסט שב-[`merge-request.md`](merge-request.md) ועם צילומי מסך, ולענות לבודקים. אחרי האישור הפרסום לוקח בדרך כלל יום או יומיים.

אם GitLab מבקש טלפון או כרטיס אשראי כדי להריץ את ה-pipeline, לא נותנים. F-Droid מבקשים לכתוב להם על זה ב-Merge Request, והם מפעילים אותו בעצמם.

מכאן והלאה גרסאות חדשות נמצאות לבד, לפי התגיות `android-v*`. לכל גרסה מוסיפים `changelogs/<versionCode>.txt`, עד 500 תווים.

## מה הבודקים עשויים לשאול

- **המודלים** (`scanignore: engine/models`): ארבעה קבצים מאומנים, שאי אפשר לבנות מהקוד. [TinyASR](https://github.com/dkaraush/tinyasr#license) משחרר אותם ברישיון Apache 2.0, ומפרט על מה אומנו. זיהוי הדיבור מהשקט הוא Silero VAD, ברישיון MIT. הרישיון חופשי, ולכן אין במתכון `NonFreeAssets`. ההחלטה שלהם.
- **המנוע** יורד ב-`prebuild` מ-commit קבוע. ה-wasm שלו נמחק, ולא משמש כאן.
- **ספריית התקן של Rust** נבנית מהמקור של Debian, והחבילות שהיא צריכה יורדות מ-crates.io לפי ה-`Cargo.lock` שלה.
- **מה-SDK** נלקחים רק `dx` ו-`android.jar`, כי ב-Debian 13 אין אותם.
