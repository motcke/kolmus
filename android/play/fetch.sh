#!/bin/bash
# What only the version for Google Play needs, into build/play: Google's library for asset packs, and the language files.
# Each is checked before it is used. LANGUAGES: a folder that has the files already.
# The library is Google's, under its own terms (developer.android.com/guide/playcore/license), and is not in this repository.
# 2.2.2 and not 2.3.0, which brings WorkManager and all that it needs, for the same work.
set -euo pipefail
cd "$(dirname "$0")/.."; mkdir -p build/play/lib build/play/languages
MAVEN=https://dl.google.com/dl/android/maven2/com/google/android
while read -r sha path; do
  f=build/play/lib/$(basename "$path"); f=${f%-*}.aar
  echo "$sha  $f" | sha256sum -c --status 2> /dev/null || { curl -sSf --retry 3 -o "$f" "$MAVEN/$path.aar"; echo "$sha  $f" | sha256sum -c --quiet; }
done <<L
23a60c530cb9bab676a4535c207cb31d3256fab8847c796b607310457835bc72 play/asset-delivery/2.2.2/asset-delivery-2.2.2
4303255f152c59b954919bb471d14ee5fed2df783565dea8528b08083ba7342b play/core-common/2.0.3/core-common-2.0.3
d60575eae39350e6234858bc9d7d775375707ae82a684e6caf7f3e41a12e25a2 gms/play-services-tasks/18.1.0/play-services-tasks-18.1.0
6c11ae3eb2dd7f17373f919c4c557a70e4cf891bc0c9b66926a0a6445d654352 gms/play-services-basement/18.3.0/play-services-basement-18.3.0
L
[ "${1:-}" = lib ] && exit 0
SUMS=$PWD/../.github/languages.sha256; cd build/play/languages
[ -z "${LANGUAGES:-}" ] || cp -n "$LANGUAGES"/*.tzf.gz .
sha256sum -c --quiet "$SUMS" > /dev/null 2>&1 || {
  # our copy, the same that the other versions download (Pack.FROM)
  COMMIT=$(sed -n 's/.*COMMIT = "\([0-9a-f]*\)".*/\1/p' ../../../src/dev/mordechai/kolmus/Pack.java)
  cut -c67- "$SUMS" | xargs -P 4 -I{} curl -sSfL --retry 3 -o {} "https://github.com/motcke/kolmus/releases/download/languages-${COMMIT:0:7}/{}"
  sha256sum -c --quiet "$SUMS"
}
