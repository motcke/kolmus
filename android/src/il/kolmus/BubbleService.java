package il.kolmus;

import android.accessibilityservice.AccessibilityService;
import android.accessibilityservice.InputMethod;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.res.Configuration;
import android.graphics.Rect;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityWindowInfo;
import android.widget.Toast;

/** Shows the bubble while a keyboard is open, over any app. */
public class BubbleService extends AccessibilityService {
    static BubbleService running;

    private final Handler main = new Handler(Looper.getMainLooper());
    private Bubble bubble;
    private Engine engine;
    private Target target;
    private final Runnable check = new Runnable() { @Override public void run() { check(); } };
    private final BroadcastReceiver screenOff = new BroadcastReceiver() {
        @Override public void onReceive(Context c, Intent i) { if (bubble != null) bubble.finish(); }
    };

    @Override protected void onServiceConnected() {
        super.onServiceConnected();
        if (bubble != null) return;
        Prefs prefs = new Prefs(this);
        engine = new Engine(this, prefs);
        target = new Target(this);
        bubble = new Bubble(this, prefs, engine, target);
        registerReceiver(screenOff, new IntentFilter(Intent.ACTION_SCREEN_OFF));
        running = this;
        if (prefs.agreed()) engine.warm(prefs.choice());
        soon();
        try { if (prefs.agreed()) GuideActivity.back(this); else GuideActivity.ask(this); } catch (RuntimeException e) { Log.w("Kolmus", e); }
    }

    @Override public boolean onUnbind(Intent i) { stop(); return super.onUnbind(i); }
    @Override public void onDestroy() { stop(); super.onDestroy(); }

    private void stop() {
        if (bubble == null) return;
        running = null;
        main.removeCallbacksAndMessages(null);
        unregisterReceiver(screenOff);
        bubble.destroy();
        engine.destroy();
        bubble = null;
    }

    /** Only Android 13 and later calls this, to get the object that types for us. */
    public InputMethod onCreateInputMethod() { return new Ime(this); }

    @Override public void onAccessibilityEvent(AccessibilityEvent e) { soon(); }
    @Override public void onInterrupt() {}
    @Override public void onConfigurationChanged(Configuration c) { super.onConfigurationChanged(c); soon(); }

    /** Turns its own switch off, in the phone's settings. By name: Android 7 and later, and the jar is older. */
    void off() {
        try { AccessibilityService.class.getMethod("disableSelf").invoke(this); }
        catch (ReflectiveOperationException e) { Log.w("Kolmus", e); }
    }

    /** Something changed in the app. */
    void settings() { nextLook = 0; if (bubble != null) {
        bubble.settings();
        Prefs p = new Prefs(this);
        if (p.agreed()) engine.warm(p.choice());
        soon();
    } }

    /** Window events come in bursts while a keyboard slides in, and the last one can miss its final height. */
    void soon() {
        main.removeCallbacks(check);
        main.postDelayed(check, 60);
        main.postDelayed(check, 400);
    }

    private void check() {
        if (bubble == null) return;
        if (!new Prefs(this).agreed()) { bubble.hide(); return; }
        updates();
        int top = keyboardTop();
        if (top >= 0 && target.wantsText()) bubble.show(top); else bubble.hide();
    }

    private long nextLook;
    /** Once a day, if the user wants it, looks for a newer version. The app shows what was found. */
    private void updates() {
        final long now = System.currentTimeMillis();
        if (now < nextLook) return;
        nextLook = now + Update.DAY / 24;
        final Prefs prefs = new Prefs(this);
        if (!Update.possible(this) || !prefs.updates() || now >= prefs.looked() && now - prefs.looked() < Update.DAY) return;
        new Thread(new Runnable() {
            @Override public void run() {
                try {
                    final String newest = Update.ask();
                    main.post(new Runnable() { @Override public void run() { found(prefs, now, newest); } });
                } catch (Exception e) { Log.i("Kolmus", "no answer about versions: " + e); }   // again in an hour
            }
        }, "updates").start();
    }

    private void found(Prefs prefs, long now, String newest) {
        boolean tell = running == this && !newest.equals(prefs.newest()) && Update.newer(newest, MainActivity.version(this));
        prefs.looked(now, newest);
        if (tell) Toast.makeText(this, "יש גרסה חדשה של קולמוס: " + newest + ". ההורדה מתוך האפליקציה.", Toast.LENGTH_LONG).show();
    }

    /** The y of the keyboard's upper edge on the screen, or -1 when none is open. */
    private int keyboardTop() {
        Rect r = new Rect();
        for (AccessibilityWindowInfo w : getWindows()) {
            if (w.getType() != AccessibilityWindowInfo.TYPE_INPUT_METHOD) continue;
            w.getBoundsInScreen(r);
            // some keyboards keep a thin strip on screen when they are closed
            if (r.height() > 100 * getResources().getDisplayMetrics().density) return r.top;
        }
        return -1;
    }
}
