package dev.mordechai.kolmus;
import java.lang.reflect.Field; import java.nio.file.*; import java.util.*; import java.util.regex.*;
/** The app's texts without a phone: from the files of one language, "" for English or "-iw", "-ru"... English where that has none, as in Android. */
public class Texts implements Guide.Words {
    static final Path RES = Paths.get("res");
    private static final Pattern ITEM = Pattern.compile("<string name=\"(\\w+)\"[^>]*>(.*?)</string>|<plurals name=\"(\\w+)\"[^>]*>(.*?)</plurals>", Pattern.DOTALL);
    private static final Pattern FORM = Pattern.compile("<item quantity=\"(\\w+)\"[^>]*>(.*?)</item>", Pattern.DOTALL);
    private static final Map<Integer, String> NAMES = new HashMap<>();
    static { try { for (Field f : R.string.class.getFields()) NAMES.put(f.getInt(null), f.getName()); } catch (IllegalAccessException e) { throw new IllegalStateException(e); } }
    private final Map<String, String> all = new HashMap<>();

    public Texts(String language) {
        for (String d : new String[] {"", language}) for (String f : new String[] {"app.xml", "strings.xml"}) if (Files.exists(RES.resolve("values" + d).resolve(f))) all.putAll(file(RES.resolve("values" + d).resolve(f)));
    }
    /** What is written in a file, as it is there; the forms of a plural are "name/one", "name/other"... */
    static Map<String, String> file(Path p) {
        Map<String, String> m = new LinkedHashMap<>();
        try {
            for (Matcher i = ITEM.matcher(new String(Files.readAllBytes(p), "UTF-8").replaceAll("(?s)<!--.*?-->", "")); i.find();) {
                if (i.group(1) != null) { if (m.put(i.group(1), i.group(2)) != null) throw new IllegalStateException(p + ": " + i.group(1) + " twice"); }
                else for (Matcher q = FORM.matcher(i.group(4)); q.find();) m.put(i.group(3) + "/" + q.group(1), q.group(2));
            }
        } catch (java.io.IOException e) { throw new IllegalStateException(e); }
        return m;
    }
    /** As Android reads it. */
    static String read(String xml) {
        String s = xml.replaceAll("\\s+", " ").trim().replaceAll("(?<!\\\\)\"", "").replace("\\n ", "\n").replace("\\n", "\n").replaceAll("\\\\([@?'\"])", "$1");
        return s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&");
    }
    /** "-iw", "-ru"... without English. */
    static List<String> languages() {
        List<String> l = new ArrayList<>();
        for (String d : RES.toFile().list()) if (d.startsWith("values-") && Files.exists(RES.resolve(d).resolve("strings.xml"))) l.add(d.substring(6));
        Collections.sort(l);
        return l;
    }
    @Override public String get(int id, Object... with) {
        String s = read(all.get(NAMES.get(id)));
        return with.length == 0 ? s : String.format(Locale.ROOT, s, with);
    }
}
