"""Runs the `#[ignore]`d tests that can meet C-4's switch (app defaults and a World Structure world) one by one, with a time limit each: the ones no gate runs and no pin holds off.
`list` names all 61; without it only the 11 that assert something about the world and need neither an output folder nor a quiet machine are run (`CHECKS`).
Prints one line a test. A test past its limit is stopped by its own process handle and reported as such, never as passed.
ignored.py <scratch dir> <limit in s> [list | <names>]   CARGO_TARGET_DIR must be set"""
import json, os, re, subprocess, sys, time
R, LIMIT = sys.argv[1], float(sys.argv[2]); os.makedirs(R + '/cwd_out', exist_ok=True)
W = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '..')).replace('\\', '/')
CHECKS = '''mountain_relief_civ_regression gf6_carve_bars gf6_carve_identity_hashes town_trace volcano_cx_bars va6_rare_kind_census c6b_crater_census gf5_bars
nwprev_overlap nwprev_generate_identity bench_census'''.split()
MORE = sys.argv[3:]; ONLY = None if MORE == ['list'] else MORE or CHECKS
FILES = {('cartalith-civ', t): f for t, f in (('mountain_relief_civ', ['tests/mountain_relief_civ.rs']), ('civ_it', ['tests/civ_it/gf6_carve.rs', 'tests/civ_it/volcano_cx_bars.rs']))}
FILES |= {('cartalith-engine', 'cartalith_engine'): ['src/gpu_divergence_bench.rs', 'src/lib.rs']}
FILES |= {('cartalith-godot', t): f for t, f in (
    ('cartalith_godot', ['src/bake_bridge.rs', 'src/peak_refit_harness.rs', 'src/sea_site_census.rs']), ('ki_frames', ['tests/ki_frames.rs']), ('mountain_relief', ['tests/mountain_relief.rs']),
    ('volcano_appearance', ['tests/volcano_appearance.rs', 'tests/support/crater_age_frames.rs']), ('params_it', ['tests/params_it/gf5_karst.rs', 'tests/params_it/nwprev_cost.rs']),
    ('render_it', [f'tests/render_it/{x}.rs' for x in ('co2_volcano_gullies', 'colour_paint_frames', 'lava_flows', 'terrain_streak_spike', 'zoom_detail_ladder')]))}
IGN = re.compile(r'#\[ignore[^\]]*\](?:\s*(?:#\[[^\]]*\]|//[^\n]*))*\s*(?:pub )?fn (\w+)')
o = subprocess.run(['cargo', 'test', '-j', '3', '--workspace', '--no-run', '--message-format=json'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace').stdout
exe = {}
for l in o.splitlines():
    if l.startswith('{') and (m := json.loads(l)).get('executable') and m['profile']['test']: exe[(re.search(r'crates/([\w-]+)', m['manifest_path'].replace('\\', '/'))[1], m['target']['name'])] = m['executable']
n = {'passed': 0, 'FAILED': 0, 'over the limit': 0, 'needs a folder': 0}
for (crate, target), files in FILES.items():
    e = exe[(crate, target)]; cwd = f'{W}/crates/{crate}'
    names = {x.rsplit(': ', 1)[0] for x in subprocess.run([e, '--list', '--ignored'], cwd=cwd, capture_output=True, text=True).stdout.splitlines() if x.endswith(': test')}
    want = {t for f in files for t in IGN.findall(open(f'{cwd}/{f}', encoding='utf-8').read())}
    full = sorted(x for x in names if x.rsplit('::', 1)[-1] in want); lost = want - {x.rsplit('::', 1)[-1] for x in full}
    if lost: print('NOT FOUND', target, lost)
    for t in full:
        if ONLY is None: print(f'{target}::{t}'); continue
        if t.rsplit('::', 1)[-1] not in ONLY: continue
        log = f'{R}/{target}__{t.replace("::", "__")}.txt'; t0 = time.time()
        env = {**os.environ, 'CARGO_MANIFEST_DIR': cwd.replace('/', '\\'), 'RAYON_NUM_THREADS': '3', 'TEMP': R + '/cwd_out', 'TMP': R + '/cwd_out'}
        with open(log, 'w', encoding='utf-8') as f:
            p = subprocess.Popen([e, t, '--exact', '--ignored', '--nocapture', '--test-threads', '1'], cwd=cwd, stdout=f, stderr=subprocess.STDOUT, env=env)
            try: r = 'passed' if p.wait(LIMIT) == 0 else 'FAILED'
            except subprocess.TimeoutExpired: p.kill(); p.wait(); r = 'over the limit'
        s = open(log, encoding='utf-8', errors='replace').read()
        if r == 'passed' and '1 passed' not in s: r = 'FAILED'
        why = re.search(r'panicked at[^\n]*\n[^\n]*', s) if r == 'FAILED' else None
        if why and re.search(r'[A-Z0-9]+_OUT', why[0]): r = 'needs a folder'  # a maker of pictures, not a check: it stops at once without its output folder
        n[r] += 1
        print(f'{r:15} {time.time() - t0:5.0f} s  {target}::{t}  {why[0][:260] if why else ""}'.replace('\n', ' '), flush=True)
print(n)
