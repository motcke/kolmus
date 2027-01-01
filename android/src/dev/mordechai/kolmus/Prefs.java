package dev.mordechai.kolmus;

import android.content.Context;
import android.content.SharedPreferences;
import java.io.File;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONArray;
import org.json.JSONException;

/** Settings and the last dictations, in this app's private storage. */
final class Prefs {
    private static final int KEEP = 20;
    private final SharedPreferences p;

    private final boolean play;   // the version for Google Play
    Prefs(Context c) { p = c.getSharedPreferences("kolmus", Context.MODE_PRIVATE); play = c.getResources().getBoolean(R.bool.play); }

    /** All languages, in the user's order. */
    List<String> order() {
        return Lang.order(p.getString("order", ""), added());
    }
    /** The downloaded languages, each with its pack in place. */
    List<String> added() { return Lang.split(p.getString("added", "")); }
    /** And it is on: the user has just asked for it. */
    void add(String lang) {
        List<String> l = added();
        if (!l.contains(lang)) l.add(lang);
        p.edit().putString("added", Lang.join(l)).putBoolean("on." + lang, true).commit();
    }
    /** Asked for, and not here yet: Downloads brings them. */
    List<String> wanted() { return Lang.split(p.getString("wanted", "")); }
    void wanted(List<String> l) { p.edit().putString("wanted", Lang.join(l)).commit(); }
    /** In the version for Google Play, after the one from GitHub, which had languages inside: their files are here, and go on working. */
    void adopt(File dir) {
        if (Inside.LANGUAGES || p.getBoolean("adopted", false)) return;
        List<String> l = added();
        for (Pack k : Pack.BASE) if (k.ready(dir)) for (String c : k.codes) if (!l.contains(c)) l.add(c);
        p.edit().putString("added", Lang.join(l)).putBoolean("adopted", true).commit();
    }
    void remove(String lang) {
        List<String> l = added();
        l.remove(lang);
        p.edit().putString("added", Lang.join(l)).remove("on." + lang).commit();
    }
    boolean on(String lang) { return p.getBoolean("on." + lang, lang.equals("he") || lang.equals("en")); }
    void on(String lang, boolean v) { p.edit().putBoolean("on." + lang, v).apply(); }
    void move(String lang, int by) {
        List<String> l = order();
        int at = l.indexOf(lang), to = at + by;
        if (at < 0 || to < 0 || to >= l.size()) return;
        l.remove(at); l.add(to, lang);
        p.edit().putString("order", Lang.join(l)).apply();
    }
    /** The choices the button by the bubble goes through. With one, there is no button. One that is "" when there is no language yet. */
    List<String> circle() {
        List<String> on = new ArrayList<String>();
        for (String s : order()) if (on(s)) on.add(s);
        return Lang.circle(order(), on);
    }
    /** The choice for the next dictation: the first of the circle, until the button moves on. */
    String choice() {
        String v = p.getString("choice", "");
        return circle().contains(v) ? v : circle().get(0);
    }
    void next() {
        List<String> l = circle();
        p.edit().putString("choice", l.get((l.indexOf(choice()) + 1) % l.size())).apply();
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

    /** The microphone (Mic.id); "": the one that the phone chooses. */
    String mic() { return p.getString("mic", ""); }
    void mic(String id) { p.edit().putString("mic", id).apply(); }

    /** How solid the black of the waiting bubble is, 0 to 100. */
    int solid() { return p.getInt("solid", 45); }
    void solid(int v) { p.edit().putInt("solid", v).apply(); }

    /** Agreed to what the accessibility service reads (Guide.WHY). Until then the bubble does not work. Who used the app
     *  before there was a guide has turned the service on knowingly, and has the models unpacked; but Google wants
     *  everyone asked. */
    boolean agreed() { return p.getBoolean("agreed", !play && p.contains("unpacked")); }
    /** The guide was opened once by itself. */
    boolean guided() { return p.getBoolean("guided", false); }

    /** Looking for newer versions: off until the user says yes. */
    boolean updates() { return p.getBoolean("updates", false); }
    boolean askedAboutUpdates() { return p.contains("updates"); }
    /** When it last looked, and the newest version it found. */
    long looked() { return p.getLong("looked", 0); }
    String newest() { return p.getString("newest", ""); }
    void looked(long when, String newest) { p.edit().putLong("looked", when).putString("newest", newest).apply(); }

    /** The bubble's place: which edge, and how far above the keyboard (in dp). */
    boolean right() { return p.getBoolean("right", true); }
    int above() { return p.getInt("above", 10); }
    void place(boolean right, int above) { p.edit().putBoolean("right", right).putInt("above", above).apply(); }

    JSONArray recent() {
        try { return new JSONArray(p.getString("recent", "[]")); } catch (JSONException e) { return new JSONArray(); }
    }
    /** How many dictations there were, for a report that the user may send. */
    int dictated() { return p.getInt("dictated", 0); }
    void remember(String text) {
        p.edit().putInt("dictated", dictated() + 1).apply();
        if (!history()) return;
        JSONArray old = recent(), now = new JSONArray().put(text);
        for (int i = 0; i < old.length() && i < KEEP - 1; i++) now.put(old.optString(i));
        p.edit().putString("recent", now.toString()).apply();
    }
    void clear() { p.edit().remove("recent").apply(); }

    int unpacked() { return p.getInt("unpacked", 0); }
    void unpacked(int v) { p.edit().putInt("unpacked", v).commit(); }
}
