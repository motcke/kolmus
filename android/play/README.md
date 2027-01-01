# הגשה לגוגל פליי: הצהרת הנגישות

הטקסטים להעתקה ל-Play Console, תחת App content, בהצהרה על AccessibilityService API. הם חייבים להתאים למסך ההסכמה (`Guide.WHY`) ולמה שהקוד עושה (`BubbleService`, `Target`).

**לא מסמנים את קולמוס ככלי נגישות** (`isAccessibilityTool`). הסימון שמור לאפליקציות שהמטרה העיקרית שלהן היא עזרה לאנשים עם מוגבלות. קולמוס היא אפליקציית הכתבה לכולם, שעוזרת גם להם.

## מטרת השימוש

App functionality בלבד. לא אנליטיקה, לא פרסום.

## תיאור השימוש (באנגלית, להעתקה)

> Kolmus is a dictation app. It uses the AccessibilityService API for its core feature: to show a small microphone bubble above whatever keyboard the user has open, in any app, and to type the dictated text into the focused text field.
>
> Through the service it reads whether a keyboard is open and where it is on the screen, the type of the focused field (so that the bubble does not appear in password and number fields), and the character before the cursor (to add a space where one is due). On Android 12 and earlier it reads the text of the focused field, in order to insert the dictation at the cursor.
>
> None of this is stored or shared. Speech recognition runs entirely on the device, and the Google Play version has no internet permission.
>
> Kolmus is meant for everyone, and is especially useful to people who find typing difficult. It is not declared as an accessibility tool. It does not act on its own: text is typed only after the user dictates and confirms.

## איסוף ושיתוף נתונים דרך השירות

לא נאסף ולא משותף שום מידע.

## הסרטון

סרטון אחד, עם כתוביות או קריינות, שמראה לפי הסדר:

1. פתיחת האפליקציה, ומסך ההסכמה. גוללים לאט, כך שרואים את כל הטקסט.
2. לחיצה על "לא עכשיו". המדריך נסגר, ופותחים אותו שוב מהכפתור "להמשיך בהתקנה".
3. לחיצה על "מסכים, להמשיך", אישור המיקרופון, והפעלה בהגדרות הנגישות.
4. הכתבה באפליקציה אחרת: הבועה, הטקסט החי, והטקסט שנכנס לשדה.
5. שדה סיסמה, שבו הבועה לא מופיעה.

מצלמים עם הגרסה לחנות, כדי שלא יופיעו השלבים של שחרור החסימה.
