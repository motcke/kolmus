package il.kolmus;

/** jni/kolmus.c. Every call comes from the engine's one recognition thread. */
final class Native {
    static { System.loadLibrary("kolmus"); }
    private Native() {}

    static native long load(String asrPath, String vadPath, int threads);
    static native void unload(long model);
    /** context: NUL-terminated UTF-8, or null. */
    static native long open(long model, String lang, byte[] context);
    /** Mono 16 kHz audio, up to 1600 samples a call. Returns what changed, as a UTF-8 JSON array of events. */
    static native byte[] push(long take, short[] pcm, int n);
    static native byte[] finish(long take);
    static native void close(long take);
}
