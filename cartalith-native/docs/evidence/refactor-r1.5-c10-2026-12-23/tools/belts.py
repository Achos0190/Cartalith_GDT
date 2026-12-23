"""The belt study's bars with the continents' cover off and on (C-10), on finished worlds: `MOUNTAIN_BELT_REALISM_STUDY.md` section 7.2 (B1 to B8, B10, B11,
B13) by the study's own readers, unchanged, and section 11.11's (G5 to G7, G10, G11, G13 to G15) by CB-7's, with "rock-blind" read as cover off.
  py -3.11 belts.py run <mrb_belts exe> <scratch dir> <out jsonl> <world:seed,seed> ...   one world at a time; its dumps are deleted before the next
  py -3.11 belts.py table <jsonl>
Two arms, `c0+sh+rk` (what ships) and `c0+sh+rk+cv`. Must never write into an evidence folder but its own."""
import glob, json, os, re, shutil, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__)); EV = os.path.normpath(os.path.join(HERE, '..', '..')); STUDY = os.path.join(EV, 'mountain-belt-study-2026-12-13', 'tools')
OFF, ON = 'c0+sh+rk', 'c0+sh+rk+cv'

def py(script, *a, env=None):
    r = subprocess.run([sys.executable, '-I', script, *a], capture_output=True, text=True, env=env)
    if r.returncode: print('READER FAILED', os.path.basename(script), r.stderr[-1500:], flush=True)
    return r.stdout

def read(world, seed, d, prints):
    import numpy as np
    os.environ.update(MBS_FIELDS=d, CB5_FIELDS=d, CB5_OUT=d + '/cb5'); os.makedirs(d + '/cb5', exist_ok=True)
    e = dict(os.environ); w = f'{world}_s{seed}'; out = dict(world=w, prints=prints); m = d + '/m'; os.makedirs(m, exist_ok=True)
    if world != 'world40k':
        code = f"import sys; sys.argv=['cb7bars.py', r'{d}', '{w}']; sys.path.insert(0, r'{EV}/causal-belts-cb7-rust-2026-12-20/tools'); import cb7bars, json; cb7bars.BLIND, cb7bars.ROCK = '{OFF}', '{ON}'; print('JSON', json.dumps(cb7bars.world('{w}'), default=str))"
        r = subprocess.run([sys.executable, '-I', '-c', code], capture_output=True, text=True, env=e); g = re.search(r'^JSON (.*)$', r.stdout, re.M)
        out['cb7'] = json.loads(g[1]) if g else dict(failed=r.stderr[-600:])
        # The study's readers take every sidecar for a world: only the two worlds' own stay.
        for f in glob.glob(d + '/*.json'):
            if os.path.basename(f) not in (f'{w}_{OFF}.json', f'{w}_{ON}.json'): os.remove(f)
        py(os.path.join(STUDY, 'run_port.py'), m, w + '_*', env=e)
        out['study'] = {r['label'].rsplit('_', 1)[1]: r for f in glob.glob(m + '/port_metrics_*.json') for r in json.load(open(f))}
        for name, tool in (('fold', 'mountain-belt-br3-2026-12-14/tools/br3_measure.py'), ('width', 'mountain-belt-br2-2026-12-13/tools/br2_measure.py')):
            py(os.path.join(EV, tool), d, f'{m}/{name}.json', w + '_*', env=e)
            if os.path.exists(f'{m}/{name}.json'): out[name] = json.load(open(f'{m}/{name}.json'))
    else:
        sys.path.insert(0, STUDY); import dem, planet; dem.FIELDS = d; out['planet'] = {}
        for a in (OFF, ON):
            h, meta = dem.port(f'{w}_{a}'); h = np.nan_to_num(h.astype(float)); res = meta['km'] / meta['gw']; lat = 90 - (np.arange(h.shape[0]) + 0.5) * 180 / h.shape[0]
            hb = np.where((np.abs(lat) < 60)[:, None], h, -1.0)
            out['planet'][a] = dict(hyps60=planet.hyps(hb, np.ones_like(h)), b2000=planet.bodies(hb, 2000, res, lambda _r: res, wrap=True), land=float((h > 0).mean()), p50=float(np.median(h[h > 0])))
    return out

def run(exe, scratch, dst, specs):
    for spec in specs:
        world, seeds = spec.split(':')
        for seed in seeds.split(','):
            d = scratch.replace('\\', '/') + '/fields'; shutil.rmtree(d, ignore_errors=True); os.makedirs(d)
            e = dict(os.environ, MRB_WORLDS=world, MRB_SEEDS=seed, MRB_ARMS=OFF + ';' + ON, MRB_FIELDS=d, RAYON_NUM_THREADS='3')
            if world != 'world40k': e['MRB_STAGES'] = '1'
            r = subprocess.run([exe, 'measure_multi_ridge_belts', '--ignored', '--nocapture', '--test-threads', '1'], capture_output=True, text=True, env=e, cwd=os.path.join(EV, '..', '..', 'crates', 'cartalith-godot'))
            if r.returncode: print('HARNESS FAILED', spec, r.stdout[-800:], r.stderr[-800:], flush=True); continue
            got = read(world, seed, d, [l for l in r.stdout.splitlines() if re.search(r'CB-7 ground|terrain land', l)])
            open(dst, 'a').write(json.dumps(got, default=str) + '\n'); print('done', world, seed, flush=True); shutil.rmtree(d, ignore_errors=True)

