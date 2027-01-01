package dev.mordechai.kolmus;

import android.app.AlertDialog;
import android.content.DialogInterface;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.RippleDrawable;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.ScrollView;
import android.widget.TextView;
import java.text.Collator;
import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.List;

/** The languages that are not in the app: downloading one (Downloads.java, from where Source says), and taking it off again. */
public class LanguagesActivity extends Screen {
    private final Handler main = new Handler(Looper.getMainLooper());
    private Prefs prefs;
    private LinearLayout list;
    private TextView line;
    private ProgressBar bar;
    private final Runnable tick = new Runnable() { @Override public void run() { progress(); main.postDelayed(this, 300); } };
    private final Runnable again = new Runnable() { @Override public void run() { list(); } };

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

    @Override protected void onResume() { super.onResume(); if (list == null) return; Downloads.watch = again; list(); tick.run(); }
    @Override protected void onPause() { super.onPause(); main.removeCallbacks(tick); if (Downloads.watch == again) Downloads.watch = null; }

    /** The ones in use first. */
    private void list() {
        final List<String> added = prefs.added(), codes = new ArrayList<String>();
        for (Pack p : Pack.all()) codes.addAll(p.codes);
        final Collator abc = Collator.getInstance();
        Collections.sort(codes, new Comparator<String>() {
            @Override public int compare(String a, String b) {
                return added.contains(a) != added.contains(b) ? (added.contains(a) ? -1 : 1) : abc.compare(language(a), language(b));
            }
        });
        line = null; bar = null;
        list.removeAllViews();
        List<String> wanted = prefs.wanted();
        for (String c : codes) row(c, added.contains(c), wanted.contains(c));
        progress();
    }

    private void row(final String code, boolean added, boolean wanted) {
        final Pack pack = Pack.of(code);
        final String name = language(code);
        final Download now = Downloads.now;
        final boolean running = Downloads.running;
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
        else if (running && wanted) {
            more = getString(R.string.in_line);
            cancel(keys, code);
        }
        else {
            if (came > 0) more = getString(R.string.stopped_at, "" + came / 1000000, more);
            else if (pack.codes.size() > 1) more = getString(R.string.shared_file, more, others(pack, code));
            if (mine && Downloads.why != null) more = Downloads.why;
            key(keys, came > 0 ? R.string.resume : mine ? R.string.again : R.string.download, getString(R.string.download_language, name), new View.OnClickListener() { @Override public void onClick(View v) { ask(code); } });
            if (came > 0) key(keys, R.string.delete, getString(R.string.delete_part), new View.OnClickListener() {
                @Override public void onClick(View v) {
                    if (Downloads.running && Downloads.now.pack == pack) return;
                    pack.part(getFilesDir()).delete();
                    if (!Downloads.running) Downloads.now = null;
                    list();
                }
            });
            else if (wanted && !Inside.LANGUAGES) cancel(keys, code);   // or it is tried again whenever the app opens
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

    /** Not any more, for one that is not being fetched right now. */
    private void cancel(LinearLayout keys, final String code) {
        key(keys, R.string.cancel, getString(R.string.cancel_download), new View.OnClickListener() {
            @Override public void onClick(View v) { Downloads.forget(LanguagesActivity.this, Collections.singletonList(code)); list(); }
        });
    }

    private void progress() {
        if (!Downloads.running || line == null) return;
        Download now = Downloads.now;
        Source.ask(this, now);
        line.setText(progress(now));
        bar.setProgress((int) (now.got * 1000 / now.pack.size));
    }

    /** Nothing is fetched before a yes here. */
    private void ask(final String code) {
        Pack p = Pack.of(code);
        new AlertDialog.Builder(this).setTitle(getString(R.string.ask_download_title, language(code)))
                .setMessage(getString(Source.ASK, mega(p.size - Math.min(p.size, Source.came(p, getFilesDir()))), mega(p.unpacked)))
                .setPositiveButton(R.string.download_yes, new DialogInterface.OnClickListener() { @Override public void onClick(DialogInterface d, int which) { Downloads.want(LanguagesActivity.this, Collections.singletonList(code)); list(); } })
                .setNegativeButton(R.string.no, null).show();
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
