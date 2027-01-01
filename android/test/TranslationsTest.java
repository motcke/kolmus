package dev.mordechai.kolmus;
import java.nio.file.*; import java.util.*; import java.util.regex.*; import java.util.stream.*;
/** That every language says everything, with what the app fills in, and that no text is left inside the code. */
public class TranslationsTest {
    static int bad = 0;
    static void no(String what) { bad++; System.out.println("BAD " + what); }

    /** The forms that a number takes in a language: unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html. */
    static final Map<String, String> FORMS = new HashMap<>();
    static {
        for (String l : "en de nl sv da nb fi et hu tr el bg".split(" ")) FORMS.put(l, "one other");
        for (String l : "es fr it pt".split(" ")) FORMS.put(l, "many one other");
        for (String l : "ru uk be pl cs sk lt".split(" ")) FORMS.put(l, "few many one other");
        for (String l : "ja ko zh vi th in".split(" ")) FORMS.put(l, "other");
        FORMS.put("iw", "one other two"); FORMS.put("ar", "few many one other two zero"); FORMS.put("ro", "few one other");
    }

    /** Hebrew that belongs in the code: what is said in Hebrew and looked for, the mark of Hebrew on the bubble, and a hyphen. */
    static final Set<String> HEBREW = new HashSet<>(Arrays.asList(
            "Text.java א+מ{2,}|אמ{2,}ם|אה{2,}|אהמ+|ה?מ{3,}", "Text.java (^|[.,?!:;])\\\\s*(?:שורה חדשה|[Nn]ew line)\\\\s*(?:[.,!]+\\\\s*|$)",
            "Text.java ([{\\\"'«“‘@#/־-", "Lang.java עב", "Pack.java עב"));

    static List<String> all(String regex, String s) { List<String> l = new ArrayList<>(); for (Matcher m = Pattern.compile(regex).matcher(s); m.find();) l.add(m.group()); Collections.sort(l); return l; }
    static String forms(Map<String, String> m, String name) { return m.keySet().stream().filter(k -> k.startsWith(name + "/")).map(k -> k.substring(name.length() + 1)).sorted().collect(Collectors.joining(" ")); }

    static void language(String l, Map<String, String> english, Map<String, String> m) {
        String code = l.isEmpty() ? "en" : l.substring(1).split("-")[0];
        Set<String> want = new TreeSet<>(), have = new TreeSet<>();
        for (String k : english.keySet()) want.add(k.split("/")[0]);
        for (String k : m.keySet()) have.add(k.split("/")[0]);
        for (String k : want) if (!have.contains(k)) no(l + ": " + k + " is missing");
        for (String k : have) if (!want.contains(k)) no(l + ": " + k + " is not in English");
        for (Map.Entry<String, String> e : m.entrySet()) {
            String k = e.getKey(), name = k.split("/")[0], s = e.getValue(), en = k.equals(name) ? english.get(k) : english.get(name + "/other"), where = l + ": " + k + ": " + s;
            if (en == null) continue;
            if (s.trim().isEmpty()) no(where + " is empty");
            // "one" may say the number in words
            if (!all("%[^%]*?[a-zA-Z]", s).equals(all("%[^%]*?[a-zA-Z]", en)) && !k.matches(".*/(one|two|zero)")) no(where + " does not have the same %1$s as: " + en);
            if (s.contains("%1$") != s.contains("%") && !s.contains("%2$")) no(where + ": % is written %%, and only where there is %1$s");
            if (!all("%(?!%|[1-9]\\$s)", s.replace("%%", "")).isEmpty()) no(where + ": only %1$s, %2$s and %%");
            if (all("\\*", s).size() != all("\\*", en).size()) no(where + " does not have the same *stars* as: " + en);
            if (all("\\\\n", s).size() != all("\\\\n", en).size()) no(where + " does not have the same new lines as: " + en);
            if (Pattern.compile("(?<!\\\\)'|^[@?]").matcher(s).find()) no(where + ": ' is written \\', and @ and ? at the beginning \\@ and \\?");
            if (!code.equals("iw") && Pattern.compile("\\p{InHebrew}").matcher(s).find()) no(where + " has Hebrew");
        }
        for (String k : have) if (!m.containsKey(k)) {
            if (!FORMS.containsKey(code)) no(l + ": write its plural forms in TranslationsTest.FORMS");
            else if (!forms(m, k).equals(FORMS.get(code))) no(l + ": " + k + " has the forms " + forms(m, k) + ", and needs " + FORMS.get(code));
        }
    }

    public static void main(String[] x) throws Exception {
        Map<String, String> english = Texts.file(Texts.RES.resolve("values/strings.xml"));
        List<String> languages = Texts.languages();
        language("", english, english);
        for (String l : languages) language(l, english, Texts.file(Texts.RES.resolve("values" + l).resolve("strings.xml")));
        // what Google Play requires is said in all of them, and the name is in Hebrew letters only in Hebrew
        for (String l : languages) {
            Texts t = new Texts(l);
            if (!t.get(R.string.why_intro).contains("AccessibilityService API")) no(l + ": why_intro does not name the AccessibilityService API");
            if (!t.get(R.string.app).equals(l.equals("-iw") ? "קולמוס" : "Kolmus")) no(l + ": the name is " + t.get(R.string.app));
            if (t.get(R.string.all).length() > 5) no(l + ": " + t.get(R.string.all) + " is too long for the bubble");
        }
        Set<String> found = new HashSet<>();
        StringBuilder code = new StringBuilder();
        for (String src : new String[] { "src", "src-web", "src-play" }) try (Stream<Path> files = Files.walk(Paths.get(src))) {
            for (Path p : files.filter(f -> f.toString().endsWith(".java")).collect(Collectors.toList())) {
                String s = new String(Files.readAllBytes(p), "UTF-8");
                code.append(s);
                // comments first, so that a quote in one does not begin a literal
                for (Matcher m = Pattern.compile("//[^\n]*|/\\*(?s:.*?)\\*/|'(?:\\\\.|[^'\\\\])+'|\"((?:\\\\.|[^\"\\\\])*)\"").matcher(s); m.find();)
                    if (m.group(1) != null && Pattern.compile("\\p{InHebrew}").matcher(m.group(1)).find()) { String it = p.getFileName() + " " + m.group(1); found.add(it); if (!HEBREW.contains(it)) no("a text inside the code: " + it); }
            }
        }
        for (String s : HEBREW) if (!found.contains(s)) no("not in the code any more: " + s);
        for (String k : english.keySet()) if (!k.startsWith("pic_") && !Pattern.compile("R\\.(string|plurals)\\." + k.split("/")[0] + "\\b").matcher(code).find() && !new String(Files.readAllBytes(Paths.get("res/xml/service.xml")), "UTF-8").contains("@string/" + k + "\"")) no(k + " is not used");
        System.out.println(bad == 0 ? "TRANSLATIONS GOOD: " + english.size() + " texts, " + (languages.size() + 1) + " languages" : bad + " BAD");
        if (bad > 0) System.exit(1);
    }
}
