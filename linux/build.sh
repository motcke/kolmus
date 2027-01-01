#!/bin/bash
# Builds the packages of Kolmus for the processor it runs on: build/*.deb (Debian, Ubuntu, Mint) and, where rpmbuild is,
# build/*.rpm (Fedora, openSUSE). Needs Rust, a C compiler, and the files for building of GTK 4 and PulseAudio; on Ubuntu:
#   sudo apt install build-essential libgtk-4-dev libpulse-dev rpm
# Fetches the engine the first time. A package works on systems at least as new as the one it is built on.
set -euo pipefail
cd "$(dirname "$0")"; ../engine.sh
cargo build --release --locked ${FEATURES:+--features "$FEATURES"}
V=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rm -rf build; R=$PWD/build/root; S=$R/usr/share
install -D -m755 target/release/kolmus "$R/usr/bin/kolmus"
install -D -m755 target/release/kolmus-keys "$R/usr/lib/kolmus/kolmus-keys"
install -D -m644 ../site/icon.svg "$S/icons/hicolor/scalable/apps/il.kolmus.svg"
install -D -m644 /dev/stdin "$S/icons/hicolor/symbolic/apps/il.kolmus-symbolic.svg" <<'X'
<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M2,6.5V9.5M5,4V12M8,5.5V10.5M11,2V14M14,6.5V9.5" fill="none" stroke="#2e3436" stroke-width="1.8" stroke-linecap="round"/></svg>
X
each() {   # a line for each language: its code, when it is not English, and the text
  for f in ../core/lang/*.properties; do
    L=$(basename "$f" .properties); T=$(sed -n "s/^$1=//p" "$f"); [ "$L" = en ] && L= ; [ -z "$T" ] || printf "$2\n" "${L:+$(printf "$3" "$L")}" "$T"
  done
}
mkdir -p "$S/applications" "$S/metainfo" "$S/doc/kolmus"
cat > "$S/applications/il.kolmus.desktop" <<X
[Desktop Entry]
Type=Application
$(each "app" 'Name%s=%s' '[%s]')
$(each "linux.about" 'Comment%s=%s' '[%s]')
Exec=/usr/bin/kolmus
Icon=il.kolmus
Categories=Utility;Accessibility;
Keywords=dictation;speech;voice;typing;
X-KDE-Wayland-Interfaces=org_kde_kwin_fake_input
X
cat > "$S/metainfo/il.kolmus.metainfo.xml" <<X
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>il.kolmus</id>
  <launchable type="desktop-id">il.kolmus.desktop</launchable>
$(each "app" '  <name%s>%s</name>' ' xml:lang="%s"')
$(each "linux.about" '  <summary%s>%s</summary>' ' xml:lang="%s"')
  <description><p>Hold Ctrl+Super and talk: the words are typed where the cursor is, and correct themselves on the way. Everything happens on this computer, without the internet.</p></description>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>Apache-2.0</project_license>
  <developer id="dev.mordechai"><name>Mordechai Alter</name></developer>
  <url type="homepage">https://kolmus.mordechai.dev</url>
  <url type="bugtracker">https://github.com/motcke/kolmus/issues</url>
  <content_rating type="oars-1.1"/>
  <releases><release version="$V" date="$(git log -1 --format=%cs -- Cargo.toml)"/></releases>
</component>
X
cp ../THIRD-PARTY.txt "$S/doc/kolmus/"; cp ../LICENSE "$S/doc/kolmus/copyright"

D=build/deb; cp -r build/root $D; mkdir $D/DEBIAN; A=$(dpkg --print-architecture 2> /dev/null || uname -m)
C=$(objdump -T build/root/usr/bin/kolmus | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1)
cat > $D/DEBIAN/control <<X
Package: kolmus
Version: $V
Architecture: $A
Maintainer: Mordechai Alter <kolmus@mordechai.dev>
Installed-Size: $(du -ks build/root | cut -f1)
Depends: libc6 (>= ${C#GLIBC_}), libgtk-4-1 (>= 4.6), libpulse0, curl, hicolor-icon-theme
Recommends: pipewire-pulse | pulseaudio, xwayland
Section: utils
Priority: optional
Homepage: https://kolmus.mordechai.dev
Description: Dictation in Hebrew and English, offline
 Hold Ctrl+Super and talk: the words are typed where the cursor is, and correct
 themselves on the way. Everything happens on this computer.
X
# the group that may read the keyboards, for the small program that listens to the shortcut, and for nothing else
cat > $D/DEBIAN/postinst <<'X'
#!/bin/sh
set -e
if [ "$1" = configure ] && getent group input > /dev/null && ! dpkg-statoverride --list /usr/lib/kolmus/kolmus-keys > /dev/null; then
  chgrp input /usr/lib/kolmus/kolmus-keys && chmod 2755 /usr/lib/kolmus/kolmus-keys
fi
X
chmod 755 $D/DEBIAN/postinst
if command -v dpkg-deb > /dev/null; then dpkg-deb --root-owner-group -Zxz -z1 --build $D "build/kolmus-$A.deb" > /dev/null; fi

if command -v rpmbuild > /dev/null; then
  cat > build/kolmus.spec <<X
Name: kolmus
Version: $V
Release: 1
Summary: Dictation in Hebrew and English, offline
License: Apache-2.0
URL: https://kolmus.mordechai.dev
Requires: curl, hicolor-icon-theme
Recommends: pipewire-pulseaudio
Requires(pre): systemd
%global __strip /bin/true
%global _build_id_links none
%global debug_package %{nil}
%global _binary_payload w1.gzdio
%description
Hold Ctrl+Super and talk: the words are typed where the cursor is, and correct
themselves on the way. Everything happens on this computer.
%install
cp -r $R/. %{buildroot}
%files
/usr/bin/kolmus
%dir /usr/lib/kolmus
%attr(2755, root, input) /usr/lib/kolmus/kolmus-keys
/usr/share/applications/il.kolmus.desktop
/usr/share/metainfo/il.kolmus.metainfo.xml
/usr/share/icons/hicolor/*/apps/*
%doc /usr/share/doc/kolmus
X
  rpmbuild --quiet -bb --define "_topdir $PWD/build/rpm" build/kolmus.spec
  cp build/rpm/RPMS/*/*.rpm "build/kolmus-$(uname -m).rpm"
fi
rm -rf build/root build/deb build/rpm build/kolmus.spec; ls -l build
