"""CB-7's world mutants: each bar read on the worlds of `mrb_belts` with one exact literal applied (asserted to occur
once) to the engine, the harness rebuilt in its own target directory, both arms (`c0+sh`, `c0+sh+rk`) dumped for the
named world, `cb7bars.py` (or the harness's own print) read, and the file restored in `finally` (its line endings kept).
A mutant that leaves its bar green means the bar cannot see that fault.

    py -3.11 -I world_mutants.py <cartalith-native> <target dir> <scratch dir>     # ONLY=<name part> to run one

Must never: leave a mutant in the tree, write into an evidence folder (the dumps go to `<scratch dir>/<name>`), or
assert.
"""
import glob
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
T = "crates/cartalith-terrain/src/"
BEDS, ST, DI = T + "geology/beds.rs", T + "belt/structure.rs", T + "belt/dissect.rs"
# (name, file, old, new, world, bar key read from cb7bars' JSON or "print" for the harness's G4/G5/G12 line)
M = [
    ("G3 salt share 0.35", ST, "if d == Detachment::Salt { 0.5 } else { FORELIMB_SHARE }",
     "if d == Detachment::Salt { 0.35 } else { FORELIMB_SHARE }", "region800 4242", "g3"),
    ("G5 cut in metres as km", BEDS, "b.depth_km[i] + cut[i] * self.m_per_unit / 1000.0 })", "b.depth_km[i] + cut[i] * self.m_per_unit })",
     "region3200 71077345", "print"),
    ("G6 ROCK_C 0", BEDS, "pub const ROCK_C: f64 = 1.0;", "pub const ROCK_C: f64 = 0.0;", "region3200 4242", "g6_lift"),
    ("G10 ISO_KM 0", BEDS, "pub const ISO_KM: f64 = 15.0;", "pub const ISO_KM: f64 = 0.0;", "region3200 71077345", "g10_ratio"),
    ("G13 FRACTURE_F 0", BEDS, "pub const FRACTURE_F: f64 = 0.5;", "pub const FRACTURE_F: f64 = 0.0;", "region3200 71077345", "g13_ratio"),
    ("G14 RockNet k 1", DI, "inp.rock.filter(|_| k > 1).map(|_| RockNet::new(&cells, gw, gh, k))",
     "inp.rock.filter(|_| k > 1_000_000).map(|_| RockNet::new(&cells, gw, gh, k))", "region800 71077345", "g14"),
    ("G15 fade weight 1", DI, "    erode(field, inp, &fade(inp))\n",
     "    erode(field, inp, &fade(inp).iter().map(|&v| if v > 0.0 { 1.0 } else { 0.0 }).collect::<Vec<f64>>())\n",
     "region3200 4242", "g15_ratio"),
]


def main(root, target, scratch):
    only = os.environ.get("ONLY")
    for name, rel, old, new, world, key in M:
        if only and only not in name:
            continue
        path = os.path.join(root, rel)
        raw = open(path, encoding="utf-8", newline="").read()
        s = raw.replace("\r\n", "\n")
        if s.count(old) != 1:
            print(f"SKIP {name}: literal occurs {s.count(old)} times", flush=True)
            continue
        out = os.path.join(scratch, name.split()[0])
        os.makedirs(out, exist_ok=True)
        try:
            m = s.replace(old, new)
            open(path, "w", encoding="utf-8", newline="").write(m.replace("\n", "\r\n") if "\r\n" in raw else m)
            env = dict(os.environ, CARGO_TARGET_DIR=target)
            b = subprocess.run(["cargo", "test", "--release", "-p", "cartalith-godot", "--test", "mrb_belts", "--no-run"],
                               cwd=root, env=env, capture_output=True, text=True)
            if b.returncode != 0:
                print(f"BUILD FAILED {name}: {b.stderr[-400:]}", flush=True)
                continue
        finally:
            open(path, "w", encoding="utf-8", newline="").write(raw)
        exe = max(glob.glob(os.path.join(target, "release", "deps", "mrb_belts-*.exe")), key=os.path.getmtime)
        tag, seed = world.split()
        env = dict(os.environ, MRB_ARMS="c0+sh;c0+sh+rk", MRB_WORLDS=tag, MRB_SEEDS=seed, MRB_FIELDS=out, MRB_STAGES="1")
        r = subprocess.run([exe, "measure_multi_ridge_belts", "--ignored", "--nocapture"], cwd=os.path.join(root, "crates", "cartalith-godot"),
                           env=env, capture_output=True, text=True)
        if key == "print":
            got = [ln for ln in r.stdout.splitlines() if "CB-7 ground" in ln]
            print(name, "|", got[0][got[0].find("G5"):] if got else r.stdout[-300:], flush=True)
            continue
        env = dict(os.environ, CB5_FIELDS=out, CB5_OUT=os.path.join(out, "o"))
        os.makedirs(env["CB5_OUT"], exist_ok=True)
        q = subprocess.run([sys.executable, "-I", os.path.join(HERE, "cb7bars.py"), out, f"{tag}_s{seed}"], env=env, capture_output=True, text=True)
        line = [ln for ln in q.stdout.splitlines() if ln.startswith("{")]
        print(name, "|", json.loads(line[0]).get(key) if line else q.stderr[-300:], flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:4])
