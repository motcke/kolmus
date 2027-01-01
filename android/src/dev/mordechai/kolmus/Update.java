package dev.mordechai.kolmus;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Whether there is a newer version, only for those who said yes: one request a day to GitHub, that says nothing about the
 * user or the phone. Besides it, only Download.java uses the internet.
 */
final class Update {
    static final String PAGE = "https://github.com/motcke/kolmus/releases?q=android&expanded=true";
    static final long DAY = 24 * 60 * 60 * 1000L;
    private static final String RELEASES = "https://api.github.com/repos/motcke/kolmus/releases?per_page=50";
    private static final Pattern TAG = Pattern.compile("\"tag_name\"\\s*:\\s*\"android-v([0-9]+(?:\\.[0-9]+)*)\"");
    private Update() {}

    /** Not in the version for Google Play: the store updates it, and build.sh leaves the internet permission out of it.
     *  What brings a language there, and in the other versions: Source.java, in src-play and in src-web. */
    static boolean possible(android.content.Context c) {
        return c.checkSelfPermission("android.permission.INTERNET") == android.content.pm.PackageManager.PERMISSION_GRANTED;
    }

    /** The newest released version. Not on the main thread. */
    static String ask() throws IOException {
        HttpURLConnection c = (HttpURLConnection) new URL(RELEASES).openConnection();
        try {
            c.setConnectTimeout(15000); c.setReadTimeout(15000);
            c.setRequestProperty("User-Agent", "kolmus");
            if (c.getResponseCode() != 200) throw new IOException("answer " + c.getResponseCode());
            InputStream in = c.getInputStream();
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] b = new byte[8192];
            for (int n; (n = in.read(b)) > 0 && out.size() < 2000000;) out.write(b, 0, n);
            return newest(out.toString("UTF-8"));
        } finally { c.disconnect(); }
    }

    /** From GitHub's list of releases, of both apps. Empty when there is none. */
    static String newest(String releases) {
        String best = "";
        for (Matcher m = TAG.matcher(releases); m.find();) if (newer(m.group(1), best)) best = m.group(1);
        return best;
    }

    static boolean newer(String a, String than) {
        String[] x = a.split("\\."), y = than.split("\\.");
        for (int i = 0; i < Math.max(x.length, y.length); i++) {
            int d = part(x, i) - part(y, i);
            if (d != 0) return d > 0;
        }
        return false;
    }
    private static int part(String[] v, int i) {
        try { return i < v.length ? Integer.parseInt(v[i]) : 0; } catch (NumberFormatException e) { return 0; }
    }
}
