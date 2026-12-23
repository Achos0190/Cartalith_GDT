"""Which planned moves would point upward in the crate order (FABLE_REVIEW.md, section 3). Reads two committed files.

Usage, from the repository root: python -I <this file>

It gives every file of `module_deps.txt` the target crate of `REFACTOR_PLAN.md` section 4.1, with the corrections of
this folder's README (FIX below), and prints every name a file uses whose home ranks above the file's own.

Limits, so the result is a LOWER BOUND: `module_deps.txt` does not see a glob import or an unqualified call; a file
with a mixed target ("godot + app") is cut by hand at its step and is NOT ranked here (the count is printed); the homes
of items defined in `lib.rs` are the ones in SYM, typed in by hand from the plan's section 4.2.
"""
import os, re

HERE = os.path.dirname(os.path.abspath(__file__))
plan = open('REFACTOR_PLAN.md', encoding='utf-8').read()
deps = open(os.path.join(HERE, '..', 'module_deps.txt'), encoding='utf-8').read().splitlines()

tgt = {m.group(1): m.group(2).strip()
       for m in re.finditer(r'^\| `([a-z_0-9/]+\.rs)` \| *[\d ]+ \| *[^|]*\| *([^|]*)\|', plan, re.M)}
FIX = {'info_tile.rs': 'render', 'river_leg_current_census.rs': 'app (tests)', 'town_river_census.rs': 'app (tests)',
       'llm_keystore.rs': 'godot', 'regen_keep.rs': 'civ', 'regen_turn.rs': 'godot + app', 'regen_bridge.rs': 'godot',
       'popout_close.rs': 'godot', 'world_digest.rs': 'app (tests)', 'export_digest.rs': 'render (tests)',
       'info_tile_digest.rs': 'render (tests)', 'gate_world.rs': 'render (tests)', 'regen_keep_tests.rs': 'civ (tests)',
       'rock_column_tests.rs': 'civ (tests)', 'seam_wiring_tests.rs': 'app (tests)'}
tgt.update(FIX)
RANK = {'llm': 1, 'engine': 5, 'civ': 6, 'render': 7, 'app': 8, 'godot': 9}
# `with_call_args` and `reference_grid_h` have no home in the plan ("wherever their callers land"): ranked as glue here,
# so that every file below glue that uses them is printed.
SYM = {'CivData': 6, 'KeptCiv': 6, 'CivRebuild': 6, 'CivRebuilt': 6, 'SettlementExplanation': 6, 'compute_civilisation': 6,
       'coarse_ocean_wind_fields': 6, 'civ_river_network': 6, 'map_river_network': 6, 'civ_merge': 6, 'CIV_FACTION_COUNT': 6,
       'WorldGen': 9, 'WorldSource': 8, 'gen_watch': 9, 'with_call_args': 9, 'reference_grid_h': 9}

def rank(t):
    t = t.replace('(tests)', '').strip()
    return None if '+' in t else RANK.get(t)

ranked = mixed = norow = 0
for line in deps:
    m = re.match(r'(\S+\.rs) (\d+) test (\d+) crate: ([^|]*)\|', line)
    if not m:
        continue
    f, t = m.group(1), tgt.get(m.group(1))
    if t is None:
        norow += 1
        print('NO ROW', f)
        continue
    rf = rank(t)
    if rf is None:
        mixed += 1
        continue
    ranked += 1
    for d in filter(None, m.group(4).strip().split(',')):
        if d in SYM:
            rd, where = SYM[d], d
        elif d + '.rs' in tgt and rank(tgt[d + '.rs']) is not None:
            rd, where = rank(tgt[d + '.rs']), d + ' [' + tgt[d + '.rs'] + ']'
        else:
            continue
        if rd > rf:
            print('UP', f, '[' + t + ']', '->', where)
print('files ranked', ranked, '| mixed target, not ranked', mixed, '| no row', norow)
