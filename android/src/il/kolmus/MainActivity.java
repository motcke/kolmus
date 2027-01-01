package il.kolmus;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Typeface;
import android.graphics.drawable.RippleDrawable;
import android.content.res.ColorStateList;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.Gravity;
import android.view.View;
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
import java.util.List;
import org.json.JSONArray;

/** Setup, a place to try, and settings. */
public class MainActivity extends Screen {
    private Prefs prefs;
    private LinearLayout page, steps, recent, languages;
    private Switch updates;
    private final Handler main = new Handler(Looper.getMainLooper());
    // the service connects a moment after its switch is turned on
    private final Runnable watch = new Runnable() { @Override public void run() { steps(); main.postDelayed(this, 1500); } };
    private int shown = -1;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        prefs = new Prefs(this);
        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(bg);
        scroll.setLayoutDirection(View.LAYOUT_DIRECTION_RTL);
        LinearLayout all = column();
        scroll.addView(all);

        LinearLayout top = column();
        top.setBackgroundColor(SUN);
        top.setPadding(px(22), px(26), px(22), px(24));
        TextView name = text("קולמוס", 36, INK); name.setTypeface(Typeface.DEFAULT_BOLD);
        top.addView(name);
        top.addView(text("מדברים במקום להקליד, בכל אפליקציה. בלי מכסה, והקול לא יוצא מהטלפון.", 17, INK));
        all.addView(top);

        page = column();
        page.setPadding(px(22), px(18), px(22), px(40));
        all.addView(page);
        steps = column();
        page.addView(steps);

        head("לנסות כאן");
        EditText tryIt = field("לחץ כאן, וכשהמקלדת נפתחת לחץ על הבועה ודבר", "", 3);
        page.addView(tryIt);
        page.addView(note("לחיצה קצרה: מדברים חופשי, והמילים מופיעות תוך כדי. לחיצה נוספת באותו מקום מכניסה את הטקסט. איקס מבטל.\nלחיצה ארוכה: מדברים כל עוד האצבע על הבועה.\nגרירה: מזיזה את הבועה.\nהתווית הקטנה שעל הבועה: מחליפה שפה, לפי מה שסומן למטה."));

        head("מילון אישי");
        final EditText words = field("כרישים\nגיטהאב = GitHub", prefs.dictionary(), 4);
        words.addTextChangedListener(new TextWatcher() {
            @Override public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void onTextChanged(CharSequence s, int a, int b, int c) {}
            @Override public void afterTextChanged(Editable e) { prefs.dictionary(e.toString()); }
        });
        page.addView(words);
        page.addView(note("מילה או שם בכל שורה, כדי שהמודל יטה לזהות אותם. שורה עם = מחליפה את מה שנשמע במה שייכתב."));

        head("שפות");
        languages = column();
        page.addView(languages);
        languages();

