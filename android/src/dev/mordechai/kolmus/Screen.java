package dev.mordechai.kolmus;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.res.ColorStateList;
import android.content.res.Configuration;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.text.InputType;
import android.text.SpannableStringBuilder;
import android.text.Spanned;
import android.text.TextDirectionHeuristics;
import android.text.style.StyleSpan;
import android.util.Log;
import android.view.Gravity;
import android.view.View;
import android.view.WindowInsets;
import android.view.inputmethod.EditorInfo;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

/** What the app's screens share: colors, small builders, and the way to the phone's settings. */
abstract class Screen extends Activity {
    static final int INK = 0xFF1D1A13, SUN = 0xFFFFCF33;
    int bg, ink, soft, card;
    boolean rtl;
    private float dp;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        dp = getResources().getDisplayMetrics().density;
        rtl = rtl(this);
        boolean night = (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
        bg = night ? 0xFF17140E : 0xFFFFFFFF; ink = night ? 0xFFF6EFDF : INK; soft = night ? 0xFFB5AB95 : 0xFF6A6352;
        card = night ? 0xFF262117 : 0xFFF6F2E6;
        // up to Android 14; from 15 the screen goes under both bars, and fit() keeps the content out of them
        getWindow().setStatusBarColor(SUN);
        getWindow().setNavigationBarColor(bg);
        getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | (night ? 0 : 0x10 /* light navigation bar */));
    }

    /** Adds the room that the system's bars, a camera hole and the keyboard take, to the top, the sides and the bottom. */
    void fit(final View all, final View top, final View bottom) {
        final int t = top.getPaddingTop(), b = bottom.getPaddingBottom();
        all.setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() {
            @Override public WindowInsets onApplyWindowInsets(View v, WindowInsets i) {
                v.setPadding(i.getSystemWindowInsetLeft(), 0, i.getSystemWindowInsetRight(), 0);
                top.setPadding(top.getPaddingLeft(), t + i.getSystemWindowInsetTop(), top.getPaddingRight(), top.getPaddingBottom());
                bottom.setPadding(bottom.getPaddingLeft(), bottom.getPaddingTop(), bottom.getPaddingRight(), b + i.getSystemWindowInsetBottom());
                return i;
            }
        });
    }

    void open(Intent i) {
        try { startActivity(i); } catch (RuntimeException e) { Toast.makeText(this, R.string.page_not_opened, Toast.LENGTH_LONG).show(); }
    }
    void appInfo() { open(new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", getPackageName(), null))); }

    static final String PRIVACY = "https://github.com/motcke/kolmus/blob/master/docs/privacy.md";
    static final String MAIL = "kolmus@mordechai.dev";
    /** Opens the user's own mail app with what is known filled in; the user writes, sees everything, and sends, or does not. */
    void report(int step) {
        Prefs prefs = new Prefs(this);
        String body = Guide.report(step, GuideActivity.phone(this, prefs), MainActivity.version(this), Build.MANUFACTURER + " " + Build.MODEL, prefs.choice(), prefs.dictated(), App.crash(this));
        Intent i = new Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:" + MAIL + "?subject=" + Uri.encode(getString(R.string.report_subject)) + "&body=" + Uri.encode(body)));
        try { startActivity(i); return; } catch (RuntimeException e) { Log.i("Kolmus", "no mail app"); }
        Intent share = new Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, body);
        open(Intent.createChooser(share, getString(R.string.report_share, MAIL)));
    }
    /** A quiet line to press. */
    TextView link(int says, View.OnClickListener go) {
        TextView t = text(getString(says), 16, soft);
        t.setPaintFlags(t.getPaintFlags() | android.graphics.Paint.UNDERLINE_TEXT_FLAG);
        t.setMinHeight(px(48));
        t.setGravity(Gravity.CENTER_VERTICAL | Gravity.START);
        t.setOnClickListener(go);
        return t;
    }

    /**
     * Whether the app's texts run from right to left. By the letters of one of them and not by the phone's language: on a
     * phone in a language that is not translated here, they are in English.
     */
    static boolean rtl(Context c) {
        String s = c.getString(R.string.why_title);
        return TextDirectionHeuristics.FIRSTSTRONG_LTR.isRtl(s, 0, s.length());
    }
    /** For the root of a screen: everything in it follows. */
    void direct(View all) { all.setLayoutDirection(rtl ? View.LAYOUT_DIRECTION_RTL : View.LAYOUT_DIRECTION_LTR); }
    /** For what the user says or types: by its own first letter. */
    void own(TextView t) { t.setTextDirection(rtl ? View.TEXT_DIRECTION_FIRST_STRONG_RTL : View.TEXT_DIRECTION_FIRST_STRONG_LTR); }

    /** The texts for Guide. */
    static Guide.Words words(final Context c) {
        return new Guide.Words() {
            @Override public String get(int id, Object... with) { return with.length == 0 ? c.getString(id) : c.getString(id, with); }
        };
    }
    String language(String code) { return getString(Lang.name(code)); }
    String languages(Iterable<String> codes) {
        StringBuilder b = new StringBuilder();
        for (String c : codes) b.append(b.length() > 0 ? getString(R.string.comma) + " " : "").append(language(c));
        return b.toString();
    }
    /** How a download is doing, in a few words. */
    String progress(Download d) {
        return d.cancelled() ? getString(R.string.cancelling) : d.checking ? getString(R.string.checking) : d.waiting ? getString(R.string.waiting_wifi)
                : getString(R.string.came_of, "" + d.got / 1000000, mega(d.pack.size));
    }
    String mega(long bytes) { return getString(R.string.mega, Pack.mega(bytes)); }

    // ---------- small builders ----------

    int px(float v) { return Math.round(v * dp); }
    LinearLayout column() { LinearLayout l = new LinearLayout(this); l.setOrientation(LinearLayout.VERTICAL); return l; }
    GradientDrawable round(int color, int r) { GradientDrawable d = new GradientDrawable(); d.setColor(color); d.setCornerRadius(px(r)); return d; }
    TextView text(CharSequence s, int size, int color) {
        TextView t = new TextView(this);
        t.setText(s); t.setTextSize(size); t.setTextColor(color); t.setLineSpacing(px(2), 1);
        t.setTextDirection(rtl ? View.TEXT_DIRECTION_RTL : View.TEXT_DIRECTION_LTR); t.setGravity(Gravity.START);
        return t;
    }
    /** *Stars* make bold. */
    static CharSequence stars(String line) {
        SpannableStringBuilder s = new SpannableStringBuilder();
        String[] part = line.split("\\*");
        for (int k = 0; k < part.length; k++) {
            int from = s.length();
            s.append(part[k]);
            if (k % 2 == 1) s.setSpan(new StyleSpan(Typeface.BOLD), from, s.length(), Spanned.SPAN_EXCLUSIVE_EXCLUSIVE);
        }
        return s;
    }
    Button button(String says, View.OnClickListener go) {
        Button b = new Button(this);
        b.setText(says); b.setAllCaps(false); b.setTextSize(16); b.setTextColor(INK);
        b.setStateListAnimator(null);
        b.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33000000), round(SUN, 12), null));
        b.setPadding(px(20), 0, px(20), 0);
        b.setOnClickListener(go);
        return b;
    }
    EditText field(String hint, String value, int lines) {
        EditText e = new EditText(this);
        e.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        e.setImeOptions(EditorInfo.IME_FLAG_NO_EXTRACT_UI);
        e.setMinLines(lines); e.setGravity(Gravity.TOP | Gravity.START);
        own(e);
        e.setTextSize(17); e.setTextColor(ink); e.setHintTextColor(soft); e.setHint(hint); e.setText(value);
        e.setBackground(round(card, 14)); e.setPadding(px(14), px(12), px(14), px(12));
        return e;
    }
}
