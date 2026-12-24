"""Literal mutants of belief_map.rs: each must turn a test red. Restores the file in `finally`. Arguments: only the mutants whose text holds one of them."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "../../../../.."))
F = os.path.join(ROOT, "cartalith-native/crates/cartalith-civ/src/belief_map.rs")
M = [
 ("if self.shares[i] > self.shares[best] {", "if self.shares[i] >= self.shares[best] {"),
 ("if u < 1.0 {", "if u < 4.0 {"),
 ("let w = t.people * k;", "let w = k;"),
 ("if wrap && dx > width - dx {", "if false && dx > width - dx {"),
 ("t.people > 0.0\n", "t.people >= 0.0\n"),
 ("|| !self.land[cy * self.gw + cx]", "|| false"),
 ("let k = (1.0 - u) * (1.0 - u);", "let k = 1.0;"),
 ("pub const SHARE_FULL: f64 = 0.95;", "pub const SHARE_FULL: f64 = 0.9;"),
 ("pub const HATCH_FULL: f64 = 0.55;", "pub const HATCH_FULL: f64 = 0.5;"),
 ("self.shares[i] > 0.0 && best", "self.shares[i] >= 0.0 && best"),
 ("pub const LATTICE_MIN_KM: f64 = 4.0;", "pub const LATTICE_MIN_KM: f64 = 5.0;"),
 ("pub const REACH_NN_FACTOR: f64 = 1.5;", "pub const REACH_NN_FACTOR: f64 = 1.4;"),
 ("if has_second { 1.0 - smoothstep", "if true { 1.0 - smoothstep"),
 ("Some(Mix { shares: acc, coverage: sk.min(1.0) })", "Some(Mix { shares: acc, coverage: 1.0 })"),
 ("if sw <= 0.0 {\n            return None;", "if sw < 0.0 {\n            return None;"),
 ("pub const FILL_FLOOR: f64 = 0.34;", "pub const FILL_FLOOR: f64 = 0.5;"),
 ("let w = t.people / (d * d);", "let w = 1.0 / (d * d);"),
 ("if lead != base || share[base] <= 0.0 {", "if share[base] <= 0.0 {"),
 ("*o = m.coverage * a + (1.0 - m.coverage) * b;", "*o = a;"),
 ("        self.mask[cy * self.gw + cx]\n", "        true\n"),
 ("let fc = FILL_FLOOR + (1.0 - FILL_FLOOR) *", "let fc = FILL_FLOOR + 0.0 *"),
 ("found.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));", "found.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));"),
]
orig = open(F, encoding="utf-8", newline="").read()
bad = 0
try:
    for a, b in M:
        if sys.argv[1:] and not any(o in a for o in sys.argv[1:]):
            continue
        a2 = a.replace("\n", "\r\n") if "\r\n" in orig else a
        assert orig.count(a2) == 1, ("not once", a)
        open(F, "w", encoding="utf-8", newline="").write(orig.replace(a2, b.replace("\n", "\r\n") if "\r\n" in orig else b))
        r = subprocess.run(["cargo", "test", "-p", "cartalith-civ", "--lib", "belief_map", "-q", "-j", "3"], cwd=os.path.join(ROOT, "cartalith-native"), capture_output=True, text=True)
        out = r.stdout + r.stderr
        status = "BUILD_ERROR" if "error[" in out or "could not compile" in out else ("KILLED" if r.returncode != 0 else "SURVIVED")
        if status != "KILLED": bad += 1
        print(status, "|", a.strip()[:60], flush=True)
finally:
    open(F, "w", encoding="utf-8", newline="").write(orig)
sys.exit(1 if bad else 0)
