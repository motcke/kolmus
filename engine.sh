#!/bin/bash
# Fetches the engine (TinyASR) and its models into engine/, about 77 MB, and applies patches/. All the apps are built with
# it. On Windows: run it in Git Bash.
set -euo pipefail
cd "$(dirname "$0")"
COMMIT=c2e03f26442ab2e4b9e14c3919a85eede2f86d84
if [ ! -e engine ]; then
  git init -q engine
  git -C engine config core.autocrlf false
  git -C engine remote add origin https://github.com/dkaraush/tinyasr
  # in the file, not as arguments: Git Bash would turn /models into a Windows path
  git -C engine config core.sparseCheckout true
  printf '%s\n' '/*' '!/models/*' /models/{he.tzf,en-ru-uk.tzf,silero_vad.onnx,tinylid.bin}.gz > engine/.git/info/sparse-checkout
  git -C engine fetch -q --depth 1 --filter=blob:none origin $COMMIT
  git -C engine checkout -q FETCH_HEAD
fi
P=$PWD/patches/hebrew-only.patch   # applied once
if git -C engine apply --check "$P" 2>/dev/null; then git -C engine apply "$P"; else git -C engine apply --check -R "$P"; fi
