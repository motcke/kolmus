"""The App Bundle's modules for the languages: one on-demand asset pack for each file of Pack.java (BASE and ALL), which Google Play
downloads when the user asks for a language (src-play/dev/mordechai/kolmus/PlayDownload.java knows the names). Makes what Gradle would:
developer.android.com/guide/playcore/asset-delivery/integrate-java. Usage: packs.py languages/ out/ framework-res.apk"""
import pathlib, subprocess, sys, zipfile
languages, out, framework = sys.argv[1:]
MANIFEST = """<manifest xmlns:android="http://schemas.android.com/apk/res/android" xmlns:dist="http://schemas.android.com/apk/distribution"
    package="dev.mordechai.kolmus" split="%s">
  <dist:module dist:type="asset-pack">
    <dist:fusing dist:include="false" />
    <dist:delivery><dist:on-demand /></dist:delivery>
  </dist:module>
</manifest>
"""
out = pathlib.Path(out); out.mkdir(parents=True, exist_ok=True)
for file in sorted(pathlib.Path(languages).glob("*.tzf.gz")):
    pack = file.name[:-len(".tzf.gz")]; name = "lang_" + pack.replace("-", "_")
    xml, linked = out / (name + ".xml"), out / (name + ".linked")
    xml.write_text(MANIFEST % name)
    subprocess.run(["aapt2", "link", "--proto-format", "-I", framework, "--manifest", xml, "-o", linked], check=True)
    with zipfile.ZipFile(linked) as a, zipfile.ZipFile(out / (name + ".zip"), "w") as b:
        b.writestr("manifest/AndroidManifest.xml", a.read("AndroidManifest.xml"))
        b.write(file, "assets/languages/" + pack + ".bin")   # compressed already
    xml.unlink(); linked.unlink()
