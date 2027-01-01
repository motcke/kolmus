package dev.mordechai.kolmus;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.graphics.drawable.StateListDrawable;
import android.content.res.ColorStateList;
import android.media.AudioDeviceCallback;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.Gravity;
import android.view.View;
import android.view.accessibility.AccessibilityNodeInfo;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.CompoundButton;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.SeekBar;
import android.widget.Switch;
import android.widget.TextView;
import android.widget.Toast;
import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStreamReader;
import java.util.ArrayList;
import java.util.List;
import org.json.JSONArray;

/** Setup, a place to try, and settings. */
public class MainActivity extends Screen {
    private Prefs prefs;
    private ScrollView scroll;
    private LinearLayout page, steps, recent, languages;
    private Switch updates;
    private TextView microphone;
    private final AudioDeviceCallback plugged = new AudioDeviceCallback() {
        @Override public void onAudioDevicesAdded(AudioDeviceInfo[] d) { microphone(); }
        @Override public void onAudioDevicesRemoved(AudioDeviceInfo[] d) { microphone(); }
    };
    private final Handler main = new Handler(Looper.getMainLooper());
    // the service connects a moment after its switch is turned on
    private final Runnable watch = new Runnable() { @Override public void run() { steps(); main.postDelayed(this, 1500); } };
    private final Runnable arrived = new Runnable() { @Override public void run() { shown = -1; steps(); languages(); } };
    private int shown = -1;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        prefs = new Prefs(this);
        scroll = new ScrollView(this);
        scroll.setBackgroundColor(bg);
        direct(scroll);
        LinearLayout all = column();
        scroll.addView(all);

        LinearLayout top = column();
        top.setBackgroundColor(SUN);
        top.setPadding(px(22), px(26), px(22), px(24));
        TextView name = text(getString(R.string.app), 36, INK); name.setTypeface(Typeface.DEFAULT_BOLD);
        top.addView(name);
        top.addView(text(getString(R.string.tagline), 17, INK));
        all.addView(top);

        page = column();
        page.setPadding(px(22), px(18), px(22), px(40));
        all.addView(page);
        steps = column();
        page.addView(steps);

        head(R.string.try_head);
        EditText tryIt = field(getString(R.string.try_hint), "", 3);
        page.addView(tryIt);
        page.addView(note(getString(R.string.bubble_tap) + "\n" + getString(R.string.bubble_hold) + "\n" + getString(R.string.bubble_drag) + "\n" + getString(R.string.bubble_label)));

