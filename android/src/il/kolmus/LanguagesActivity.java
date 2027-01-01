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
import java.text.Collator;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

/** The languages that are not in the app: downloading one (Download.java, from where Source says), and taking it off again. */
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
        if (!Source.possible(this)) { finish(); return; }
        prefs = new Prefs(this);
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(bg);
        direct(scroll);
        LinearLayout all = column();
        scroll.addView(all);
        LinearLayout top = column();
        top.setBackgroundColor(SUN);
        top.setPadding(px(22), px(22), px(22), px(20));
        TextView name = text(getString(R.string.more_languages), 30, INK); name.setTypeface(Typeface.DEFAULT_BOLD);
        top.addView(name);
        all.addView(top);
        LinearLayout page = column();
        page.setPadding(px(22), px(14), px(22), px(40));
        all.addView(page);
        TextView how = text(getString(Source.HOW), 16, ink);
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
        final Collator abc = Collator.getInstance();
        Collections.sort(codes, new Comparator<String>() {
            @Override public int compare(String a, String b) {
                return added.contains(a) != added.contains(b) ? (added.contains(a) ? -1 : 1) : abc.compare(language(a), language(b));
            }
        });
        line = null; bar = null;
        list.removeAllViews();
        for (String c : codes) row(c, added.contains(c));
        progress();
    }

    private void row(final String code, boolean added) {
        final Pack pack = Pack.of(code);
        final String name = language(code);
        boolean ready = pack.ready(getFilesDir()), mine = now != null && now.code.equals(code), going = running && now.pack == pack;
        long came = Source.came(pack, getFilesDir());
        LinearLayout box = column(), keys = new LinearLayout(this), words = column();
        box.setBackground(round(card, 12));
        box.setPaddingRelative(px(10), px(10), px(14), px(10));
        LinearLayout row = new LinearLayout(this);
        row.setGravity(Gravity.CENTER_VERTICAL);
        TextView t = text(name, 18, ink);
        if (added) t.setTypeface(Typeface.DEFAULT_BOLD);
        words.addView(t);
        row.addView(words, new LinearLayout.LayoutParams(0, -2, 1));
        row.addView(keys);
        box.addView(row);

        String more = mega(pack.size);
        if (added) {
            more = "";
            key(keys, R.string.remove, getString(R.string.remove_language, name), new View.OnClickListener() { @Override public void onClick(View v) { remove(code); } });
        } else if (mine && running) {
            bar = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
            bar.setMax(1000);
            box.addView(bar, new LinearLayout.LayoutParams(-1, -2));
            key(keys, R.string.cancel, getString(R.string.cancel_download), new View.OnClickListener() { @Override public void onClick(View v) { now.cancel(); progress(); } });
        } else if (ready) {
            more = getString(R.string.file_here);
            key(keys, R.string.add, getString(R.string.add_language, name), new View.OnClickListener() { @Override public void onClick(View v) { prefs.add(code); changed(); } });
        } else if (going) more = getString(R.string.file_coming);
        else {
            if (came > 0) more = getString(R.string.stopped_at, "" + came / 1000000, more);
            else if (pack.codes.size() > 1) more = getString(R.string.shared_file, more, others(pack, code));
            if (mine && why != null) more = why;
            key(keys, came > 0 ? R.string.resume : mine ? R.string.again : R.string.download, getString(R.string.download_language, name), new View.OnClickListener() { @Override public void onClick(View v) { ask(code); } });
            if (came > 0) key(keys, R.string.delete, getString(R.string.delete_part), new View.OnClickListener() {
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

    private String others(Pack pack, String code) {
        List<String> l = new ArrayList<String>(pack.codes);
        l.remove(code);
        return languages(l);
    }

    private void progress() {
        if (!running || line == null) return;
        Source.ask(this, now);
        line.setText(now.cancelled() ? getString(R.string.cancelling) : now.checking ? getString(R.string.checking) : now.waiting ? getString(R.string.waiting_wifi)
                : getString(R.string.came_of, "" + now.got / 1000000, mega(now.pack.size)));
        bar.setProgress((int) (now.got * 1000 / now.pack.size));
    }

    /** Nothing is fetched before a yes here. */
    private void ask(final String code) {
        if (running) { Toast.makeText(this, R.string.one_at_a_time, Toast.LENGTH_SHORT).show(); return; }
        Pack p = Pack.of(code);
        new AlertDialog.Builder(this).setTitle(getString(R.string.ask_download_title, language(code)))
                .setMessage(getString(Source.ASK, mega(p.size - Math.min(p.size, Source.came(p, getFilesDir()))), mega(p.unpacked)))
                .setPositiveButton(R.string.download_yes, new DialogInterface.OnClickListener() { @Override public void onClick(DialogInterface d, int which) { start(code); } })
                .setNegativeButton(R.string.no, null).show();
    }

    private void start(final String code) {
        if (running) return;
        final Context app = getApplicationContext();
        final Download d = Source.download(app, Pack.of(code), code);
        now = d; running = true; why = null;
        new Thread(new Runnable() {
            @Override public void run() {
                boolean good = false;
                String no = null;
                try { good = d.run();
                } catch (Download.Problem e) { no = app.getString(e.says, e.with); Log.w("Kolmus", "download", e);
                } catch (RuntimeException e) { no = app.getString(R.string.download_failed, e.getMessage()); Log.w("Kolmus", "download", e); }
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
        if (done) Toast.makeText(app, app.getString(R.string.language_added, app.getString(Lang.name(d.code))), Toast.LENGTH_LONG).show();
        if (done && BubbleService.running != null) BubbleService.running.settings();
        if (shown != null) shown.list();
    }

    private void remove(final String code) {
        final Pack p = Pack.of(code);
        List<String> left = prefs.added();
        left.remove(code);
        boolean last = Collections.disjoint(left, p.codes);
        new AlertDialog.Builder(this).setTitle(getString(R.string.ask_remove_title, language(code)))
                .setMessage(last ? getString(R.string.remove_last, mega(p.unpacked)) : getString(R.string.remove_shared))
                .setPositiveButton(R.string.remove, new DialogInterface.OnClickListener() {
                    @Override public void onClick(DialogInterface d, int which) { prefs.remove(code); p.delete(getFilesDir(), prefs.added()); changed(); }
                }).setNegativeButton(R.string.no, null).show();
    }

    private void changed() {
        list();
        if (BubbleService.running != null) BubbleService.running.settings();
    }

    private void key(LinearLayout to, int says, String whole, View.OnClickListener go) {
        Button b = button(getString(says), go);
        b.setContentDescription(whole);
        b.setTextSize(15); b.setTextColor(ink);
        b.setMinWidth(0); b.setMinimumWidth(0);
        b.setPadding(px(12), 0, px(12), 0);
        b.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33888888), null, round(0xFFFFFFFF, 12)));
        b.setTypeface(Typeface.DEFAULT_BOLD);
        to.addView(b, new LinearLayout.LayoutParams(-2, px(48)));
    }
}
