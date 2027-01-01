#!/usr/bin/env python3
"""Writes THIRD-PARTY.txt: the licenses of what is inside the apps. Run it after a Cargo.lock changes, with the crates
fetched and engine/ in place (./engine.sh)."""
import glob, json, os, subprocess, urllib.request

os.chdir(os.path.dirname(os.path.abspath(__file__)))
packages, used = {}, {}
APPS = ("windows", "x86_64-pc-windows-msvc"), ("mac", "aarch64-apple-darwin"), ("linux", "x86_64-unknown-linux-gnu")
for app, target in APPS:
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--filter-platform", target, "--manifest-path", app + "/Cargo.toml"]))
    packages |= {p["id"]: p for p in meta["packages"]}
    nodes, todo = {n["id"]: n for n in meta["resolve"]["nodes"]}, [meta["resolve"]["root"]]
    while todo:  # what is linked in: no build or test dependencies, and no macros
        for d in nodes[todo.pop()]["deps"]:
            p = packages[d["pkg"]]
            if any(k["kind"] is None for k in d["dep_kinds"]) and app not in used.get(d["pkg"], []) and not any("proc-macro" in t["kind"] for t in p["targets"]):
                used.setdefault(d["pkg"], []).append(app); todo.append(d["pkg"])

texts = {}  # the same text once, for all that share it
def add(name, text):
    texts.setdefault("\n".join(l.rstrip() for l in text.strip().splitlines()), []).append(name)

add("TinyASR and its models (https://github.com/dkaraush/tinyasr), changed by patches/hebrew-only.patch", open("engine/LICENSE", encoding="utf-8").read())
add("Silero VAD (https://github.com/snakers4/silero-vad)", urllib.request.urlopen("https://raw.githubusercontent.com/snakers4/silero-vad/master/LICENSE").read().decode())
add("The Rust standard library (https://github.com/rust-lang/rust)", urllib.request.urlopen("https://raw.githubusercontent.com/rust-lang/rust/1.97.1/LICENSE-MIT").read().decode())
SPDX, PLAIN = "https://raw.githubusercontent.com/spdx/license-list-data/main/text/", {"ksni": "Unlicense"}  # crates without the file
objc2 = urllib.request.urlopen("https://raw.githubusercontent.com/madsmtm/objc2/main/LICENSE-MIT.txt").read().decode()
for p in sorted((packages[i] for i in used), key=lambda p: p["name"]):
    if p["name"] in ("tinyasr", "kolmus-core"): continue
    folder = os.path.dirname(p["manifest_path"])
    files = {os.path.basename(f).lower(): f for f in glob.glob(folder + "/*")}
    name = next((n for n in ("license-mit", "license-mit.md", "license-mit.txt", "license.md", "license", "license.txt", "license-apache") if n in files), None)
    if name: text = open(files[name], encoding="utf-8").read()
    elif (p["repository"] or "").startswith("https://github.com/madsmtm/objc2"): text = objc2  # its crates come without the file
    elif p["name"] in PLAIN: text = urllib.request.urlopen(SPDX + PLAIN[p["name"]] + ".txt").read().decode()
    else: raise SystemExit("no license file in " + folder)
    where = "" if len(used[p["id"]]) == len(APPS) else f" (only {' and '.join(used[p['id']])})"
    add(f"{p['name']} {p['version']}{where}", text)

with open("THIRD-PARTY.txt", "w", encoding="utf-8", newline="\n") as out:
    out.write("Kolmus is under the Apache License 2.0. It includes the following, each under its own license.\nThe Rust crates are only in the apps for computers.\n")
    for text, names in texts.items():
        out.write("\n" + "=" * 100 + "\n" + "\n".join(names) + "\n" + "=" * 100 + "\n\n" + text + "\n")
