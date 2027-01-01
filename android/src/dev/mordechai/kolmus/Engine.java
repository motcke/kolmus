package dev.mordechai.kolmus;

import android.content.Context;
import android.media.AudioFormat;
import android.media.AudioRecord;
import android.media.MediaRecorder;
import android.os.Handler;
import android.os.Looper;
import android.os.Process;
import android.util.Log;
import java.io.DataInputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.RejectedExecutionException;
import java.util.concurrent.ThreadFactory;
import java.util.zip.GZIPInputStream;

/**
 * Microphone to text. One thread records, so nothing is lost while the model loads; one thread recognizes. The text
 * comes while you speak and corrects itself until a sentence ends, so only the last one is left to do when you stop.
 */
final class Engine {
    /** Called on the main thread. After cancel() nothing more is called. */
    interface Listener {
        /** A Bluetooth headset opens its microphone; what is said before recording() is lost. */
        void waiting(String mic);
        /** `missing`: the chosen microphone, when it is not connected and the phone chose another; otherwise null. */
        void recording(String missing);
        void level(float loudness);
        /** The text so far; its last `fresh` characters are the newest guesses. */
        void heard(String soFar, int fresh);
        void done(String text, boolean mute);
        /** It ended by itself: what went wrong, and what was heard until then. */
        void failed(String why, String heard);
    }

    private static final String TAG = "Kolmus";
    private static final int RATE = 16000, FRAME = 800, LIMIT = RATE * 60 * 15;
    // raise when the files in assets change. Another number where they are fewer, for who moves from one version of the app to the other
    private static final int MODELS_VERSION = Inside.LANGUAGES ? 2 : 1002;
    private static final long KEEP_LOADED = 10 * 60 * 1000;
    private static final int AT_ONCE = 3;   // models in memory, about 50 MB each; 2 or more, as two are in use when the language changes

    private final Context context;
    private final Prefs prefs;
    private final Handler main = new Handler(Looper.getMainLooper());
    private final ExecutorService asr = Executors.newSingleThreadExecutor(new ThreadFactory() {
        @Override public Thread newThread(final Runnable r) {
            return new Thread(new Runnable() {
                @Override public void run() { Process.setThreadPriority(Process.THREAD_PRIORITY_DISPLAY); r.run(); }
            }, "recognize");
        }
    });
    // recognition thread only
    private final Map<String, Long> loaded = new LinkedHashMap<String, Long>(8, .75f, true);   // the one used longest ago is first
    private long detector;
    private Take active;   // the one whose native session is open: the models must outlive it

    private final Runnable unload = new Runnable() {
        @Override public void run() {
            later(new Runnable() { @Override public void run() { if (active == null) drop(); } });
        }
    };

    /** On the recognition thread; nothing once the service has stopped. */
    private void later(Runnable r) {
        try { asr.execute(r); } catch (RejectedExecutionException e) { Log.i(TAG, "stopped"); }
    }

    Engine(Context c, Prefs p) { context = c; prefs = p; }

    /** One dictation. */
    final class Take {
        private final String lang, words, chosen;
        private final Listener listener;
        private volatile boolean stop, cancelled;
        private Speech speech;      // recognition thread only
        private boolean broken;     // recognition thread only

        private Take(String lang, String words, Listener l) { this.lang = lang; this.words = words; listener = l; chosen = prefs.mic(); }

        void finish() { stop = true; }
        void cancel() { cancelled = true; stop = true; }

        private void fail(final String why, final String heard, Throwable e) {
            Log.w(TAG, why, e);
            stop = true;
            main.post(new Runnable() { @Override public void run() { if (!cancelled) { cancelled = true; listener.failed(why, heard); } } });
        }

