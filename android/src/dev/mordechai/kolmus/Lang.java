package dev.mordechai.kolmus;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/**
 * The languages, and what a choice of them means for the engine. A choice is a list of codes in the user's order,
 * "he,en": one language, or several together, which are then told apart sentence by sentence. ALL is what the app comes
 * with (but for the version for Google Play, where these are downloaded too: Inside.java), the same as core/src/lang.rs; the languages of Pack.java are downloaded, and core/src/pack.rs has the same list.
 */
final class Lang {
    static final String[] ALL = {"he", "en", "ru", "uk"};
    private static final int[] NAMES = {R.string.lang_he, R.string.lang_en, R.string.lang_ru, R.string.lang_uk};
    private static final String[] SHORT = {"עב", "EN", "RU", "UA"};
    private Lang() {}

    private static int at(String code) { return Math.max(0, Arrays.asList(ALL).indexOf(code)); }
    /** Whether it is one of those four. */
    static boolean own(String code) { return Arrays.asList(ALL).contains(code); }
    static List<String> split(String choice) {
        List<String> l = new ArrayList<String>();
        for (String s : choice.split(",")) if ((own(s) || Pack.of(s) != null) && !l.contains(s)) l.add(s);
        return l;
    }
    static String join(List<String> codes) {
        StringBuilder b = new StringBuilder();
        for (String s : codes) b.append(b.length() > 0 ? "," : "").append(s);
        return b.toString();
    }

    /** R.string. */
    static int name(String code) { Pack p = Pack.of(code); return p != null ? p.name(code) : NAMES[at(code)]; }
    private static String mark(String code) { Pack p = Pack.of(code); return p != null ? p.brief(code) : SHORT[at(code)]; }
    /** For the button by the bubble; `all` is what it says for more than two. */
    static String brief(String choice, String all) {
        List<String> l = split(choice);
        return l.size() == 1 ? mark(l.get(0)) : l.size() == 2 ? mark(l.get(0)) + "/" + mark(l.get(1)) : all;
    }

    /** All the languages there are, in the user's order; `added` are the downloaded ones. Where no language is inside, it may be empty. */
    static List<String> order(String saved, List<String> added) {
        List<String> l = new ArrayList<String>(), all = new ArrayList<String>();
        if (Inside.LANGUAGES) all.addAll(Arrays.asList(ALL));
        all.addAll(added);
        for (String s : split(saved)) if (all.contains(s)) l.add(s);
        for (String s : all) if (!l.contains(s)) l.add(s);
        return l;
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
    /** Our code for a language of the phone, from a java.util.Locale, or null. */
    static String of(String language, String script, String country) {
        String l = language;
        if (l.equals("iw")) l = "he";
        else if (l.equals("in")) l = "id";
        else if (l.equals("no") || l.equals("nb")) l = "no-Bokmål";
        else if (l.equals("nn")) l = "no-Nynorsk";
        else if (l.equals("ku") || l.equals("kmr")) l = "ku-Kurmanji";
        else if (l.equals("ckb")) l = "ku-Sorani";
        else if (l.equals("sr") && script.equals("Latn")) l = "sr_latn";
        else if (l.equals("uz")) l = script.equals("Cyrl") ? "uz-Cyrl" : "uz-Latn";
        else if (l.equals("zh")) l = script.equals("Hant") || script.isEmpty() && Arrays.asList("TW", "HK", "MO").contains(country) ? "zh-Hant" : "zh-Hans";
        return own(l) || Pack.of(l) != null ? l : null;
    }
    /** What is marked when the user is first asked: what the phone speaks. Hebrew comes with English, as people here mix them in a sentence. */
    static List<String> guess(List<String> phone) {
        List<String> l = new ArrayList<String>(phone);
        if (l.contains("he") && !l.contains("en")) l.add(l.indexOf("he") + 1, "en");
        return l;
    }
    /** What stands first there, above the whole list. In Israel many phones are in English. */
    static List<String> offer(List<String> phone, boolean israel) {
        List<String> l = guess(phone);
        if (israel && !l.contains("he")) l.add("he");
        if (!l.contains("en")) l.add("en");
        return l;
    }

    /** The model file an engine code is in. */
    static String pack(String engineCode) { Pack p = Pack.of(engineCode); return p != null ? p.file : engineCode.startsWith("he") ? "he" : "en"; }
}
