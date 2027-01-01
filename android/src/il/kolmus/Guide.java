package il.kolmus;

import java.util.ArrayList;
import java.util.List;

/**
 * What the setup guide says, one page for every thing to do, and which page is next. GuideActivity shows it. No Android
 * here, so it runs in a plain JVM test.
 */
final class Guide {
    static final int WHY = 0, MIC = 1, ON = 2, BLOCKED = 3, TRY = 4;

    /** What the phone is, and what was already done. */
    static final class Phone {
        boolean hebrew;      // the language of its settings
        int sdk;
        boolean store;       // the app came from Google Play
        boolean agreed, mic, on;
        boolean refused;     // the microphone, for good: Android does not ask again
        boolean stuck;       // the switch is on, but Android has not started the service
        boolean released;    // came back from releasing it after a block
        boolean tried;       // came back from the accessibility settings, and the service is not on
        /** From Android 13, an app that came from outside a store cannot be given accessibility until it is released. */
        boolean blocks() { return sdk >= 33 && !store; }
        String ui(String english, String hebrew) { return this.hebrew ? hebrew : english; }
    }

    static final class Page {
        final int step;
        String title, go, other;
        /** In order: lines, with *stars* around what to look for on the screen, and pictures, as "@name". */
        final List<String> body = new ArrayList<String>();
        Page(int s, String t) { step = s; title = t; }
        Page add(String... lines) { for (String l : lines) body.add(l); return this; }
        /** go: the yellow button. other: the quiet one, or null. */
        Page keys(String g, String o) { go = g; other = o; return this; }
    }

    private Guide() {}

    private static final String[] NAMES = {"הסכמה לנגישות", "מיקרופון", "הפעלה בנגישות", "שחרור חסימה", "ניסיון"};
    /** What is known of a problem before the user says a word. Nothing that was dictated, and the user sees it all before sending. */
    static String report(int step, Phone p, String version, String model, String languages, int dictated, String crash) {
        StringBuilder b = new StringBuilder("מה קרה?\n\n\nמה עשית לפני זה?\n\n\n--- פרטים שקולמוס מילא, אפשר למחוק ---\n");
        b.append("איפה: ").append(step < 0 ? "המסך הראשי" : "מדריך, " + place(step) + " (" + NAMES[step] + ")").append('\n');
        b.append("גרסה: ").append(version).append(p.store ? ", מגוגל פליי" : ", לא מגוגל פליי").append('\n');
        b.append("טלפון: ").append(model).append(", אנדרואיד API ").append(p.sdk).append('\n');
        b.append("שפות: ").append(languages).append('\n');
        b.append("מה כבר סודר: הסכמה ").append(yes(p.agreed)).append(", מיקרופון ").append(yes(p.mic)).append(", נגישות ").append(p.stuck ? "תקועה" : yes(p.on)).append('\n');
        b.append("הכתבות עד עכשיו: ").append(dictated == 0 ? "אף אחת" : dictated == 1 ? "אחת" : dictated < 10 ? "כמה" : dictated < 100 ? "עשרות" : "מאות").append('\n');
        if (!crash.isEmpty()) b.append("\nהקריסה האחרונה:\n").append(crash);
        return b.toString();
    }
    private static String yes(boolean v) { return v ? "כן" : "לא"; }

    static int next(Phone p) {
        if (!p.agreed) return WHY;
        if (!p.mic) return MIC;
        if (!p.on) return p.tried && p.blocks() && !p.stuck ? BLOCKED : ON;
        return TRY;
    }

    static boolean ready(Phone p) { return p.agreed && p.mic && p.on; }

    /** "2 of 4": being blocked is part of turning it on. */
    static String place(int step) { return "שלב " + (step >= BLOCKED ? step : step + 1) + " מתוך 4"; }

