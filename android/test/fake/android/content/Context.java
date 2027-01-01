package android.content; import java.io.*; public class Context { public static final int MODE_PRIVATE = 0; public static File dir; public static class Assets { public InputStream open(String n) throws IOException { return new FileInputStream("build/apk/assets/" + n); } }
  public Assets getAssets() { return new Assets(); } public int checkSelfPermission(String p) { return 0; } public File getFilesDir() { return dir; }
  public String getString(int id, Object... with) { return new il.kolmus.Texts("").get(id, with); } }