        private void record() {
            Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO);
            AudioRecord mic = null;
            boolean held = false;
            String wrong = null;
            int total = 0, peak = 0;
            try {
                Mic from = chosen.isEmpty() ? null : Mic.find(Mic.list(context), chosen);
                final String name = Mic.name(context, chosen);
                if (from != null && from.bluetooth()) {
                    main.post(new Runnable() { @Override public void run() { if (!cancelled) listener.waiting(name); } });
                    held = from.hold(context, new Mic.Enough() { @Override public boolean now() { return stop; } });
                    if (!held) from = null;
                }
                int min = AudioRecord.getMinBufferSize(RATE, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT);
                mic = new AudioRecord(MediaRecorder.AudioSource.VOICE_RECOGNITION, RATE, AudioFormat.CHANNEL_IN_MONO,
                        AudioFormat.ENCODING_PCM_16BIT, Math.max(min, RATE));
                if (mic.getState() != AudioRecord.STATE_INITIALIZED) throw new IllegalStateException("state " + mic.getState());
                if (from != null) mic.setPreferredDevice(from.device);
                mic.startRecording();
                if (mic.getRecordingState() != AudioRecord.RECORDSTATE_RECORDING) throw new IllegalStateException("busy");
                final String missing = chosen.isEmpty() || from != null || stop ? null : name;
                main.post(new Runnable() { @Override public void run() { if (!cancelled) listener.recording(missing); } });
                boolean last = false;
                while (!cancelled) {
                    if (stop) { if (last) break; last = true; }   // one more frame, for the end of the last word
                    else if (total >= LIMIT) { wrong = context.getString(R.string.too_long); break; }
                    final short[] pcm = new short[FRAME];
                    final int n = mic.read(pcm, 0, FRAME);
                    if (n <= 0) throw new IllegalStateException("read " + n);
                    total += n;
                    double sum = 0;
                    for (int i = 0; i < n; i++) { sum += pcm[i] * (double) pcm[i]; peak = Math.max(peak, Math.abs(pcm[i])); }
                    final float loud = (float) Math.min(1, Math.sqrt(sum / n) / 3500);
                    main.post(new Runnable() { @Override public void run() { if (!cancelled) listener.level(loud); } });
                    later(new Runnable() { @Override public void run() { push(pcm, n); } });
                }
            } catch (RuntimeException e) {
                wrong = context.getString(R.string.mic_busy);
                if (total == 0) fail(wrong, "", e); else Log.w(TAG, wrong, e);   // what was heard until then is not lost: see end
            } finally {
                if (mic != null) mic.release();
                if (held) Mic.release(context);
            }
            final boolean mute = peak == 0;
            final String why = wrong;
            later(new Runnable() { @Override public void run() { end(mute, why); } });
        }

        // ---- recognition thread ----

        private void open() {
            if (cancelled) return;
            try {
                if (active != null) active.close();
                speech = new Speech(models, lang, words);
                active = this;
            } catch (Exception e) { broken = true; fail(context.getString(R.string.model_failed, e.getMessage()), "", e);
            } catch (LinkageError e) { broken = true; fail(context.getString(R.string.engine_failed, e.getMessage()), "", e); }
        }

        private void push(short[] pcm, int n) {
            if (cancelled || broken || speech == null) return;
            try { if (speech.push(pcm, n)) heard(); }
            catch (Exception e) { broken = true; fail(context.getString(R.string.speech_failed, e.getMessage()), speech.all(), e); }
        }

        private void heard() {
            final String s = speech.all();
            final int fresh = speech.fresh();
            main.post(new Runnable() { @Override public void run() { if (!cancelled) listener.heard(s, fresh); } });
        }

        private void close() {
            if (speech != null) speech.close();
            speech = null;
            if (active == this) active = null;
        }

