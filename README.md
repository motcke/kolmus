# קולמוס

הכתבה בעברית, באנגלית או בשתיהן יחד, שכולה נעשית במכשיר: הקול לא יוצא ממנו, ואין מכסה. גם רוסית ואוקראינית.

| | איך מכתיבים | הורדה |
|---|---|---|
| [אנדרואיד](android/README.md) | לוחצים על הבועה שמעל המקלדת ומדברים | [Kolmus.apk](https://github.com/motcke/kolmus/releases/latest/download/Kolmus.apk) |
| [Windows](windows/README.md) | מחזיקים Ctrl+Win ומדברים | [Kolmus.exe](https://github.com/motcke/kolmus/releases?q=windows&expanded=true) |

כל עוד הריפו פרטי, צריך להיות מחוברים ל-GitHub כדי להוריד.

## מה משותף

| קובץ | תפקיד |
|---|---|
| `engine.sh` | מביא את המנוע והמודלים לתיקייה `engine`, ומחיל את התוספת שלנו |
| `patches/hebrew-only.patch` | תוספת למנוע: מצב "עברית בלבד" |
| `clips.sh` | מביא את ההקלטות לבדיקות |

הכללים של השפות, הניקוי והמילון כתובים פעמיים, ב-Java וב-Rust. שינוי באחד צריך לעשות גם בשני: `Lang`, `Text`, `Speech`.

חולשה ידועה של המנוע: במעבר מעברית לאנגלית כמעט בלי הפסקה, הוא מאבד לפעמים את המילים הראשונות באנגלית.

המנוע והמודלים: [TinyASR](https://github.com/dkaraush/tinyasr) של טלגרם (Apache 2.0) ו-[Silero VAD](https://github.com/snakers4/silero-vad) (MIT).
