package dev.mordechai.kolmus;
import com.google.android.gms.tasks.*; import com.google.android.play.core.assetpacks.*; import com.google.android.play.core.assetpacks.model.*;
import java.io.*; import java.lang.reflect.*; import java.nio.file.*; import java.util.*; import java.util.zip.GZIPOutputStream;
/** A language from Google Play: what the app does with each answer of the store. */
public class PlayTest {
    static int bad = 0;
    static void eq(Object got, Object want) { if (!got.equals(want)) { bad++; System.out.println("BAD " + got + " want " + want + "  " + new Throwable().getStackTrace()[1]); } }

    static AssetPackState state(final int status, final long got, final int error) {
        return new AssetPackState() {
            @Override public int errorCode() { return error; } @Override public int status() { return status; } @Override public int transferProgressPercentage() { return 0; }
            @Override public int updateAvailability() { return 0; } @Override public long bytesDownloaded() { return got; } @Override public long totalBytesToDownload() { return 1000; }
            @Override public String availableVersionTag() { return ""; } @Override public String installedVersionTag() { return ""; } @Override public String name() { return "lang_xx_yy"; }
        };
    }
    /** The store: goes through the states, a moment each, and puts the file in its place at COMPLETED. */
    static final class Store implements InvocationHandler {
        final List<String> asked = Collections.synchronizedList(new ArrayList<String>());
        final AssetPackState[] way; final byte[] file; final int refuses; AssetPackStateUpdateListener listener; volatile boolean here, stop;
        Store(byte[] file, int refuses, AssetPackState... way) { this.file = file; this.refuses = refuses; this.way = way; }
        final File at = new File(dir, "../store-" + dir.getName());
        AssetPackManager manager() { return (AssetPackManager) Proxy.newProxyInstance(PlayTest.class.getClassLoader(), new Class<?>[] { AssetPackManager.class }, this); }
        @Override public Object invoke(Object p, Method m, Object[] a) throws Throwable {
            String n = m.getName();
            if (!n.equals("getPackLocation")) asked.add(n + (a != null && (a[0] instanceof List || a[0] instanceof String) ? " " + a[0] : ""));
            if (n.equals("registerListener")) listener = (AssetPackStateUpdateListener) a[0];
            if (n.equals("unregisterListener")) listener = null;
            if (n.equals("cancel")) stop = true;
            if (n.equals("removePack")) { here = false; return Tasks.forResult(null); }
            if (n.equals("getPackLocation")) return !here ? null : new AssetPackLocation() {
                @Override public int packStorageMethod() { return 0; } @Override public String path() { return at.getPath(); } @Override public String assetsPath() { return at.getPath(); }
            };
            if (n.equals("fetch")) {
                if (refuses != 0) { Constructor<AssetPackException> c = AssetPackException.class.getDeclaredConstructor(int.class); c.setAccessible(true); return Tasks.forException(c.newInstance(refuses)); }
                new Thread(() -> { for (AssetPackState s : way) { try { Thread.sleep(30); } catch (InterruptedException e) {} if (stop) return;
                    if (s.status() == AssetPackStatus.COMPLETED) put();
                    AssetPackStateUpdateListener l = listener; if (l != null) l.onStateUpdate(s); } }).start();
                return Tasks.forResult(new AssetPackStates() { @Override public long totalBytes() { return 1000; } @Override public Map<String, AssetPackState> packStates() { return Collections.singletonMap("lang_xx_yy", state(AssetPackStatus.PENDING, 0, 0)); } });
            }
            return null;
        }
        void put() { try { Files.createDirectories(at.toPath().resolve("languages")); Files.write(at.toPath().resolve("languages/xx-yy.bin"), file); here = true; } catch (IOException e) { throw new RuntimeException(e); } }
    }

    static File dir; static Pack pack;
    static String run(Download d) {
        String s;
        try { s = d.run() ? "good" : "cancelled"; } catch (Download.Problem e) { try { s = new Texts("").get(e.says, e.with); } catch (Exception x) { throw new RuntimeException(x); } }
        String[] left = dir.list(); Arrays.sort(left);
        return s + " " + Arrays.toString(left);
    }
    static PlayDownload get(Store s) { return new PlayDownload(s.manager(), pack, "xx", dir); }

