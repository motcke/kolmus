# קולמוס ב-winget

ב-winget מתקינים תוכנות ל-Windows בפקודה. אחרי שהקבצים יתקבלו שם:

```text
winget install MordechaiAlter.Kolmus
```

אחר כך מריצים `kolmus`. winget מתקין קובץ בודד כמו שלנו בלי סמל בתפריט "התחל", אבל מההפעלה הראשונה קולמוס עולה לבד יחד עם Windows. אפשר לכבות את זה בהגדרות.

## הקבצים

הסקריפט `make.py` כותב אותם לגרסה ששוחררה כבר. טביעת האצבע של `Kolmus.exe` נלקחת מ-GitHub:

```bash
python windows/winget/make.py 1.3.1 winget
```

ה-workflow בשם [winget](https://github.com/motcke/kolmus/actions/workflows/winget.yml) עושה את זה לבד, ואז בודק על Windows אמיתי: winget מאשר את הקבצים, מתקין מהם, מפעיל את קולמוס ומסיר אותו. הקבצים נשמרים בריצה, תחת Artifacts. הוא לא שולח כלום.

## ההגשה

1. עושים Fork ל-[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs).
2. מעתיקים אליו את התיקייה `manifests` מה-Artifact, בענף חדש.
3. פותחים Pull Request, עם גרסה אחת בלבד. בדיקה אוטומטית רצה שם, ואחריה עובר אדם.
4. אם הבוט מבקש לאשר את הסכם התורמים של Microsoft, רק אתה יכול לאשר אותו.

בכל גרסה חדשה של Windows מגישים שוב, עם הקבצים של אותה גרסה.
