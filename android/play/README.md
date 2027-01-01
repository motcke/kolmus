# קולמוס ב-Google Play

מעלים לחנות את `Kolmus-google-play.aab`: אותו קוד כמו ב-GitHub, בלי הרשאת האינטרנט ובלי בדיקת גרסאות. אין בה אף שפה בפנים, גם לא עברית ואנגלית. בפתיחה הראשונה בוחרים באילו שפות מדברים, ו-Google Play מורידה רק אותן, מתוך חבילות שנמצאות בקובץ הזה. לכן הקובץ שוקל בערך 1.3 ג'יגה, אבל ההורדה הראשונה מהחנות היא כ-7 מגה. כל שפה מוסיפה 30 עד 40 מגה. הטקסטים כאן מוכנים להדבקה. מה שבסוגריים מרובעים `[...]` רק אתה יודע.

חשבון פרטי שנפתח אחרי 13 בנובמבר 2023 חייב קודם בדיקה סגורה: לפחות 12 בודקים שרשומים 14 ימים ברצף.

## מה עושים, לפי הסדר

### לפני שמתחילים

לוודא שבגרסה שמעלים:

- יש קישור ל"מדיניות הפרטיות" במסך הראשי. Google דורשת אותו גם בתוך האפליקציה.
- מסך ההסכמה מופיע באנגלית בטלפון שמוגדר באנגלית, כי הבודק של Google כנראה לא קורא עברית.
- מספר הגרסה (`versionCode`) הוא 13 (גרסה 1.7) לפחות. ב-1.6 הודעות הבועה לא נראות בהתקנה חדשה מאנדרואיד 13, ובגרסאות שלפניה אין הורדת שפות מהחנות.
- הקובץ [docs/privacy.md](../../docs/privacy.md) נמצא ב-`master` ומזכיר את Google Play.

### פעם אחת

