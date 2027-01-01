package dev.mordechai.kolmus;

import android.app.Activity;
import com.google.android.gms.tasks.OnCompleteListener;
import com.google.android.gms.tasks.Task;
import com.google.android.gms.tasks.Tasks;
import com.google.android.play.core.assetpacks.AssetPackException;
import com.google.android.play.core.assetpacks.AssetPackLocation;
import com.google.android.play.core.assetpacks.AssetPackManager;
import com.google.android.play.core.assetpacks.AssetPackState;
import com.google.android.play.core.assetpacks.AssetPackStateUpdateListener;
import com.google.android.play.core.assetpacks.model.AssetPackErrorCode;
import com.google.android.play.core.assetpacks.model.AssetPackStatus;
import java.io.File;
import java.util.Collections;
import java.util.List;
import java.util.concurrent.ExecutionException;

/**
 * Brings the file of a language from Google Play, which does the downloading: this app has no internet permission. Each
 * file is an on-demand asset pack in the App Bundle (play/packs.py), with the same file that the other versions download.
 * Once it is unpacked to its place, the store's copy is removed.
 */
class PlayDownload extends Download {
    private final AssetPackManager store;
    private final List<String> name;
    private final Object news = new Object();
    private AssetPackState state;       // under news
    private volatile boolean asked, refused;

    PlayDownload(AssetPackManager m, Pack p, String code, File dir) {
        super(p, code, new String[0], dir);
        store = m;
        name = Collections.singletonList(name(p));
        got = 0;
    }

    /** As packs.py names it: letters, digits and _ only. */
    static String name(Pack p) { return "lang_" + p.file.replace('-', '_'); }

    @Override File packed() {
        AssetPackLocation l = store.getPackLocation(name.get(0));
        return l == null || l.assetsPath() == null ? new File(dir, "none") : new File(l.assetsPath(), "languages/" + pack.file + ".bin");
    }
    /** The store's copy is here too, for a moment twice. */
    @Override long need() { return packed().exists() ? pack.unpacked + SPARE : 2 * pack.size + pack.unpacked + SPARE; }
    @Override void forget() {
        pack.part(dir).delete();   // of the version from GitHub, when this one was installed over it
        store.removePack(name.get(0));
    }

    private final AssetPackStateUpdateListener listener = new AssetPackStateUpdateListener() {
        @Override public void onStateUpdate(AssetPackState s) { if (s.name().equals(name.get(0))) set(s, true); }
    };
    /** What the listener heard is newer than the answer to fetch(). */
    private void set(AssetPackState s, boolean newer) {
        synchronized (news) { if (s != null && (newer || state == null)) state = s; news.notifyAll(); }
    }

    @Override void bring() throws Problem {
        if (!packed().exists()) fetch();
        got = pack.size;
        checking = true;
        check();
    }

    private void fetch() throws Problem {
        store.registerListener(listener);
        try {
            go();
            set(Tasks.await(store.fetch(name)).packStates().get(name.get(0)), false);
            for (;;) {
                if (cancelled()) { store.cancel(name); go(); }
                if (refused) throw no(AssetPackErrorCode.UNRECOGNIZED_INSTALLATION);
                AssetPackState s;
                synchronized (news) { if (state == null) news.wait(300); s = state; }
                if (s == null) continue;
                int now = s.status();
                waiting = now == AssetPackStatus.WAITING_FOR_WIFI;
                checking = now == AssetPackStatus.TRANSFERRING;
                if (s.totalBytesToDownload() > 0) got = Math.min(pack.size, (long) (pack.size * (double) s.bytesDownloaded() / s.totalBytesToDownload()));
                if (now == AssetPackStatus.COMPLETED) { if (packed().exists()) return; throw no(AssetPackErrorCode.PACK_UNAVAILABLE); }
                if (now == AssetPackStatus.FAILED) throw no(s.errorCode());
                if (now == AssetPackStatus.CANCELED) throw new Stop();   // from the store's own notification
                synchronized (news) { if (state == s) news.wait(300); }
            }
        } catch (ExecutionException e) {
            throw no(e.getCause() instanceof AssetPackException ? ((AssetPackException) e.getCause()).getErrorCode() : AssetPackErrorCode.INTERNAL_ERROR);
        } catch (InterruptedException e) { throw new Stop();
        } finally { waiting = false; store.unregisterListener(listener); }
    }

    private Problem no(int code) {
        switch (code) {
            case AssetPackErrorCode.NETWORK_ERROR: return new Problem(R.string.no_internet, null);
            case AssetPackErrorCode.INSUFFICIENT_STORAGE: return new Problem(R.string.no_room, null, Pack.mega(Math.max(1000000, need() - room() + 999999)));
            // installed from a file, or a version that the store does not know
            case AssetPackErrorCode.APP_UNAVAILABLE: case AssetPackErrorCode.APP_NOT_OWNED:
            case AssetPackErrorCode.API_NOT_AVAILABLE: case AssetPackErrorCode.UNRECOGNIZED_INSTALLATION: return new Problem(R.string.store_only, null, code);
            default: return new Problem(R.string.store_failed, null, code);
        }
    }

    /** The store wants a yes of its own: to go on without Wi-Fi, or to put its version in the place of this one. Once. */
    void ask(Activity a) {
        final int now;
        synchronized (news) { now = state == null ? AssetPackStatus.UNKNOWN : state.status(); }
        if (asked || cancelled() || now != AssetPackStatus.WAITING_FOR_WIFI && now != AssetPackStatus.REQUIRES_USER_CONFIRMATION) return;
        asked = true;
        store.showConfirmationDialog(a).addOnCompleteListener(new OnCompleteListener<Integer>() {
            @Override public void onComplete(Task<Integer> t) {
                boolean yes = t.isSuccessful() && t.getResult() != null && t.getResult() == Activity.RESULT_OK;
                if (!yes && now == AssetPackStatus.REQUIRES_USER_CONFIRMATION) refused = true;   // without Wi-Fi it just waits
            }
        });
    }
}
