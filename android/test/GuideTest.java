package il.kolmus;
import java.util.*;
/** The way through the setup guide. With an argument: prints its pages, to look at them without a phone. */
public class GuideTest {
    static int bad = 0;
    static void eq(Object got, Object want) { if (!got.equals(want)) { bad++; System.out.println("BAD " + got + " want " + want); } }
    static Guide.Phone phone(int sdk, boolean store) { Guide.Phone p = new Guide.Phone(); p.sdk = sdk; p.store = store; p.hebrew = true; return p; }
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
        if (x.length > 0) { show(); return; }
        eq(way(phone(35, false), true), "012324");     // from GitHub: blocked, released, on
        eq(way(phone(35, false), false), "0124");      // installed with adb: nothing blocks
        eq(way(phone(35, true), false), "0124");
        eq(way(phone(31, false), false), "0124");
        Guide.Phone p = phone(35, true); p.agreed = p.mic = p.tried = true;
        eq(Guide.next(p), Guide.ON);                   // from the store it is never "blocked"
        p = phone(35, false); p.agreed = p.mic = p.tried = p.stuck = true;
        eq(Guide.next(p), Guide.ON);
        p = phone(35, false); p.mic = p.on = true;
        eq(Guide.next(p), Guide.WHY); eq(Guide.ready(p), false);
        // what Google Play looks for before the service is turned on, and nobody from the store hears of a block
        String why = "" + Guide.page(Guide.WHY, phone(35, true)).body;
        eq(why.contains("AccessibilityService API") && why.contains("לא נשלח") && why.contains("הטקסט המסומן") && why.contains("סגור"), true);
        eq(("" + Guide.page(Guide.ON, phone(35, true)).body).contains("יחסום"), false);
        eq(("" + Guide.page(Guide.ON, phone(35, false)).body).contains("יחסום"), true);
        eq(Guide.place(Guide.WHY) + Guide.place(Guide.ON) + Guide.place(Guide.BLOCKED) + Guide.place(Guide.TRY), "שלב 1 מתוך 4שלב 3 מתוך 4שלב 3 מתוך 4שלב 4 מתוך 4");
        String r = Guide.report(Guide.BLOCKED, phone(35, false), "1.5", "samsung SM-S931B", "he,en", 0, "");
        eq(r.contains("שלב 3 מתוך 4 (שחרור חסימה)") && r.contains("samsung SM-S931B") && r.contains("API 35") && !r.contains("קריסה") && r.contains("אף אחת") && r.contains("מיקרופון לא"), true);
        eq(Guide.report(-1, phone(35, true), "1.5", "x", "he", 12, "java.lang.X").contains("המסך הראשי"), true);
        System.out.println(bad == 0 ? "GUIDE GOOD" : bad + " BAD");
        if (bad > 0) System.exit(1);
    }
    static void show() {
        for (int s : new int[] {0, 1, 2, 3, 4}) {
            Guide.Page g = Guide.page(s, phone(35, false));
            System.out.println("=" + Guide.place(s) + "\t" + g.title + "\t" + g.go + "\t" + g.other);
            for (String l : g.body) System.out.println(l);
        }
    }
}
