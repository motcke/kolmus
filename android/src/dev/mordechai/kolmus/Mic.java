package dev.mordechai.kolmus;

import android.content.Context;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.os.Build;
import android.util.Log;
import java.util.ArrayList;
import java.util.List;

/** A microphone that is connected to the phone, and how to record from it. */
final class Mic {
    // types that are newer than the jar
    private static final int USB_HEADSET = 22, BLE_HEADSET = 26;
    private static final int PATIENCE = 4000;   // ms, for a Bluetooth headset to open its microphone

    /** What is kept in the settings: the kind, and for what has a name also the name. The numbers that Android gives change with every connection. */
    final String id;
    final AudioDeviceInfo device;
    private Mic(String id, AudioDeviceInfo d) { this.id = id; device = d; }

    private static String id(AudioDeviceInfo d) {
        switch (d.getType()) {
            case AudioDeviceInfo.TYPE_BUILTIN_MIC: return "phone";   // some phones have two, and choose between them better than the user
            case AudioDeviceInfo.TYPE_WIRED_HEADSET: return "wired";
            case AudioDeviceInfo.TYPE_USB_DEVICE: case AudioDeviceInfo.TYPE_USB_ACCESSORY: case USB_HEADSET: return "usb:" + product(d);
            case AudioDeviceInfo.TYPE_BLUETOOTH_SCO: case BLE_HEADSET: return "bluetooth:" + product(d);
            default: return null;   // the radio, a call, another app's sound
        }
    }
    /** "" when Android has nothing better than the phone's own name. */
    private static String product(AudioDeviceInfo d) {
        CharSequence n = d.getProductName();
        return n == null || n.toString().equals(Build.MODEL) ? "" : n.toString().trim();
    }

    /** How to call it, also when it is not connected any more. "": no one was chosen. */
    static String name(Context c, String id) {
        if (id.isEmpty()) return c.getString(R.string.mic_system);
        if (id.equals("phone")) return c.getString(R.string.mic_phone);
        if (id.equals("wired")) return c.getString(R.string.mic_wired);
        String n = id.substring(id.indexOf(':') + 1);
        // isolated, as the name may run in the other direction
        return n.isEmpty() ? id.startsWith("usb") ? "USB" : "Bluetooth" : "\u2068" + n + "\u2069";
    }

    private static AudioManager manager(Context c) { return (AudioManager) c.getSystemService(Context.AUDIO_SERVICE); }

    static List<Mic> list(Context c) {
        List<Mic> l = new ArrayList<Mic>();
        for (AudioDeviceInfo d : manager(c).getDevices(AudioManager.GET_DEVICES_INPUTS)) {
            String id = id(d);
            if (id != null && find(l, id) == null) l.add(new Mic(id, d));
        }
        return l;
    }
    /** null: it is not connected. */
    static Mic find(List<Mic> l, String id) {
        for (Mic m : l) if (m.id.equals(id)) return m;
        return null;
    }

    // ---------- Bluetooth: the headset opens its microphone only when asked, and then plays no music ----------

    boolean bluetooth() { return id.startsWith("bluetooth"); }

    private static int held;   // a dictation may begin while the one before it still closes

    /** Waits until its microphone is open. False: it did not open, or `enough` says to stop waiting. After true, release(). */
    boolean hold(Context c, Enough enough) {
        AudioManager a = manager(c);
        synchronized (Mic.class) { held++; }
        boolean open = false;
        try {
            AudioDeviceInfo to = null;
            if (Build.VERSION.SDK_INT >= 31) {
                for (Object o : (List<?>) call(a, "getAvailableCommunicationDevices")) if (id.equals(id((AudioDeviceInfo) o))) { to = (AudioDeviceInfo) o; break; }
                if (to == null || !(Boolean) AudioManager.class.getMethod("setCommunicationDevice", AudioDeviceInfo.class).invoke(a, to)) return false;
            } else a.startBluetoothSco();
            for (long until = System.nanoTime() + PATIENCE * 1000000L; !(open = open(a, to)) && !enough.now() && System.nanoTime() < until;) Thread.sleep(30);
        } catch (Exception e) { Log.w("Kolmus", "bluetooth", e);
        } finally { if (!open) release(c); }
        return open;
    }
    private static boolean open(AudioManager a, AudioDeviceInfo to) throws Exception {
        if (to == null) return a.isBluetoothScoOn();
        AudioDeviceInfo now = (AudioDeviceInfo) call(a, "getCommunicationDevice");
        return now != null && now.getId() == to.getId();
    }
    static void release(Context c) {
        synchronized (Mic.class) {
            if (--held > 0) return;
            AudioManager a = manager(c);
            try { if (Build.VERSION.SDK_INT >= 31) call(a, "clearCommunicationDevice"); else a.stopBluetoothSco(); }
            catch (Exception e) { Log.w("Kolmus", "bluetooth", e); }
        }
    }
    /** By name: newer than the jar. */
    private static Object call(AudioManager a, String method) throws Exception { return AudioManager.class.getMethod(method).invoke(a); }

    interface Enough { boolean now(); }
}