        /** `why`: the microphone stopped before the user did. */
        private void end(final boolean mute, final String why) {
            String all = "";
            if (speech != null) {
                try { if (!cancelled && !broken) { speech.finish(); all = speech.all(); } }
                catch (Exception e) { broken = true; fail(context.getString(R.string.speech_failed, e.getMessage()), speech.all(), e); }
                close();
            }
            main.removeCallbacks(unload);
            main.postDelayed(unload, KEEP_LOADED);
            if (broken) return;
            final String s = all;
            main.post(new Runnable() { @Override public void run() { if (!cancelled) { cancelled = true; if (why == null) listener.done(s, mute); else listener.failed(why, s); } } });
        }
    }

    Take start(String lang, String words, Listener l) {
        main.removeCallbacks(unload);
        main.postDelayed(unload, KEEP_LOADED);
        final Take t = new Take(lang, words, l);
        later(new Runnable() { @Override public void run() { t.open(); } });
        new Thread(new Runnable() { @Override public void run() { t.record(); } }, "microphone").start();
        return t;
    }

    /** Loads ahead of the first dictation. */
    void warm(final String lang) {
        if (lang.isEmpty()) return;   // none was downloaded yet
        main.removeCallbacks(unload);
        main.postDelayed(unload, KEEP_LOADED);
        later(new Runnable() {
            @Override public void run() {
                if (active != null) return;
                try { models.model(Lang.engine(Lang.split(lang).get(0), lang)); if (Lang.detect(lang)) models.detector(); } catch (Exception e) { Log.w(TAG, "warm", e); } catch (LinkageError e) { Log.w(TAG, "warm", e); }
            }
        });
    }

    void destroy() {
        main.removeCallbacks(unload);
        later(new Runnable() { @Override public void run() { drop(); } });
        asr.shutdown();
    }

    private void drop() {
        if (active != null) active.close();
        for (long m : loaded.values()) Native.unload(m);
        loaded.clear();
        if (detector != 0) Native.freeDetector(detector);
        detector = 0;
    }

    private final Speech.Models models = new Speech.Models() {
        @Override public long model(String engineCode) throws IOException {
            String pack = Lang.pack(engineCode);
            Long m = loaded.get(pack);
            if (m == null) {
                unpack();
                if (!file(pack).exists()) throw new IOException(context.getString(R.string.file_missing, context.getString(Lang.name(engineCode))));
                if (loaded.size() >= AT_ONCE) { Map.Entry<String, Long> old = loaded.entrySet().iterator().next(); Native.unload(old.getValue()); loaded.remove(old.getKey()); }
                m = Native.load(file(pack).getPath(), file("vad").getPath(), threads());
                loaded.put(pack, m);
            }
            return m;
        }
        @Override public long detector() throws IOException {
            if (detector == 0) {
                unpack();
                detector = Native.detector(read("lid"), read("vad"), threads());
            }
            return detector;
        }
    };

    private static int threads() { return Math.max(1, Math.min(4, Runtime.getRuntime().availableProcessors() / 2)); }

    private void unpack() throws IOException {
        if (prefs.unpacked() == MODELS_VERSION) return;
        for (String f : Inside.LANGUAGES ? new String[] {"he", "en", "vad", "lid"} : new String[] {"vad", "lid"}) unpack(f);
        prefs.unpacked(MODELS_VERSION);
    }

    private byte[] read(String name) throws IOException {
        byte[] b = new byte[(int) file(name).length()];
        DataInputStream in = new DataInputStream(new FileInputStream(file(name)));
        try { in.readFully(b); } finally { in.close(); }
        return b;
    }

    private File file(String name) { return new File(context.getFilesDir(), name + ".model"); }

    private void unpack(String name) throws IOException {
        File part = new File(context.getFilesDir(), name + ".part");
        InputStream in = new GZIPInputStream(context.getAssets().open(name + ".bin"), 1 << 16);
        try {
            OutputStream out = new FileOutputStream(part);
            try { byte[] b = new byte[1 << 16]; for (int n; (n = in.read(b)) > 0;) out.write(b, 0, n); } finally { out.close(); }
        } finally { in.close(); }
        if (!part.renameTo(file(name))) throw new IOException("no room for the model");
    }
}
