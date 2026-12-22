"""C-6b's off-gates against the records. Run: python -I compare_off.py <evidence dir> <dir of gates_off.sh's logs>

GT-switch: the dump without this step's key and without `causal_tail` (added after lane A's record) must hash to lane A's.
GT-world: every line but the seven `params` folds, which hold the whole parameter table, must equal the C-2 preparation's."""
import hashlib, pathlib, re, sys
ev, g = map(pathlib.Path, sys.argv[1:3])
rd = lambda p: p.read_text(encoding="utf-8", errors="replace")
bad = 0
want = rd(ev / "refactor-r2-0-2026-12-21/lane-a/final_gt_switch.sha256").split()
log = rd(g / "switch_dump.log")
for tag in "AENK":
    v = [x.rstrip("\r") for x in re.findall(rf"DUMP{tag}\|(.*)", log)]
    own = [x for x in v if "own_age" in x]
    h = hashlib.sha256(("\n".join(x for x in v if "own_age" not in x and "causal_tail" not in x) + "\n").encode()).hexdigest()
    bad += h not in want
    print(f"GT-switch DUMP{tag}: {len(v)} lines, this step's {own}; the rest", "equal" if h in want else "NOT EQUAL")
key = lambda t: {l.rsplit("|", 1)[0]: l.rsplit("|", 1)[1].strip() for l in re.findall(r"WDIG\|\S+\|\S+\|[0-9a-f]+", t)}
old, new = key(rd(ev / "refactor-r1.5-c2-prep-2026-12-22/world_lines.txt")), key(rd(g / "world_digest.log"))
diff = sorted(k for k in old if new.get(k) != old[k])
bad += any(not k.endswith("|params") for k in diff) or set(old) != set(new)
print(f"GT-world: {len(old)} recorded, {len(new)} printed, {len(old) - len(diff)} equal; moved: {len(diff)}: {diff[:8]}")
print("ALL EQUAL" if not bad else "NOT EQUAL")
sys.exit(bool(bad))
