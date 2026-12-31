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
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityWindowInfo;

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
        engine.warm(prefs.choice());
        soon();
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

    /** Languages or looks changed in the app. */
    void settings() { if (bubble != null) { bubble.settings(); engine.warm(new Prefs(this).choice()); } }

    /** Window events come in bursts while a keyboard slides in, and the last one can miss its final height. */
    void soon() {
        main.removeCallbacks(check);
        main.postDelayed(check, 60);
        main.postDelayed(check, 400);
    }

    private void check() {
        if (bubble == null) return;
        int top = keyboardTop();
        if (top >= 0 && target.wantsText()) bubble.show(top); else bubble.hide();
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
