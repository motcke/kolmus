package dev.mordechai.kolmus;
/** The text rules, on a plain JVM. */
public class TextTest {
    static int bad = 0;
    static void eq(String got, String want) { if (!got.equals(want)) { bad++; System.out.println("BAD [" + got.replace("\n","\\n") + "] want [" + want.replace("\n","\\n") + "]"); } }
    public static void main(String[] x) throws Exception {
        eq(Text.polish("אממ, שלום, אההה מה נשמע", "", true, true), "שלום, מה נשמע");
        eq(Text.polish("אמם של הילדים באה, ואמא גם", "", true, true), "אמם של הילדים באה, ואמא גם");
        eq(Text.polish("ממש ממתק um yes umbrella", "", true, true), "ממש ממתק yes umbrella");
        eq(Text.polish("שלום לך, שורה חדשה, מה נשמע?", "", true, true), "שלום לך\nמה נשמע?");
        eq(Text.polish("מה נשמע? שורה חדשה. הכול טוב.", "", true, true), "מה נשמע?\nהכול טוב.");
        eq(Text.polish("הוסף שורה חדשה לטבלה", "", true, true), "הוסף שורה חדשה לטבלה");
        eq(Text.polish("הגיטהאבים עלו, גיטהאב.", "כרישים\nגיטהאב = GitHub", true, true), "הגיטהאבים עלו, GitHub.");
        eq(Text.context("כרישים\n\nגיטהאב = GitHub\n"), "כרישים, GitHub");
        eq(Text.join("ם", "שלום"), " שלום"); eq(Text.join("", "שלום"), "שלום"); eq(Text.join("\n", "שלום"), "שלום"); eq(Text.join("ם", ", כן"), ", כן");
        eq(Text.polish("אני חושב... שכן. ואז...", "", true, true), "אני חושב שכן. ואז");
        int[] at = new int[1];
        eq(Text.splice("", -1, -1, "שלום", at) + at[0], "שלום4"); eq(Text.splice("אבא בא", 3, 3, "שלי", at) + at[0], "אבא שלי בא7");
        eq(Text.splice("אבא בא", 4, 6, "הלך.", at) + at[0], "אבא הלך.8"); eq(Text.splice("אבא", 9, 9, "בא", at) + at[0], "אבא בא6"); eq(Text.splice("אבא בא", 6, 4, "הלך", at) + at[0], "אבא הלך7");
        eq("" + Text.known("הודעה", 0, 0) + Text.known("הודעה", -1, -1) + Text.known("", -1, -1) + Text.known("שלום", 4, 4) + Text.known("שלום", 0, 4) + Text.known("של", 4, 4), "falsefalsetruetruetruefalse");
        Text.Live l = new Text.Live();
        l.accept("[{\"type\":\"partial\",\"open\":[{\"text\":\"שלום\"}],\"tail\":[{\"text\":\"לכ\"}]}]"); eq(l.all() + "/" + l.fresh(), "שלום לכ/3");
        l.accept("[{\"type\":\"commit\",\"words\":[{\"text\":\"שלום\"},{\"text\":\"לכם.\"}]},{\"type\":\"eou\",\"at\":1,\"p\":1}]"); eq(l.all() + "/" + l.fresh(), "שלום לכם./0");
        l.accept("[{\"type\":\"partial\",\"open\":[],\"tail\":[{\"text\":\"Hello\"}]}]"); eq(l.all() + "/" + l.fresh(), "שלום לכם. Hello/6");
        java.util.List<String> all = java.util.Arrays.asList(Lang.ALL);
        eq("" + Lang.circle(all, Lang.split("")), "[he,en,ru,uk]"); eq("" + Lang.circle(all, Lang.split("en")), "[en]"); eq("" + Lang.circle(all, Lang.split("en,he")), "[en,he, en, he]");
        eq(Lang.brief("en,he", "All") + " " + Lang.brief("he", "All") + " " + Lang.brief("he,en,ru", "All"), "EN/עב עב All");
        eq("" + Lang.detect("he,en") + Lang.detect("he") + Lang.detect("he,ru") + Lang.detect("ru,en"), "falsefalsetruetrue");
        eq(Lang.engine("he", "he") + " " + Lang.engine("he", "ru,he,en") + " " + Lang.engine("en", "en,he") + " " + Lang.engine("en", "en,ru") + " " + Lang.engine("he", "he,ru"), "he-Hebr he he en he-Hebr");
        eq(Update.newest("[{\"tag_name\":\"windows-v9.0\"},{\"tag_name\": \"android-v1.4\"},{\"tag_name\":\"android-v1.10\"},{\"tag_name\":\"android-v1.3.3\"}]") + Update.newest("{}"), "1.10");
        eq("" + Update.newer("1.10", "1.4") + Update.newer("1.4", "1.3.3") + Update.newer("1.4", "1.4") + Update.newer("1.4", "1.4.1") + Update.newer("", "1.4"), "truetruefalsefalsefalse");
        System.out.println(bad == 0 ? "ALL GOOD" : bad + " BAD");
        if (bad > 0) System.exit(1);
    }
}