    public static void main(String[] x) throws Exception {
        byte[] model = new byte[700000]; new Random(1).nextBytes(model); ByteArrayOutputStream z = new ByteArrayOutputStream(); try (OutputStream o = new GZIPOutputStream(z)) { o.write(model); } byte[] file = z.toByteArray();
        dir = Files.createTempDirectory("play").toFile(); pack = new Pack("xx-yy", file.length, model.length, PackTest.sha(file), "xx", 1, "X", "yy", 2, "Y");
        final String FETCH = "[registerListener, fetch [lang_xx_yy], unregisterListener", GOOD = "good [xx-yy.model]";
        AssetPackState half = state(AssetPackStatus.DOWNLOADING, 500, 0), moving = state(AssetPackStatus.TRANSFERRING, 1000, 0), done = state(AssetPackStatus.COMPLETED, 1000, 0), wifi = state(AssetPackStatus.WAITING_FOR_WIFI, 500, 0);

        Store s = new Store(file, 0, half, moving, done); Download d = get(s);
        Files.write(pack.part(dir).toPath(), new byte[5000]);   // left by the version from GitHub
        eq(run(d), GOOD); eq(d.got, (long) file.length); eq(Arrays.equals(Files.readAllBytes(pack.model(dir).toPath()), model), true);
        eq("" + s.asked, FETCH + ", removePack lang_xx_yy]"); eq(s.here, false);   // once unpacked, not twice on the phone
        s = new Store(file, 0); eq(run(get(s)), GOOD); eq("" + s.asked, "[removePack lang_xx_yy]"); pack.delete(dir, new ArrayList<String>());

        s = new Store(file, 0); s.put(); eq(run(get(s)), GOOD); eq(s.asked.contains("fetch [lang_xx_yy]"), false); pack.delete(dir, new ArrayList<String>());   // it came after the app was closed
        s = new Store(file, 0, half, wifi, half, done); eq(run(get(s)), GOOD); pack.delete(dir, new ArrayList<String>());
        byte[] other = file.clone(); other[other.length - 9]++;
        s = new Store(other, 0, done); eq(run(get(s)), "The file arrived damaged, and was deleted. Try again. []"); eq(s.here, false);

        final String OFF = "There is no internet connection, or it is blocked. []", ONLY = "Languages can be downloaded only when Kolmus was installed from Google Play (%s). []", FAILED = "Google Play did not bring the file. Try again in a while (%s). []";
        eq(run(get(new Store(file, 0, half, state(AssetPackStatus.FAILED, 500, AssetPackErrorCode.NETWORK_ERROR)))), OFF); eq(run(get(new Store(file, AssetPackErrorCode.NETWORK_ERROR))), OFF);
        for (int e : new int[] { -1, -5, -13, -15 }) eq(run(get(new Store(file, e))), String.format(ONLY, e));
        for (int e : new int[] { -2, -3, -7, -100 }) eq(run(get(new Store(file, 0, state(AssetPackStatus.FAILED, 0, e)))), String.format(FAILED, e));
        eq(run(get(new Store(file, 0, half, state(AssetPackStatus.CANCELED, 500, 0)))), "cancelled []");   // in the store's notification
        eq(run(new PlayDownload(new Store(file, 0).manager(), pack, "xx", dir) { @Override long room() { return 1000000; } }).startsWith("There is not enough room on the phone. Another "), true);

        // it waits for Wi-Fi as long as it takes, and the user can give up
        s = new Store(file, 0, half, wifi); final PlayDownload w = get(s); String[] came = new String[1]; Thread t = new Thread(() -> came[0] = run(w)); t.start();
        for (int i = 0; i < 300 && !w.waiting; i++) Thread.sleep(10);
        eq(w.waiting, true); eq(w.got, (long) (file.length * .5)); w.cancel(); t.join(3000); eq("" + came[0], "cancelled []"); eq(s.asked.contains("cancel [lang_xx_yy]"), true); eq(w.waiting, false);

        // what packs.py puts in the App Bundle is what is asked for here
        Set<String> names = new HashSet<>(); for (Pack p : Pack.all()) eq(names.add(PlayDownload.name(p)) && PlayDownload.name(p).matches("[a-zA-Z][a-zA-Z0-9_]*"), true);
        eq(names.contains("lang_he") && names.contains("lang_en") && names.size() == 37, true);
        // no language is inside: all of them are downloaded, and there may be none
        List<String> none = new ArrayList<>(), two = Lang.split("he,fr");
        eq(Lang.order("", none), none); eq(Lang.circle(none, none), Arrays.asList("")); eq(Lang.split(""), none); eq(Lang.order("", two), two); eq(Lang.order("en,fr", two), Lang.split("fr,he"));
        eq(Pack.of("he").file + Pack.of("en").file + Pack.of("uk").file + Lang.pack(Lang.engine("he", "he")) + Lang.pack(Lang.engine("en", "he,en")) + Lang.pack(Lang.engine("ru", "ru,en")), "heenenhehe" + "en");
        eq(Lang.name("he") == R.string.lang_he && Lang.brief("he,en", "All").equals("עב/EN"), true);
        eq(Pack.size(Lang.split("he,en")), 37799563L + 33400935); eq(Pack.size(Lang.split("en,ru,uk")), 33400935L); eq(Pack.size(none), 0L);
        System.out.println(bad == 0 ? "PLAY GOOD" : bad + " BAD");
        System.exit(bad > 0 ? 1 : 0);
    }
}
