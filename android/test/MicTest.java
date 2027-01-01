package dev.mordechai.kolmus;
import android.media.*; import java.util.*;
/** The list of microphones and a Bluetooth headset, with a phone that is not there. -Dsdk=30: the way of Android 11. And the real Engine, up to where the sound comes. */
public class MicTest {
    static int bad = 0; static final android.content.Context C = new android.content.Context(); static final boolean OLD = android.os.Build.VERSION.SDK_INT < 31;
    static void eq(Object a, Object b) { if (!a.equals(b)) { bad++; System.out.println("BAD " + a + "\n not " + b); } }
    static String ids() { StringBuilder b = new StringBuilder(); for (Mic m : Mic.list(C)) b.append(m.id).append(' '); return b.toString().trim(); }
    static Mic.Enough after(long ms) { final long t = System.nanoTime() + ms * 1000000; return () -> System.nanoTime() > t; }
    static String asked() { String s = String.join(", ", AudioManager.asked); AudioManager.asked.clear(); return s; }

    /** What the bubble is told when a dictation begins, and which device it is asked to record from. */
    static String begin(String chosen) throws Exception {
        Prefs.mic = chosen; AudioRecord.from = null; AudioRecord.tape = new short[0];
        EngineTest.L l = new EngineTest.L(chosen);
        Engine e = new Engine(C, new Prefs()); e.destroy();   // so that nothing looks for a model
        Engine.Take t = e.start("", "", l);
        for (int i = 0; i < 600 && !l.mic.contains("recording") && !l.f.isDone(); i++) Thread.sleep(10);
        t.cancel(); Thread.sleep(150);
        return l.mic + (AudioRecord.from == null ? "" : ", type " + AudioRecord.from.getType());
    }

    public static void main(String[] x) throws Exception {
        android.content.Context.dir = java.nio.file.Files.createTempDirectory("k").toFile();
        AudioDeviceInfo in = new AudioDeviceInfo(7, "Galaxy Buds2");
        AudioManager.inputs.addAll(Arrays.asList(new AudioDeviceInfo(15, "SM-S931B"), new AudioDeviceInfo(15, "SM-S931B"), new AudioDeviceInfo(18, "SM-S931B"), new AudioDeviceInfo(3, "SM-S931B"),
                new AudioDeviceInfo(22, "USB-Audio - Rode"), new AudioDeviceInfo(11, "SM-S931B"), in, new AudioDeviceInfo(26, "Galaxy Buds2"), new AudioDeviceInfo(25, "SM-S931B")));
        eq(ids(), "phone wired usb:USB-Audio - Rode usb: bluetooth:Galaxy Buds2");   // two inside are one; no call, no sound of other apps
        eq(Mic.name(C, ""), "Default"); eq(Mic.name(C, "phone"), "The phone’s own"); eq(Mic.name(C, "usb:"), "USB"); eq(Mic.name(C, "bluetooth:"), "Bluetooth");
        eq(Mic.name(C, "bluetooth:A:B"), "\u2068A:B\u2069");

        AudioManager.ways.add(new AudioDeviceInfo(7, "Galaxy Buds2"));
        if (!OLD) AudioManager.ways.add(0, new AudioDeviceInfo(2, "SM-S931B"));
        Mic buds = Mic.find(Mic.list(C), "bluetooth:Galaxy Buds2");
        String set = OLD ? "start" : "set Galaxy Buds2", clear = OLD ? "stop" : "clear";
        AudioManager.slow = 300;
        long t = System.nanoTime();
        eq(buds.hold(C, () -> false), true); eq((System.nanoTime() - t) / 1000000 >= 300, true); eq(asked(), set);
        eq(buds.hold(C, () -> false), true); Mic.release(C); eq(asked(), set); Mic.release(C); eq(asked(), clear);   // the next dictation began before the last one closed
        eq(buds.hold(C, after(50)), false); eq(asked(), set + ", " + clear);   // let go while it was opening
        AudioManager.never = true; t = System.nanoTime();
        eq(buds.hold(C, () -> false), false); eq((System.nanoTime() - t) / 1000000000, 4L); eq(asked(), set + ", " + clear);
        AudioManager.never = false;
        if (!OLD) { AudioManager.refuses = true; eq(buds.hold(C, () -> false), false); eq(asked(), clear); AudioManager.refuses = false; }

        eq(begin(""), "recording");
        eq(begin("phone"), "recording, type 15");
        eq(begin("usb:USB-Audio - Rode"), "recording, type 22");
        eq(begin("usb:Gone"), "recording without \u2068Gone\u2069"); eq(asked(), "");
        eq(begin("bluetooth:Galaxy Buds2"), "waiting for \u2068Galaxy Buds2\u2069, recording, type 7"); eq(asked(), set + ", " + clear);
        AudioManager.never = true;
        eq(begin("bluetooth:Galaxy Buds2"), "waiting for \u2068Galaxy Buds2\u2069, recording without \u2068Galaxy Buds2\u2069"); eq(asked(), set + ", " + clear);
        System.out.println(bad == 0 ? "MICROPHONES GOOD, Android " + android.os.Build.VERSION.SDK_INT : bad + " BAD");
        System.exit(bad == 0 ? 0 : 1);
    }
}
