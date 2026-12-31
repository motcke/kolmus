#!/usr/bin/env python3
"""Writes THIRD-PARTY.txt: the licenses of what is inside both apps. Run it after windows/Cargo.lock changes, with the
crates fetched and engine/ in place (./engine.sh)."""
import glob, json, os, subprocess, urllib.request

os.chdir(os.path.dirname(os.path.abspath(__file__)))
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc", "--manifest-path", "windows/Cargo.toml"]))
packages, nodes = {p["id"]: p for p in meta["packages"]}, {n["id"]: n for n in meta["resolve"]["nodes"]}
used, todo = set(), [meta["resolve"]["root"]]
while todo:  # what is linked in: no build or test dependencies, and no macros
    for d in nodes[todo.pop()]["deps"]:
        p = packages[d["pkg"]]
        if any(k["kind"] is None for k in d["dep_kinds"]) and d["pkg"] not in used and not any("proc-macro" in t["kind"] for t in p["targets"]):
            used.add(d["pkg"]); todo.append(d["pkg"])

texts = {}  # the same text once, for all that share it
def add(name, text):
    texts.setdefault("\n".join(l.rstrip() for l in text.strip().splitlines()), []).append(name)

add("TinyASR and its models (https://github.com/dkaraush/tinyasr), changed by patches/hebrew-only.patch", open("engine/LICENSE", encoding="utf-8").read())
add("Silero VAD (https://github.com/snakers4/silero-vad)", urllib.request.urlopen("https://raw.githubusercontent.com/snakers4/silero-vad/master/LICENSE").read().decode())
add("The Rust standard library (https://github.com/rust-lang/rust)", urllib.request.urlopen("https://raw.githubusercontent.com/rust-lang/rust/1.97.1/LICENSE-MIT").read().decode())
for p in sorted((packages[i] for i in used), key=lambda p: p["name"]):
    if p["name"] == "tinyasr": continue
    folder = os.path.dirname(p["manifest_path"])
    files = {os.path.basename(f).lower(): f for f in glob.glob(folder + "/*")}
    name = next((n for n in ("license-mit", "license-mit.md", "license-mit.txt", "license.md", "license", "license-apache") if n in files), None)
    if not name: raise SystemExit("no license file in " + folder)
    add(f"{p['name']} {p['version']}", open(files[name], encoding="utf-8").read())

with open("THIRD-PARTY.txt", "w", encoding="utf-8", newline="\n") as out:
    out.write("Kolmus is under the Apache License 2.0. It includes the following, each under its own license.\nThe Rust crates are only in the Windows app.\n")
    for text, names in texts.items():
        out.write("\n" + "=" * 100 + "\n" + "\n".join(names) + "\n" + "=" * 100 + "\n\n" + text + "\n")
