"""Literal Rust mutants for the world-timeline change. Exact replace, occurs-once assert, restore in finally,
BUILD_ERROR separate from SURVIVED. Run: python -I rs_mutants.py"""
import os, subprocess, pathlib

ROOT = pathlib.Path("C:/cw/wt_vtworld/cartalith-native")
V = "crates/cartalith-vault/src/timelines.rs"
C = "crates/cartalith-civ/src/timeline_items.rs"
MUTANTS = [
    ("rs2 absent id written as null", V, "2026-12-06 has it.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]",
     "2026-12-06 has it.\n    #[serde(default)]", "cartalith-vault"),
    ("rs3 world table also under the item", V, "        .filter(|c| !is_world_link(decisions, vault_id, rel, c))\n", "", "cartalith-vault"),
    ("rs4 any Link counts as the world's", V, "            && d.entity_kind.as_deref() == Some(WORLD_KIND)\n", "", "cartalith-vault"),
    ("rs5 world row given an entity", C, "    EntityKind::parse(&r.entity_kind).zip(r.entity_id)",
     "    EntityKind::parse(&r.entity_kind).or(Some(EntityKind::Settlement)).zip(r.entity_id.or(Some(0)))", "cartalith-civ"),
]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/tgt_vtworld")
for name, f, a, b, crate in MUTANTS:
    p = ROOT / f
    orig = p.read_bytes()
    text = orig.decode("utf-8")
    assert text.count(a) == 1, (name, text.count(a))
    try:
        p.write_bytes(text.replace(a, b).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "-j", "4", "-p", crate, "--lib", "--", "world"], cwd=ROOT, env=env,
                           capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout + r.stderr
        if "error[" in out or "could not compile" in out:
            verdict = "BUILD_ERROR"
        elif r.returncode != 0 and "FAILED" in out:
            verdict = "KILLED"
        elif r.returncode == 0:
            verdict = "SURVIVED"
        else:
            verdict = "UNKNOWN rc=%d" % r.returncode
        failed = [l for l in out.splitlines() if l.startswith("test ") and "FAILED" in l]
        print(name, "->", verdict, failed[:3], flush=True)
    finally:
        p.write_bytes(orig)
