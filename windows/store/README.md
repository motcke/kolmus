# קולמוס בחנות של Microsoft

החנות מקבלת קובץ MSIX לא חתום, וחותמת עליו בעצמה. לכן מי שמתקין מהחנות לא רואה את האזהרה הכחולה. זו אותה תוכנה שמתפרסמת ב-GitHub, וכשהיא רצה היא מזהה לבד שהגיעה מהחנות. רק מודלי הדיבור נמצאים בחבילה כקבצים ליד התוכנה, ולא בתוכה: הבדיקה האוטומטית של Microsoft קוראת את התוכנה כאילו היא טקסט, ובתוך 77 מגה של נתונים דחוסים היא מוצאת במקרה שמות של תוכנות, כמו CMD ו-Reg.

## מה עושים, לפי הסדר

### פעם אחת

1. **חשבון מפתח:** נכנסים ל-[storedeveloper.microsoft.com](https://storedeveloper.microsoft.com), בוחרים Individual developer, ומתחברים בחשבון Microsoft פרטי. ההרשמה בחינם ובלי כרטיס אשראי, אבל רק דרך הכתובת הזאת. צריך תעודה מזהה ממשלתית מקורית וצילום עצמי, בטלפון. שם המפרסם שבוחרים יופיע בחנות לכולם. אי אפשר להפוך אחר כך חשבון פרטי לחשבון חברה.
2. **שם:** ב-[Partner Center](https://aka.ms/submitwindowsapp) לוחצים New product, אחר כך MSIX or PWA app, ושומרים את השם `קולמוס`. באותו מוצר כדאי לשמור גם את `Kolmus`, לדף באנגלית. שם שלא מפרסמים איתו משתחרר אחרי שלושה חודשים.
3. **זהות:** במוצר, תחת Product management ואז Product identity, יש שלושה ערכים. מעתיקים אותם בדיוק ל-[identity.json](identity.json) במקום ערכי הבדיקה:

   | ב-Partner Center | ב-`identity.json` |
   |---|---|
   | `Package/Identity/Name` | `Name` |
   | `Package/Identity/Publisher` | `Publisher` |
   | `Package/Properties/PublisherDisplayName` | `PublisherDisplayName` |

   הערך `DisplayName` הוא השם ששמרת. אם `קולמוס` היה תפוס, משנים גם אותו. אלה לא סודות: הם גלויים בכל אפליקציה שבחנות.
4. **חבילה:** דוחפים ל-`master`. בסוף הריצה של [windows](https://github.com/motcke/kolmus/actions/workflows/windows.yml) מורידים מ-Artifacts את `kolmus-msix`, ומוציאים מה-zip את `Kolmus.msix`. הקובץ נשמר שם 30 יום.
5. **צילומי מסך:** לפחות אחד, ומומלץ ארבעה. הם PNG בגודל 1366×768 ומעלה, ולכן מצלמים מסך שלם, עם Win+PrtScn. כדאי מהגרסה שבחנות, כי בהגדרות שלה אין את השורה על בדיקת גרסאות. רעיונות: הכתבה בוואטסאפ או ב-Word עם הפס למטה, משפט עם עברית ואנגלית, חלון ההגדרות, והתפריט שליד השעון. בודקים שלא נראה במסך משהו פרטי.
6. **הגשה:** לוחצים Start submission וממלאים לפי [הטבלה](#מה-כותבים-בהגשה). לפני כן בודקים ש-[מדיניות הפרטיות](../../docs/privacy.md) כבר נמצאת ב-`master`, כי Microsoft פותחת את הקישור.
7. **אישור:** הבדיקה אורכת עד שלושה ימי עסקים, וההצדקה של runFullTrust יכולה להאריך אותה. אחרי האישור הדף מופיע בחנות תוך כרבע שעה. אם דחו, הסיבה כתובה בדוח.

### בכל גרסה

מעלים את `version` ב-`windows/Cargo.toml` כרגיל. מורידים את `kolmus-msix` מאותה ריצה, פותחים ב-Partner Center עדכון למוצר, מחליפים את החבילה, כותבים מה חדש ומגישים. החנות מעדכנת את המשתמשים.

## מה כותבים בהגשה

| איפה | מה |
|---|---|
| Pricing and availability | כל המדינות, Public, מחיר Free |
| Properties, קטגוריה | Productivity |
| Properties, איסוף מידע אישי | No. קולמוס מעבד קול וטקסט, אבל רק במחשב עצמו |
| Properties, Privacy policy URL | `https://github.com/motcke/kolmus/blob/master/docs/privacy.md` (חובה לתוכנת שולחן עבודה, גם כשלא אוספים דבר) |
| Properties, Website | `https://kolmus.mordechai.dev` |
| Age ratings | השאלון של IARC. הקטגוריה היא של כלי עזר, ולא משחק או רשת חברתית. בקולמוס אין אלימות, הימורים, קניות, פרסומות, תקשורת בין משתמשים, שיתוף מיקום או גלישה, ולכן התשובות על אלה הן לא. שם המפרסם והמייל עוברים ל-IARC |
| Packages | `Kolmus.msix`. רק Windows 10/11 Desktop |
| Store listings | הטקסטים שלמטה, בעברית ובאנגלית, עם צילומי המסך. ב-1:1 App tile icon מעלים את [page-logo.png](page-logo.png) |
| Submission options, runFullTrust | [ההצדקה](#ההצדקה-של-runfulltrust) |
| Submission options, Notes for certification | [ההסבר לבודק](#הסבר-לבודק) |

### ההצדקה של runFullTrust

```text
Kolmus is a classic Win32 desktop program (a single Rust executable), packaged as MSIX. It is a dictation tool: the user holds a shortcut (Ctrl+Win by default) in any program, talks, and the text is typed where the cursor is. This cannot be done inside an AppContainer. It needs full trust for:

1. A low-level keyboard hook (SetWindowsHookEx, WH_KEYBOARD_LL), to notice that the shortcut is held and released while another program is in front. RegisterHotKey does not report a release, or a shortcut made only of modifier keys. During a dictation a mouse hook notices a click, since the cursor may have moved. Keys are compared with the shortcut in memory. They are never stored or sent.
2. SendInput, to type the recognized text into the program in front.
3. UI Automation, to ask whether the focused element accepts text, and which character is before the cursor, so that a space is added when needed.
4. An icon in the notification area and a small always-on-top strip that shows that the microphone is on.

The program runs as the current user (asInvoker), never asks for elevation, installs no driver or service, and changes no system settings. Starting with Windows is a StartupTask, declared as disabled. The program asks Windows to enable it once, when it first runs, and the user can turn it off in its settings or in Task Manager; it never turns it on again by itself. Speech is recognized on the computer by a model inside the package. The Store version uses the network only to download a language that the user asked to add. The source code is public: https://github.com/motcke/kolmus
```

### הסבר לבודק

```text
No account is needed. The interface is in Hebrew on a Hebrew Windows, and in English on any other; dictation works in Hebrew, English, Russian and Ukrainian. About 70 more languages can be added in the settings: their files are downloaded from GitHub, only when the button is pressed, and hold data and no code.

1. Start the app. The settings window opens the first time, and an icon (yellow, with black bars) appears near the clock.
2. Open Notepad and click in it.
3. Hold Ctrl+Win, say a sentence in English, and let go. The text appears while you talk. If Windows asks about the microphone, allow it and try again.
4. Pressing Space while holding goes on without holding; any key ends it. Esc cancels and deletes the text.
5. To exit: click the icon near the clock and choose the last item (Quit, or יציאה).

A working microphone is needed. The shortcut does not work while a program that runs as administrator is in front; this is a limit of Windows.
```

### הדף בעברית

**תיאור קצר:**

```text
מחזיקים Ctrl+Win, מדברים, והטקסט נכתב במקום שהסמן נמצא. בעברית, באנגלית או בשתיהן באותו משפט. הכול קורה במחשב שלך, בלי אינטרנט ובלי חשבון.
```

**תיאור:**

```text
קולמוס כותב את מה שאומרים לו, בכל תוכנה: מסמך, מייל, הודעה או טופס בדפדפן.

מחזיקים Ctrl+Win ומדברים. הטקסט נכתב במקום שהסמן נמצא, ומתקן את עצמו תוך כדי. עוזבים, וסיימת.

עברית ואנגלית באותו משפט, וגם רוסית ואוקראינית. בהגדרות בוחרים באילו שפות מדברים, ואפשר להוריד עוד כ-70 שפות.

הקול והטקסט לא יוצאים מהמחשב. הזיהוי נעשה במודל שנמצא בתוך התוכנה, ולכן היא עובדת גם בלי אינטרנט. אין חשבון, אין מכסה ואין תשלום.

טוב לדעת:
• רווח תוך כדי החזקה ממשיך בלי להחזיק, וכל מקש מסיים. Esc מבטל ומוחק.
• כשאין איפה לכתוב, הטקסט מועתק ללוח.
• אפשר להחליף את הקיצור ל-Alt+Win או ל-F9.
• בתוכנה שרצה כמנהל המערכת הקיצור לא עובד.
• כמו כל זיהוי דיבור, קולמוס טועה לפעמים. כדאי לקרוא לפני ששולחים.

הקוד פתוח, ברישיון Apache 2.0. המנוע הוא TinyASR של טלגרם. קולמוס לא קשור לטלגרם.
```

**תכונות** (כל שורה בשדה נפרד):

```text
הטקסט נכתב תוך כדי דיבור, בכל תוכנה
עברית ואנגלית באותו משפט, וגם רוסית ואוקראינית
הזיהוי נעשה במחשב עצמו, גם בלי אינטרנט
מילון אישי לשמות ולמילים מיוחדות
השמטה של "אממ" ו"אההה"
"שורה חדשה", כשאומרים אותה לבד, יורדת שורה
העתקה חוזרת של 20 ההכתבות האחרונות, ואפשר לכבות
בחירת מיקרופון ובדיקה שלו
```

**מילות חיפוש:** הכתבה, תמלול, דיבור לטקסט, הקלדה קולית, זיהוי דיבור

### הדף באנגלית

**תיאור קצר:**

```text
Hold Ctrl+Win and talk, and the text is typed where the cursor is. Hebrew, English, or both in one sentence. Everything happens on your computer, with no internet and no account.
```

**תיאור:**

```text
Kolmus types what you say, in any program: a document, an email, a message or a form in the browser. The interface is in Hebrew and English.

Hold Ctrl+Win and talk. The text is typed where the cursor is, and corrects itself as you go. Let go, and you are done.

Hebrew and English in the same sentence, and also Russian and Ukrainian. Choose the languages you speak in the settings, and download any of about 70 more.

Sound and text never leave the computer. The speech model is inside the app, so it also works without the internet. No account, no quota, no payment.

Good to know:
• Space while holding goes on without holding, and then any key ends it. Esc cancels and deletes.
• When there is nowhere to type, the text is copied to the clipboard.
• The shortcut can be changed to Alt+Win or F9.
• The shortcut does not work in programs that run as administrator.
• Like all speech recognition, Kolmus makes mistakes. Read before you send.

Open source, under the Apache 2.0 license. The engine is Telegram's TinyASR. Kolmus is not affiliated with Telegram.
```

**תכונות:**

```text
Text appears while you talk, in any program
Hebrew and English in the same sentence, and also Russian and Ukrainian
Recognition on the computer itself, also without the internet
A personal dictionary for names and special words
Leaves out "umm" and "uhh"
"New line", said on its own, starts a new line
Copy any of the last 20 dictations again, or turn this off
Choose a microphone and try it
```

**מילות חיפוש:** dictation, speech to text, voice typing, Hebrew, offline

## מה שונה בגרסה של החנות

| | `Kolmus.exe` | מהחנות |
|---|---|---|
| מודלי הדיבור | בתוך הקובץ | קבצים לידו, בתיקייה `models` |
| הפעלה עם Windows | שורה ב-Registry | משימה שרשומה ב-`AppxManifest.xml`. מי שכיבה אותה במנהל המשימות יכול להחזיר אותה רק בהגדרות Windows, וקולמוס פותח לו אותן |
| הגדרות, מילון והכתבות אחרונות | `%APPDATA%\Kolmus` | `%LOCALAPPDATA%\Packages\<החבילה>\LocalState`. בפעם הראשונה הן מועתקות מהגרסה הרגילה, ובהסרה הן נמחקות |
| גרסה חדשה | בדיקה מול GitHub, אם אישרו | החנות. אין בדיקה, אין שאלה, ואין שורה בהגדרות |
| מיקרופון | המתג של אפליקציות שולחן העבודה | מתג משלו בהגדרות הפרטיות של Windows |

מי שעובר מ-`Kolmus.exe` לחנות: קודם מכבה בו את "להפעיל עם Windows", יוצא ממנו ומוחק את הקובץ. רק אחד מהם יכול לרוץ, והראשון שעלה הוא זה שנשאר.

## הקבצים

| קובץ | תפקיד |
|---|---|
| `pack.ps1` | בונה את `Kolmus.msix`, עם ה-SDK של Windows |
| `check.ps1` | מתקין, מפעיל, בודק ומסיר, עם חתימה זמנית. רק ב-workflow |
| `AppxManifest.xml`, `identity.json` | מה יש בחבילה, ושל מי היא |
| `logos.py` | מצייר את `logos` ואת `page-logo.png` מהסמל של המק |

ההתנהגות בתוך חבילה נמצאת ב-[package.rs](../src/package.rs) וב-[startup.rs](../src/startup.rs).

## אם החנות לא מתאימה

**חתימה בענן של Microsoft** (Artifact Signing) עולה בערך 10 דולר לחודש, אבל אדם פרטי יכול להירשם רק מארצות הברית או מקנדה. ארגון רשום בישראל כן נמצא ברשימה. **תעודת חתימה רגילה** מחברה כמו DigiCert או Sectigo עולה 150 עד 300 דולר לשנה. בשתי הדרכים האזהרה לא נעלמת מיד, אלא רק אחרי שמספיק אנשים הורידו. קובץ EXE או MSI שמגישים לחנות צריך להיות חתום מראש, ורק על MSIX החנות חותמת בעצמה.

**מקורות, נבדקו ב-1 בינואר 2027:** [הרשמה](https://learn.microsoft.com/windows/apps/publish/whats-new-individual-developer), [אפשרויות חתימה](https://learn.microsoft.com/windows/apps/package-and-deploy/code-signing-options), [Artifact Signing](https://learn.microsoft.com/azure/artifact-signing/quickstart), [צילומי מסך](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/screenshots-and-images), [תהליך האישור](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/app-certification-process), [runFullTrust](https://learn.microsoft.com/windows/apps/package-and-deploy/app-capability-declarations), [כללי החנות](https://learn.microsoft.com/windows/apps/publish/store-policies).
