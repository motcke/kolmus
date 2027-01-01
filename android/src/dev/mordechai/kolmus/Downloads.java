package dev.mordechai.kolmus;

import android.content.Context;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;
import android.widget.Toast;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** The languages that are on their way, one file after another. It goes on when the screen that asked is closed. Main thread only. */
final class Downloads {
    private Downloads() {}
    private static final Handler main = new Handler(Looper.getMainLooper());
    /** The one that runs, or the last one, when it failed: `why` says what happened. */
    static Download now;
    static boolean running;
    static String why;
    /** The screen that shows now: something began or ended. */
    static Runnable watch;

    static void want(Context c, List<String> codes) {
        Prefs p = new Prefs(c);
        // with languages inside nothing is fetched later by itself: what was left from another time is not asked for any more
        List<String> l = Inside.LANGUAGES && !running ? new ArrayList<String>() : p.wanted();
        for (String s : codes) if (!l.contains(s)) l.add(s);
        p.wanted(l);
        next(c);
    }
    /** Goes on with what the user chose, after the app was closed or the connection was lost. */
    static void resume(Context c) { if (!Inside.LANGUAGES) next(c); }
    static void forget(Context c, List<String> codes) {
        Prefs p = new Prefs(c);
        List<String> l = p.wanted();
        l.removeAll(codes);
        p.wanted(l);
    }

    private static void next(Context c) {
        if (running) return;
        final Context app = c.getApplicationContext();
        List<String> l = new Prefs(app).wanted();
        while (!l.isEmpty() && Pack.of(l.get(0)) == null) { forget(app, Collections.singletonList(l.get(0))); l.remove(0); }
        if (l.isEmpty()) return;
        final Download d = Source.download(app, Pack.of(l.get(0)), l.get(0));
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
        if (watch != null) watch.run();
    }

    private static void ended(Context app, Download d, boolean done, String problem) {
        running = false; why = problem;
        if (problem == null) now = null;
        Prefs p = new Prefs(app);
        if (done) {
            // all that were asked for of this file
            List<String> came = p.wanted();
            came.retainAll(d.pack.codes);
            if (!came.contains(d.code)) came.add(d.code);
            StringBuilder names = new StringBuilder();
            for (String s : came) { p.add(s); names.append(names.length() > 0 ? app.getString(R.string.comma) + " " : "").append(app.getString(Lang.name(s))); }
            Toast.makeText(app, app.getString(R.string.language_added, names), Toast.LENGTH_LONG).show();
            if (BubbleService.running != null) BubbleService.running.settings();
        }
        if (problem == null || Inside.LANGUAGES) forget(app, d.pack.codes);
        if (problem == null) next(app);   // what failed waits for the user, or for the next time that the app is opened
        if (watch != null) watch.run();
    }
}
