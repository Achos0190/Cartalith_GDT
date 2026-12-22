"""The LC-31 verifier's own mutants (none is one of the lane's 17): an exact literal that occurs once, the source restored in `finally`,
a control before and after, BUILD ERROR told from KILLED. Tests run: hydrology's and terrain's own unit tests and the engine's ordinary
(not ignored) tests of `stage_reference`, which hold the causal invariants on generated worlds.   mutants_v.py <workspace>"""
import re, subprocess, sys
W = sys.argv[1] + '/'
H, T = 'crates/cartalith-hydrology/src/lib.rs', 'crates/cartalith-terrain/src/orogen.rs'
CORNERS = '[(x.wrapping_sub(1), y.wrapping_sub(1)), (x + 1, y.wrapping_sub(1)), (x.wrapping_sub(1), y + 1), (x + 1, y + 1)]'
M = [
 ('the discharge is not floored at one cell of rain', H, 'f64::from(self.flow[i]).max(1.0)', 'f64::from(self.flow[i]).max(0.0)'),
 ('the breach may cut a wall outside its mask', T, 'if mask[wall] == FLANK_FLANK && field[wall] > level {', 'if field[wall] > level {'),
 ('the breach opens the two corners on the north-west to south-east line only', T, CORNERS, '[(x.wrapping_sub(1), y.wrapping_sub(1)), (x + 1, y + 1)]'),
 ('a diagonal step across the world seam is not seen by the carve', H, '(dx == 1 || (world && dx == w - 1))\n    };', '(dx == 1 || (false && dx == w - 1))\n    };'),
 ('the cell beside a step may go below the land floor', H, 'let target = if cur >= sea { f.max(land_floor) } else { f };', 'let target = f;'),
 ('the last step is also opened for a river that ends in a lake', H, '.filter(|_| !kept.contains(&end))', '.filter(|_| true)'),
 ('the bed depth is taken off after the fall, not before', H, '(terrain - grade.map_or(0.0, |g| g.depth(i))).min(want)', 'terrain.min(want) - grade.map_or(0.0, |g| g.depth(i))'),
 ('a diagonal step is twice as long', H, 'if diagonal { std::f64::consts::SQRT_2 } else { 1.0 }', 'if diagonal { 2.0 } else { 1.0 }'),
 ('the fall is left in metres, not in units of the height field', H, 'power(self.discharge_m3s(i), 1.0 / 6.0)) / self.unit_m', 'power(self.discharge_m3s(i), 1.0 / 6.0))'),
 ('Lacey in the constant of the imperial text', H, 'const LACEY_SLOPE: f64 = 3340.0;', 'const LACEY_SLOPE: f64 = 1830.0;'),
 ('the breach re-opens a cell that is already closed', T, 'let j = ny * gw + nx;\n            if closed[j] || mask[j] != FLANK_FLANK {', 'let j = ny * gw + nx;\n            if mask[j] != FLANK_FLANK {'),
 ('the breach cuts to the sea level itself', T, 'f32::from_bits(sea_bits + 1)', 'f32::from_bits(sea_bits)'),
 ('a valley may be wider than four units', H, '.min(4.0)\n}', '.min(8.0)\n}'),
 ('the valley taper may exceed one', H, '(valley_half_width(self.order[i]) / valley_half_width(self.order[last])).min(1.0)', '(valley_half_width(self.order[i]) / valley_half_width(self.order[last]))'),
]
Q = ['--config', 'profile.lc31g.inherits="release"', '--config', 'profile.lc31g.lto=false', '--config', 'profile.lc31g.codegen-units=16', '--profile', 'lc31g']
# Tier 1: every ordinary test of the four crates the rule touches (no name filter; the lane's own filter is not used). Tier 2, only for what
# tier 1 does not kill: the ignored causal record (`stage_reference_worlds_causal`, six generated worlds, `--features stage-trace`).
TIERS = [[['cargo', 'test', '-j', '3'] + Q + ['-p', 'cartalith-hydrology', '-p', 'cartalith-terrain', '--lib', '--no-fail-fast', '--', '--test-threads', '3'],
          ['cargo', 'test', '-j', '3'] + Q + ['-p', 'cartalith-engine', '--lib', '--test', 'stage_graph', '--test', 'stage_reference', '--no-fail-fast', '--', '--test-threads', '3'],
          ['cargo', 'test', '-j', '3'] + Q + ['-p', 'cartalith-civ', '--test', 'civ_it', '--no-fail-fast', '--', '--test-threads', '3', 'carve', 'river', 'volcano_cx']],
         [['cargo', 'test', '-j', '3'] + Q + ['-p', 'cartalith-engine', '--features', 'stage-trace', '--test', 'stage_reference', '--', '--include-ignored', '--test-threads', '3', 'stage_reference_worlds_causal']]]
def run(tier):
    out = []
    for c in TIERS[tier]:
        r = subprocess.run(c, cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace'); t = r.stdout + r.stderr
        if 'could not compile' in t: return ['BUILD ERROR ' + ' / '.join(re.findall(r'^error.*', t, re.M))[:300]]
        assert 'test result' in t, t[-1500:]
        out += re.findall(r'^test (\S+) \.\.\. FAILED', t, re.M)
        if not out and re.search(r'test result: FAILED|error: test failed', t): out += ['(a failure with no test name)']
        if out: break
    return sorted(set(out))
if __name__ == '__main__':
    base = run(0) + run(1); print('control before:', base, flush=True); bad = ordinary = 0
    for name, f, a, b in M:
        raw = open(W + f, 'rb').read(); crlf = b'\r\n' in raw; t = raw.decode().replace('\r\n', '\n'); assert t.count(a) == 1, (name, t.count(a))
        try:
            t = t.replace(a, b); open(W + f, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode())
            red = [x for x in run(0) if x not in base]; tier = 'ordinary tests'
            if not red: red = [x for x in run(1) if x not in base]; tier = 'the ignored causal record only'
        finally: open(W + f, 'wb').write(raw)
        v = 'BUILD ERROR' if red and red[0].startswith('BUILD') else 'KILLED' if red else 'SURVIVED'; bad += v != 'KILLED'; ordinary += v == 'KILLED' and tier == 'ordinary tests'
        print(f'{v:9} {name} -- {tier if red else "nothing red"}: {", ".join(red)[:300]}', flush=True)
    print('control after:', run(0) + run(1)); print(len(M), 'mutants,', bad, 'not killed,', ordinary, 'killed by ordinary tests')
