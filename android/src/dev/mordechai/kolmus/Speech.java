package dev.mordechai.kolmus;

import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.List;
import org.json.JSONException;

/**
 * One dictation on the recognition thread: audio in, text out. When the choice of languages needs detection, each
 * sentence starts in the language of the one before it, and once it is clear that another is spoken, the sentence is
 * heard again in that one.
 */
final class Speech {
    interface Models {
        /** The loaded model that has this engine code. */
        long model(String engineCode) throws Exception;
        long detector() throws Exception;
    }

    private static final int RATE = 16000, STEP = 1600;
    /** After this much speech (s), a detection this sure is enough. An early one is often wrong, so it must be surer. */
    private static final float[][] SURE = {{1, .85f}, {2, .75f}, {4, .6f}, {7, .6f}, {12, .6f}};

    private final Models models;
    private final String choice;
    private final byte[] context;
    private final List<String> languages;
    private final boolean detect;
    private final Text.Live text = new Text.Live();
    private long session;
    private String engine;
    // the audio whose language may still change, and where in the session it starts
    private short[] kept = new short[RATE * 30];
    private int n, step, look;
    private long base;
    private boolean settled;
    private float heard;   // seconds of speech in the last look

    Speech(Models m, String choice, String words) throws Exception {
        models = m;
        this.choice = choice;
        languages = Lang.split(choice);
        detect = Lang.detect(choice);
        context = words.isEmpty() ? null : (words + "\0").getBytes(StandardCharsets.UTF_8);
        open(Lang.engine(languages.get(0), choice));
    }

    private void open(String code) throws Exception {
        long s = Native.open(models.model(code), code, context);
        close();
        session = s; engine = code;
    }
    void close() { if (session != 0) Native.close(session); session = 0; }

    String all() { return text.all(); }
    int fresh() { return text.fresh(); }

    /** True if the text changed. */
    boolean push(short[] pcm, int count) throws Exception {
        if (detect) keep(pcm, count);
        boolean changed = take(Native.push(session, pcm, count));
        if (detect && !settled && step < SURE.length && n >= SURE[step][0] * RATE && n >= look) {
            look = n + RATE * 3 / 10;
            if (another(SURE[step][0], SURE[step][1], true)) { again(); changed = true; }
        }
        return changed;
    }

    boolean finish() throws Exception {
        boolean changed = false;
        if (detect && !settled && n > 0 && another(.5f, .6f, false)) { again(); changed = true; }
        return take(Native.finish(session)) | changed;
    }

    private void keep(short[] pcm, int count) {
        if (n + count > kept.length) {   // longer than any open sentence: drop the oldest
            int drop = Math.min(n, kept.length / 3);
            System.arraycopy(kept, drop, kept, 0, n - drop);
            n -= drop; base += drop; look = 0;
        }
        System.arraycopy(pcm, 0, kept, n, count);
        n += count;
    }

    private boolean take(byte[] bytes) throws Exception {
        if (bytes == null) return false;
        String events = new String(bytes, StandardCharsets.UTF_8);
        double end = detect ? Text.Live.ended(events) : -1;
        if (end < 0) return text.accept(events);
        // a sentence ended. A short one may end before the language was clear, so look at it once more first
        if (!settled && another(.5f, .6f, false)) { again(); return true; }
        boolean changed = text.accept(events);
        // too short to tell ("yes."): it stays open to change together with the sentence after it
        if (!settled && !sure && heard < 2.5f) return changed;
        text.keep();
        int cut = (int) Math.max(0, Math.min(n, (long) (end * RATE) + RATE / 10 - base));
        System.arraycopy(kept, cut, kept, 0, n - cut);
        n -= cut; base += cut;
        step = 0; look = 0; settled = false;
        return changed;
    }

    /** Whether what is kept is surely in a language that another engine code writes; that one is then `next`. */
    private String next;
    private boolean sure;
    private boolean another(float least, float sure, boolean count) throws Exception {
        if (n == 0) { this.sure = false; heard = 0; return false; }   // all of it was in the sentence before
        byte[] code = new byte[32];
        float[] r = Native.detect(models.detector(), kept, n, choice, least, code);
        this.sure = false;
        heard = r == null ? 0 : r[0];
        if (r == null || r[0] < least) return false;
        if (count) step++;
        if (r[1] < sure) return false;
        this.sure = true;
        int len = 0;
        while (code[len] != 0) len++;
        String lang = new String(code, 0, len, StandardCharsets.UTF_8);
        if (!languages.contains(lang)) return false;
        next = Lang.engine(lang, choice);
        if (!next.equals(engine)) return true;
        settled = r[0] >= 2;
        return false;
    }

    /** Hears what is kept again, in the language it turned out to be. */
    private void again() throws Exception {
        open(next);
        text.rewind();
        settled = true;
        base = 0;
        short[] audio = Arrays.copyOf(kept, n);
        n = 0;
        for (int at = 0; at < audio.length; at += STEP) {
            int count = Math.min(STEP, audio.length - at);
            short[] part = Arrays.copyOfRange(audio, at, at + count);
            keep(part, count);
            take(Native.push(session, part, count));
        }
    }
}
