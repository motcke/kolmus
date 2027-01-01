package il.kolmus;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.RippleDrawable;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

/** The languages that are not in the app: downloading one (Download.java), and taking it off again. */
public class LanguagesActivity extends Screen {
    private static final Handler main = new Handler(Looper.getMainLooper());
    // the one download, which goes on when this screen is closed. Main thread only
    private static Download now;
    private static boolean running;
    private static String why;   // it failed
    private static LanguagesActivity shown;

    private Prefs prefs;
    private LinearLayout list;
    private TextView line;
    private ProgressBar bar;
    private final Runnable tick = new Runnable() { @Override public void run() { progress(); main.postDelayed(this, 300); } };

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        if (!Update.possible(this)) { finish(); return; }
        prefs = new Prefs(this);
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(bg);
        scroll.setLayoutDirection(View.LAYOUT_DIRECTION_RTL);
        LinearLayout all = column();
        scroll.addView(all);
        LinearLayout top = column();
        top.setBackgroundColor(SUN);
        top.setPadding(px(22), px(22), px(22), px(20));
        TextView name = text("עוד שפות", 30, INK); name.setTypeface(Typeface.DEFAULT_BOLD);
        top.addView(name);
        all.addView(top);
        LinearLayout page = column();
        page.setPadding(px(22), px(14), px(22), px(40));
        all.addView(page);
        TextView how = text("הקובץ של שפה יורד מ-GitHub פעם אחת, רק כשאתה מבקש. אחרי זה היא עובדת בלי אינטרנט, והקול לא יוצא מהטלפון. רמת הדיוק משתנה משפה לשפה.", 16, ink);
        how.setPadding(0, 0, 0, px(14));
        page.addView(how);
        list = column();
        page.addView(list);
        setContentView(scroll);
        fit(scroll, top, page);
    }

    @Override protected void onResume() { super.onResume(); if (list == null) return; shown = this; list(); tick.run(); }
    @Override protected void onPause() { super.onPause(); main.removeCallbacks(tick); if (shown == this) shown = null; }

    /** The ones in use first. */
    private void list() {
        final List<String> added = prefs.added(), codes = new ArrayList<String>();
        for (Pack p : Pack.ALL) codes.addAll(p.codes);
        Collections.sort(codes, new Comparator<String>() {
            @Override public int compare(String a, String b) {
                return added.contains(a) != added.contains(b) ? (added.contains(a) ? -1 : 1) : Lang.name(a).compareTo(Lang.name(b));
            }
        });
        line = null; bar = null;
        list.removeAllViews();
        for (String c : codes) row(c, added.contains(c));
        progress();
    }

    private void row(final String code, boolean added) {
        final Pack pack = Pack.of(code);
        final String name = Lang.name(code);
        boolean ready = pack.ready(getFilesDir()), mine = now != null && now.code.equals(code), going = running && now.pack == pack;
        long came = pack.part(getFilesDir()).length();
        LinearLayout box = column(), keys = new LinearLayout(this), words = column();
        box.setBackground(round(card, 12));
        box.setPadding(px(14), px(10), px(10), px(10));
        LinearLayout row = new LinearLayout(this);
        row.setGravity(Gravity.CENTER_VERTICAL);
        TextView t = text(name, 18, ink);
        if (added) t.setTypeface(Typeface.DEFAULT_BOLD);
        words.addView(t);
        row.addView(words, new LinearLayout.LayoutParams(0, -2, 1));
        row.addView(keys);
        box.addView(row);

        String more = Pack.mega(pack.size);
        if (added) {
            more = "";
            key(keys, "להסיר", "להסיר " + name, new View.OnClickListener() { @Override public void onClick(View v) { remove(code); } });
        } else if (mine && running) {
            bar = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
            bar.setMax(1000);
            box.addView(bar, new LinearLayout.LayoutParams(-1, -2));
            key(keys, "לבטל", "לבטל את ההורדה", new View.OnClickListener() { @Override public void onClick(View v) { now.cancel(); progress(); } });
        } else if (ready) {
            more = "הקובץ כבר בטלפון";
            key(keys, "להוסיף", "להוסיף " + name, new View.OnClickListener() { @Override public void onClick(View v) { prefs.add(code); changed(); } });
        } else if (going) more = "בקובץ שיורד עכשיו";
        else {
            if (came > 0) more = "ההורדה נעצרה ב-" + came / 1000000 + " מתוך " + more;
            else if (pack.codes.size() > 1) more += ", הקובץ משותף ל" + others(pack, code);
            if (mine && why != null) more = why;
            key(keys, came > 0 ? "להמשיך" : mine ? "שוב" : "להורדה", "להוריד " + name, new View.OnClickListener() { @Override public void onClick(View v) { ask(code); } });
            if (came > 0) key(keys, "למחוק", "למחוק את מה שירד", new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (running && now.pack == pack) return;
                    pack.part(getFilesDir()).delete();
                    if (!running) now = null;
                    list();
                }
            });
        }
        if (!more.isEmpty()) {
            TextView s = text(more, 14, soft);
            words.addView(s);
            if (mine && running) line = s;
        }
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
        p.bottomMargin = px(6);
        list.addView(box, p);
    }

    private static String others(Pack pack, String code) {
        StringBuilder b = new StringBuilder();
        for (String c : pack.codes) if (!c.equals(code)) b.append(b.length() > 0 ? ", " : "").append(Lang.name(c));
        return b.toString();
    }

    private void progress() {
        if (!running || line == null) return;
        line.setText(now.cancelled() ? "מבטל…" : now.checking ? "בודק את הקובץ…" : now.got / 1000000 + " מתוך " + Pack.mega(now.pack.size));
        bar.setProgress((int) (now.got * 1000 / now.pack.size));
    }

    /** Nothing is fetched before a yes here. */
    private void ask(final String code) {
        if (running) { Toast.makeText(this, "אפשר להוריד שפה אחת בכל פעם.", Toast.LENGTH_SHORT).show(); return; }
        Pack p = Pack.of(code);
        new AlertDialog.Builder(this).setTitle("להוריד " + Lang.name(code) + "?")
                .setMessage("קולמוס יתחבר לאינטרנט ויוריד מ-GitHub " + Pack.mega(p.size - Math.min(p.size, p.part(getFilesDir()).length())) + ". כדאי ב-Wi-Fi.\n\nבטלפון היא תתפוס " + Pack.mega(p.unpacked) + ".")
                .setPositiveButton("להוריד", new DialogInterface.OnClickListener() { @Override public void onClick(DialogInterface d, int which) { start(code); } })
                .setNegativeButton("לא", null).show();
    }

    private void start(final String code) {
        if (running) return;
        final Context app = getApplicationContext();
        final Download d = new Download(Pack.of(code), code, Pack.FROM, getFilesDir());
        now = d; running = true; why = null;
        new Thread(new Runnable() {
            @Override public void run() {
                boolean good = false;
                String no = null;
                try { good = d.run();
                } catch (Download.Problem e) { no = e.getMessage(); Log.w("Kolmus", "download", e);
                } catch (RuntimeException e) { no = "ההורדה נכשלה: " + e.getMessage(); Log.w("Kolmus", "download", e); }
                final boolean done = good;
                final String problem = no;
                main.post(new Runnable() { @Override public void run() { ended(app, d, done, problem); } });
            }
        }, "download").start();
        list();
    }

    private static void ended(Context app, Download d, boolean done, String problem) {
        running = false; why = problem;
        if (problem == null) now = null;
        if (done) new Prefs(app).add(d.code);
        if (done) Toast.makeText(app, Lang.name(d.code) + " נוספה לקולמוס.", Toast.LENGTH_LONG).show();
        if (done && BubbleService.running != null) BubbleService.running.settings();
        if (shown != null) shown.list();
    }

    private void remove(final String code) {
        final Pack p = Pack.of(code);
        List<String> left = prefs.added();
        left.remove(code);
        boolean last = Collections.disjoint(left, p.codes);
        new AlertDialog.Builder(this).setTitle("להסיר " + Lang.name(code) + "?")
                .setMessage(last ? "הקובץ יימחק ויתפנו " + Pack.mega(p.unpacked) + ". כדי להחזיר אותה צריך להוריד שוב." : "הקובץ נשאר, כי שפה אחרת משתמשת בו.")
                .setPositiveButton("להסיר", new DialogInterface.OnClickListener() {
                    @Override public void onClick(DialogInterface d, int which) { prefs.remove(code); p.delete(getFilesDir(), prefs.added()); changed(); }
                }).setNegativeButton("לא", null).show();
    }

    private void changed() {
        list();
        if (BubbleService.running != null) BubbleService.running.settings();
    }

    private void key(LinearLayout to, String says, String whole, View.OnClickListener go) {
        Button b = button(says, go);
        b.setContentDescription(whole);
        b.setTextSize(15); b.setTextColor(ink);
        b.setMinWidth(0); b.setMinimumWidth(0);
        b.setPadding(px(12), 0, px(12), 0);
        b.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33888888), null, round(0xFFFFFFFF, 12)));
        b.setTypeface(Typeface.DEFAULT_BOLD);
        to.addView(b, new LinearLayout.LayoutParams(-2, px(48)));
    }
}
