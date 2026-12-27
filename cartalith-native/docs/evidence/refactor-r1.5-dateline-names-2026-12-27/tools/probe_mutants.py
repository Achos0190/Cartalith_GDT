"""Literal mutants of the lines only Godot can reach (the `#[func]` wiring): each must turn the probe's check leg red.

usage: python probe_mutants.py <probe root> <out dir of a passing run_probe.sh>
Builds the debug dll with one mutant at a time, runs `dateline_probe.gd --check` against the older build's project, and
restores the source in `finally`. Ends by building the unmutated dll again.
"""
import os, shutil, subprocess, sys

ROOT = "C:/cw/exitc/cartalith-native/"
G = "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
DLL = "C:/cw/exitc-target/debug/cartalith_godot.dll"
probe, out = sys.argv[1], sys.argv[2]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target")
scratch = dict(os.environ, APPDATA=probe + "/appdata", LOCALAPPDATA=probe + "/appdata", CARTALITH_CONFIG_PATH=probe + "/appdata/config.toml")
LINE = "crates/cartalith-godot/src/label_bridge/line.rs"
GEN = "crates/cartalith-godot/src/label_bridge/generate.rs"
MUTANTS = [
    ("river_joins_not_filed", LINE, "b.set_river_joins(joins);", "let _ = joins;"),
    ("river_rows_stored_edit", LINE, "match b.edit_of(&key) {", "match b.overrides.get(&key) {"),
    ("landmass_not_noted", GEN, "joined.extend(crate::label_bridge::continents_across(&civ.continents, gw));", "let _ = civ;"),
    ("sides_not_noted", GEN, "style.as_ref(), &joined);", "style.as_ref(), &[]);"),
]


def build():
    subprocess.run(["cargo", "build", "-q", "-j", "3", "-p", "cartalith-godot"], cwd=ROOT, env=env, check=True, capture_output=True)


survivors = []
try:
    for name, path, old, new in MUTANTS:
        p = ROOT + path
        orig = open(p, "rb").read()
        assert orig.count(old.encode()) == 1, (name, orig.count(old.encode()))
        try:
            open(p, "wb").write(orig.replace(old.encode(), new.encode()))
            build()
            shutil.copy(DLL, probe + "/target/debug/cartalith_godot.dll")
            r = subprocess.run([G, "--headless", "--path", probe + "/godot-project", "--script", "dateline_probe.gd", "--", "--check", out],
                               env=scratch, capture_output=True, text=True, errors="replace")
            text = r.stdout + r.stderr
            red = [l.strip() for l in text.splitlines() if "FAIL:" in l]
            if not red and "dateline --check: PASS" in text:
                survivors.append(name)
            print(f"{name}: {'SURVIVED' if name in survivors else 'red: ' + '; '.join(red[:3])[:300] if red else 'BROKEN RUN'}", flush=True)
        finally:
            open(p, "wb").write(orig)
finally:
    build()
print("survivors:", survivors)
