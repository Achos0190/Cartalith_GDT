"""The checker's engine mutants: literal in the worktree, library rebuilt, the builder's cases run, source put back. usage: mut_eng.py <out>"""
import io, os, pathlib, re, shutil, subprocess, sys
W = pathlib.Path("C:/cw/fx08/cartalith-native"); S = "C:/cw/s3v_scr/"; env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/fx08-target")
G = "crates/cartalith-godot/src/"
M = {
 "label_styles_uncounted": (G + "regen_bridge.rs", '("label_styles", set), ', "", ("flow", "unsaid")),
 "events_stay_under_the_old_number": ("crates/cartalith-vault/src/links.rs", "        events.events.iter_mut().for_each(|e| refile(Some(&e.entity_kind), &mut e.entity_id));\n", "", ("cases", "turnnotes")),
 "UR_every_number_one_up": (G + "regen_bridge.rs", "                self.regen_settle(k, done);\n", "                self.regen_settle(k, done);\n                if let Some(c) = self.civ.as_mut() { rk::shift_ids(c, 1); }\n", ("ur", "")),
 "UR_one_cell_of_ground": (G + "regen_bridge.rs", "                self.regen_settle(k, done);\n", "                self.regen_settle(k, done);\n                if let Some(WorldSource::Generated(ws)) = self.source.as_mut() { Arc::make_mut(&mut ws.field).as_mut_slice()[0] += 0.001; }\n", ("ur", "")),
 "UR_numbers_dealt_again": (G + "regen_bridge.rs", "        bound.settlements.extend(k.civ.iter().flat_map(OldCiv::held_ids));\n", "", ("ur", "")),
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
def go(kind, c):
    if kind == "cases": return cases(c)
    if kind == "ur":
        subprocess.run([sys.executable, S + "win.py", "mute", "_llmundoregen_probe", "none", "150"], capture_output=True); log = S + "w_mute/run.log"
    else:
        subprocess.run(["C:/Program Files/Git/bin/bash.exe", S + "hl.sh", "mute", "_regenflow_probe.tscn", "--vp", "1600x900", "--out", "@S/out", "--fixtures", str(W / "crates").replace("\\", "/"), "--legs", c]); log = S + "hl_mute/run.log"
    t = io.open(log, encoding="utf-8", errors="replace").read()
    return [l.strip()[:260] for l in t.splitlines() if " FAIL " in l and "floor lets go" not in l and "RESULT" not in l], "RESULT" in t
for n, (file, a, b, c) in M.items():
    if len(sys.argv) > 2 and n not in sys.argv[2:]: continue
    p = W / file; raw = p.read_bytes(); t = raw.decode("utf-8"); nl = "\r\n" if "\r\n" in t else "\n"; a, b = a.replace("\n", nl), b.replace("\n", nl)
    kind, c = c
    if t.count(a) != 1: f.write(f"{n} NOT APPLIED {t.count(a)}\n"); f.flush(); continue
    try:
        p.write_bytes(t.replace(a, b).encode("utf-8")); e = build()
        if e: f.write(f"{n} {e}\n")
        else:
            bad, done = go(kind, c); f.write(f"{n} | {c} | {'RED ' + str(len(bad)) + ' | ' + bad[0] if bad else ('green (SURVIVES)' if done else 'DID NOT FINISH')}\n")
    finally: p.write_bytes(raw)
    f.flush()
e = build(); bad, done = cases("turnnotes,turndrawn,turnstyles"); f.write(f"restored: {e or ('green' if done and not bad else 'RED ' + str(bad))}\n"); f.close()
