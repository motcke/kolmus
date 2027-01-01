package dev.mordechai.kolmus;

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

    static native long detector(byte[] model, byte[] vad, int threads);
    static native void freeDetector(long detector);
    /**
     * Which of the candidates ("he,ru") is spoken. Returns {seconds of speech, probability}; its code goes to lang, up
     * to a 0. With less than `least` seconds of speech it does not decide: the probability is 0.
     */
    static native float[] detect(long detector, short[] pcm, int n, String candidates, float least, byte[] lang);
}
