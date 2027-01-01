package dev.mordechai.kolmus;

import android.app.Activity;
import android.content.Context;
import com.google.android.play.core.assetpacks.AssetPackManagerFactory;
import java.io.File;

/** Where the file of a language comes from in the version for Google Play: the store. The other versions have src-web. */
final class Source {
    private Source() {}
    static final int HOW = R.string.languages_how_play, ASK = R.string.ask_download_play;

    static boolean possible(Context c) { return true; }
    static Download download(Context c, Pack p, String code) { return new PlayDownload(AssetPackManagerFactory.getInstance(c), p, code, c.getFilesDir()); }
    /** The store keeps what came, and goes on by itself. */
    static long came(Pack p, File dir) { return 0; }
    /** On the main thread, again and again while the screen shows. */
    static void ask(Activity a, Download d) { ((PlayDownload) d).ask(a); }
}
