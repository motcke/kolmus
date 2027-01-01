package dev.mordechai.kolmus;

import android.app.Application;
import android.content.Context;
import android.util.Log;

/** Keeps the languages of who moved here from the other version (Prefs.adopt), and writes down why the app last crashed, on the phone only, for the report that the user may send (Screen.report). */
public class App extends Application {
    private static final int MOST = 3000;   // of characters: a mail's link has to stay short

    @Override public void onCreate() {
        super.onCreate();
        new Prefs(this).adopt(getFilesDir());
        final Thread.UncaughtExceptionHandler android = Thread.getDefaultUncaughtExceptionHandler();
        Thread.setDefaultUncaughtExceptionHandler(new Thread.UncaughtExceptionHandler() {
            @Override public void uncaughtException(Thread t, Throwable e) {
                try {
                    getSharedPreferences("crash", MODE_PRIVATE).edit().putString("last", trace(e, MainActivity.version(App.this))).commit();
                } catch (Throwable x) { Log.w("Kolmus", x); }
                if (android != null) android.uncaughtException(t, e);
            }
        });
    }

    /** Where it happened, without the messages: they may quote text. */
    static String trace(Throwable e, String version) {
        StringBuilder b = new StringBuilder("version ").append(version).append('\n');
        for (int deep = 0; e != null && deep < 4; e = e.getCause(), deep++) {
            b.append(e.getClass().getName()).append('\n');
            StackTraceElement[] at = e.getStackTrace();
            for (int i = 0; i < at.length && i < 12; i++) b.append("  ").append(at[i]).append('\n');
        }
        return b.length() > MOST ? b.substring(0, MOST) : b.toString();
    }
    static String crash(Context c) { return c.getSharedPreferences("crash", MODE_PRIVATE).getString("last", ""); }
}
