"""Rust mutants of the three mends and of the closed test gaps. Works in a scratch copy of the workspace with its own build folder.
Each mutant is an exact text that must stand exactly `of` times; the `nth` is replaced; the file is put back in `finally`."""
import os, pathlib, shutil, subprocess, sys, time
SRC = pathlib.Path("C:/cw/t8/cartalith-native"); M = pathlib.Path("C:/cw/t8_f/mut"); OUT = pathlib.Path("C:/cw/t8_f/mutants.txt")
def quiet():
    while pathlib.Path("C:/cw/.quiet_wanted").exists(): time.sleep(5)
def sync():
    M.mkdir(exist_ok=True)
    for f in ("Cargo.toml", "Cargo.lock"): shutil.copy2(SRC / f, M / f)
    subprocess.run(["robocopy", str(SRC / "crates"), str(M / "crates"), "/MIR", "/NFL", "/NDL", "/NJH", "/NJS", "/NP"], stdout=subprocess.DEVNULL)
    for f in (SRC / "godot-project/shell").glob("*.gd*"):  # tests read shaders and scripts by include_str!
        (M / "godot-project/shell").mkdir(parents=True, exist_ok=True); shutil.copy2(f, M / "godot-project/shell")
W, I = "crates/cartalith-render/src/lod_worker.rs", "crates/cartalith-render/src/info_tile.rs"
LAND = "            if !me.give_back(&mut st, generation, job) {\n"
ASKED = "            if st.answered_by_a_panic(job) {\n"
def drain(q): return (W, "        let n = max.min(st.%s.len());\n        st.%s.drain(..n).collect()" % (q, q), "        let n = max.min(st.%s.len());\n        let at = st.%s.len() - n;\n        st.%s.drain(at..).collect()" % (q, q, q))
def name(k): return (W, 'target: "cartalith_godot::lod_worker", "lod::job", kind = "%s"' % k, 'target: "cartalith_render::lod_worker", "lod::job", kind = "%s"' % k)
MUT = {
 "stale map tile accepted": (W, LAND, "            if !me.give_back(&mut st, generation, job) && false {\n", 1, 3),
 "stale information tile accepted": (W, LAND, "            if !me.give_back(&mut st, generation, job) && false {\n", 2, 3),
 "stale relief tile accepted": (W, LAND, "            if !me.give_back(&mut st, generation, job) && false {\n", 3, 3),
 "a late tile frees the present one's place": (W, "            st.count_dropped(job);\n            return false;\n", "            st.count_dropped(job);\n            st.in_flight.clear();\n            st.info_in_flight.clear();\n            st.relief_in_flight.clear();\n            return false;\n"),
 "take_ready: last first": drain("ready"),
 "take_ready_info: last first": drain("info_ready"),
 "take_ready_relief: last first": drain("relief_ready"),
 "shutdown_pool does not join": (W, "        let _ = h.join();\n", "        drop(h);\n"),
 "trace name of the snapshot job": name("snapshot"),
 "trace name of the map job": name("tile"),
 "trace name of the information job": name("info"),
 "trace name of the relief job": name("relief"),
 "slope without the pixel pitch": (I, "((r - l) * 0.5 / cx, (d - u) * 0.5 / cy)", "((r - l) * 0.5, (d - u) * 0.5)"),
 "slope: the width for the height": (I, "((r - l) * 0.5 / cx, (d - u) * 0.5 / cy)", "((r - l) * 0.5 / cx, (d - u) * 0.5 / cx)"),
 "mend 2: waiting relief tiles kept": (W, "        self.relief_ready.clear();\n", ""),
 "mend 2: relief places kept": (W, "        self.relief_in_flight.clear();\n", ""),
 "mend 2: prepare forgets nothing": (W, "            st.forget_tiles();\n", "", 1, 3),
 "mend 2: install forgets nothing": (W, "            st.forget_tiles();\n", "", 2, 3),
 "mend 3: no place back after a panic": (W, "        if !std::thread::panicking() {\n", "        if !std::thread::panicking() || true {\n"),
 "mend 3: the panic is not noted": (W, "            st.panicked.insert(self.job);\n", ""),
 "mend 3: a panic does not count as dropped": (W, "            st.count_dropped(self.job);\n", ""),
 "mend 3: map tile drawn again": (W, ASKED, "            if st.answered_by_a_panic(job) && false {\n", 1, 3),
 "mend 3: information tile drawn again": (W, ASKED, "            if st.answered_by_a_panic(job) && false {\n", 2, 3),
 "mend 3: relief tile drawn again": (W, ASKED, "            if st.answered_by_a_panic(job) && false {\n", 3, 3),
 "mend 3: the note outlives the snapshot": (W, "        self.panicked.clear();\n", ""),
 "map place not given back": (W, "st.in_flight.remove(&(z, col, row, conform)),", "false,"),
 "information place not given back": (W, "st.info_in_flight.remove(&(view, z, col, row)),", "false,"),
 "relief place not given back": (W, "st.relief_in_flight.remove(&(z, col, row, grid)),", "false,"),
}
ENV = dict(os.environ, CARGO_TARGET_DIR="C:/cw/t8_f/mut_target", CARGO_BUILD_JOBS="2")
def test():
    quiet()
    r = subprocess.run(["cargo", "test", "-p", "cartalith-render", "--lib", "--", "lod_worker::tests", "info_tile::tests"], cwd=M, env=ENV, capture_output=True, text=True, encoding="utf-8", errors="replace")
    t = r.stdout + r.stderr
    red = sorted({l.split()[1].split("::")[-1] for l in t.splitlines() if l.startswith("test ") and l.rstrip().endswith("FAILED")})
    if "error: could not compile" in t or "error[" in t: return "BUILD_ERROR", t[-600:]
    if r.returncode == 0: return "SURVIVED", [l for l in t.splitlines() if l.startswith("test result")][-1]
    return "KILLED", ", ".join(red) or t[-300:]
if __name__ == "__main__":
    sync(); only = sys.argv[1:]
    with open(OUT, "a", encoding="utf-8") as out:
        def say(l): print(l, flush=True); out.write(l + "\n"); out.flush()
        s, d = test(); say(f"unchanged: {'GREEN' if s == 'SURVIVED' else s} ({d})")
        if s != "SURVIVED": sys.exit(2)
        for n, m in MUT.items():
            if only and not any(o in n for o in only): continue
            f, old, new, nth, of = (*m, 1, 1)[:5] if len(m) == 3 else m
            p = M / f; b = p.read_bytes(); t = b.decode("utf-8").replace("\r\n", "\n")
            assert t.count(old) == of, (n, t.count(old))
            parts = t.split(old); t2 = old.join(parts[:nth]) + new + old.join(parts[nth:])
            try:
                p.write_text(t2, encoding="utf-8", newline="\n"); s, d = test()
            finally: p.write_bytes(b); os.utime(p)
            say(f"{s:12} {n}: {d}")