    static Page page(int step, Phone p) {
        String installed = p.ui("Installed apps", "אפליקציות מותקנות"), allow = p.ui("Allow", "אישור");
        switch (step) {
            case WHY:
                // Google Play asks for this page: what the accessibility service reads and why, apart from any other
                // matter, before it is turned on, and with a button to agree and one to refuse.
                return new Page(WHY, "למה צריך הרשאת נגישות").add("@guide_bubble",
                        "קולמוס משתמש בשירות הנגישות של אנדרואיד (AccessibilityService API) כדי להציג את הבועה מעל המקלדת שלך ולהקליד בשבילך, בכל אפליקציה, גם כשקולמוס עצמו סגור. זה נוח לכולם, ועוזר במיוחד למי שקשה לו להקליד.",
                        "*מה הוא קורא:*",
                        "• אם יש מקלדת פתוחה, ואיפה היא על המסך.",
                        "• איזה סוג שדה פעיל, כדי לא להופיע בשדה של סיסמה או מספר.",
                        p.sdk >= 33 ? "• את התו שלפני הסמן, ואת הטקסט המסומן אם יש, כדי לדעת אם צריך רווח." : "• את הטקסט שבשדה הפעיל, כדי להוסיף את מה שאמרת במקום של הסמן.",
                        "*מה הוא עושה:* מכניס לשדה את מה שהכתבת, או מעתיק אותו ללוח אם אין לאן להכניס.",
                        "מה שנקרא דרך הנגישות לא נשמר, ולא נשלח לשום מקום.").keys("מסכים, להמשיך", "לא עכשיו");
            case MIC:
                if (p.refused) return new Page(MIC, "לאשר מיקרופון").add(
                        "אנדרואיד כבר לא ישאל, אז מאשרים ידנית:",
                        "1. לחץ על הכפתור למטה.",
                        "2. היכנס אל *" + p.ui("Permissions", "הרשאות") + "*, ואז *" + p.ui("Microphone", "מיקרופון") + "*.",
                        "3. בחר *" + p.ui("Allow only while using the app", "אישור רק בזמן השימוש באפליקציה") + "*, וחזור לכאן.").keys("לפתוח את פרטי האפליקציה", null);
                return new Page(MIC, "לאשר מיקרופון").add("אנדרואיד ישאל אם לאפשר הקלטה. בחר *" + p.ui("While using the app", "בזמן השימוש באפליקציה") + "*.",
                        "@guide_mic", "ההקלטה נעשית רק כשאתה מכתיב, והתמלול כולו בטלפון.").keys("לאשר מיקרופון", null);
            case ON:
                if (p.stuck) return new Page(ON, "להפעיל מחדש").add("הנגישות מסומנת, אבל אנדרואיד לא מפעיל אותה.",
                        "1. לחץ על הכפתור למטה, והיכנס אל *" + installed + "*.",
                        "2. היכנס אל *קולמוס*, כבה את המתג, חכה שנייה, והפעל שוב.",
                        "@guide_switch").keys("לפתוח נגישות", null);
                Page on = new Page(ON, "להפעיל את קולמוס");
                if (p.released) on.add("אם שחררת את החסימה, עכשיו ההפעלה תעבוד.");
                else if (p.blocks()) on.add("*שים לב:* התקנת את קולמוס לא מחנות, ולכן אנדרואיד כנראה יחסום את הניסיון הראשון. זה צפוי. חזור לכאן, והמסך הבא יראה איך משחררים.");
                return on.add("1. לחץ על הכפתור למטה, והיכנס אל *" + installed + "*."
                                + (p.sdk >= 33 ? "" : " אם אין שם כזה, חפש *" + p.ui("Downloaded apps", "אפליקציות שהורדו") + "*."),
                        "@guide_list", "2. היכנס אל *קולמוס*, הפעל את המתג, ואשר ב-*" + allow + "*.", "@guide_switch")
                        .keys("לפתוח נגישות", !p.blocks() ? null : p.released ? "עדיין חסום" : "כבר נחסמתי");
            case BLOCKED:
                return new Page(BLOCKED, "אנדרואיד חסם? משחררים פעם אחת").add(
                        "1. אם מופיעה הודעה כזאת, סגור אותה וחזור לכאן.", "@guide_denied",
                        "2. לחץ על הכפתור למטה. בפינה למעלה לחץ על *שלוש הנקודות*, ובחר *" + p.ui("Allow restricted settings", "אפשר הגדרות מוגבלות") + "*.", "@guide_menu",
                        "3. אשר בטביעת אצבע או בקוד, וחזור לכאן.",
                        "אין שלוש נקודות? הן מופיעות רק אחרי ניסיון הפעלה שנחסם. בחלק מהטלפונים האפשרות בתחתית העמוד.")
                        .keys("לפתוח את פרטי האפליקציה", "לנסות שוב להפעיל");
            default:
                return new Page(TRY, "הכול מוכן, בוא ננסה").add("לחץ על השדה. כשהמקלדת נפתחת, לחץ על הבועה, אמור משפט, ולחץ עליה שוב.", "@field", "@guide_bubble").keys("סיום", null);
        }
    }
}
