package dev.mordechai.kolmus;

import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** What happens to the words between the engine and the text field. No Android here, so it runs in a plain JVM test. */
final class Text {
    private Text() {}
    // a letter or digit on either side means we are inside a word (\b does not know Hebrew without flags)
    private static final String L = "(?<![\\p{L}\\p{N}])", R = "(?![\\p{L}\\p{N}])";
    private static final String ERM = "א+מ{2,}|אמ{2,}ם|אה{2,}|אהמ+|ה?מ{3,}";
    private static final Pattern FILLER = Pattern.compile(L + "(?:" + ERM + "|[Uu]m+|[Uu]h+|[Hh]mm+)" + R + "[,.…]*\\s*");
    private static final Pattern HEBREW_FILLER = Pattern.compile(L + "(?:" + ERM + ")" + R + "[,.…]*\\s*");
// only when said on its own, between pauses: "add a new line to the table" stays as it is
    private static final Pattern NEW_LINE = Pattern.compile("(^|[.,?!:;])\\s*(?:שורה חדשה|[Nn]ew line)\\s*(?:[.,!]+\\s*|$)");

    /** What was heard so far: finished sentences, the open one (still being corrected), and the newest guesses. */
    static final class Live {
        private final StringBuilder done = new StringBuilder();
        private String open = "", all = "";
        private int kept;

        /** Takes the engine's events. True if the text changed. */
        boolean accept(String json) throws JSONException {
            JSONArray events = new JSONArray(json);
            boolean changed = false;
            for (int i = 0; i < events.length(); i++) {
                JSONObject e = events.getJSONObject(i);
                String type = e.getString("type");
                if (type.equals("commit")) {
                    append(done, e.getJSONArray("words"));
                    open = all = done.toString();
                } else if (type.equals("partial")) {
                    StringBuilder b = new StringBuilder(done);
                    append(b, e.getJSONArray("open"));
                    open = b.toString();
                    append(b, e.getJSONArray("tail"));
                    all = b.toString();
                } else continue;
                changed = true;
            }
            return changed;
        }
        /** Everything finished so far stays for good. */
        void keep() { kept = done.length(); }
        /** Forgets what came after keep(): another language will write it again. */
        void rewind() { done.setLength(kept); open = all = done.toString(); }

        /** The time (s) the last finished word in these events ends at, or -1 when no sentence ended. */
        static double ended(String json) throws JSONException {
            JSONArray events = new JSONArray(json);
            double at = -1;
            for (int i = 0; i < events.length(); i++) {
                JSONObject e = events.getJSONObject(i);
                JSONArray w = e.getString("type").equals("commit") ? e.getJSONArray("words") : null;
                if (w != null && w.length() > 0) at = w.getJSONObject(w.length() - 1).getDouble("end");
            }
            return at;
        }
        String all() { return all; }
        /** How many characters at the end are the newest guesses. */
        int fresh() { return all.length() - open.length(); }
    }

    private static void append(StringBuilder out, JSONArray words) throws JSONException {
        for (int i = 0; i < words.length(); i++) {
            JSONObject w = words.getJSONObject(i);
            String t = w.getString("text");
            if (t.isEmpty()) continue;
            boolean space = out.length() > 0 && !w.optBoolean("join", false)
                    && !Character.isWhitespace(out.charAt(out.length() - 1)) && !Character.isWhitespace(t.charAt(0));
            if (space) out.append(' ');
            out.append(t);
        }
    }

    static String polish(String s, String dictionary, boolean fillers, boolean commands) { return polish(s, dictionary, fillers, commands, "he,en"); }
    /** choice: the languages it was said in. */
    static String polish(String s, String dictionary, boolean fillers, boolean commands, String choice) {
        s = s.replaceAll("\\s*(?:\\.{3}|…)", "");   // the engine's mark for "stopped in mid-thought"; nobody dictates it
        s = s.replaceAll("([。？！።။։])\\.", "$1");   // the engine adds its own to a full stop of another writing
        // "um" is a word in German and Portuguese, and maybe in others that are not in the app
        boolean own = true;
        for (String l : Lang.split(choice)) own &= Lang.own(l);
        if (fillers) s = (own ? FILLER : HEBREW_FILLER).matcher(s).replaceAll("");
        if (commands) {
            Matcher m = NEW_LINE.matcher(s);
            StringBuffer b = new StringBuffer();
            while (m.find()) m.appendReplacement(b, (m.group(1).equals(",") ? "" : m.group(1)) + "\n");
            s = m.appendTail(b).toString();
        }
        for (String line : dictionary.split("\n")) {
            int eq = line.indexOf('=');
            if (eq < 1) continue;
            String from = line.substring(0, eq).trim(), to = line.substring(eq + 1).trim();
            if (from.isEmpty()) continue;
            s = Pattern.compile(L + Pattern.quote(from) + R, Pattern.CASE_INSENSITIVE | Pattern.UNICODE_CASE)
                    .matcher(s).replaceAll(Matcher.quoteReplacement(to));
        }
        return s.replaceAll("[ \\t]{2,}", " ").trim();
    }

    /** The dictionary's words for the engine to listen for: plain lines, and the right side of "heard = written". */
    static String context(String dictionary) {
        List<String> w = new ArrayList<String>();
        for (String line : dictionary.split("\n")) {
            String t = line.substring(line.indexOf('=') + 1).trim();
            if (!t.isEmpty()) w.add(t);
        }
        StringBuilder b = new StringBuilder();
        for (String t : w) b.append(b.length() > 0 ? ", " : "").append(t);
        return b.toString();
    }

    /**
     * Whether a field's text and cursor can be trusted. Some apps (WhatsApp) report the gray hint of an empty field as if
     * it were typed. The cursor of an empty field is at 0, so text with the cursor there, or nowhere, may be a hint.
     */
    static boolean known(String text, int from, int to) {
        if (text.isEmpty()) return true;
        return from >= 0 && to >= 0 && from <= text.length() && to <= text.length() && from + to > 0;
    }

    /** old with text in place of the selection (or at the end, when there is none); cursor[0]: where it ends. */
    static String splice(String old, int from, int to, String text, int[] cursor) {
        if (from < 0 || to < 0 || from > old.length() || to > old.length()) from = to = old.length();
        String head = old.substring(0, Math.min(from, to));
        head += join(head, text);
        cursor[0] = head.length();
        return head + old.substring(Math.max(from, to));
    }

    /** text as it goes in after the character before the cursor: with a space where one is due. */
    static String join(CharSequence before, String text) {
        if (before == null || before.length() == 0 || text.isEmpty()) return text;
        char b = before.charAt(before.length() - 1);
        if (dense(b) && dense(text.charAt(0))) return text;
        if (Character.isWhitespace(b) || "([{\"'«“‘@#/־-".indexOf(b) >= 0 || ".,?!;:)\n".indexOf(text.charAt(0)) >= 0) return text;
        return " " + text;
    }
    /** Of a writing without spaces between words: Chinese, Japanese, Thai, Lao, Burmese, Khmer. */
    private static boolean dense(char c) {
        return c >= 0x0E00 && c <= 0x0EFF || c >= 0x1000 && c <= 0x109F || c >= 0x1780 && c <= 0x17FF || c >= 0x3000 && c <= 0x30FF
                || c >= 0x3400 && c <= 0x9FFF || c >= 0xFF00 && c <= 0xFFEF;
    }
}
