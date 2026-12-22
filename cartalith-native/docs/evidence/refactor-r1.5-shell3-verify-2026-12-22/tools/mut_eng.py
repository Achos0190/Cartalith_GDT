"""The checker's engine mutants: literal in the worktree, library rebuilt, the builder's cases run, source put back. usage: mut_eng.py <out>"""
import io, os, pathlib, re, shutil, subprocess, sys
W = pathlib.Path("C:/cw/fx08/cartalith-native"); S = "C:/cw/s3v_scr/"; env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/fx08-target")
G = "crates/cartalith-godot/src/"
M = {
 "map_pictures_not_refiled": (G + "regen_turn.rs", '        Some(to) => format!("{}{}", links::entity_key(kind, *to), &key[key.find(\'|\').unwrap_or(key.len())..]),\n', "        Some(_) => key.to_string(),\n", "turnnotes"),
 "live_tiles_stay": (G + "lib.rs", "            self.lod_worker.invalidate();\n            self.lod_worker.clear_seed();\n            self.atlas_clear();\n", "            self.atlas_clear();\n", "turndrawn"),
 "style_of_a_held_faction_not_copied": (G + "name_style_bridge.rs", "        self.held_civ().map(|c| c.faction_roster", "        self.civ.as_ref().map(|c| c.faction_roster", "turnstyles"),
}
f = io.open(sys.argv[1], "a", encoding="utf-8", newline="\n")
def build():
    r = subprocess.run(["cargo", "build", "-p", "cartalith-godot", "-j", "3"], cwd=W, env=env, capture_output=True, text=True, encoding="utf-8")
    if r.returncode: return "BUILD_ERROR " + "".join(l + " " for l in r.stderr.splitlines() if l.startswith("error"))[:300]
    shutil.copy2("C:/cw/fx08-target/debug/cartalith_godot.dll", "C:/cw/s3v_run/cartalith-native/target/debug/cartalith_godot.dll"); return ""
def cases(c):
    subprocess.run(["C:/Program Files/Git/bin/bash.exe", S + "hl.sh", "mute", "_regenkeep_cases_probe.gd", "--out", "@S/out", "--pack", str(W / "crates/cartalith-assets/tests/fixtures/reference_pack.zip").replace("\\", "/"), "--cases", c])
    t = io.open(S + "hl_mute/run.log", encoding="utf-8", errors="replace").read()
    return [l.strip()[:260] for l in t.splitlines() if "FAIL:" in l or "SCRIPT ERROR" in l], "regenkeep cases:" in t
for n, (file, a, b, c) in M.items():
    p = W / file; raw = p.read_bytes(); t = raw.decode("utf-8"); nl = "\r\n" if "\r\n" in t else "\n"; a, b = a.replace("\n", nl), b.replace("\n", nl)
    if t.count(a) != 1: f.write(f"{n} NOT APPLIED {t.count(a)}\n"); f.flush(); continue
    try:
        p.write_bytes(t.replace(a, b).encode("utf-8")); e = build()
        if e: f.write(f"{n} {e}\n")
        else:
            bad, done = cases(c); f.write(f"{n} | {c} | {'RED ' + str(len(bad)) + ' | ' + bad[0] if bad else ('green (SURVIVES)' if done else 'DID NOT FINISH')}\n")
    finally: p.write_bytes(raw)
    f.flush()
e = build(); bad, done = cases("turnnotes,turndrawn,turnstyles"); f.write(f"restored: {e or ('green' if done and not bad else 'RED ' + str(bad))}\n"); f.close()
