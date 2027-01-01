#!/usr/bin/env python3
"""Writes the files that winget asks for, for a released version of Kolmus for Windows: make.py 1.3.1 [folder].

The hash and the date are GitHub's own, of the file in the release. The folders are as in microsoft/winget-pkgs."""
import json, os, pathlib, sys, urllib.request

ID, SCHEMA = "MordechaiAlter.Kolmus", "1.12.0"
V = sys.argv[1]; OUT = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else ".") / "manifests/m/MordechaiAlter/Kolmus" / V
REPO = "https://github.com/motcke/kolmus"

ask = urllib.request.Request(f"https://api.github.com/repos/motcke/kolmus/releases/tags/windows-v{V}")
if os.environ.get("GH_TOKEN"): ask.add_header("Authorization", "Bearer " + os.environ["GH_TOKEN"])
release = json.load(urllib.request.urlopen(ask))
exe = next(a for a in release["assets"] if a["name"] == "Kolmus.exe")
sha = exe["digest"].removeprefix("sha256:").upper(); assert len(sha) == 64

def write(name, kind, body):
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / f"{name}.yaml").write_text(
        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.{kind}.{SCHEMA}.schema.json\n\n"
        f"PackageIdentifier: {ID}\nPackageVersion: {V}\n{body}ManifestType: {kind}\nManifestVersion: {SCHEMA}\n", encoding="utf-8", newline="\n")

write(ID, "version", "DefaultLocale: en-US\n")
write(f"{ID}.installer", "installer", f"""Platform:
- Windows.Desktop
MinimumOSVersion: 10.0.17763.0
InstallerType: portable
Commands:
- kolmus
UpgradeBehavior: install
ReleaseDate: {release["published_at"][:10]}
Installers:
- Architecture: x64
  InstallerUrl: {exe["browser_download_url"]}
  InstallerSha256: {sha}
""")
write(f"{ID}.locale.en-US", "defaultLocale", f"""PackageLocale: en-US
Publisher: Mordechai Alter
PublisherUrl: https://github.com/motcke
PublisherSupportUrl: {REPO}/issues
PrivacyUrl: {REPO}/blob/master/docs/privacy.md
Author: Mordechai Alter
PackageName: Kolmus
PackageUrl: https://kolmus.mordechai.dev
License: Apache-2.0
LicenseUrl: {REPO}/blob/master/LICENSE
ShortDescription: Offline dictation in Hebrew, English and about 70 more languages
Description: |-
  Hold Ctrl+Win and talk: the text is typed where the cursor is, and corrects itself as you go. Hebrew and English work in the same sentence, and so do Russian and Ukrainian; about 70 more languages can be downloaded in the settings.
  Speech is recognized on the computer itself. There is no server, no account and no quota.
  Kolmus sits next to the clock. After the installation, run the command kolmus. From then on it starts with Windows, and its settings can turn that off.
Moniker: kolmus
Tags:
- dictation
- hebrew
- offline
- speech-recognition
- speech-to-text
- voice-typing
ReleaseNotesUrl: {release["html_url"]}
""")
write(f"{ID}.locale.he-IL", "locale", """PackageLocale: he-IL
PackageName: קולמוס
ShortDescription: הכתבה בעברית, באנגלית ובעוד כ-70 שפות, בלי אינטרנט
Description: |-
  מחזיקים Ctrl+Win ומדברים: הטקסט נכתב במקום שהסמן נמצא, ומתקן את עצמו תוך כדי. עברית ואנגלית באותו משפט, וגם רוסית ואוקראינית. עוד כ-70 שפות אפשר להוריד בהגדרות.
  הזיהוי נעשה במחשב עצמו: בלי שרת, בלי חשבון ובלי מכסה.
  קולמוס יושב ליד השעון. אחרי ההתקנה מריצים את הפקודה kolmus. מאז הוא מופעל לבד יחד עם Windows, ואפשר לכבות את זה בהגדרות.
""")
print(OUT)
