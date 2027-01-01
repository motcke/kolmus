<p align="center"><img src="docs/icon.png" width="96" alt=""></p>

# קולמוס

[English](README.en.md)

מדברים במקום להקליד, בעברית, באנגלית או בשתיהן באותו משפט. גם רוסית ואוקראינית, ובאנדרואיד עוד כ-70 שפות להורדה. ההקלטה והתמלול נעשים כולם במכשיר, בלי שרת, בלי חשבון ובלי מכסה.

| | איך מכתיבים | הורדה |
|---|---|---|
| [Windows](windows/README.md) 10 ו-11 | מחזיקים Ctrl+Win ומדברים, והטקסט נכתב במקום שהסמן נמצא | [Kolmus.exe](https://github.com/motcke/kolmus/releases?q=windows&expanded=true) |
| [מק](mac/README.md) עם macOS 12 ומעלה | מחזיקים Control+Command ומדברים, והטקסט נכתב במקום שהסמן נמצא | [Kolmus.dmg](https://github.com/motcke/kolmus/releases?q=mac&expanded=true) |
| [אנדרואיד](android/README.md) 11 ומעלה | לוחצים על הבועה שמעל המקלדת ומדברים | [Kolmus.apk](https://github.com/motcke/kolmus/releases?q=android&expanded=true) |

<p align="center"><img src="docs/windows-strip.png" width="420" alt="הפס שמופיע בתחתית המסך בזמן הכתבה ב-Windows"></p>
<p align="center"><img src="docs/windows-settings.png" width="620" alt="חלון ההגדרות ב-Windows"></p>
<p align="center"><img src="docs/mac-settings.png" width="620" alt="חלון ההגדרות במק"></p>

## פרטיות

- **הקול והטקסט לא יוצאים מהמכשיר.** התמלול נעשה במודל שנמצא במכשיר.
- **האינטרנט** משמש לבדיקה אם יש גרסה חדשה, פעם ביום מול GitHub. היא כבויה עד שמאשרים אותה. באנדרואיד הוא משמש גם להורדת שפה נוספת מ-GitHub, רק כשמבקשים אותה. חוץ משני אלה אין בו שימוש, ולא נשלח שום מידע על המשתמש.
- **ב-Windows ובמק** התוכנה מאזינה למקלדת כדי לזהות את הקיצור, וכדי לדעת שהסמן אולי זז. היא לא שומרת מקשים.
- **באנדרואיד** הרשאת הנגישות משמשת כדי לדעת שמקלדת פתוחה, להציג את הבועה ולכתוב בשדה. בשדה סיסמה הבועה לא מופיעה.
- **20 ההכתבות האחרונות** נשמרות במכשיר בטקסט רגיל, כדי שאפשר יהיה להעתיק אותן שוב. אפשר לכבות את זה בהגדרות.

## מגבלות ידועות

- במעבר מעברית לאנגלית כמעט בלי הפסקה, המנוע מאבד לפעמים את המילים הראשונות באנגלית.
- עצירה באמצע משפט יכולה להפוך לנקודה.
- זיהוי אוטומטי בין הרבה שפות טועה יותר. עדיף לסמן רק את השפות שמדברים.

## בנייה ותרומה

הוראות הבנייה והמבנה נמצאים ב-[windows/README.md](windows/README.md), ב-[mac/README.md](mac/README.md) וב-[android/README.md](android/README.md). דיווחים והצעות מתקבלים ב-[Issues](https://github.com/motcke/kolmus/issues), וגם pull requests.

| קובץ | תפקיד |
|---|---|
| `core` | מה שמשותף ל-Windows ולמק: ההכתבה, השפות, הניקוי, המילון וההגדרות |
| `engine.sh` | מביא את המנוע והמודלים לתיקייה `engine`, ומחיל את התוספת שלנו |
| `patches/hebrew-only.patch` | תוספת למנוע: מצב "עברית בלבד" |
| `clips.sh` | מביא הקלטות פתוחות לבדיקות |
| `third_party.py` | כותב את `THIRD-PARTY.txt`, הרישיונות של מה שבתוך האפליקציות |

הכללים של השפות, הניקוי והמילון כתובים פעמיים, ב-Java (`android`) וב-Rust (`core`). שינוי באחד צריך לעשות גם בשני: `Lang`, `Text`, `Speech`, `Update`.

## רישיון

הקוד ברישיון [Apache 2.0](LICENSE). המנוע והמודלים הם [TinyASR](https://github.com/dkaraush/tinyasr) של טלגרם (Apache 2.0) ו-[Silero VAD](https://github.com/snakers4/silero-vad) (MIT). שאר הרכיבים ב-[THIRD-PARTY.txt](THIRD-PARTY.txt). הפרויקט לא קשור לטלגרם.
