"""GT-world carry-over mutants (R2-0 lane A fix, verifier finding). For each of the six lines `civ_merge`'s
Downstream arm uses to carry user-made state across, comment that one line out, run GT-world once, and record which
WDIG lines moved against the clean run. Exact literal, located inside the Downstream arm only (the Replace arm repeats
the roster line), asserted to occur there once; restored in `finally` and the file hash re-checked after each.
Usage: python -I gt_world_carry_mutants.py <cartalith-native dir> <clean WDIG file> <out file>"""
import hashlib, os, subprocess, sys
root, clean_path, out_path = sys.argv[1:4]
lib = os.path.join(root, 'crates', 'cartalith-godot', 'src', 'lib.rs')
LINES = ["fresh.timeline = old.timeline;", "fresh.year = old.year;", "fresh.faction_roster = old.faction_roster;",
         "fresh.religions = old.religions;", "fresh.place_extras = old.place_extras;", "fresh.names_tracked = old.names_tracked;"]
clean = [l for l in open(clean_path, encoding='utf-8').read().splitlines() if l.startswith('WDIG|')]
env = dict(os.environ, CARGO_TARGET_DIR='C:/cw/g0a2-target')
out = open(out_path, 'w', encoding='utf-8', newline='\n')
for target in LINES:
    orig = open(lib, 'rb').read(); h0 = hashlib.sha256(orig).hexdigest(); s = orig.decode()
    start = s.index("CivRebuild::Downstream | CivRebuild::Villages => {"); assert s.count("CivRebuild::Downstream | CivRebuild::Villages => {") == 1
    end = s.index("CivRebuild::Replace =>", start)
    arm = s[start:end]; assert arm.count(target) == 1, target
    i = start + arm.index(target)
    mutated = s[:i] + "// MUTANT " + s[i:]
    try:
        open(lib, 'wb').write(mutated.encode())
        r = subprocess.run(['cargo', 'test', '-j', '4', '--release', '-p', 'cartalith-godot', '--lib', 'world_digest::world_digest', '--',
                            '--exact', '--ignored', '--nocapture', '--test-threads', '1'], cwd=root, capture_output=True, env=env)
        text = r.stdout.decode('utf-8', 'replace')
        got = [l.rstrip('\r') for l in text.splitlines() if 'WDIG|' in l]
        got = [l[l.index('WDIG|'):] for l in got]
    finally:
        open(lib, 'wb').write(orig)
        assert hashlib.sha256(open(lib, 'rb').read()).hexdigest() == h0
    moved = sorted(set(got) - set(clean))
    out.write(f"== mutant: `{target}` commented out of civ_merge's Downstream arm; rc {r.returncode}; {len(got)} lines; restored {h0[:12]}\n")
    out.write(("\n".join(moved) if moved else "(none: SURVIVED)") + "\n")
    out.flush(); print(target, 'moved', len(moved))
