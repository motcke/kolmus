package dev.mordechai.kolmus;
import java.util.*;
/** The way through the setup guide. With an argument, "en" or "iw" or "ru"...: prints its pages in that language, to look at them without a phone. */
public class GuideTest {
    static int bad = 0;
    static final Texts HEBREW = new Texts("-iw");
    static void eq(Object got, Object want) { if (!got.equals(want)) { bad++; System.out.println("BAD " + got + " want " + want); } }
    static Guide.Phone phone(int sdk, boolean store) { Guide.Phone p = new Guide.Phone(); p.sdk = sdk; p.store = store; p.words = HEBREW; return p; }
    static String way(Guide.Phone p, boolean blocked) {
        StringBuilder b = new StringBuilder();
        for (int i = 0; i < 9; i++) {
            int s = Guide.next(p);
            b.append(s);
            if (s == Guide.WHY) p.agreed = true;
            else if (s == Guide.MIC) p.mic = true;
            else if (s == Guide.ON) { if (blocked) p.tried = true; else p.on = true; }
            else if (s == Guide.BLOCKED) { blocked = false; p.tried = false; p.released = true; }
            else break;
        }
        return b.toString();
    }
    public static void main(String[] x) {
        if (x.length > 0) { show(new Texts(x[0].equals("en") ? "" : "-" + x[0])); return; }
        eq(way(phone(35, false), true), "012324");     // from GitHub: blocked, released, on
        eq(way(phone(35, false), false), "0124");      // installed with adb: nothing blocks
        eq(way(phone(35, true), false), "0124");
        eq(way(phone(31, false), false), "0124");
        Guide.Phone p = phone(35, true); p.agreed = p.mic = p.tried = true;
        eq(Guide.next(p), Guide.ON);                   // from the store it is never "blocked"
        p = phone(35, false); p.agreed = p.mic = p.tried = p.stuck = true;
        eq(Guide.next(p), Guide.ON);
        // from Google Play the languages are chosen first, and may still be on their way at the end
        p = phone(35, true); p.apart = p.choose = p.empty = true; eq(Guide.next(p), Guide.CHOOSE); eq(Guide.place(Guide.CHOOSE, p), "שלב 1 מתוך 5"); eq(Guide.place(Guide.WHY, p) + Guide.place(Guide.TRY, p), "שלב 2 מתוך 5שלב 5 מתוך 5");
        p.agreed = p.mic = p.on = true; eq(Guide.ready(p), false); p.choose = false; eq(Guide.ready(p), true); eq(Guide.next(p), Guide.TRY);
        int lines = Guide.page(Guide.TRY, p).body.size(); p.empty = false; eq(Guide.page(Guide.TRY, p).body.size(), lines - 1);
        eq(Guide.report(Guide.CHOOSE, p, "1.6", "x", "", 0, "").contains("step 1 of 5 (choosing languages)"), true);
        p = phone(35, false); p.mic = p.on = true;
        eq(Guide.next(p), Guide.WHY); eq(Guide.ready(p), false);
        // what Google Play looks for before the service is turned on, and nobody from the store hears of a block
        String why = "" + Guide.page(Guide.WHY, phone(35, true)).body;
        eq(why.contains("AccessibilityService API") && why.contains("לא נשלח") && why.contains("הטקסט המסומן") && why.contains("סגור"), true);
        eq(("" + Guide.page(Guide.ON, phone(35, true)).body).contains("יחסום"), false);
        eq(("" + Guide.page(Guide.ON, phone(35, false)).body).contains("יחסום"), true);
        // the row is grey, and has to be tapped all the same: both pages say so, until the block is released
        p = phone(35, false);
        eq(("" + Guide.page(Guide.ON, p).body).contains("גם אם הוא אפור"), true);
        eq(("" + Guide.page(Guide.BLOCKED, p).body).contains("למרות שהוא אפור") && ("" + Guide.page(Guide.BLOCKED, p).body).contains("*לנסות שוב להפעיל*"), true);
        p.released = true; eq(("" + Guide.page(Guide.ON, p).body).contains("אפור"), false);
        eq(("" + Guide.page(Guide.ON, phone(35, true)).body).contains("אפור"), false);
        eq(Guide.place(Guide.WHY, p) + Guide.place(Guide.ON, p) + Guide.place(Guide.BLOCKED, p) + Guide.place(Guide.TRY, p), "שלב 1 מתוך 4שלב 3 מתוך 4שלב 3 מתוך 4שלב 4 מתוך 4");
        String r = Guide.report(Guide.BLOCKED, phone(35, false), "1.5", "samsung SM-S931B", "he,en", 0, "");
        eq(r.startsWith("מה קרה?\n\n\nמה עשית לפני זה?\n\n\n--- פרטים") && r.contains("step 3 of 4 (releasing the block)") && r.contains("samsung SM-S931B") && r.contains("API 35") && !r.contains("crash") && r.contains("none") && r.contains("microphone no"), true);
        eq(Guide.report(-1, phone(35, true), "1.5", "x", "he", 12, "java.lang.X").contains("the main screen"), true);
        // every page in every language, with everything filled in
        List<String> languages = Texts.languages(); languages.add("");
        for (String l : languages) for (int sdk : new int[] {30, 35}) for (int step = 0; step < 6; step++) for (int k = 0; k < 8; k++) {
            p = phone(sdk, false); p.words = new Texts(l); p.refused = (k & 1) > 0; p.stuck = (k & 2) > 0; p.released = (k & 4) > 0;
            Guide.Page g = Guide.page(step, p);
            String all = Guide.place(step, p) + g.title + g.go + g.other + g.body;
            eq(all.contains("%") || all.contains("\\") || g.title.isEmpty() || g.go.isEmpty(), false);
            for (String s : g.body) eq(s.chars().filter(c -> c == '*').count() % 2, 0L);
            if (step == Guide.WHY) eq(g.body.size() == 8 && g.body.get(1).contains("AccessibilityService API") && !g.other.isEmpty(), true);
        }
        System.out.println(bad == 0 ? "GUIDE GOOD" : bad + " BAD");
        if (bad > 0) System.exit(1);
    }
    static void show(Texts t) {
        for (int s : new int[] {5, 0, 1, 2, 3, 4}) {
            Guide.Phone p = phone(35, false); p.words = t;
            Guide.Page g = Guide.page(s, p);
            System.out.println("=" + Guide.place(s, p) + "\t" + g.title + "\t" + g.go + "\t" + g.other);
            for (String l : g.body) System.out.println(l);
        }
    }
}
