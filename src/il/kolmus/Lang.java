package il.kolmus;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/**
 * The languages, and what a choice of them means for the engine. A choice is a list of codes in the user's order,
 * "he,en": one language, or several together, which are then told apart sentence by sentence.
 */
final class Lang {
    static final String[] ALL = {"he", "en", "ru", "uk"};
    private static final String[] NAMES = {"עברית", "אנגלית", "רוסית", "אוקראינית"}, SHORT = {"עב", "EN", "RU", "UA"};
    private Lang() {}

    private static int at(String code) { return Math.max(0, Arrays.asList(ALL).indexOf(code)); }
    static List<String> split(String choice) {
        List<String> l = new ArrayList<String>();
        for (String s : choice.split(",")) if (Arrays.asList(ALL).contains(s) && !l.contains(s)) l.add(s);
        return l;
    }
    static String join(List<String> codes) {
        StringBuilder b = new StringBuilder();
        for (String s : codes) b.append(b.length() > 0 ? "," : "").append(s);
        return b.toString();
    }

    static String name(String code) { return NAMES[at(code)]; }
    /** For the button by the bubble. */
    static String brief(String choice) {
        List<String> l = split(choice);
        return l.size() == 1 ? SHORT[at(l.get(0))] : l.size() == 2 ? SHORT[at(l.get(0))] + "/" + SHORT[at(l.get(1))] : "הכול";
    }

    /** What the button goes through, for the languages that are on: nothing on is everything, by detection. */
    static List<String> circle(List<String> order, List<String> on) {
        List<String> l = new ArrayList<String>();
        if (on.size() != 1) l.add(join(on.isEmpty() ? order : on));
        l.addAll(on);
        return l;
    }

    /**
     * The engine's code for one language of a choice. The Hebrew model also writes English, in the same sentence, so
     * with both in the choice they are one; alone, Hebrew is kept to Hebrew letters (patches/hebrew-only.patch).
     */
    static String engine(String code, String choice) {
        List<String> l = split(choice);
        if (code.equals("he")) return l.contains("en") ? "he" : "he-Hebr";
        return code.equals("en") && l.contains("he") ? "he" : code;
    }
    /** Whether the engine has to be told which language of the choice is being spoken. */
    static boolean detect(String choice) {
        for (String s : split(choice)) if (!engine(s, choice).equals(engine(split(choice).get(0), choice))) return true;
        return false;
    }
    /** The model file an engine code is in. */
    static String pack(String engineCode) { return engineCode.startsWith("he") ? "he" : "en"; }
}
