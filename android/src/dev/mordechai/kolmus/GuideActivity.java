package dev.mordechai.kolmus;

import android.Manifest;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.content.res.Resources;
import android.graphics.Typeface;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.provider.Settings;
import android.text.Editable;
import android.text.TextWatcher;
import android.util.Log;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.CompoundButton;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import java.text.Collator;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Comparator;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.TimeZone;

/** The setup, a page at a time, with pictures of what the phone will show. What it says is in Guide. */
public class GuideActivity extends Screen {
    /** The user is in the accessibility settings because this guide sent them: the service brings them back. */
    static boolean waiting;

    private Prefs prefs;
    private Guide.Phone phone;
    private LinearLayout body, keys;
    private TextView place, title, coming;
    private final Set<String> marked = new LinkedHashSet<String>();   // the languages, on the first page
    private Button go;
    private ScrollView scroll;
    private int shown = -1;
    private boolean askedInfo;     // sent to the app's details, to release it or for the microphone
    private final Handler main = new Handler(Looper.getMainLooper());
    // the service connects a moment after its switch is turned on
    private final Runnable watch = new Runnable() { @Override public void run() { look(); coming(); main.postDelayed(this, 1000); } };

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        prefs = new Prefs(this);
        prefs.set("guided", true);
        phone = phone(this, prefs);
        if (b != null) { phone.refused = b.getBoolean("refused"); phone.tried = b.getBoolean("tried"); phone.released = b.getBoolean("released"); }
        marked.addAll(b != null ? b.getStringArrayList("marked") : Lang.guess(spoken()));