        head(R.string.dictionary_head);
        final EditText words = field(getString(R.string.dictionary_hint), prefs.dictionary(), 4);
        words.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void onTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void afterTextChanged(Editable e) { prefs.dictionary(e.toString()); }
        });
        page.addView(words);
        page.addView(note(getString(R.string.dictionary_note)));

        head(R.string.languages_head);
        languages = column();
        languages.setClipChildren(false); page.setClipChildren(false); page.setClipToPadding(false);   // a row that is dragged is larger, and has a shadow
        page.addView(languages);
        languages();

        head(R.string.settings_head);
        final TextView see = text(seeThrough(100 - prefs.solid()), 17, ink);
        see.setPadding(0, 0, 0, px(4));
        page.addView(see);
        SeekBar bar = new SeekBar(this);
        bar.setMax(100);   // 0: solid, 100: only the yellow is left
        bar.setProgress(100 - prefs.solid());
        bar.setMinimumHeight(px(48));
        bar.setContentDescription(getString(R.string.see_through_label));
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override public void onProgressChanged(SeekBar b, int v, boolean user) { see.setText(seeThrough(v)); if (user) prefs.solid(100 - v); }
            @Override public void onStartTrackingTouch(SeekBar b) {}
            @Override public void onStopTrackingTouch(SeekBar b) { if (BubbleService.running != null) BubbleService.running.settings(); }
        });
        page.addView(bar, new LinearLayout.LayoutParams(-1, -2));
        microphone = text("", 17, ink);
        microphone.setMinHeight(px(52));
        microphone.setGravity(Gravity.CENTER_VERTICAL | Gravity.START);
        microphone.setPadding(px(14), px(8), px(14), px(8));
        microphone.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33888888), round(card, 12), null));
        microphone.setOnClickListener(new View.OnClickListener() { @Override public void onClick(View v) { chooseMicrophone(); } });
        LinearLayout.LayoutParams mp = new LinearLayout.LayoutParams(-1, -2);
        mp.topMargin = px(8); mp.bottomMargin = px(8);
        page.addView(microphone, mp);
        toggle(R.string.fillers, "fillers", prefs.fillers());
        toggle(R.string.commands, "commands", prefs.commands());
        toggle(R.string.history, "history", prefs.history());
        if (Update.possible(this)) {
            updates = toggle(R.string.updates, "updates", prefs.updates());
            page.addView(note(getString(R.string.updates_note)));
        }

        head(R.string.recent_head);
        recent = column();
        page.addView(recent);

        page.addView(note("\n" + getString(R.string.about, version(this))));
        page.addView(link(R.string.report_problem, new View.OnClickListener() { @Override public void onClick(View v) { report(-1); } }));
        page.addView(link(R.string.privacy, new View.OnClickListener() { @Override public void onClick(View v) { open(new Intent(Intent.ACTION_VIEW, android.net.Uri.parse(PRIVACY))); } }));
        TextView licenses = text(getString(R.string.licenses), 16, ink);
        licenses.setPadding(0, px(12), 0, px(12));
        licenses.setPaintFlags(licenses.getPaintFlags() | android.graphics.Paint.UNDERLINE_TEXT_FLAG);
        licenses.setOnClickListener(new View.OnClickListener() { @Override public void onClick(View v) { licenses(); } });
        page.addView(licenses, new LinearLayout.LayoutParams(-2, -2));
        setContentView(scroll);
        fit(scroll, top, page);
        if (!prefs.guided() && !Guide.ready(GuideActivity.phone(this, prefs))) startActivity(new Intent(this, GuideActivity.class));
    }

    private boolean asking;
    private void askAboutUpdates() {
        asking = true;
        DialogInterface.OnClickListener answer = new DialogInterface.OnClickListener() {
            @Override public void onClick(DialogInterface d, int which) {
                updates.setChecked(which == DialogInterface.BUTTON_POSITIVE);
                prefs.set("updates", updates.isChecked());
                if (BubbleService.running != null) BubbleService.running.settings();
            }
        };
        new AlertDialog.Builder(this).setTitle(R.string.ask_updates_title)
                .setMessage(R.string.ask_updates)
                .setPositiveButton(R.string.ask_updates_yes, answer).setNegativeButton(R.string.no, answer).setCancelable(false).show();
    }

    private void licenses() {
        StringBuilder all = new StringBuilder();
        try {
            BufferedReader in = new BufferedReader(new InputStreamReader(getAssets().open("licenses.txt"), "UTF-8"));
            try { for (String l; (l = in.readLine()) != null;) all.append(l).append('\n'); } finally { in.close(); }
        } catch (IOException e) { all.append(e.getMessage()); }
        new AlertDialog.Builder(this).setMessage(all).setPositiveButton(R.string.close, null).show();
    }

    @Override protected void onResume() { super.onResume(); shown = -1; Downloads.watch = arrived; Downloads.resume(this); watch.run(); languages(); recent();
        getSystemService(AudioManager.class).registerAudioDeviceCallback(plugged, main);   // also calls it with what is connected now
        // after the guide, not over it
        if (Update.possible(this) && !prefs.askedAboutUpdates() && !asking && (prefs.guided() || Guide.ready(GuideActivity.phone(this, prefs)))) askAboutUpdates();
    }
    @Override protected void onPause() { super.onPause(); getSystemService(AudioManager.class).unregisterAudioDeviceCallback(plugged); main.removeCallbacks(watch); if (Downloads.watch == arrived) Downloads.watch = null; }
    /** Cards for what is missing. The way to do it is in the guide. */
    private void steps() {
        Guide.Phone p = GuideActivity.phone(this, prefs);
        boolean ready = Guide.ready(p), kept = kept(), fresh = Update.possible(this) && prefs.updates() && Update.newer(prefs.newest(), version(this));
        int now = (ready ? 1 : 0) + (p.agreed ? 2 : 0) + (p.mic ? 4 : 0) + (kept ? 8 : 0) + (fresh ? 16 : 0) + (p.empty ? 32 : 0) + (p.choose ? 64 : 0);
        if (now == shown) return;
        shown = now;
        steps.removeAllViews();
        if (fresh) step(getString(R.string.new_version, prefs.newest()), getString(R.string.new_version_how), R.string.download, new View.OnClickListener() {
            @Override public void onClick(View v) { open(new Intent(Intent.ACTION_VIEW, Uri.parse(Update.PAGE))); }
        });
        if (!ready) step(getString(R.string.unfinished), getString(p.choose ? R.string.no_language : !p.agreed ? R.string.no_accessibility : !p.mic ? R.string.no_mic : R.string.not_on), R.string.go_on, new View.OnClickListener() {
            @Override public void onClick(View v) { startActivity(new Intent(MainActivity.this, GuideActivity.class)); }
        });
        else if (p.empty) step(getString(R.string.no_language), getString(R.string.no_language_how), R.string.more_languages, new View.OnClickListener() {
            @Override public void onClick(View v) { startActivity(new Intent(MainActivity.this, LanguagesActivity.class)); }
        });
        else {
            TextView t = text(getString(R.string.all_ready), 18, ink);
            t.setTypeface(Typeface.DEFAULT_BOLD); t.setPadding(0, 0, 0, px(12));
            steps.addView(t);
        }
        if (ready && !kept) step(getString(R.string.keep_title), getString(R.string.keep_why) + "\n" + getString(R.string.do_press) + "\n"
                + getString(R.string.keep_off, getString(p.sdk >= 33 ? R.string.ui_manage_unused : R.string.ui_remove_unused)), R.string.open_app_info, new View.OnClickListener() {
            @Override public void onClick(View v) { appInfo(); }
        });
    }

    /** Whether Android leaves this app's permissions alone when it is not opened (by name: newer than the jar). */
    private boolean kept() {
        try { return (Boolean) PackageManager.class.getMethod("isAutoRevokeWhitelisted").invoke(getPackageManager()); }
        catch (Exception e) { return true; }
    }

    /** more: one instruction a line; *stars* around what to look for on the screen. */
    private void step(String title, String more, int action, View.OnClickListener go) {
        LinearLayout box = column();
        box.setBackground(round(card, 16));
        box.setPadding(px(16), px(14), px(16), px(16));
        TextView t = text(title, 18, ink);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        box.addView(t);
        for (String line : more.split("\n")) {
            TextView l = text(stars(line), 16, ink);
            l.setPadding(0, px(5), 0, 0);
            box.addView(l);
        }
        Button b = button(getString(action), go);
        LinearLayout.LayoutParams bp = new LinearLayout.LayoutParams(-2, px(48));
        bp.topMargin = px(12);
        box.addView(b, bp);
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
        p.bottomMargin = px(12);
        steps.addView(box, p);
    }

    /** Every language with its mark and a handle to drag it to another place, and in words what the choice means. */
    private void languages() {
        languages.removeAllViews();
        final List<String> order = prefs.order();
        float dp = getResources().getDisplayMetrics().density;
        Drag drag = new Drag(languages, order.size(), scroll, dp, new Drag.Done() {
            @Override public void moved(int from, int to) { prefs.move(order.get(from), to - from); changed(); }
        });
        for (int i = 0; i < order.size(); i++) {
            final String l = order.get(i);
            LinearLayout row = new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setBackground(movable());
            row.setPaddingRelative(px(4), 0, 0, 0);
            CheckBox c = new CheckBox(this);
            c.setText(language(l)); c.setTextSize(18); c.setTextColor(ink); c.setMinHeight(px(54)); c.setChecked(prefs.on(l));
            c.setOnCheckedChangeListener(new CompoundButton.OnCheckedChangeListener() {
                @Override public void onCheckedChanged(CompoundButton b, boolean v) { prefs.on(l, v); changed(); }
            });
            c.setAccessibilityDelegate(moves(l, i > 0, i < order.size() - 1));
            row.addView(c, new LinearLayout.LayoutParams(0, -2, 1));
            View handle = new View(this);
            handle.setBackground(new Drag.Handle(soft, dp));
            handle.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            handle.setOnTouchListener(drag);
            row.addView(handle, new LinearLayout.LayoutParams(px(56), -1));
            LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
            p.bottomMargin = px(6);
            languages.addView(row, p);
        }
        List<String> circle = prefs.circle();
        String means;
        if (order.isEmpty()) means = getString(R.string.no_language_how);
        else if (circle.size() > 1) {
            StringBuilder b = new StringBuilder(getString(R.string.circle_title)).append('\n');
            for (int i = 0; i < circle.size(); i++) b.append(i > 0 ? "\n" : "").append(i + 1).append(". ").append(getString(i == 0 ? R.string.circle_together : R.string.circle_only, languages(Lang.split(circle.get(i)))));
            means = b.toString();
        } else if (circle.get(0).contains(",")) means = getString(R.string.none_chosen);
        else means = getString(R.string.one_chosen, languages(Lang.split(circle.get(0))));
        languages.addView(note(means));
        if (!Source.possible(this)) return;   // nothing to download with
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-2, px(48));
        p.topMargin = px(12);
        languages.addView(button(getString(R.string.more_languages), new View.OnClickListener() {
            @Override public void onClick(View v) { startActivity(new Intent(MainActivity.this, LanguagesActivity.class)); }
        }), p);
    }

    private void microphone() {
        String id = prefs.mic();
        microphone.setText(getString(R.string.mic_row, name(id, id.isEmpty() || Mic.find(Mic.list(this), id) != null)));
    }
    private String name(String mic, boolean here) { return here ? Mic.name(this, mic) : getString(R.string.mic_gone, Mic.name(this, mic)); }

    private void chooseMicrophone() {
        final List<String> ids = new ArrayList<String>(), names = new ArrayList<String>();
        ids.add("");
        for (Mic m : Mic.list(this)) ids.add(m.id);
        for (String id : ids) names.add(name(id, true));
        if (!ids.contains(prefs.mic())) { ids.add(prefs.mic()); names.add(name(prefs.mic(), false)); }
        new AlertDialog.Builder(this).setTitle(R.string.mic_title)
                .setSingleChoiceItems(names.toArray(new String[0]), ids.indexOf(prefs.mic()), new DialogInterface.OnClickListener() {
                    @Override public void onClick(DialogInterface d, int which) { prefs.mic(ids.get(which)); microphone(); d.dismiss(); }
                }).setNegativeButton(R.string.close, null).show();
    }

    private String seeThrough(int percent) { return getString(R.string.see_through, "" + percent); }

    /** The background of a row: with a yellow line around it while it is dragged. */
    private StateListDrawable movable() {
        GradientDrawable up = round(card, 12);
        up.setStroke(px(2), SUN);
        StateListDrawable d = new StateListDrawable();
        d.addState(new int[] { android.R.attr.state_activated }, up);
        d.addState(new int[0], round(card, 12));
        return d;
    }

    /** For who does not see the handle: TalkBack offers to move the language up and down. */
    private View.AccessibilityDelegate moves(final String lang, final boolean up, final boolean down) {
        return new View.AccessibilityDelegate() {
            @Override public void onInitializeAccessibilityNodeInfo(View v, AccessibilityNodeInfo i) {
                super.onInitializeAccessibilityNodeInfo(v, i);
                if (up) i.addAction(new AccessibilityNodeInfo.AccessibilityAction(R.string.move_up, getString(R.string.move_up, language(lang))));
                if (down) i.addAction(new AccessibilityNodeInfo.AccessibilityAction(R.string.move_down, getString(R.string.move_down, language(lang))));
            }
            @Override public boolean performAccessibilityAction(View v, int action, Bundle with) {
                if (action != R.string.move_up && action != R.string.move_down) return super.performAccessibilityAction(v, action, with);
                prefs.move(lang, action == R.string.move_up ? -1 : 1);
                changed();
                return true;
            }
        };
    }

    private void changed() {
        // after the touch is over: the row that was touched is replaced
        main.post(new Runnable() { @Override public void run() { languages(); } });
        if (BubbleService.running != null) BubbleService.running.settings();
    }

    private void recent() {
        recent.removeAllViews();
        JSONArray a = prefs.recent();
        if (a.length() == 0) { recent.addView(note(getString(R.string.recent_empty))); return; }
        for (int i = 0; i < a.length(); i++) {
            final String s = a.optString(i);
            TextView t = text(s, 16, ink);
            own(t);
            t.setPadding(px(14), px(12), px(14), px(12));
            t.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33888888), round(card, 12), null));
            t.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) { Target.copy(MainActivity.this, s); Toast.makeText(MainActivity.this, R.string.copied, Toast.LENGTH_SHORT).show(); }
            });
            LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
            p.bottomMargin = px(8);
            recent.addView(t, p);
        }
        TextView clear = text(getString(R.string.clear_all), 16, soft);
        clear.setPadding(0, px(12), 0, px(12));
        clear.setOnClickListener(new View.OnClickListener() { @Override public void onClick(View v) { prefs.clear(); recent(); } });
        recent.addView(clear);
    }

    static String version(Context c) {
        try { return c.getPackageManager().getPackageInfo(c.getPackageName(), 0).versionName; }
        catch (PackageManager.NameNotFoundException e) { return "?"; }
    }

    // ---------- small builders ----------

    private TextView note(String s) { TextView t = text(s, 15, soft); t.setPadding(0, px(8), 0, 0); return t; }
    private void head(int s) {
        TextView t = text(getString(s), 21, ink);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setPadding(0, px(26), 0, px(10));
        page.addView(t);
    }
    private Switch toggle(int label, final String key, boolean on) {
        Switch s = new Switch(this);
        s.setText(label); s.setTextSize(17); s.setTextColor(ink); s.setChecked(on);
        s.setTextDirection(rtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
        s.setMinHeight(px(52));
        s.setOnCheckedChangeListener(new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton b, boolean v) { prefs.set(key, v); if (key.equals("history")) recent(); if (key.equals("updates") && BubbleService.running != null) BubbleService.running.settings(); }
        });
        page.addView(s, new LinearLayout.LayoutParams(-1, -2));
        return s;
    }
}
