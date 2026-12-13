"""BR-1 ablations: exact replace (occurs once), run the mrb_belts harness on the w1 arm, restore in `finally`."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
E = "crates/cartalith-engine/src/lib.rs"
A = {
 "base_per_plate": (E, "        Some(crust) => crust,\n", "        Some(_) => plate_id.iter().map(|&pid| plates[pid as usize].base as f32).collect(),\n"),
 "resist_old": (E, "    let mut resistance_field = if window {", "    let mut resistance_field = if false {"),
 "shelf": ("crates/cartalith-terrain/src/planet_window.rs", "let k = (((1.0 - continentality) * n as f64)", "let k = (((1.0 - (continentality * 41.2 / 29.2).min(1.0)) * n as f64)"),
}
names = sys.argv[1].split(",")
worlds = sys.argv[2]
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/mb_target"), MRB_ARMS="w1", MRB_WORLDS=worlds)
for n in names:
    raws = {}
    try:
        for f, a, b in [A[n]]:
            p = os.path.join(ROOT, f)
            raw = open(p, "rb").read(); raws[p] = raw
            s = raw.decode("utf-8")
            if a not in s and a.replace("\n", "\r\n") in s:
                a, b = a.replace("\n", "\r\n"), b.replace("\n", "\r\n")
            assert s.count(a) == 1, (n, s.count(a))
            open(p, "wb").write(s.replace(a, b).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-p", "cartalith-godot", "--test", "mrb_belts", "measure_multi_ridge_belts", "--", "--ignored", "--nocapture"],
                           cwd=ROOT, env=env, capture_output=True, text=True)
        for l in r.stdout.splitlines():
            if "terrain land" in l:
                print(n, l.split("|")[0], flush=True)
        if r.returncode != 0:
            print(n, "EXIT", r.returncode, r.stderr[-800:])
    finally:
        for p, raw in raws.items():
            open(p, "wb").write(raw)