1. **חשבון:** ב-[Play Console](https://play.google.com/console) משלימים את האימותים שבדף הבית, כולל אימות טלפון דרך אפליקציית Play Console. השם החוקי, המדינה והמייל יופיעו בחנות לכולם. אם לא הצהרת עדיין על Trader status, זה חובה עד 1 בפברואר 2027. אפליקציה חינמית בלי פרסומות ובלי מטרה עסקית היא בדרך כלל non-trader, אבל ההחלטה שלך.
2. **אפליקציה חדשה:** לוחצים Create app. ממלאים שם מ[הטקסטים](#דף-החנות), חבילה `il.kolmus`, שפה Hebrew, סוג App, ומחיר Free.
3. **בעלות על השם:** החבילה `il.kolmus` כבר מותקנת בטלפונים, ולכן Google תבקש הוכחה. בוחרים Add key, ואז את המפתח שמתחיל ב-`F8:BC:C0:1C`. היא נותנת קטע טקסט, שמכניסים ל-APK וחותמים במפתח הרגיל, [בפקודות שכאן](#הוכחת-בעלות). ה-APK הזה משמש רק להוכחה. אם המפתח לא ברשימה, מגישים בקשה עם ההסבר [שכאן](#בקשה-לשם-החבילה).
4. **מפתח החתימה, לפני שמישהו מתקין:** נכנסים אל Play app signing, בוחרים Change key, ומעלים עותק של המפתח הקיים לפי ההוראות שם. לפני כן בודקים אותו בפקודה [שכאן](#בדיקת-המפתח). בלי השלב הזה Google תיצור מפתח אחר, וגרסת החנות לא תותקן מעל זו שמ-GitHub. אחרי בדיקה פתוחה או פרסום אי אפשר להחליף.
5. **קובץ:** בסוף הריצה של [android](https://github.com/motcke/kolmus/actions/workflows/android.yml) מורידים מ-Artifacts את `Kolmus for Google Play`, ומוציאים מה-zip את `Kolmus-google-play.aab`. הקובץ גדול, וגם ההעלאה שלו ל-Console לוקחת זמן.
6. **בדיקה פנימית:** ב-Internal testing מעלים את הקובץ, מוסיפים רק את עצמך ומתקינים מהקישור. כאן גם בודקים לראשונה [הורדה של שפה](#בדיקה-של-הורדת-שפה), כי היא עובדת רק בהתקנה מהחנות. אם ה-Console מבקש כבר כאן את סרטון הנגישות, משתמשים במקום זה ב-[Internal app sharing](https://support.google.com/googleplay/android-developer/answer/9844679). שם החתימה אחרת, ולכן מסירים קודם את הגרסה הקיימת.
7. **סרטון:** מצלמים לפי [התסריט](#סרטון-ההצהרה), ומעלים ל-YouTube כ-Unlisted.
8. **הצהרות:** ב-App content ממלאים לפי [הטבלה](#הצהרות).
9. **דף החנות:** מדביקים את [הטקסטים](#דף-החנות), ומעלים את התמונות ואת [צילומי המסך](#צילומי-מסך).
10. **בדיקה סגורה:** ב-Closed testing מוסיפים את [קבוצת הבודקים](#קבוצת-הבודקים-ועמוד-הבטא) לפי הכתובת שלה, ולא רשימת מיילים. בוחרים מדינות (לפחות ישראל), מוסיפים מייל למשוב, מעלים את הגרסה ושולחים לאישור. אישור של הרשאה רגישה יכול לקחת כמה שבועות.
11. **בודקים:** אחרי האישור מעתיקים את קישור ההצטרפות לשורה `play` ב-`site/beta/links.js`, מפרסמים את האתר, ושולחים את [ההזמנה](#הזמנה-לבודקים). כדאי לגייס יותר מ-12, כי מי שיוצא לפני הזמן לא נספר. במשך 14 הימים ממלאים את [יומן המשוב](#יומן-משוב).
12. **פרסום:** כשהכפתור Apply for production נפתח ב-Dashboard, עונים לפי [התשובות](#בקשה-לפרסום). התשובה מגיעה במייל, בדרך כלל תוך שבוע. אחריה יוצרים גרסה ב-Production.

### בכל גרסה

מעלים את `versionCode` ואת `versionName` כרגיל, מורידים את `Kolmus-google-play.aab` מאותה ריצה, ומעלים אותו. חבילות השפה נמצאות בו בכל פעם מחדש. מי שכבר הוריד שפה לא מוריד אותה שוב. אם השתנה מה ששירות הנגישות קורא או עושה, מעדכנים גם את ההצהרה ואת הסרטון.

## דף החנות

קטגוריה: Tools. בכתובת המייל שמים `kolmus@mordechai.dev`, כי כולם רואים אותה. אתר: `https://kolmus.mordechai.dev`.

### בעברית

**שם** (עד 30 תווים):

```text
קולמוס: הכתבה בלי אינטרנט
```

**תיאור קצר** (עד 80):

```text
לוחצים על הבועה שמעל המקלדת, מדברים, והטקסט נכתב בשדה. התמלול נעשה בטלפון.
```

**תיאור מלא:**

```text
קולמוס כותב את מה שאומרים לו: הודעה, מייל, פתק או חיפוש.

כשהמקלדת נפתחת, מופיעה מעליה בועה קטנה. לוחצים עליה ומדברים, והמילים מופיעות תוך כדי. לוחצים שוב, והטקסט נכנס לשדה. המקלדת שלך נשארת כמו שהיא.

עברית ואנגלית באותו משפט, וגם רוסית, אוקראינית ועוד כ-70 שפות. בפתיחה הראשונה בוחרים באילו שפות מדברים, ורק הן יורדות. אפשר להוסיף ולהסיר בכל זמן.

הקול לא יוצא מהטלפון. התמלול נעשה בטלפון עצמו, ולכן הוא עובד גם בלי אינטרנט. לאפליקציה אין בכלל הרשאת אינטרנט. האפליקציה עצמה קטנה. את הקובץ של כל שפה מורידה Google Play, פעם אחת (30 עד 40 מ"ב), ומאז השפה עובדת בלי חיבור. אין חשבון, אין פרסומות ואין תשלום.

זה נוח לכולם, ועוזר במיוחד למי שקשה לו להקליד.

מה עוד יש:
• החזקה ארוכה על הבועה: מדברים כל עוד האצבע עליה.
• מילון אישי לשמות ולמילים מיוחדות.
• השמטה של "אממ" ו"אההה".
• "שורה חדשה", כשאומרים אותה לבד, יורדת שורה.
• העתקה חוזרת של 20 ההכתבות האחרונות. הן נשמרות רק בטלפון, ואפשר לכבות את זה.

למה צריך הרשאת נגישות:
קולמוס משתמש בשירות הנגישות של אנדרואיד (AccessibilityService API) כדי להציג את הבועה מעל המקלדת ולהקליד בשדה הפעיל. הוא בודק אם יש מקלדת פתוחה, איזה סוג שדה פעיל, ומה כתוב ליד הסמן, כדי להוסיף את הטקסט במקום הנכון. באנדרואיד 11 ו-12 הוא קורא לשם כך את הטקסט שבשדה. מה שנקרא כך לא נשמר ולא נשלח. האפליקציה מסבירה את זה ומבקשת הסכמה לפני ההפעלה.

טוב לדעת:
• צריך אנדרואיד 11 ומעלה, ומעבד arm64.
• בשדות של סיסמה, מספר, טלפון או תאריך הבועה לא מופיעה.
• אם אפליקציה לא מקבלת את הטקסט, הוא מועתק ואפשר להדביק אותו.
• כמו כל זיהוי דיבור, קולמוס טועה לפעמים, ורמת הדיוק משתנה משפה לשפה. כדאי לקרוא לפני ששולחים.

הקוד פתוח, ברישיון Apache 2.0: github.com/motcke/kolmus
```

### באנגלית

מוסיפים שפה: English (United States).

**שם:**

```text
Kolmus: offline dictation
```

**תיאור קצר:**

```text
Tap the bubble above your keyboard and talk. The text is made on your phone.
```

**תיאור מלא:**

```text
Kolmus types what you say: a message, an email, a note or a search.

When the keyboard opens, a small bubble appears above it. Tap it and talk, and the words show as you go. Tap again, and the text goes into the field. Your keyboard stays as it is.

Hebrew and English in the same sentence, and also Russian, Ukrainian and about 70 more languages. The first time you open the app you choose the languages you speak, and only those are downloaded. Add or remove languages at any time.

Your voice never leaves the phone. Speech is recognized on the phone itself, so it also works without the internet. The app does not even have the internet permission. The app itself is small. Google Play downloads the file of each language, once (30 to 40 MB), and from then on it works without a connection. No account, no ads, no payment.

It is handy for everyone, and helps especially those who find typing hard.

What else is there:
• Press and hold the bubble to talk for as long as your finger is on it.
• A personal dictionary for names and special words.
• Leaves out "umm" and "uhh".
• "New line", said on its own, starts a new line.
• Copy any of the last 20 dictations again. They are kept only on the phone, and you can turn this off.

Why it needs accessibility:
Kolmus uses Android's AccessibilityService API to show the bubble above the keyboard and to type into the active field. It checks whether a keyboard is open, what kind of field is active, and what is written next to the cursor, to add the text in the right place. On Android 11 and 12 it reads the text of the field for this. What it reads this way is not kept and not sent. The app explains this and asks for your consent before you turn it on.

Good to know:
• Needs Android 11 or later and an arm64 processor.
• The bubble does not appear in fields for passwords, numbers, phone numbers or dates.
• If an app does not take the text, it is copied and you can paste it.
• Like all speech recognition, Kolmus makes mistakes, and accuracy differs from one language to another. Read before you send.

Open source, under the Apache 2.0 license: github.com/motcke/kolmus
```

### תמונות

| קובץ | איפה |
|---|---|
| אייקון: [icon.png](icon.png) | שדה App icon, ‏512×512 |
| תמונה בעברית: [feature-he.png](feature-he.png) | שדה Feature graphic בדף העברי, ‏1024×500 |
| תמונה באנגלית: [feature-en.png](feature-en.png) | אותו שדה בדף האנגלי |
| סקריפט: [pictures.py](pictures.py) | מצייר את שלושתן מהסמל של האפליקציה |

### צילומי מסך

צריך 2 עד 8, ומומלץ לפחות ארבעה. מצלמים בטלפון, מהגרסה של החנות, ומעלים כמו שהם. לפני כן מפעילים "נא לא להפריע", ובודקים שאין במסך שמות, הודעות או מספרים של אנשים. עדיף באפליקציית פתקים ולא בצ'אט אמיתי.

1. הכתבה באמצע: הבועה פתוחה, והמילים מופיעות מעליה.
2. אותו פתק אחרי שהטקסט נכנס.
3. משפט שיש בו גם עברית וגם אנגלית.
4. בפתיחה הראשונה: המסך "באילו שפות אתה מדבר?".
5. בהגדרות: המילון האישי, עם מילים לדוגמה.
6. מסך ההסכמה להרשאת הנגישות.

## הצהרות

| איפה ב-App content | מה עונים | למה |
|---|---|---|
| מדיניות, Privacy policy | הכתובת `https://github.com/motcke/kolmus/blob/master/docs/privacy.md` | חובה גם כשלא אוספים דבר |
| פרסומות, Ads | לא | אין פרסומות |
| גישה, App access | הכול פתוח, בלי כניסה | אין חשבון. אם יש שדה להוראות, מדביקים את [ההסבר לבודק](#הסבר-לבודק) |
| דירוג, Content rating | ראה [למטה](#דירוג-תוכן) | |
| קהל, Target audience | גילאי 13-15, 16-17 ו-18 ומעלה | לא מיועד לילדים. גיל צעיר יותר מפעיל את כללי Families |
| נתונים, Data safety | ראה [למטה](#בטיחות-נתונים) | |
| מזהה פרסום, Advertising ID | לא | אין ספריות פרסום, ואין הרשאת AD_ID |
| ממשלה, Government apps | לא | |
| פיננסים, Financial features | האפשרות My app doesn't provide any financial features | |
| בריאות, Health apps | האפשרות My app doesn't provide any health features | |
| נגישות, Accessibility services | ראה [למטה](#הצהרת-הנגישות) | |
| שירות בחזית, Foreground service | ראה [למטה](#הצהרת-השירות-בחזית) | הספרייה של Google שמורידה שפות מוסיפה אותו. על מיקרופון לא מצאנו טופס |

### הצהרת הנגישות

לא מסמנים שקולמוס הוא accessibility tool. זה מותר רק למי שהמטרה העיקרית שלו היא אנשים עם מוגבלות.

**למה צריך את ה-API:** מסמנים רק App functionality.

**האם נאסף או משותף מידע אישי דרך הנגישות:** No. אצל Google "איסוף" הוא שליחה אל מחוץ למכשיר, ושום דבר לא נשלח. אם הבודק חולק על זה, לא משנים לבד: עונים לו עם ההסבר שכאן.

**קישור לסרטון:** `[הקישור ל-YouTube]`

**הסבר, אם יש שדה חופשי:**

```text
Kolmus is an offline dictation app. When a keyboard is open in any app, Kolmus shows a small bubble above it. The user taps the bubble, talks, and taps again, and the text is typed into the active field.

Kolmus is not an accessibility tool, and does not set isAccessibilityTool. It uses the AccessibilityService API only for this feature:
1. To know that a keyboard is open and where its top edge is, and to show the bubble there (TYPE_ACCESSIBILITY_OVERLAY).
2. To know the type of the active field, so that the bubble is not shown for passwords, numbers, phone numbers and dates.
3. To type the dictated text at the cursor. On Android 13 and later it uses the accessibility input method, and reads the character before the cursor (Android returns selected text with it), to know if a space is needed. On Android 11 and 12 it reads the text of the active field and the cursor position, to insert the text there.

Why a narrower API is not enough: a regular input method would replace the user's own keyboard. An overlay permission alone cannot tell when a keyboard is open, or type into the field.

What the service reads is used in memory only. It is not stored and not sent. The app has no INTERNET permission. Text is inserted only after the user dictates it. The service does not tap, navigate or change settings, and takes no action on its own.

Before the user is sent to turn the service on, the app shows a separate disclosure screen with a button to agree and a button to refuse. Until the user agrees, the bubble does not appear.
```

### הצהרת השירות בחזית

הספרייה של Google להורדת השפות (Play Asset Delivery) מוסיפה לאפליקציה את ההרשאות `FOREGROUND_SERVICE` ו-`FOREGROUND_SERVICE_DATA_SYNC`. בגללן ה-Console מבקש הצהרה על הסוג Data sync. לא מסירים את ההרשאות: החנות מפעילה את השירות הזה בעצמה, ובלעדיהן האפליקציה יכולה לקרוס באמצע הורדה.

**שימוש:** בוחרים Network transfer: Upload or download.

**תיאור, ומה קורה אם השירות נעצר:**

```text
No dictation language is inside the app. When the app is first opened the user chooses languages, and can add more later. Google Play downloads the file of each one (30 to 40 MB) as an on-demand asset pack. The foreground service is the one of Google's Play Asset Delivery library (com.google.android.play.core.assetpacks.ExtractionForegroundService). It runs only while a file that the user asked for is being put in its place, with a notification (from Android 13 it is in the list of active apps, as the app does not ask for the notification permission). The app does not start it in any other case, and has no foreground service of its own.

If the task is deferred or interrupted, the language is not added yet, and the download goes on the next time the app is opened. Until the first language has come, the user cannot dictate. Dictation in languages that are already on the phone goes on working.
```

**סרטון:** ה-Console מבקש קישור לסרטון שרואים בו את המשתמש מתחיל את ההורדה. אפשר באותו סרטון של הנגישות (הצילום הראשון והאחרון ב[טבלה](#סרטון-ההצהרה)), או בסרטון נפרד. צריך להיות מותקן מהחנות.

### סרטון ההצהרה

**הכנה ב-Galaxy S25:**

- קולמוס שמור אצלך עם מילון והגדרות, וההסרה מוחקת אותם. קודם מעתיקים את המילון לפתק.
- מסירים את קולמוס ומתקינים את גרסת החנות, כדי שהמדריך יתחיל מההתחלה.
- מפעילים "נא לא להפריע", וסוגרים כל דבר פרטי.
- מצלמים עם מקליט המסך, ברצף אחד. קודם עושים ניסיון קצר: אם ההקלטה עם מיקרופון מפריעה להכתבה, מקליטים בלי מיקרופון ומסתפקים בכתוביות.
- מוסיפים את הכתוביות באנגלית, כי הממשק בעברית.

| צילום | מה עושים | כתובית |
|---|---|---|
| ראשון | פותחים את קולמוס ממסך הבית, ב-Wi-Fi. בוחרים שפות ולוחצים "להוריד". ההתקדמות מופיעה מתחת לכותרת. מיד נפתח מסך ההסכמה. גוללים לאט עד הסוף, שכל הטקסט ייראה | `1. The user chooses languages, and Google Play downloads them. Then the disclosure is shown, before any permission is asked for.` |
| שני | לוחצים "לא עכשיו". מגיעים למסך הראשי, ובו "ההתקנה לא הושלמה" | `2. The user refuses ("Not now"). The app stays open and asks for nothing.` |
| שלישי | פותחים פתק ולוחצים בו. המקלדת נפתחת, והבועה לא מופיעה | `3. Without consent, the bubble does not appear.` |
| רביעי | חוזרים לקולמוס, לוחצים "להמשיך בהתקנה", וגוללים שוב את מסך ההסכמה | `4. The user opens the disclosure again.` |
| חמישי | לוחצים "מסכים, להמשיך", ואז מאשרים את המיקרופון | `5. The user agrees. Then Android asks for the microphone.` |
| שישי | לוחצים "לפתוח נגישות", נכנסים לאפליקציות מותקנות ואז לקולמוס, מפעילים ומאשרים | `6. The user turns on the accessibility service in Android's settings.` |
| שביעי | פותחים את הפתק, לוחצים על הבועה, אומרים משפט, ולוחצים שוב. הטקסט נכנס. קודם מחכים שהשפה תסיים לרדת | `7. Core feature: tap the bubble, talk, tap again. The service types the text at the cursor.` |
| שמיני, לא חובה | לוחצים בשדה סיסמה ריק. הבועה לא מופיעה | `8. In a password field the bubble is not shown.` |
| תשיעי, לא חובה, להצהרת השירות בחזית | בקולמוס, תחת "שפות", לוחצים "עוד שפות", ואז "להוריד" ליד שפה אחת | `9. The user asks to add a language.` |
| עשירי, לא חובה, להצהרת השירות בחזית | מאשרים "להוריד". רואים את ההתקדמות, מושכים לרגע את חלונית ההתראות, ומחכים שהשפה תופיע ברשימה | `10. Google Play downloads its file. The language is added.` |

### בטיחות נתונים

בשאלה אם האפליקציה אוספת או משתפת מידע: **No**. הסעיף על הורדת שפות הוא הערכה ולא תשובה של Google, ולכן כדאי לקרוא אותו לפני שעונים. הסיבות, למקרה שישאלו:

- **הקול** מעובד בטלפון ולא נשמר. עיבוד במכשיר לא נחשב איסוף.
- **הטקסט** נכנס לאפליקציה אחרת רק כשהמשתמש מכתיב לתוכה. העברה שהמשתמש יזם ומצפה לה לא נחשבת שיתוף.
- **ההכתבות האחרונות**, המילון, ההגדרות ופרטי הקריסה האחרונה נשמרים רק בטלפון.
- **הכפתור "דווח על בעיה"** פותח את אפליקציית המייל עם טקסט מוכן. המשתמש רואה אותו ומחליט אם לשלוח. Google לא כותבת במפורש איך להחשיב מקרה כזה, ולכן הוא מוסבר במדיניות הפרטיות.
- **הורדת שפה**, גם של הראשונה, נעשית על ידי Google Play. [Google כותבת](https://developer.android.com/guide/playcore/asset-delivery) שהספרייה שלה אוספת פרטים על המכשיר ואת גרסת האפליקציה, כדי להתאים את הקובץ לטלפון. המידע מוצפן, לא עובר לאף אחד אחר ונמחק אחרי זמן קבוע. היא גם כותבת שהתשובה בטופס היא באחריות המפתח. ההערכה שלנו היא שאפשר להשאיר No: דגם וגרסה אינם מזהה של המכשיר, ואין להם סעיף ברשימת סוגי המידע. מי שרוצה ללכת על בטוח, או אם הבודק חולק, מצהיר על איסוף תחת App info and performance, למטרה App functionality, מוצפן ולא משותף. אז גם מורידים מהתיאורים כל משפט שאומר שלא נאסף דבר.

### דירוג תוכן

ממלאים את המייל שלך, ובוחרים את הקטגוריה של כלים ואפליקציות אחרות, לא משחק ולא רשת חברתית. התשובה לכל אלה היא לא: אלימות, תוכן מיני, שפה גסה, סמים, הימורים, תקשורת בין משתמשים, שיתוף מיקום, קניות וגלישה. קולמוס רק כותב את מה שהמשתמש אומר. את הנוסח המדויק של השאלות רואים רק ב-Console.

### הסבר לבודק

הממשק הוא בשפת הטלפון, והשמות כאן הם אלה שבודק עם טלפון באנגלית יראה.

```text
No account is needed. Please install from Google Play and with an internet connection: no language is inside the app, and the store downloads the ones you choose. The app itself has no internet permission.

1. Open the app. Choose the languages you speak (the language of the phone is already marked) and press "Download". The progress is under the title, and you can go on meanwhile.
2. A disclosure screen explains the accessibility service. Press "I agree, continue" to continue, or "Not now".
3. Press "Allow the microphone" and allow the microphone.
4. Press "Open accessibility settings", open Installed apps, then Kolmus, and turn it on. The app comes back by itself.
5. Press the text field. When the keyboard opens, a round bubble with a microphone appears above it.
6. When the language has arrived, tap the bubble, say a sentence, and tap the same spot again. The text is typed. X cancels. The first dictation can take a few seconds, while the speech model loads.

To add a language later: on the main screen, under "Languages", press "More languages".

If you refuse, the app stays open and the bubble does not appear. The card on the main screen ("Continue setup") opens the disclosure again.

A working microphone and an arm64 phone with Android 11 or later are needed. Once a language was downloaded, the app works in airplane mode.
```

### בדיקה של הורדת שפה

רק בהתקנה מהחנות, מבדיקה פנימית או מ-Internal app sharing. בהתקנה ביד אין שפות, ואי אפשר להוריד אותן.

**ההתקנה הראשונה:**

1. בדף החנות ובהתקנה כתוב כ-7 מגה.
2. בפתיחה, בטלפון בעברית, מסומנות עברית ואנגלית, והכפתור אומר 71 מ"ב. מבטלים את האנגלית ומסמנים שוב, והמספר משתנה.
3. לוחצים "להוריד" וממשיכים במדריך. ההתקדמות מופיעה מתחת לכותרת: קודם עברית, ואחריה אנגלית.
4. כשהעברית הגיעה מכתיבים משפט, גם אם האנגלית עוד יורדת.
5. מי שהיה לו קולמוס מ-GitHub לא נשאל על שפות, וכולן נשארות לו.

**שפה נוספת:**

1. ב-Wi-Fi: מורידים צרפתית. רואים התקדמות, והיא נוספת לרשימה ומסומנת. מכתיבים משפט.
2. גרמנית, שבאותו קובץ: מופיע "להוסיף" במקום "להוריד".
3. מתחילים להוריד יפנית ומבטלים. היא לא נוספת.
4. מכבים את האינטרנט ומורידים ספרדית: מופיעה הודעה שאין חיבור. הצרפתית ממשיכה לעבוד.
5. סוגרים את האפליקציה באמצע הורדה ופותחים: היא ממשיכה לבד.
6. מסירים את הצרפתית ואת הגרמנית, ובודקים בהגדרות הטלפון שהמקום התפנה.

### הוכחת בעלות

באובונטו או ב-WSL, עם `apksigner` ו-`zipalign`. שמים בתיקייה אחת את `Kolmus.apk` מ-GitHub ואת קובץ המפתח, ומחליפים את שתי המילים `SNIPPET` ו-`PASSWORD`. מעלים את `proof.apk`:

```bash
mkdir -p assets
printf %s 'SNIPPET' > assets/adi-registration.properties
zip -X Kolmus.apk assets/adi-registration.properties
zipalign -f -p 4 Kolmus.apk aligned.apk
KEYPASS='PASSWORD' apksigner sign --ks kolmus-release.p12 --ks-pass env:KEYPASS --min-sdk-version 30 --out proof.apk aligned.apk
apksigner verify --min-sdk-version 30 --print-certs proof.apk
```

השורה האחרונה צריכה להראות SHA-256 שמתחיל ב-`f8bcc01c`.

### בקשה לשם החבילה

רק אם המפתח לא הופיע ברשימה:

```text
I am the developer of Kolmus (il.kolmus), an open source app. I have published it on GitHub, signed with this key: https://github.com/motcke/kolmus/releases. I want to publish the same app on Google Play under the same package name and with the same key, so that people who already have it get updates.
```

### בדיקת המפתח

צריך RSA של 2048 ומעלה, ותוקף שנגמר אחרי 22 באוקטובר 2033. ה-SHA256 צריך להתחיל ב-`F8:BC:C0:1C`:

```bash
keytool -list -v -keystore kolmus-release.p12 | grep -E "Valid|SHA256|RSA"
```

## מה חדש

עד 500 תווים לכל שפה:

```text
<iw-IL>
הגרסה הראשונה ב-Google Play.
• הכתבה בעברית, באנגלית ובעוד כ-70 שפות, מתוך בועה שמעל המקלדת.
• בוחרים שפות בפתיחה, ורק הן יורדות.
• מדריך התקנה עם תמונות.
• כפתור "דווח על בעיה".
</iw-IL>
<en-US>
The first version on Google Play.
• Dictation in Hebrew, English and about 70 more languages, from a bubble above the keyboard.
• You choose the languages at the start, and only those are downloaded.
• A setup guide with pictures.
• A button to report a problem.
</en-US>
```

## קבוצת הבודקים ועמוד הבטא

העמוד https://kolmus.mordechai.dev/beta/ מוביל את הבודק בשלושה צעדים: קבוצה, התקנה, וואטסאפ. כל כפתור מופיע כשהכתובת שלו כתובה ב-`site/beta/links.js`. עד אז כתוב שם "נפתח בקרוב", ואפשר לשמור מקום במייל.

1. **קבוצה:** ב-[Google Groups](https://groups.google.com) יוצרים קבוצה מחשבון פרטי. ב-Who can join group בוחרים Anyone can join, כדי שלא יהיה צריך לאשר אף אחד. את רשימת החברים ואת השיחות פותחים רק למנהלים, וגם את הפרסום, כדי שרק אתה תשלח לכולם מייל. את הכתובת שלה שמים ב-`group`.
2. **וואטסאפ:** יוצרים קהילה, ולא קבוצה רגילה. בקבוצת ההודעות שלה רק המנהל כותב, ומספרי הטלפון מוסתרים ממי שלא מכיר. מוסיפים קבוצת שאלות אחת. את קישור ההזמנה שמים ב-`chat`.
3. **התקנה:** את קישור ההצטרפות מה-Console שמים ב-`play`. הוא מופיע שם רק אחרי ש-Google אישרה את הבדיקה.
4. **העמוד הראשי:** כש-15 עד 20 מכרים עברו את המסלול בלי להיתקע, משנים את `home` ל-`true`. הכפתור של אנדרואיד יוביל אז לבטא, והקובץ יישאר כקישור קטן.

אחרי כל שינוי מפרסמים: Actions, site, Run workflow.

## הזמנה לבודקים

```text
היי, בניתי אפליקציה שכותבת מה שאומרים לה, בעברית ובאנגלית, גם בלי אינטרנט. קוראים לה קולמוס, והיא חינם.

כדי להעלות אותה ל-Google Play אני צריך אנשים שיתקינו אותה וישתמשו בה שבועיים. צריך טלפון עם אנדרואיד 11 ומעלה.

מתאים לך? הכול כאן, בשלושה צעדים:
https://kolmus.mordechai.dev/beta/

אם משהו נתקע, פשוט תכתוב לי.
```

## יומן משוב

ממלאים תוך כדי. Google תשאל מה אמרו, איך אספת ומה שינית. עדיף לשמור אותו אצלך ולא בריפו, כי יש בו שמות.

```text
תאריך הפתיחה: [ ]    תאריך שבו יש 12 רשומים: [ ]    היום ה-14 אחריו: [ ]

| תאריך | בודק | טלפון ואנדרואיד | מה ניסה | מה אמר | איך הגיע (מייל, טלפון, Play) | מה עשינו, ובאיזו גרסה |
|---|---|---|---|---|---|---|
|  |  |  |  |  |  |  |

| תאריך | כמה רשומים ב-Console | קריסות ב-Android vitals |
|---|---|---|
|  |  |  |
```

## בקשה לפרסום

עונים רק מה שקרה באמת, לפי היומן. אלה הנושאים ש-Google מפרסמת, והנוסח ב-Console יכול להיות שונה.

**כמה קל היה לגייס בודקים:** `[בוחרים לפי מה שהיה]`

**איך השתמשו הבודקים:**

```text
[NUMBER] testers were opted in for 14 days in a row, from [DATE] to [DATE]. They dictated in [APPS THEY NAMED], in [LANGUAGES]. They tried: the setup guide, tapping and holding the bubble, moving it, changing the language, the personal dictionary, and the settings [DELETE WHAT WAS NOT TRIED]. Their use was [SIMILAR TO / DIFFERENT FROM] what we expect after release, because [REASON].
```

**מה היה המשוב, ואיך נאסף:**

```text
Feedback was collected by [EMAIL / PHONE / GOOGLE PLAY] and kept in a log. The main points were: [POINT 1], [POINT 2], [POINT 3].
```

**למי זה מיועד:**

```text
Adults and teenagers from the age of 13 who write on their phone in Hebrew, English, Russian, Ukrainian or one of about 70 other languages, and prefer to talk instead of typing. It helps especially those who find typing hard. It is not designed for children.
```

**מה הערך למשתמש:**

```text
Kolmus turns speech into text above the keyboard the user already has, in the apps where they write. Recognition is done on the phone, so it works without the internet, and the voice is not sent anywhere. Hebrew and English can be mixed in the same sentence. There is no account, no ads and no payment, and the source code is public.
```

**כמה התקנות בשנה הראשונה:** `[ההערכה שלך]`

**מה השתנה בעקבות הבדיקה:**

```text
Following the test we changed: [CHANGE 1, IN VERSION X], [CHANGE 2, IN VERSION Y]. We did not change [POINT], because [REASON].
```

**איך ידעת שהיא מוכנה:**

```text
Every version is built automatically, with tests of the text rules and the setup guide. During the closed test there were [NUMBER] crashes in Android vitals, and [THEY WERE FIXED IN VERSION X / NONE ARE OPEN]. Testers finished the setup and dictated on [PHONE MODELS AND ANDROID VERSIONS]. Known limits are written in the store description.
```

## מקורות

נבדקו ב-1 בינואר 2027. חלק מהדפים נקראו מעותק שמור מדצמבר 2026:
[נגישות](https://support.google.com/googleplay/android-developer/answer/10964491),
[גילוי והסכמה](https://support.google.com/googleplay/android-developer/answer/11150561),
[בדיקה סגורה ובקשה לפרסום](https://support.google.com/googleplay/android-developer/answer/14151465),
[נתוני משתמש ומדיניות פרטיות](https://support.google.com/googleplay/android-developer/answer/10144311),
[בטיחות נתונים](https://support.google.com/googleplay/android-developer/answer/10787469),
[הצהרת הרשאות](https://support.google.com/googleplay/android-developer/answer/9214102),
[שירות בחזית](https://support.google.com/googleplay/android-developer/answer/13392821),
[חבילות לפי דרישה](https://developer.android.com/guide/playcore/asset-delivery),
[מגבלות גודל](https://support.google.com/googleplay/android-developer/answer/9859372),
[חתימה](https://support.google.com/googleplay/android-developer/answer/9842756),
[בעלות על שם חבילה](https://support.google.com/googleplay/android-developer/answer/16761053),
[הוכחה עם APK](https://support.google.com/googleplay/android-developer/answer/16761055),
[גרסת יעד](https://support.google.com/googleplay/android-developer/answer/11926878),
[תמונות](https://support.google.com/googleplay/android-developer/answer/9866151),
[שם ותיאור](https://support.google.com/googleplay/android-developer/answer/9898842),
[דירוג](https://support.google.com/googleplay/android-developer/answer/9859655),
[קהל יעד](https://support.google.com/googleplay/android-developer/answer/9867159),
[מה מוצג על המפתח](https://support.google.com/googleplay/android-developer/answer/13628312),
[סטטוס סוחר](https://support.google.com/googleplay/android-developer/answer/17594752).
