package dev.mordechai.kolmus;

import android.app.Activity;
import android.content.Context;
import java.io.File;

/** Where the file of a language comes from: GitHub. The version for Google Play has another Source, in src-play. */
final class Source {
    private Source() {}
    static final int HOW = R.string.languages_how, ASK = R.string.ask_download;

    /** Not in the version for F-Droid, which has no internet permission. */
    static boolean possible(Context c) { return Update.possible(c); }
    static Download download(Context c, Pack p, String code) { return new Download(p, code, Pack.FROM, c.getFilesDir()); }
    /** What is left of a download that was cut. */
    static long came(Pack p, File dir) { return p.part(dir).length(); }
    static void ask(Activity a, Download d) {}
}
