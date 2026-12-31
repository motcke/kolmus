package il.kolmus;

import android.content.Context;
import android.content.SharedPreferences;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;

/** Settings and the last dictations, in this app's private storage. */
final class Prefs {
    private static final int KEEP = 20;
    private final SharedPreferences p;

    Prefs(Context c) { p = c.getSharedPreferences("kolmus", Context.MODE_PRIVATE); }

    /** What the next dictation is in: the main choice, until the button by the bubble moves on. */
    String mode() {
        String v = p.getString("mode", "");
        return modes().contains(v) ? v : main();
    }
    void mode(String v) { p.edit().putString("mode", v).apply(); }
    void next() { List<String> l = modes(); mode(l.get((l.indexOf(mode()) + 1) % l.size())); }
    String main() { return p.getString("main", "both"); }
    void main(String v) { p.edit().putString("main", v).putString("mode", v).apply(); }
    boolean circle(String mode) { return p.getBoolean("circle." + mode, Lang.usual(mode)); }
    /** The circle: the main one first, then the others that are on. */
    List<String> modes() {
        List<String> l = new ArrayList<String>();
        l.add(main());
        for (String s : Lang.ALL) if (circle(s) && !l.contains(s)) l.add(s);
        return l;
    }
    boolean fillers() { return p.getBoolean("fillers", true); }
    boolean commands() { return p.getBoolean("commands", true); }
    boolean history() { return p.getBoolean("history", true); }
    void set(String key, boolean v) {
        p.edit().putBoolean(key, v).apply();
        if (key.equals("history") && !v) clear();
    }
    String dictionary() { return p.getString("dictionary", ""); }
    void dictionary(String v) { p.edit().putString("dictionary", v).apply(); }

    /** The bubble's place: which edge, and how far above the keyboard (in dp). */
    boolean right() { return p.getBoolean("right", true); }
    int above() { return p.getInt("above", 10); }
    void place(boolean right, int above) { p.edit().putBoolean("right", right).putInt("above", above).apply(); }

    JSONArray recent() {
        try { return new JSONArray(p.getString("recent", "[]")); } catch (JSONException e) { return new JSONArray(); }
    }
    void remember(String text) {
        if (!history()) return;
        JSONArray old = recent(), now = new JSONArray().put(text);
        for (int i = 0; i < old.length() && i < KEEP - 1; i++) now.put(old.optString(i));
        p.edit().putString("recent", now.toString()).apply();
    }
    void clear() { p.edit().remove("recent").apply(); }

    int unpacked() { return p.getInt("unpacked", 0); }
    void unpacked(int v) { p.edit().putInt("unpacked", v).commit(); }
}
