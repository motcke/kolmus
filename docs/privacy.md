# מדיניות הפרטיות של קולמוס

[English](#privacy-policy-of-kolmus)

עודכן ב-1 בינואר 2027. המדיניות חלה על קולמוס ל-Windows, למק, ללינוקס ולאנדרואיד.

**בקצרה:** הקול והטקסט לא יוצאים מהמכשיר. אין שרת, אין חשבון, אין פרסומות ואין איסוף נתונים. המפתח לא מקבל מהאפליקציה שום מידע עליך, אלא אם שלחת לו דיווח בעצמך.

## במה קולמוס משתמש, ולמה

- **המיקרופון:** קולמוס מקליט רק בזמן הכתבה, או כשבודקים מיקרופון בהגדרות. ההקלטה הופכת לטקסט במכשיר עצמו, ולא נשמרת.
- **המקלדת והעכבר, ב-Windows, במק ובלינוקס:** קולמוס מאזין להם כדי לזהות את הקיצור, וכדי לדעת שהסמן אולי זז. הוא לא שומר מקשים. בלינוקס עם Wayland מאזינה להם תוכנה קטנה ונפרדת, שאומרת לקולמוס רק מתי להתחיל ומתי לסיים.
- **השדה שכותבים בו:** קולמוס שואל את המערכת אם אפשר לכתוב במקום שהסמן נמצא, ומה כבר כתוב שם, כדי להוסיף את הטקסט במקום הנכון ועם רווח. מה שהוא קורא לא נשמר.
- **הנגישות, באנדרואיד:** ההרשאה משמשת כדי לדעת שמקלדת פתוחה, להציג את הבועה ולכתוב בשדה. בשדה סיסמה הבועה לא מופיעה.
- **לוח ההעתקה:** כשאין איפה לכתוב, או כשהסמן זז באמצע, הטקסט מועתק ללוח. בלינוקס עם KDE ו-Wayland כל הכתבה עוברת דרך הלוח. אם הפעלת במערכת היסטוריה או סנכרון של הלוח, הם חלים גם על הטקסט הזה.

## מה נשמר במכשיר

ההגדרות, המילון האישי ו-20 ההכתבות האחרונות נשמרים במכשיר, בטקסט רגיל ובלי הצפנה. ההכתבות נשמרות כדי שאפשר יהיה להעתיק אותן שוב. ב-Windows, במק ובלינוקס, מה שמוכתב לשדה שהתוכנה מסמנת כשדה סיסמה לא נשמר. אם התוכנה נופלת ב-Windows, במק או בלינוקס, נשמר לידן גם קובץ קצר שאומר איפה היא נפלה. גם באנדרואיד נשמרים פרטי הנפילה האחרונה. שום דבר מזה לא נשלח מעצמו.

**איך מוחקים:** כיבוי השמירה של ההכתבות האחרונות, בהגדרות, מוחק אותן. את השאר:

- ב-Windows, מהחנות של Microsoft: הסרת האפליקציה מוחקת הכול.
- ב-Windows, עם הקובץ `Kolmus.exe`: מוחקים את התיקייה `%APPDATA%\Kolmus`. מי שעבר ממנו לחנות צריך למחוק אותה בעצמו.
- במק: מוחקים את התיקייה `~/Library/Application Support/Kolmus`.
- בלינוקס: מוחקים את התיקייה `~/.local/share/kolmus`.
- באנדרואיד: הסרת האפליקציה מוחקת הכול.

## דיווח על בעיה, באנדרואיד

הכפתור "דווח על בעיה" פותח את אפליקציית המייל שלך עם הודעה מוכנה. יש בה גרסת האפליקציה, דגם הטלפון וגרסת אנדרואיד, השפות שבחרת, אילו שלבים במדריך הושלמו, כמה הכתבות היו בערך, ופרטי הנפילה האחרונה, אם הייתה. אין בה קול, ואין בה מה שהכתבת. אפשר לקרוא אותה, לשנות אותה, ולהחליט אם לשלוח. אם שלחת, המפתח מקבל אותה ואת כתובת המייל שלך, ומשתמש בהן רק כדי לטפל בבעיה ולענות.

## האינטרנט

קולמוס עובד בלי אינטרנט. מי שהתקין אותו מ-GitHub יכול לאשר לו לבדוק פעם ביום אם יש גרסה חדשה. הבדיקה כבויה עד שמאשרים אותה, ואפשר לכבות אותה בהגדרות. היא פנייה ל-GitHub שלא אומרת דבר עליך או על המכשיר, אבל כמו בכל פנייה באינטרנט, GitHub רואה את כתובת ה-IP. על זה חלה [מדיניות הפרטיות של GitHub](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).

מי שמבקש להוסיף עוד שפה מוריד את הקובץ שלה מ-GitHub (חוץ מהגרסה שב-Google Play), ורק אחרי שלחץ על הכפתור לכך. גם ההורדה לא אומרת דבר עליך, חוץ מכתובת ה-IP ומהשפה שביקשת.

לגרסת אנדרואיד שב-Google Play אין הרשאת אינטרנט בכלל, והיא לא בודקת אם יש גרסה חדשה. אין בה שפות בפנים: כשבוחרים שפה, בפתיחה הראשונה או אחר כך, Google Play היא שמורידה את הקובץ. לשם כך [היא מקבלת](https://developer.android.com/guide/playcore/asset-delivery) את השפה שביקשת, פרטים על המכשיר ואת גרסת האפליקציה. Google גם יודעת מי מתקין מהחנות, ומציגה למפתחים נתונים מסכמים, כמו מספר ההתקנות והתקלות. על זה חלה [מדיניות הפרטיות של Google](https://policies.google.com/privacy). הקול והטקסט לא נשלחים גם שם.

גם לגרסה שמיועדת ל-F-Droid אין הרשאת אינטרנט. היא לא בודקת אם יש גרסה חדשה, ולא מורידה שפות.

הגרסה שבחנות של Microsoft לא בודקת אם יש גרסה חדשה, כי החנות מעדכנת אותה. היא פונה לאינטרנט רק כשמבקשים להוסיף שפה. Microsoft עצמה יודעת מי מתקין מהחנות, ומציגה למפתחים נתונים מסכמים, כמו מספר ההתקנות והתקלות. על זה חלה [הצהרת הפרטיות של Microsoft](https://privacy.microsoft.com/privacystatement).

## הניסיון באתר

באתר kolmus.mordechai.dev אפשר לנסות את קולמוס בלי להתקין. אחרי לחיצה על הכפתור, המנוע והמודל יורדים לדפדפן, והזיהוי נעשה בו. הקול והטקסט לא נשלחים ולא נשמרים, והטקסט נעלם כשסוגרים את הדף. האתר מאוחסן ב-GitHub, שרואה את כתובת ה-IP של מי שנכנס אליו.

## ילדים

קולמוס לא אוסף מידע על אף אחד, וגם לא על ילדים.

## שינויים ושאלות

שינוי במדיניות יופיע בדף הזה, והתאריך שלמעלה יתעדכן. [כל השינויים](https://github.com/motcke/kolmus/commits/master/docs/privacy.md) גלויים. שאלות אפשר לשאול ב-[Issues](https://github.com/motcke/kolmus/issues). הדף ציבורי, אז לא כותבים שם מידע פרטי.

---

# Privacy policy of Kolmus

Updated on 1 January 2027. This policy covers Kolmus (קולמוס) for Windows, Mac, Linux and Android.

**In short:** sound and text never leave the device. There is no server, no account, no advertising and no collection of data. The developer receives nothing about you from the app, unless you send a report yourself.

## What Kolmus uses, and why

- **The microphone:** Kolmus records only during a dictation, or when you try a microphone in the settings. The recording is turned into text on the device itself, and is not kept.
- **The keyboard and the mouse, on Windows, Mac and Linux:** Kolmus listens to them for its shortcut, and to know that the cursor may have moved. It keeps no keys. On Linux with Wayland a small program of its own listens to them, and tells Kolmus only when to start and when to stop.
- **The field you write in:** Kolmus asks the system whether text can be written where the cursor is, and what is already written there, to add the text in the right place and with a space. What it reads is not kept.
- **Accessibility, on Android:** the permission is used to know that a keyboard is open, to show the bubble, and to write in the field. The bubble does not appear in password fields.
- **The clipboard:** when there is nowhere to write, or the cursor moved in the middle, the text is copied to the clipboard. On Linux with KDE and Wayland every dictation goes through the clipboard. If you turned on clipboard history or clipboard sync in the system, they apply to this text too.

## What is kept on the device

The settings, the personal dictionary and the last 20 dictations are kept on the device, as plain text that is not encrypted. The dictations are kept so that they can be copied again. On Windows, Mac and Linux, what is dictated into a field that its program marks as a password field is not kept. If the program crashes on Windows, Mac or Linux, a short file that says where it crashed is kept beside them. On Android too, the details of the last crash are kept. None of this is sent on its own.

**To delete it:** turning off the keeping of the last dictations, in the settings, deletes them. As for the rest:

- On Windows, from the Microsoft Store: removing the app deletes everything.
- On Windows, with the file `Kolmus.exe`: delete the folder `%APPDATA%\Kolmus`. If you moved from it to the Store, that folder is still yours to delete.
- On a Mac: delete the folder `~/Library/Application Support/Kolmus`.
- On Linux: delete the folder `~/.local/share/kolmus`.
- On Android: removing the app deletes everything.

## Reporting a problem, on Android

The button "Report a problem" opens your own mail app with a message that is ready to send. It holds the version of the app, the model of the phone and its Android version, the languages you chose, which steps of the guide are done, roughly how many dictations there were, and the details of the last crash, if there was one. It holds no sound, and nothing that you dictated. You can read it, change it, and decide whether to send it. If you do, the developer receives it with your mail address, and uses them only to deal with the problem and to answer you.

## The internet

Kolmus works without the internet. If you installed it from GitHub, you can allow it to look for a newer version once a day. This is off until you allow it, and can be turned off in the settings. It is a request to GitHub that says nothing about you or the device, but as with any request on the internet, GitHub sees the IP address. [GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement) applies to that.

If you ask to add another language, its file is downloaded from GitHub (except in the version on Google Play), and only after you press the button for it. That too says nothing about you, except for the IP address and the language you asked for.

The Android version on Google Play has no internet permission at all, and does not look for newer versions. It has no language inside: when you choose one, at the start or later, it is Google Play that downloads the file. For this [it receives](https://developer.android.com/guide/playcore/asset-delivery) the language you asked for, details about the device and the version of the app. Google also knows who installs from the store, and shows developers summarized figures, such as the number of installs and crashes. [Google's privacy policy](https://policies.google.com/privacy) applies to that. Sound and text are not sent there either.

The version meant for F-Droid has no internet permission either. It does not look for newer versions, and does not download languages.

The version in the Microsoft Store does not look for newer versions, as the Store updates it. It uses the internet only when you ask to add a language. Microsoft itself knows who installs from the Store, and shows developers summarized figures, such as the number of installs and crashes. [Microsoft's privacy statement](https://privacy.microsoft.com/privacystatement) applies to that.

## Trying it on the site

On kolmus.mordechai.dev you can try Kolmus without installing it. After a click on the button, the engine and the model are downloaded to the browser, and the recognition is done there. Sound and text are not sent and not kept, and the text is gone when the page is closed. The site is hosted on GitHub, which sees the IP address of its visitors.

## Children

Kolmus collects no information about anyone, children included.

## Changes and questions

A change in this policy will appear on this page, with a new date at the top. [All changes](https://github.com/motcke/kolmus/commits/master/docs/privacy.md) are public. Questions are welcome in [Issues](https://github.com/motcke/kolmus/issues). That page is public, so please do not write private details there.