        head("הגדרות");
        final TextView see = text(seeThrough(100 - prefs.solid()), 17, ink);
        see.setPadding(0, 0, 0, px(4));
        page.addView(see);
        SeekBar bar = new SeekBar(this);
        bar.setMax(100);   // 0: solid, 100: only the yellow is left
        bar.setProgress(100 - prefs.solid());
        bar.setMinimumHeight(px(48));
        bar.setContentDescription("שקיפות הרקע השחור בהמתנה");
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            @Override public void onProgressChanged(SeekBar b, int v, boolean user) { see.setText(seeThrough(v)); if (user) prefs.solid(100 - v); }
            @Override public void onStartTrackingTouch(SeekBar b) {}
            @Override public void onStopTrackingTouch(SeekBar b) { if (BubbleService.running != null) BubbleService.running.settings(); }
        });
        page.addView(bar, new LinearLayout.LayoutParams(-1, -2));
        toggle("להשמיט ״אממ״ ו״אההה״", "fillers", prefs.fillers());
        toggle("״שורה חדשה״ יורדת שורה", "commands", prefs.commands());
        toggle("לשמור את ההכתבות האחרונות בטלפון", "history", prefs.history());
        if (Update.possible(this)) {
            updates = toggle("לבדוק באינטרנט אם יש גרסה חדשה", "updates", prefs.updates());
            page.addView(note("פעם ביום, מול GitHub. חוץ מזה קולמוס משתמש באינטרנט רק כשאתה מוריד שפה."));
        }

        head("הכתבות אחרונות");
        recent = column();
        page.addView(recent);

        page.addView(note("\nגרסה " + version(this) + ". קוד פתוח, ברישיון Apache 2.0. מנוע ומודלים: TinyASR של טלגרם (Apache 2.0) ו-Silero VAD (MIT)."));
        page.addView(link("דווח על בעיה", new View.OnClickListener() { @Override public void onClick(View v) { report(-1); } }));
        page.addView(link("מדיניות הפרטיות", new View.OnClickListener() { @Override public void onClick(View v) { open(new Intent(Intent.ACTION_VIEW, android.net.Uri.parse(PRIVACY))); } }));
        TextView licenses = text("רישיונות", 16, ink);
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
        new AlertDialog.Builder(this).setTitle("לבדוק אם יש גרסה חדשה?")
                .setMessage("קולמוס ניגש לאינטרנט רק אם אתה מאשר: כשאתה מוריד שפה נוספת, וכדי לבדוק פעם ביום אם יצאה גרסה חדשה. לאשר את הבדיקה?\n\nבכל מקרה, מה שאתה אומר לא יוצא מהטלפון. אפשר לשנות את זה בהגדרות.")
                .setPositiveButton("כן, לבדוק", answer).setNegativeButton("לא", answer).setCancelable(false).show();
    }

    private void licenses() {
        StringBuilder all = new StringBuilder();
        try {
            BufferedReader in = new BufferedReader(new InputStreamReader(getAssets().open("licenses.txt"), "UTF-8"));
            try { for (String l; (l = in.readLine()) != null;) all.append(l).append('\n'); } finally { in.close(); }
        } catch (IOException e) { all.append(e.getMessage()); }
        new AlertDialog.Builder(this).setMessage(all).setPositiveButton("סגירה", null).show();
    }

    @Override protected void onResume() { super.onResume(); shown = -1; watch.run(); languages(); recent();
        // after the guide, not over it
        if (Update.possible(this) && !prefs.askedAboutUpdates() && !asking && (prefs.guided() || Guide.ready(GuideActivity.phone(this, prefs)))) askAboutUpdates();
    }
    @Override protected void onPause() { super.onPause(); main.removeCallbacks(watch); }
    /** Cards for what is missing. The way to do it is in the guide. */
    private void steps() {
        Guide.Phone p = GuideActivity.phone(this, prefs);
        boolean ready = Guide.ready(p), kept = kept(), fresh = Update.possible(this) && prefs.updates() && Update.newer(prefs.newest(), version(this));
        int now = (ready ? 1 : 0) + (p.agreed ? 2 : 0) + (p.mic ? 4 : 0) + (kept ? 8 : 0) + (fresh ? 16 : 0);
        if (now == shown) return;
        shown = now;
        steps.removeAllViews();
        if (fresh) step("יש גרסה חדשה: " + prefs.newest(), "ההורדה נפתחת בדפדפן, ומתקינים מעל הגרסה הקיימת. ההגדרות נשמרות.", "להורדה", new View.OnClickListener() {
            @Override public void onClick(View v) { open(new Intent(Intent.ACTION_VIEW, Uri.parse(Update.PAGE))); }
        });
        if (!ready) step("ההתקנה לא הושלמה", !p.agreed ? "בלי הרשאת נגישות הבועה לא מופיעה." : !p.mic ? "חסר אישור למיקרופון." : "חסרה הפעלה של קולמוס בנגישות.", "להמשיך בהתקנה", new View.OnClickListener() {
            @Override public void onClick(View v) { startActivity(new Intent(MainActivity.this, GuideActivity.class)); }
        });
        else {
            TextView t = text("הכול מוכן. הבועה תופיע בכל פעם שהמקלדת נפתחת.", 18, ink);
            t.setTypeface(Typeface.DEFAULT_BOLD); t.setPadding(0, 0, 0, px(12));
            steps.addView(t);
        }
        if (ready && !kept) step("מומלץ: שההרשאות לא יתבטלו", "אנדרואיד מבטל הרשאות לאפליקציה שלא פותחים זמן רב, גם אם הבועה בשימוש.\n"
                + "1. לחץ על הכפתור למטה.\n"
                + "2. כבה את *" + (p.sdk >= 33 ? p.ui("Manage app if unused", "ניהול האפליקציה אם אינה בשימוש") : p.ui("Remove permissions if app is unused", "הסרת הרשאות אם האפליקציה אינה בשימוש")) + "*.", "לפתוח את פרטי האפליקציה", new View.OnClickListener() {
            @Override public void onClick(View v) { appInfo(); }
        });
    }

    /** Whether Android leaves this app's permissions alone when it is not opened (by name: newer than the jar). */
    private boolean kept() {
        try { return (Boolean) PackageManager.class.getMethod("isAutoRevokeWhitelisted").invoke(getPackageManager()); }
        catch (Exception e) { return true; }
    }

    /** more: one instruction a line; *stars* around what to look for on the screen. */
    private void step(String title, String more, String action, View.OnClickListener go) {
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
        Button b = button(action, go);
        LinearLayout.LayoutParams bp = new LinearLayout.LayoutParams(-2, px(48));
        bp.topMargin = px(12);
        box.addView(b, bp);
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
        p.bottomMargin = px(12);
        steps.addView(box, p);
    }

    /** Every language with its mark and its place, and in words what the choice means. */
    private void languages() {
        languages.removeAllViews();
        final List<String> order = prefs.order();
        for (int i = 0; i < order.size(); i++) {
            final String l = order.get(i);
            LinearLayout row = new LinearLayout(this);
            row.setGravity(Gravity.CENTER_VERTICAL);
            row.setBackground(round(card, 12));
            row.setPadding(px(10), 0, px(4), 0);
            CheckBox c = new CheckBox(this);
            c.setText(Lang.name(l)); c.setTextSize(18); c.setTextColor(ink); c.setMinHeight(px(54)); c.setChecked(prefs.on(l));
            c.setOnCheckedChangeListener(new CompoundButton.OnCheckedChangeListener() {
                @Override public void onCheckedChanged(CompoundButton b, boolean v) { prefs.on(l, v); changed(); }
            });
            row.addView(c, new LinearLayout.LayoutParams(0, -2, 1));
            row.addView(arrow("▲", "להעלות את " + Lang.name(l), l, -1, i > 0));
            row.addView(arrow("▼", "להוריד את " + Lang.name(l), l, 1, i < order.size() - 1));
            LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
            p.bottomMargin = px(6);
            languages.addView(row, p);
        }
        List<String> circle = prefs.circle();
        String means;
        if (circle.size() > 1) {
            StringBuilder b = new StringBuilder("התווית שעל הבועה עוברת במעגל:\n");
            for (int i = 0; i < circle.size(); i++) b.append(i > 0 ? "\n" : "").append(i + 1).append(". ").append(i == 0 ? "ביחד: " : "רק ").append(names(circle.get(i)));
            means = b.toString();
        } else if (circle.get(0).contains(",")) means = "לא סומנה שפה, אז קולמוס מזהה לבד בין כולן. עדיף לסמן את השפות שלך: ככה הוא טועה פחות.";
        else means = "רק " + names(circle.get(0)) + ". אין תווית שפה על הבועה.";
        languages.addView(note(means));
        if (!Update.possible(this)) return;   // nothing to download with
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-2, px(48));
        p.topMargin = px(12);
        languages.addView(button("עוד שפות", new View.OnClickListener() {
            @Override public void onClick(View v) { startActivity(new Intent(MainActivity.this, LanguagesActivity.class)); }
        }), p);
    }

    private static String seeThrough(int percent) { return "שקיפות הרקע השחור בהמתנה: " + percent + "%"; }

    private static String names(String choice) {
        StringBuilder b = new StringBuilder();
        for (String l : Lang.split(choice)) b.append(b.length() > 0 ? ", " : "").append(Lang.name(l));
        return b.toString();
    }

    private View arrow(String sign, String says, final String lang, final int by, boolean can) {
        TextView t = new TextView(this);
        t.setText(sign); t.setTextSize(18); t.setTextColor(ink); t.setGravity(Gravity.CENTER);
        t.setContentDescription(says);
        t.setAlpha(can ? 1 : .25f);
        t.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33888888), null, round(0xFFFFFFFF, 24)));
        if (can) t.setOnClickListener(new View.OnClickListener() { @Override public void onClick(View v) { prefs.move(lang, by); changed(); } });
        t.setLayoutParams(new LinearLayout.LayoutParams(px(48), px(48)));
        return t;
    }

    private void changed() {
        // after the touch is over: the row that was touched is replaced
        main.post(new Runnable() { @Override public void run() { languages(); } });
        if (BubbleService.running != null) BubbleService.running.settings();
    }

    private void recent() {
        recent.removeAllViews();
        JSONArray a = prefs.recent();
        if (a.length() == 0) { recent.addView(note("עוד אין. אם אפליקציה מסרבת לקבל טקסט, אפשר להעתיק אותו מכאן.")); return; }
        for (int i = 0; i < a.length(); i++) {
            final String s = a.optString(i);
            TextView t = text(s, 16, ink);
            t.setTextDirection(View.TEXT_DIRECTION_FIRST_STRONG_RTL);
            t.setPadding(px(14), px(12), px(14), px(12));
            t.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33888888), round(card, 12), null));
            t.setOnClickListener(new View.OnClickListener() {
                @Override public void onClick(View v) { Target.copy(MainActivity.this, s); Toast.makeText(MainActivity.this, "הועתק", Toast.LENGTH_SHORT).show(); }
            });
            LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(-1, -2);
            p.bottomMargin = px(8);
            recent.addView(t, p);
        }
        TextView clear = text("למחוק הכול", 16, soft);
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
    private void head(String s) {
        TextView t = text(s, 21, ink);
        t.setTypeface(Typeface.DEFAULT_BOLD);
        t.setPadding(0, px(26), 0, px(10));
        page.addView(t);
    }
    private Switch toggle(String label, final String key, boolean on) {
        Switch s = new Switch(this);
        s.setText(label); s.setTextSize(17); s.setTextColor(ink); s.setChecked(on);
        s.setTextDirection(View.TEXT_DIRECTION_RTL);
        s.setMinHeight(px(52));
        s.setOnCheckedChangeListener(new CompoundButton.OnCheckedChangeListener() {
            @Override public void onCheckedChanged(CompoundButton b, boolean v) { prefs.set(key, v); if (key.equals("history")) recent(); if (key.equals("updates") && BubbleService.running != null) BubbleService.running.settings(); }
        });
        page.addView(s, new LinearLayout.LayoutParams(-1, -2));
        return s;
    }
}
