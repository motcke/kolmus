package il.kolmus;

/**
 * What the button by the bubble goes through. The Hebrew model also writes English, in the same sentence, so "both" is
 * one model and needs no guessing; "Hebrew" is the same model kept to Hebrew letters (patches/hebrew-only.patch).
 * The other model has English, Russian and Ukrainian, one at a time.
 */
final class Lang {
    static final String[] ALL = {"both", "he", "en", "ru", "uk"};
    private static final String[] NAMES = {"עברית ואנגלית ביחד", "עברית בלבד", "אנגלית בלבד", "רוסית", "אוקראינית"},
            SHORT = {"עב/EN", "עב", "EN", "RU", "UA"}, CODES = {"he", "he-Hebr", "en", "ru", "uk"};
    private Lang() {}

    private static int at(String mode) {
        for (int i = 0; i < ALL.length; i++) if (ALL[i].equals(mode)) return i;
        return 0;
    }
    static String name(String mode) { return NAMES[at(mode)]; }
    static String brief(String mode) { return SHORT[at(mode)]; }
    /** The engine's code. */
    static String code(String mode) { return CODES[at(mode)]; }
    /** The model file it is in. */
    static String pack(String mode) { return at(mode) < 2 ? "he" : "en"; }
    /** In the circle until turned off. */
    static boolean usual(String mode) { return at(mode) < 3; }
}
