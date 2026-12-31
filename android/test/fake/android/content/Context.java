package android.content; import java.io.*; public class Context { public static final int MODE_PRIVATE = 0; public static File dir; public static class Assets { public InputStream open(String n) throws IOException { return new FileInputStream("build/apk/assets/" + n); } }
  public Assets getAssets() { return new Assets(); } public File getFilesDir() { return dir; } }
