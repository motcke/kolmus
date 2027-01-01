package dev.mordechai.kolmus;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.zip.GZIPInputStream;

/**
 * Brings the file of a language (Pack), only when the user asked for it. What came is kept when the connection breaks,
 * and the next try goes on from there. Nothing is used before its SHA-256 was checked. No Android here, only the numbers
 * of its texts, so it runs in a plain JVM test. In the version for Google Play the store brings the file instead
 * (src-play), and the rest is the same.
 */
class Download {
    /** What to tell the user: an R.string, and what goes into it. */
    static final class Problem extends IOException {
        final int says;
        final Object[] with;
        Problem(int says, Throwable e, Object... with) { super(e); this.says = says; this.with = with; }
    }

    static final long SPARE = 20000000;   // the phone needs some room too

    final Pack pack;
    /** The language that was asked for; the pack may hold more. */
    final String code;
    private final String[] from;
    final File dir;
    private final File part;
    private volatile boolean cancelled;
    /** For the screen: bytes that came, and whether it is past them. */
    volatile long got;
    volatile boolean checking;
    /** It goes on by itself when there is Wi-Fi. */
    volatile boolean waiting;

    /** from: the places to try, in this order. */
    Download(Pack p, String code, String[] from, File dir) {
        pack = p; this.code = code; this.from = from; this.dir = dir;
        part = p.part(dir);
        got = part.length();
    }

    /** Also forgets what came. */
    void cancel() { cancelled = true; }
    boolean cancelled() { return cancelled; }

    long room() { return dir.getUsableSpace(); }

    /** Not on the main thread. True when the pack is ready, false when it was cancelled. */
    boolean run() throws Problem {
        try {
            if (!pack.ready(dir)) {
                got = part.length();
                long need = need() - room();
                if (need > 0) throw new Problem(R.string.no_room, null, Pack.mega(need + 999999));
                bring();
                unpack();
            }
            forget();
            return true;
        } catch (Stop e) {
            forget();
            return false;
        } finally { checking = false; }
    }

    static final class Stop extends RuntimeException {}
    void go() { if (cancelled) throw new Stop(); }

    /** The file as it came, its room, and how to be rid of it. */
    File packed() { return part; }
    long need() { return pack.size - got + pack.unpacked + SPARE; }
    void forget() { part.delete(); }

    /** The same file is in every place, so the next one goes on from where the one before it stopped. */
    void bring() throws Problem {
        for (int i = 0;; i++) {
            try {
                checking = false;
                if (got < pack.size) fetch(from[i]);
                checking = true;
                check();
                return;
            } catch (Problem e) {
                boolean phone = e.says == R.string.not_written || e.says == R.string.not_read;
                if (phone || i == from.length - 1) throw e;
            }
        }
    }

    private void fetch(String from) throws Problem {
        HttpURLConnection c = null;
        try {
            go();
            c = (HttpURLConnection) new URL(from + pack.file + ".tzf.gz").openConnection();
            c.setConnectTimeout(15000); c.setReadTimeout(15000);
            c.setRequestProperty("User-Agent", "kolmus");
            c.setRequestProperty("Accept-Encoding", "identity");   // the file as it is
            if (got > 0) c.setRequestProperty("Range", "bytes=" + got + "-");
            int answer = c.getResponseCode();
            String range = c.getHeaderField("Content-Range");
            if (answer == 206 && range != null && range.equals("bytes " + got + "-" + (pack.size - 1) + "/" + pack.size)) { /* goes on */ }
            else if (answer == 200) got = 0;
            else {
                if (answer == 206 || answer == 416) { part.delete(); got = 0; }   // what is here does not fit: next time from the start
                throw new Problem(R.string.not_available, null, answer);
            }
            // a page of a filtered network, say
            int length = c.getHeaderFieldInt("Content-Length", -1);
            if (length >= 0 && length != pack.size - got) throw new Problem(R.string.wrong_file, null);
            InputStream in = c.getInputStream();
            FileOutputStream out = out(part, got > 0);
            try {
                byte[] b = new byte[1 << 16];
                for (int n; (n = in.read(b)) > 0;) {
                    go();
                    if (got + n > pack.size) { got = pack.size; break; }   // check() will refuse it
                    write(out, b, n);
                    got += n;
                }
            } finally { close(out); }
            go();
            if (got < pack.size) throw new IOException("cut");
        } catch (Problem e) { throw e;
        } catch (IOException e) {
            go();
            throw new Problem(got > 0 ? R.string.connection_cut : R.string.no_internet, e);
        } finally { if (c != null) c.disconnect(); }
    }

    final void check() throws Problem {
        StringBuilder hex = new StringBuilder();
        try {
            MessageDigest d = MessageDigest.getInstance("SHA-256");
            InputStream in = new FileInputStream(packed());
            try { byte[] b = new byte[1 << 16]; for (int n; (n = in.read(b)) > 0;) { go(); d.update(b, 0, n); } } finally { in.close(); }
            for (byte x : d.digest()) hex.append(String.format("%02x", x & 255));
        } catch (IOException e) { throw new Problem(R.string.not_read, e);
        } catch (NoSuchAlgorithmException e) { throw new IllegalStateException(e); }
        if (hex.toString().equals(pack.sha256)) return;
        forget();
        got = 0;
        throw new Problem(R.string.damaged, null);
    }

    /** Aside first, and into its place when it is whole and on the disk. */
    private void unpack() throws Problem {
        File aside = new File(dir, pack.file + ".part");
        boolean whole = false;
        try {
            InputStream in = new GZIPInputStream(new FileInputStream(packed()), 1 << 16);
            try {
                FileOutputStream out = out(aside, false);
                try {
                    byte[] b = new byte[1 << 16];
                    for (int n; (n = in.read(b)) > 0;) { go(); write(out, b, n); }
                    out.getFD().sync();
                } finally { close(out); }
            } finally { in.close(); }
            whole = aside.length() == pack.unpacked && aside.renameTo(pack.model(dir));
            if (!whole) throw full(null);
        } catch (Problem e) { throw e;
        } catch (IOException e) { throw full(e);
        } finally { if (!whole) aside.delete(); }
    }

    private static Problem full(Throwable e) { return new Problem(R.string.not_written, e); }
    private static FileOutputStream out(File f, boolean more) throws Problem {
        try { return new FileOutputStream(f, more); } catch (IOException e) { throw full(e); }
    }
    void write(FileOutputStream out, byte[] b, int n) throws Problem {
        try { out.write(b, 0, n); } catch (IOException e) { throw full(e); }
    }
    private static void close(FileOutputStream out) throws Problem {
        try { out.close(); } catch (IOException e) { throw full(e); }
    }
}