        LinearLayout all = column();
        all.setBackgroundColor(bg);
        direct(all);
        LinearLayout top = column();
        top.setBackgroundColor(SUN);
        top.setPadding(px(22), px(18), px(22), px(18));
        place = text("", 15, INK);
        title = text("", 26, INK);
        title.setTypeface(Typeface.DEFAULT_BOLD);
        coming = text("", 15, INK);
        coming.setPadding(0, px(6), 0, 0);
        coming.setVisibility(View.GONE);
        coming.setOnClickListener(new View.OnClickListener() { @Override public void onClick(View v) { startActivity(new Intent(GuideActivity.this, LanguagesActivity.class)); } });
        top.addView(place); top.addView(title); top.addView(coming);
        all.addView(top, new LinearLayout.LayoutParams(-1, -2));
        body = column();
        body.setPadding(px(22), px(10), px(22), px(16));
        scroll = new ScrollView(this);
        scroll.addView(body);
        all.addView(scroll, new LinearLayout.LayoutParams(-1, 0, 1));
        keys = column();
        keys.setPadding(px(22), px(8), px(22), px(12));
        all.addView(keys, new LinearLayout.LayoutParams(-1, -2));
        setContentView(all);
        fit(all, top, keys);
    }

    static Guide.Phone phone(Context c, Prefs prefs) {
        Guide.Phone p = new Guide.Phone();
        p.words = words(c);
        p.sdk = Build.VERSION.SDK_INT;
        try {
            // Android 11 and later; by name, because the jar this app is compiled against is older
            Object from = PackageManager.class.getMethod("getInstallSourceInfo", String.class).invoke(c.getPackageManager(), c.getPackageName());
            p.store = "com.android.vending".equals(from.getClass().getMethod("getInstallingPackageName").invoke(from));
        } catch (Exception e) { p.store = false; }
        if (c.getResources().getBoolean(R.bool.play)) p.store = true;   // that version never tells how to release a block, however it was installed
        read(c, prefs, p);
        return p;
    }

    /** What may change while the guide is open. */
    private static void read(Context c, Prefs prefs, Guide.Phone p) {
        p.agreed = prefs.agreed();
        p.mic = c.checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED;
        p.on = BubbleService.running != null;
        // the switch is on but Android has not started the service, as after a crash or a force stop
        String enabled = Settings.Secure.getString(c.getContentResolver(), Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES);
        p.apart = !Inside.LANGUAGES;
        p.empty = prefs.order().isEmpty();
        p.choose = p.apart && p.empty && prefs.wanted().isEmpty();
        p.stuck = !p.on && enabled != null && enabled.contains(c.getPackageName() + "/");
    }

    @Override protected void onSaveInstanceState(Bundle b) {
        super.onSaveInstanceState(b);
        b.putBoolean("refused", phone.refused); b.putBoolean("tried", phone.tried); b.putBoolean("released", phone.released);
        b.putStringArrayList("marked", new ArrayList<String>(marked));
    }

    @Override protected void onResume() {
        super.onResume();
        // back from the accessibility settings, and it is still off: most likely Android blocked it
        if (waiting) phone.tried = true;
        // back from the app's details: released, so now it will turn on
        if (askedInfo) { phone.tried = false; phone.released = true; askedInfo = false; }
        waiting = false;
        Downloads.resume(this);
        watch.run();
    }
    @Override protected void onPause() { super.onPause(); main.removeCallbacks(watch); }

    @Override public void onRequestPermissionsResult(int code, String[] p, int[] r) {
        // refused for good: the system will not ask again, so the page explains the way through the settings
        phone.refused = r.length > 0 && r[0] != PackageManager.PERMISSION_GRANTED && !shouldShowRequestPermissionRationale(Manifest.permission.RECORD_AUDIO);
        look();
    }

    private void look() {
        read(this, prefs, phone);
        int step = Guide.next(phone), now = step * 8 + (phone.refused ? 1 : 0) + (phone.stuck ? 2 : 0) + (phone.released ? 4 : 0) + (step == Guide.TRY && phone.empty ? 64 : 0);
        if (now == shown) return;
        shown = now;
        show(Guide.page(step, phone));
    }

    private void show(final Guide.Page p) {
        place.setText(Guide.place(p.step, phone));
        title.setText(p.title);
        body.removeAllViews();
        for (String s : p.body) {
            if (s.equals("@languages")) { body.addView(choose(), gap(12)); continue; }
            if (s.equals("@field")) { body.addView(tryIt(), gap(12)); continue; }
            if (!s.startsWith("@")) { body.addView(text(stars(s), 17, ink), gap(8)); continue; }
            ImageView i = new ImageView(this);
            i.setImageResource(picture(s.substring(1)));
            i.setAdjustViewBounds(true);
            i.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);   // the line by it says the same
            LinearLayout.LayoutParams at = new LinearLayout.LayoutParams(Math.min(px(300), getResources().getDisplayMetrics().widthPixels - px(44)), -2);
            at.gravity = Gravity.CENTER_HORIZONTAL; at.topMargin = px(12); at.bottomMargin = px(6);
            body.addView(i, at);
        }
        body.addView(link(R.string.guide_report, new View.OnClickListener() { @Override public void onClick(View v) { report(p.step); } }), gap(12));
        keys.removeAllViews();
        go = button(p.go, new View.OnClickListener() { @Override public void onClick(View v) { go(p.step); } });
        keys.addView(go, new LinearLayout.LayoutParams(-1, px(52)));
        if (p.step == Guide.CHOOSE) much();
        if (p.other != null) {
            TextView t = text(p.other, 16, ink);
            t.setGravity(Gravity.CENTER);
            t.setMinHeight(px(48));
            t.setOnClickListener(new View.OnClickListener() { @Override public void onClick(View v) { other(p.step); } });
            keys.addView(t, new LinearLayout.LayoutParams(-1, -2));
        }
        scroll.scrollTo(0, 0);
    }

    private static int picture(String name) {
        switch (name) {
            case "guide_bubble": return R.drawable.guide_bubble;
            case "guide_mic": return R.drawable.guide_mic;
            case "guide_list": return R.drawable.guide_list;
            case "guide_switch": return R.drawable.guide_switch;
            case "guide_denied": return R.drawable.guide_denied;
            case "guide_menu": return R.drawable.guide_menu;
            default: throw new IllegalArgumentException(name);
        }
    }

    private LinearLayout.LayoutParams gap(int above) {
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
        p.topMargin = px(above);
        return p;
    }

    /** The languages that the phone is in, as far as they can be downloaded. */
    private static List<String> spoken() {
        List<String> l = new ArrayList<String>();
        try {
            // Android 7 and later; by name, because the jar this app is compiled against is older
            Object all = Configuration.class.getMethod("getLocales").invoke(Resources.getSystem().getConfiguration());
            int n = (Integer) all.getClass().getMethod("size").invoke(all);
            for (int i = 0; i < n; i++) {
                Locale x = (Locale) all.getClass().getMethod("get", int.class).invoke(all, i);
                String code = Lang.of(x.getLanguage(), x.getScript(), x.getCountry());
                if (code != null && !l.contains(code)) l.add(code);
            }
        } catch (Exception e) { Log.w("Kolmus", e); }
        return l;
    }

    /** All the languages, and first those that are likely. */
    private LinearLayout choose() {
        LinearLayout all = column();
        List<String> first = Lang.offer(spoken(), Arrays.asList("Asia/Jerusalem", "Asia/Tel_Aviv", "Israel").contains(TimeZone.getDefault().getID()));
        List<String> rest = new ArrayList<String>();
        for (Pack p : Pack.all()) for (String c : p.codes) if (!first.contains(c)) rest.add(c);
        final Collator abc = Collator.getInstance();
        Collections.sort(rest, new Comparator<String>() { @Override public int compare(String a, String b) { return abc.compare(language(a), language(b)); } });
        for (String c : first) all.addView(mark(c), gap(6));
        TextView more = text(getString(R.string.more_languages), 19, ink);
        more.setTypeface(Typeface.DEFAULT_BOLD);
        all.addView(more, gap(20));
        for (String c : rest) all.addView(mark(c), gap(6));
        return all;
    }
    private CheckBox mark(final String code) {
        CheckBox c = new CheckBox(this);
        c.setText(language(code)); c.setTextSize(18); c.setTextColor(ink); c.setMinHeight(px(54));
        c.setBackground(round(card, 12)); c.setPaddingRelative(px(8), 0, px(8), 0);
        c.setTextDirection(rtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR);
        c.setChecked(marked.contains(code));
        c.setOnCheckedChangeListener(new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton b, boolean v) { if (v) marked.add(code); else marked.remove(code); much(); }
        });
        return c;
    }
    private void much() { go.setText(marked.isEmpty() ? getString(R.string.choose_none) : getString(R.string.choose_go, mega(Pack.size(marked)))); }

    /** Under the title, what is being downloaded meanwhile. */
    private void coming() {
        Download d = Downloads.now;
        boolean failed = !Downloads.running && Downloads.why != null;
        coming.setVisibility(d != null && (Downloads.running || failed) ? View.VISIBLE : View.GONE);
        if (d == null) return;
        if (Downloads.running) Source.ask(this, d);
        coming.setText(language(d.code) + ": " + (failed ? Downloads.why : progress(d)));
    }

    private EditText tryIt() {
        EditText e = field(getString(R.string.try_here), "", 3);
        e.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void onTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void afterTextChanged(Editable t) { title.setText(t.length() > 0 ? getString(R.string.try_works) : Guide.page(Guide.TRY, phone).title); }
        });
        return e;
    }

    private void go(int step) {
        if (step == Guide.CHOOSE) {
            if (marked.isEmpty()) return;
            // as they stand on the screen: the phone's own first
            List<String> l = new ArrayList<String>();
            for (String c : Lang.guess(spoken())) if (marked.contains(c)) l.add(c);
            for (String c : marked) if (!l.contains(c)) l.add(c);
            Downloads.want(this, l);
            look(); coming();
            return;
        }
        if (step == Guide.WHY) {
            prefs.set("agreed", true);
            if (BubbleService.running != null) BubbleService.running.settings();
            look();
        } else if (step == Guide.MIC && !phone.refused) requestPermissions(new String[] {Manifest.permission.RECORD_AUDIO}, 1);
        else if (step == Guide.MIC) appInfo();
        else if (step == Guide.ON) { waiting = true; open(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)); }
        else if (step == Guide.BLOCKED) { askedInfo = true; appInfo(); }
        else finish();
    }

    private void other(int step) {
        if (step == Guide.WHY) {
            prefs.set("agreed", false);
            if (BubbleService.running != null) BubbleService.running.off();   // no means no, also when it was already on
            finish();
            return;
        }
        phone.tried = step == Guide.ON;   // "I was blocked", or back from there to try again
        look();
    }

    /** From the service, the moment it is turned on: out of the settings and back to the guide. */
    static void back(Context service) {
        if (!waiting) return;
        waiting = false;
        ask(service);
    }
    /** The service is on, and the user has not agreed yet: without this the bubble would just not appear. */
    static void ask(Context service) {
        service.startActivity(new Intent(service, GuideActivity.class)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TOP | Intent.FLAG_ACTIVITY_SINGLE_TOP));
    }
}
