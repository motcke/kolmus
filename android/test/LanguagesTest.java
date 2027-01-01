package dev.mordechai.kolmus;
import java.io.File; import java.nio.charset.StandardCharsets; import java.util.*; import java.util.concurrent.TimeUnit;
/** The real files from the internet, in the real engine, with a tape in place of the microphone. "all": every pack. */
public class LanguagesTest {
    static int bad = 0;
    static final File dir = new File("build/host/packs");
    static void no(String what) { bad++; System.out.println("BAD " + what); }

    static final String[][] SAID = {
        {"es", "Las arenas son blanquecinas de grano medio y tiene muy poca asistencia"}, {"it", "Sempre al radio nacquero anche alcune sue canzoni o meglio ritmi"},
        {"pt", "Uma raposa velha não consegue aprender nenhum ofício"}, {"fr", "Sous le consulat il devient conservateur des eaux et forêts et conseiller général"},
        {"de", "Der hinter diesem Portal liegenden Raum wurde als Leichenhalle genutzt"}, {"ja", "客観的実在の判断的知識が成立するのである"}, {"ko", "그는 이리저리 피하면서 길 한 옆으로 걸어갔다"}};

    /** The share of letters that are wrong. */
    static double wrong(String got, String want) {
        String a = got.toLowerCase().replaceAll("[^\\p{L}\\p{N}]", ""), b = want.toLowerCase().replaceAll("[^\\p{L}\\p{N}]", "");
        int[] row = new int[b.length() + 1];
        for (int j = 0; j < row.length; j++) row[j] = j;
        for (int i = 1; i <= a.length(); i++) for (int j = 0, old = 0; j < row.length; j++) { int t = row[j]; row[j] = j == 0 ? i : Math.min(Math.min(row[j], row[j - 1]) + 1, old + (a.charAt(i - 1) == b.charAt(j - 1) ? 0 : 1)); old = t; }
        return (double) row[b.length()] / b.length();
    }

    static void say(Engine e, String choice, String clip, String want) throws Exception {
        android.media.AudioRecord.frame = 12; android.media.AudioRecord.tape = EngineTest.tape(clip);
        EngineTest.L l = new EngineTest.L(choice);
        Engine.Take t = e.start(choice, "", l); Thread.sleep(android.media.AudioRecord.tape.length / 800 * 13 + 200); t.finish();
        String s = Text.polish(l.f.get(60, TimeUnit.SECONDS).replace("done mute=false ", ""), "", true, true, choice);
        double w = wrong(s, want);
        System.out.printf(Locale.ROOT, "%s / %s: %s (%.0f%% wrong)%n", choice, clip, s, w * 100);
        if (w > .2) no("wanted " + want);
    }

    public static void main(String[] x) throws Exception {
        boolean all = x.length > 0 && x[0].equals("all");
        List<Pack> packs = new ArrayList<>();
        for (Pack p : Pack.ALL) for (String[] s : SAID) if ((all || p.codes.contains(s[0])) && !packs.contains(p)) packs.add(p);
        android.content.Context.dir = dir;
        Engine e = new Engine(new android.content.Context(), new Prefs());
        say(e, "he,en", "jfk", "And so my fellow Americans, ask not what your country can do for you, ask what you can do for your country.");   // and this unpacks the app's own models
        long lid = Native.detector(java.nio.file.Files.readAllBytes(new File(dir, "lid.model").toPath()), java.nio.file.Files.readAllBytes(new File(dir, "vad.model").toPath()), 2);
        short[] jfk = EngineTest.tape("jfk");
        for (Pack p : packs) {
            Download d = new Download(p, p.codes.get(0), Pack.FROM, dir);
            boolean here = p.ready(dir); long came = d.got, t0 = System.nanoTime();
            if (!d.run() || !p.ready(dir)) no(p.file);
            System.out.printf(Locale.ROOT, "%s: %s, %.1fs%n", p.file, here ? "here" : came == p.size ? "was fetched before, checked" : "fetched and checked", (System.nanoTime() - t0) / 1e9);
            long m = Native.load(p.model(dir).getPath(), new File(dir, "vad.model").getPath(), 2);
            for (String c : p.codes) {
                Native.close(Native.open(m, c, null));   // throws when the model does not have it
                byte[] code = new byte[32];
                float[] r = Native.detect(lid, jfk, jfk.length, c, .5f, code);
                if (!new String(code, StandardCharsets.UTF_8).startsWith(c + "\0")) no("the detector does not know " + c);
            }
            Native.unload(m);
        }
        for (String[] s : SAID) { say(e, s[0], s[0], s[1]); }
        // told apart, among those of the app and across files
        for (String[] s : SAID) say(e, "he,en,es,fr,de,it,pt,ja,ko", s[0], s[1]);
        say(e, "fr,de", "de", SAID[4][1]); say(e, "he,fr", "fr", SAID[3][1]);
        // a file that is gone
        File vi = Pack.of("vi").model(dir), aside = new File(dir, "aside"); vi.renameTo(aside);
        EngineTest.L l = new EngineTest.L("gone"); e.start("vi", "", l); String why = l.f.get(20, TimeUnit.SECONDS); if (!why.equals("failed Loading the model failed: a file of Vietnamese is missing")) no(why);
        aside.renameTo(vi);
        System.out.println(bad == 0 ? "LANGUAGES GOOD" : bad + " BAD");
        System.exit(bad > 0 ? 1 : 0);
    }
}