def table(path):
    R = [json.loads(l) for l in open(path)]
    BARS = [('B1 coherence', 'study', 'coherence_med', .10, .45), ('B2 crests a 50 km', 'study', 'crests_per_50km_med', 3, 6), ('B3 ridge p90 km', 'study', 'ridge_len_p90_km', 35, 70), ('B4 ends a 100 km', 'study', 'ridge_ends_per_100km', 6, 12), ('B5 spacing km', 'study', 'spacing_med_km', 5, 12),
            ('B6 width km', 'study', 'belt_width_med_km', 90, 220), ('B7 slope m/km', 'study', 'belt_slope_med_m_per_km', 0, 55), ('B8 rivers a 100 km', 'study', 'dr_crossings_per_100km', .15, .8),
            ('B1 on fold belts', 'fold', 'coherence_med', .10, .45), ('B2 on fold belts', 'fold', 'crests_per_50km_med', 3, 6), ('B3 on fold belts', 'fold', 'ridge_len_p90_km', 35, 70), ('B4 on fold belts', 'fold', 'ridge_ends_per_100km', 6, 12), ('B5 on fold belts', 'fold', 'spacing_med_km', 5, 12)]
    reg = [r for r in R if 'study' in r]; ok = lambda v, lo, hi: v == v and v is not None and lo <= v <= hi; lost = []
    get = lambda r, src, arm, k: (r['study'].get(arm, {}) if src == 'study' else r.get('fold', {}).get(f"{r['world']}_{arm}", {}).get('fold', {})).get(k)
    print('Cover off > on; * a miss of the bar\n' + f"{'':21}" + ''.join(f"{r['world'].replace('region', ''):>17}" for r in reg))
    for n, src, k, lo, hi in BARS:
        row = f'{n:21}'
        for r in reg:
            a, b = get(r, src, OFF, k), get(r, src, ON, k)
            if a is None or b is None: row += f"{'-':>17}"; continue
            oa, ob = ok(a, lo, hi), ok(b, lo, hi); f = '{:.2f}' if hi < 2 else '{:.1f}'
            row += f"{f.format(a) + ('' if oa else '*') + ' > ' + f.format(b) + ('' if ob else '*'):>17}"
            if oa != ob: lost.append((n, r['world'], 'LOST' if oa else 'gained', a, b))
        print(row + f'   {lo} to {hi}')
    print('\nCB-7\'s bars, on over off where a ratio')
    for r in reg:
        c = r['cb7']
        if 'failed' in c: print(r['world'], 'no reading:', c['failed'][-160:].replace('\n', ' ')); continue
        print(f"{r['world']:22} coherence {c['blind']['coh']} > {c['rock']['coh']}; outlet bar fails {len(c['blind']['fail'])} > {len(c['rock']['fail'])} {c['rock']['fail']}; stuck {c['blind']['stuck']} > {c['rock']['stuck']}; land {c['b13a']:+}, plains {100 * c['b13b']:+.1f} %; G6 lift {c.get('g6_lift')}; G10 {c.get('g10_ratio')}; G11 {c.get('g11_speckle')}; G13 forearc {c.get('g13')} {c.get('g13_ratio')}; G14 {c.get('g14')}; G15 {c.get('g15_ratio')}")
    print()
    for r in reg:
        for l in r['prints']:
            if 'CB-7 ground' in l: print(re.sub(r'.*?(region\S+ \S+ \S+):.*?(G4.*)', r'\1 \2', l)[:330])
    print('\nPlanets: B10 (4 to 8 % of the land over 2 km, at most 3 over 4), B11 (largest body over 2 km at most 6 M km2 and 8 000 km; at least 3 of 0.25 M km2)')
    for r in R:
        if 'planet' not in r: continue
        s = []
        for a in (OFF, ON):
            p = r['planet'][a]; t = p['b2000']['top']; s.append(f"{100 * p['hyps60']['>2km']:.2f} / {100 * p['hyps60']['>4km']:.2f} %, {t[0]['area_km2'] / 1e6:.2f} M km2, {t[0]['length_km']:.0f} km, {sum(b['area_km2'] >= 2.5e5 for b in t)} bodies, land {p['land']:.4f}, middle {p['p50']:.0f} m" if t else 'none')
        print(f"{r['world']:20} {s[0]}  >  {s[1]}")
    print('\nBars whose verdict changes:'); [print('  %s %s: %s, %.3g > %.3g' % (n, w, v, a, b)) for n, w, v, a, b in lost] or print('  none')

if __name__ == '__main__':
    (run if sys.argv[1] == 'run' else table)(*(sys.argv[2:5] + [sys.argv[5:]] if sys.argv[1] == 'run' else sys.argv[2:]))
