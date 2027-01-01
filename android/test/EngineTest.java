package dev.mordechai.kolmus;
import java.nio.*; import java.nio.file.*; import java.util.concurrent.*;
/** The real Engine.java with a tape in place of the microphone (5 times faster than life). */
public class EngineTest {
    static class L implements Engine.Listener { final String n; final CompletableFuture<String> f = new CompletableFuture<>(); int levels, after; L(String n) { this.n = n; }
        String mic = ""; public void waiting(String m) { if (f.isDone()) after++; mic += "waiting for " + m + ", "; } public void recording(String missing) { if (f.isDone()) after++; mic += missing == null ? "recording" : "recording without " + missing; }
        public void level(float v) { if (f.isDone()) after++; levels++; } public void heard(String s, int fresh) { if (f.isDone()) after++; if (show) System.out.println("   " + Text.polish(s.substring(0, s.length() - fresh) + "[" + s.substring(s.length() - fresh) + "]", "", true, true)); } boolean show;
        public void done(String t, boolean mute) { if (!f.complete("done mute=" + mute + " " + t)) after++; } public void failed(String w, String t) { if (!f.complete("failed " + w + " " + t)) after++; } }
    static short[] tape(String f) throws Exception { ShortBuffer s = ByteBuffer.wrap(Files.readAllBytes(Paths.get("build/host/" + f + ".pcm"))).order(ByteOrder.LITTLE_ENDIAN).asShortBuffer(); short[] a = new short[s.remaining()]; s.get(a); return a; }
    static void show(L l) throws Exception { System.out.println(l.n + ": " + l.f.get(60, TimeUnit.SECONDS) + (l.after > 0 ? "  !! called after the end" : "")); }
    static void never(L l) throws Exception { Thread.sleep(700); System.out.println(l.n + ": " + (l.f.isDone() ? "!! was called" : "silent, as it should be")); }
    public static void main(String[] x) throws Exception {
        android.content.Context.dir = Files.createTempDirectory("k").toFile();
        Engine e = new Engine(new android.content.Context(), new Prefs());
        android.media.AudioRecord.tape = tape("saspeech-375");
        L a = new L("first, before the model is unpacked"); Engine.Take t = e.start("he,en", "", a); Thread.sleep(1300); t.finish(); show(a);
        android.media.AudioRecord.tape = tape("hebrew_speech_kan-383");
        a = new L("with dictionary"); t = e.start("he,en", "כרישים", a); Thread.sleep(900); t.finish(); show(a);
        a = new L("cancelled"); t = e.start("he,en", "", a); Thread.sleep(300); t.cancel(); L b = new L("started right after"); Engine.Take u = e.start("he,en", "", b); Thread.sleep(900); u.finish(); show(b); never(a);
        a = new L("cancelled, then other language"); t = e.start("he,en", "", a); Thread.sleep(200); t.cancel(); e.warm("en"); b = new L("english model"); u = e.start("en", "", b); Thread.sleep(900); u.finish(); show(b); never(a);
        android.media.AudioRecord.tape = tape("mix1"); a = new L("Hebrew, English, Hebrew"); t = e.start("he,en", "", a); Thread.sleep(4700); t.finish(); long t0 = System.nanoTime(); show(a); System.out.printf("   ready %.2fs after stop%n", (System.nanoTime() - t0) / 1e9);
        android.media.AudioRecord.frame = 50; a = new L("at the speed of life"); t = e.start("he,en", "", a); Thread.sleep(21800); t.finish(); t0 = System.nanoTime(); show(a); System.out.printf("   ready %.2fs after stop%n", (System.nanoTime() - t0) / 1e9); android.media.AudioRecord.frame = 10;
        android.media.AudioRecord.tape = tape("saspeech-375"); a = new L("Hebrew only"); t = e.start("he", "", a); Thread.sleep(1300); t.finish(); show(a);
        android.media.AudioRecord.tape = tape("jfk"); a = new L("English only"); t = e.start("en", "", a); Thread.sleep(2400); t.finish(); show(a);
        for (String c : new String[] {"he,en,ru,uk", "uk,en,he,ru"}) for (String f : new String[] {"ru", "rujfk", "mix3", "ivrit_ai_eval_whatsapp-39", "ivrit_ai_eval_whatsapp-7"}) {
            android.media.AudioRecord.frame = 25; android.media.AudioRecord.tape = tape(f); a = new L(c + " / " + f); t = e.start(c, "", a); Thread.sleep(android.media.AudioRecord.tape.length / 800 * 26 + 200); t.finish(); show(a);
        }
        android.media.AudioRecord.frame = 10;
        android.media.AudioRecord.tape = tape("hebrew_speech_kan-383");
        for (int i = 0; i < 25; i++) { t = e.start(i % 2 == 0 ? "he" : "en", "", new L("rapid")); Thread.sleep(i * 4); t.cancel(); }
        a = new L("after 25 rapid cancels"); t = e.start("he,en", "", a); Thread.sleep(900); t.finish(); show(a);
        a = new L("tap at once"); t = e.start("he,en", "", a); t.finish(); show(a);
        android.media.AudioRecord.tape = new short[0]; a = new L("muted microphone"); t = e.start("he,en", "", a); Thread.sleep(300); t.finish(); show(a);
        android.media.AudioRecord.busy = true; a = new L("microphone taken"); t = e.start("he,en", "", a); show(a); android.media.AudioRecord.busy = false;
        android.media.AudioRecord.tape = tape("saspeech-375"); android.media.AudioRecord.breaks = 90; a = new L("microphone unplugged midway"); t = e.start("he", "", a); show(a); android.media.AudioRecord.breaks = Integer.MAX_VALUE;
        if (!a.f.get().matches("(?s)failed \\S+ .*\\p{InHebrew}{2,}.*")) { System.out.println("BAD what was heard before the microphone broke is lost: " + a.f.get()); System.exit(1); }
        android.media.AudioRecord.tape = tape("ivrit_ai_eval_whatsapp-7"); a = new L("service stopped midway"); t = e.start("he,en", "", a); Thread.sleep(500); t.cancel(); e.destroy(); never(a);
        System.out.println("END"); System.exit(0);
    }
}
