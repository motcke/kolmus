package dev.mordechai.kolmus;
import com.sun.net.httpserver.*; import java.io.*; import java.net.*; import java.nio.file.*; import java.security.MessageDigest; import java.util.*; import java.util.zip.GZIPOutputStream;
/** Downloading a language, from a server on this computer that does what servers and networks do. */
public class PackTest {
    static int bad = 0;
    static void eq(Object got, Object want) { if (!got.equals(want)) { bad++; System.out.println("BAD " + got + " want " + want + "  " + new Throwable().getStackTrace()[1]); } }
    static String sha(byte[] b) throws Exception { StringBuilder s = new StringBuilder(); for (byte x : MessageDigest.getInstance("SHA-256").digest(b)) s.append(String.format("%02x", x & 255)); return s.toString(); }

    static byte[] model = new byte[700000], file;
    static String way, way2; static List<String> asked = new ArrayList<>();
    static void answer(HttpExchange e) throws IOException {
        String range = e.getRequestHeaders().getFirst("Range");
        asked.add(e.getRequestURI() + (range == null ? "" : " " + range));
        String way = e.getRequestURI().getPath().startsWith("/n/") ? way2 : PackTest.way;
        int from = range == null || way.equals("no ranges") ? 0 : Integer.parseInt(range.replaceAll("\\D", ""));
        byte[] b = file.clone();
        if (way.equals("damaged")) b[b.length - 9]++;
        if (way.equals("gone")) { e.sendResponseHeaders(404, -1); e.close(); return; }
        if (way.equals("does not fit")) { e.sendResponseHeaders(416, -1); e.close(); return; }
        if (way.equals("a page")) { e.sendResponseHeaders(200, 5); e.getResponseBody().write("<html".getBytes()); e.close(); return; }
        if (way.equals("endless")) { e.sendResponseHeaders(200, 0); try { for (;;) e.getResponseBody().write(b); } finally { e.close(); } }
        if (from > 0) e.getResponseHeaders().set("Content-Range", "bytes " + from + "-" + (b.length - 1) + "/" + b.length);
        e.sendResponseHeaders(from > 0 ? 206 : 200, b.length - from);
        OutputStream out = e.getResponseBody();
        int to = way.equals("cut") ? from + (b.length - from) / 2 : b.length;
        for (int at = from; at < to; at += 10000) { out.write(b, at, Math.min(10000, to - at)); out.flush(); if (way.equals("slow")) try { Thread.sleep(50); } catch (InterruptedException x) {} }
        e.close();
    }

    static File dir; static Pack pack; static String url;
    static Download get(String w) { way = w; asked.clear(); return new Download(pack, "xx", new String[] { url }, dir); }
    /** Two places: what the first does, and what the second. */
    static Download get(String first, String second) { way = first; way2 = second; asked.clear(); return new Download(pack, "xx", new String[] { url, url.replace("/m/", "/n/") }, dir); }
    /** What came of it, and which files are left. */
    static String run(Download d) {
        String s;
        try { s = d.run() ? "good" : "cancelled"; } catch (Download.Problem e) { s = new Texts("").get(e.says, e.with); }
        String[] left = dir.list(); Arrays.sort(left);
        return s + " " + Arrays.toString(left);
    }
    static void clean() { for (File f : dir.listFiles()) f.delete(); }

