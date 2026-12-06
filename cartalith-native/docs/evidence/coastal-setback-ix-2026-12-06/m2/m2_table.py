"""m2_table.py DIR: Ruling IX point 3 at 384, per seed: river towns recording floodplain with urban_coarse_terrace off and on, how many
walked to a terrace, the walked towns' recorded distance and housing, markets that moved, guard refusals, and coastal towns that now say
"no reading". Reads DIR/off and DIR/on (cs0_probe.gd dumps)."""
import json, sys, glob, os, statistics
root = sys.argv[1]
def load(p):
    out = {}
    f = open(p, encoding='utf-8'); next(f)
    for line in f:
        r = json.loads(line); d = r.get('d') or {}
        out[r['i']] = dict(sb=d.get('setback'), market=d.get('market'), kind=r['kind'], pop=d.get('pop'), tgt=d.get('pop_target'), refused=d.get('setback_refused'), laid='d' in r, coastal=r.get('coastal'))
    return out
tot = dict(rec=0, walked=0, moved=0, ref=0)
for p in sorted(glob.glob(root + '/off/w*_384.jsonl')):
    seed = os.path.basename(p).split('_')[0][1:]
    a, b = load(p), load(os.path.join(root, 'on', os.path.basename(p)))
    riv = lambda D: [i for i, v in D.items() if v['sb'] and v['sb'].get('water') == 'river']
    walked = [i for i in riv(b) if b[i]['sb'].get('to_m') is not None]
    moved = [i for i in a if a[i]['market'] != b[i]['market']]
    dist = sorted(b[i]['sb']['to_m'] for i in walked)
    housed = lambda D, i: 100.0 * D[i]['pop'] / D[i]['tgt'] if D[i]['pop'] is not None and D[i]['tgt'] else float('nan')
    worse = [i for i in walked if housed(b, i) < housed(a, i) - 10]
    print('seed %s: towns %d laid %d | river records off %d (walked %d) on %d (walked %d) | markets moved %d | refused off %d on %d | walked setback m: min %.0f median %.0f max %.0f | walked towns housed median off %.0f %% on %.0f %% | walked towns housing down over 10 points %s | kinds %s' % (
        seed, len(a), sum(v['laid'] for v in a.values()), len(riv(a)), sum(1 for i in riv(a) if a[i]['sb'].get('to_m') is not None), len(riv(b)), len(walked), len(moved),
        sum(1 for v in a.values() if v['refused']), sum(1 for v in b.values() if v['refused']), dist[0] if dist else float('nan'), statistics.median(dist) if dist else float('nan'), dist[-1] if dist else float('nan'),
        statistics.median([housed(a, i) for i in walked]) if walked else float('nan'), statistics.median([housed(b, i) for i in walked]) if walked else float('nan'), worse, sorted({b[i]['kind'] for i in walked})))
    assert set(moved) <= set(walked) | {i for i in a if a[i]['refused'] != b[i]['refused']}, ('a market moved that did not walk', sorted(set(moved) - set(walked)))
    tot['rec'] += len(riv(a)); tot['walked'] += len(walked); tot['moved'] += len(moved); tot['ref'] += sum(1 for v in b.values() if v['refused'])
print('all seeds: floodplain river records %(rec)d, walked to a terrace %(walked)d, markets moved %(moved)d, guard refusals with the switch on %(ref)d' % tot)
