#!/bin/bash
# After a release of Windows, Mac or Linux: points the download buttons of the READMEs and of the site at it. Usage: buttons.sh windows-v1.2.0
# (The site shows it after the next run of the "site" workflow. Android needs none of this: GitHub's "latest" release is always the Android one.)
set -euo pipefail
V=$1; APP=${V%%-v*}; T=$(mktemp -d)
for try in 1 2 3; do   # the other app may be pushing its own
  git fetch -q origin master
  rm -rf "$T/r"; git worktree prune; git worktree add -q --detach "$T/r" FETCH_HEAD
  (cd "$T/r" && perl -pi -e "s#/releases/download/$APP-v[0-9.]+/#/releases/download/$V/#g" README.md README.en.md site/index.html site/en/index.html
    git diff --quiet && exit 0
    git -c user.name=github-actions -c user.email=41898282+github-actions[bot]@users.noreply.github.com commit -qam "כפתור ההורדה: $V"
    git push -q origin HEAD:master) && exit 0
  sleep 5
done
exit 1