    public static void main(String[] x) throws Exception {
        catalog();
        new Random(1).nextBytes(model); ByteArrayOutputStream z = new ByteArrayOutputStream(); try (OutputStream o = new GZIPOutputStream(z)) { o.write(model); } file = z.toByteArray();
        HttpServer server = HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(), 0), 0);
        server.createContext("/", PackTest::answer); server.setExecutor(java.util.concurrent.Executors.newCachedThreadPool(r -> { Thread t = new Thread(r); t.setDaemon(true); return t; })); server.start();
        url = "http://127.0.0.1:" + server.getAddress().getPort() + "/m/"; dir = Files.createTempDirectory("packs").toFile();
        pack = new Pack("xx-yy", file.length, model.length, sha(file), "xx", 1, "X", "yy", 2, "Y");
        final String OK = "good [xx-yy.model]", CUT = "The connection was cut. What was downloaded is kept, and you can resume. [xx-yy.gz]", DAMAGED = "The file arrived damaged, and was deleted. Try again. []", OFF = "There is no internet connection, or it is blocked. []";

        Download d = get("good"); eq(run(d), OK); eq(d.got, (long) file.length); eq(asked, Arrays.asList("/m/xx-yy.tzf.gz"));
        eq(Arrays.equals(Files.readAllBytes(pack.model(dir).toPath()), model), true); eq(pack.ready(dir), true);
        eq(run(get("gone")), OK); eq(asked.size(), 0);   // it is here already
        pack.delete(dir, Arrays.asList("he", "yy")); eq(pack.ready(dir), true);   // its other language is in use
        pack.delete(dir, Arrays.asList("he")); eq(dir.list().length, 0);

        eq(run(get("cut")), CUT); long half = pack.part(dir).length(); eq(half > 300000 && half < 400000, true); eq(pack.ready(dir), false);
        eq(run(get("cut")), CUT); eq(asked, Arrays.asList("/m/xx-yy.tzf.gz bytes=" + half + "-")); eq(pack.part(dir).length() > half, true);
        eq(run(get("good")), OK); eq(Arrays.equals(Files.readAllBytes(pack.model(dir).toPath()), model), true); clean();
        run(get("cut")); eq(run(get("no ranges")), OK); eq(Arrays.equals(Files.readAllBytes(pack.model(dir).toPath()), model), true); clean();

        eq(run(get("damaged")), DAMAGED);
        Files.write(pack.part(dir).toPath(), new byte[5000]); eq(run(get("good")), DAMAGED); eq(run(get("good")), OK); clean();   // the kept part was bad: from the start
        eq(run(get("endless")), DAMAGED);
        Files.write(pack.part(dir).toPath(), new byte[file.length + 1]); eq(run(get("good")), DAMAGED);   // too long
        eq(run(get("gone")), "The file is not available right now, or is blocked on this network (404). []");
        run(get("cut")); eq(run(get("gone")), "The file is not available right now, or is blocked on this network (404). [xx-yy.gz]"); eq(run(get("does not fit")), "The file is not available right now, or is blocked on this network (416). []");
        eq(run(get("a page")), "Something else came in place of the file. It may be blocked on this network. []");
        run(get("cut")); eq(run(get("a page")), "Something else came in place of the file. It may be blocked on this network. [xx-yy.gz]"); eq(run(get("good")), OK); clean();

        final Download slow = get("slow"); Thread t = new Thread(() -> { try { while (slow.got < 50000) Thread.sleep(5); } catch (InterruptedException e) {} slow.cancel(); }); t.start();
        eq(run(slow), "cancelled []"); eq(slow.got < file.length, true); eq(run(get("good")), OK); clean();

        // from the second place, when the first does not help
        final String FIRST = "/m/xx-yy.tzf.gz", SECOND = "/n/xx-yy.tzf.gz";
        eq(run(get("good", "gone")), OK); eq(asked, Arrays.asList(FIRST)); clean();
        for (String no : new String[] { "gone", "a page", "damaged", "endless" }) { eq(run(get(no, "good")), OK); eq(asked, Arrays.asList(FIRST, SECOND)); eq(Arrays.equals(Files.readAllBytes(pack.model(dir).toPath()), model), true); clean(); }
        d = get("cut", "good"); eq(run(d), OK); eq(asked.size() == 2 && asked.get(1).startsWith(SECOND + " bytes=3"), true); eq(Arrays.equals(Files.readAllBytes(pack.model(dir).toPath()), model), true); eq(d.got, (long) file.length); clean();
        run(get("cut")); eq(run(get("does not fit", "good")), OK); eq(asked.get(1), SECOND); clean();
        eq(run(get("cut", "cut")), CUT); clean(); eq(run(get("damaged", "damaged")), DAMAGED); eq(run(get("gone", "gone")), "The file is not available right now, or is blocked on this network (404). []");
        d = new Download(pack, "xx", new String[] { "http://no-such-host.invalid/", url }, dir); way = "good"; eq(run(d), OK); clean();
        final Download two = get("slow", "good"); t = new Thread(() -> { try { while (two.got < 50000) Thread.sleep(5); } catch (InterruptedException e) {} two.cancel(); }); t.start();
        eq(run(two), "cancelled []"); eq(asked.size(), 1);

        way = "good"; asked.clear();
        d = new Download(pack, "xx", new String[] { url, url }, dir) { @Override long room() { return 1000000; } };
        eq(run(d), "There is not enough room on the phone. Another 21 MB have to be freed. []"); eq(asked.size(), 0);
        if (new File("/dev/full").exists()) {   // every write to it says that the disk is full
            Files.createSymbolicLink(pack.part(dir).toPath(), Paths.get("/dev/full")); eq(run(get("good")), "Writing to the phone failed. There may not be enough room. [xx-yy.gz]"); clean();
            Files.createSymbolicLink(dir.toPath().resolve("xx-yy.part"), Paths.get("/dev/full")); eq(run(get("good")), "Writing to the phone failed. There may not be enough room. [xx-yy.gz]"); eq(run(get("gone")), OK); clean();
        }
        server.stop(0);
        eq(run(get("good")), OFF);
        d = new Download(pack, "xx", new String[] { "http://no-such-host.invalid/" }, dir); eq(run(d), OFF);
        clean(); dir.delete();
        System.out.println(bad == 0 ? "PACKS GOOD" : bad + " BAD");
        System.exit(bad > 0 ? 1 : 0);
    }

    static void catalog() throws Exception {
        Set<Integer> names = new HashSet<>(); Set<String> codes = new HashSet<>(Arrays.asList(Lang.ALL)), files = new HashSet<>(Arrays.asList("he", "en", "vad", "lid"));
        for (Pack p : Pack.ALL) {
            eq(files.add(p.file) && p.sha256.matches("[0-9a-f]{64}") && p.size > 25000000 && p.size < 45000000 && p.unpacked > p.size, true);
            for (String c : p.codes) { eq(codes.add(c) && names.add(Lang.name(c)), true); eq(Lang.pack(Lang.engine(c, c + ",he,en")), p.file); eq(c.contains(",") || c.getBytes("UTF-8").length > 31, false); }
        }
        // the models are of the same commit as the engine
        eq(new String(Files.readAllBytes(Paths.get("../engine.sh")), "UTF-8").contains("COMMIT=" + Pack.COMMIT), true);
        // what .github/workflows/languages.yml copies is what the app asks for
        StringBuilder sums = new StringBuilder(); for (Pack p : Pack.ALL) sums.append(p.sha256 + "  " + p.file + ".tzf.gz\n");
        eq(new String(Files.readAllBytes(Paths.get("../.github/languages.sha256")), "UTF-8"), sums.toString());
        eq(new String(Files.readAllBytes(Paths.get("../.github/workflows/languages.yml")), "UTF-8").contains("COMMIT: " + Pack.COMMIT), true);
        List<String> none = new ArrayList<>(), two = Lang.split("fr,sr_latn");
        // the phone's languages, and what is offered by them
        for (String[] s : new String[][] { {"iw", "", "IL", "he"}, {"he", "", "", "he"}, {"in", "", "ID", "id"}, {"nb", "", "NO", "no-Bokmål"}, {"nn", "", "NO", "no-Nynorsk"}, {"sr", "", "RS", "sr"}, {"sr", "Latn", "RS", "sr_latn"}, {"zh", "", "CN", "zh-Hans"},
                {"zh", "", "TW", "zh-Hant"}, {"zh", "Hant", "HK", "zh-Hant"}, {"zh", "Hans", "HK", "zh-Hans"}, {"uz", "", "UZ", "uz-Latn"}, {"ckb", "", "IQ", "ku-Sorani"}, {"fr", "", "CA", "fr"}, {"uk", "", "UA", "uk"}, {"yue", "", "HK", "yue"} }) eq("" + Lang.of(s[0], s[1], s[2]), s[3]);
        eq("" + Lang.of("sw", "", "KE"), "null");
        eq(Lang.guess(Lang.split("fr")), Lang.split("fr")); eq(Lang.guess(Lang.split("he")), Lang.split("he,en")); eq(Lang.guess(Lang.split("he,fr")), Lang.split("he,en,fr")); eq(Lang.guess(Lang.split("en,he")), Lang.split("en,he")); eq(Lang.guess(none), none);
        eq(Lang.offer(Lang.split("fr"), false), Lang.split("fr,en")); eq(Lang.offer(Lang.split("en"), true), Lang.split("en,he")); eq(Lang.offer(none, false), Lang.split("en")); eq(Lang.offer(Lang.split("he"), true), Lang.split("he,en"));
        eq("" + Pack.of("he"), "null"); eq(Pack.all().size(), Pack.ALL.length); eq(Lang.order("", Lang.split("he,fr")), Lang.split("he,en,ru,uk,fr"));   // in this version they are inside, also for who comes from Google Play
        eq(Lang.order("", none), Arrays.asList(Lang.ALL)); eq(Lang.order("fr,uk,he", none), Lang.split("uk,he,en,ru")); eq(Lang.order("fr,uk,he", two), Lang.split("fr,uk,he,en,ru,sr_latn"));
        eq(Lang.brief("fr", "All") + Lang.brief("he,fr", "All") + Lang.brief("he,en,fr", "All"), "FRעב/FRAll"); Texts iw = new Texts("-iw"); eq(iw.get(Lang.name("fr")) + iw.get(Lang.name("he")) + iw.get(Lang.name("no-Bokmål")), "צרפתיתעבריתנורווגית (בוקמול)");
        eq("" + Lang.detect("fr") + Lang.detect("fr,de") + Lang.detect("he,en,fr"), "falsetruetrue"); eq(Lang.engine("he", "he,fr") + Lang.engine("en", "en,es"), "he-Hebren"); eq(Lang.pack("he-Hebr") + Lang.pack("uk"), "heen");
        eq(Text.polish("Um fünf Uhr, אהה, um.", "", true, true, "he,de"), "Um fünf Uhr, um."); eq(Text.polish("成立するのである。.", "", true, true, "ja"), "成立するのである。"); eq(Text.polish("Um five, um.", "", true, true, "he,ru,en"), "five,");
        eq(Text.join("好", "你好") + Text.join("。", "你好") + Text.join("ก", "สวัสดี") + Text.join("好", "Hello") + Text.join("я", "你"), "你好你好สวัสดี Hello 你");
    }
}
