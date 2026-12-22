"""LC-31's mutants: an exact literal found once, the source restored in `finally`, a green control before and after, BUILD ERROR told from KILLED.
  mutants.py <workspace> <debug|record>   debug: the ordinary tests; record: the causal record on small worlds (release, stage-trace)"""
import re, subprocess, sys
W, WHICH = sys.argv[1] + '/', sys.argv[2]
H, T, C, L = ['crates/cartalith-' + x for x in ('hydrology/src/lib.rs', 'terrain/src/orogen.rs', 'engine/src/stages/carve.rs', 'engine/src/tails.rs')]
M = {'debug': [
  ('the fall is taken for a tenth of the distance', H, 'self.cell_km * 1000.0 * if diagonal', 'self.cell_km * 100.0 * if diagonal'),
  ('a diagonal step falls like a straight one', H, 'if diagonal { std::f64::consts::SQRT_2 } else { 1.0 }', 'if diagonal { 1.0 } else { 1.0 }'),
  ('a big river falls by the square root of its discharge', H, 'power(self.discharge_m3s(i), 1.0 / 6.0)', 'power(self.discharge_m3s(i), 0.5)'),
  ('the bed has no depth', H, 'BED_DEPTH_C * power(self.discharge_m3s(i), BED_DEPTH_F) / self.unit_m', '0.0 * power(self.discharge_m3s(i), BED_DEPTH_F) / self.unit_m'),
  ('a valley is as wide at its head as at its mouth', H, '(valley_half_width(self.order[i]) / valley_half_width(self.order[last])).min(1.0)', '1.0 + 0.0 * valley_half_width(self.order[i]) * valley_half_width(self.order[last])'),
  ('a last diagonal step stays shut', H, 'connect(fld, &mut out, (x, y), (to % w, to / w), f);', 'let _ = (&connect, x, y, to, f);'),
  ('a mouth on a held coast stays behind its sill', H, 'if grade.is_some() && from >= sea { land_floor.min(from) }', 'if grade.is_some() && from >= sea { land_floor }'),
  ('the planner and the carve read two rivers', H, 'pub const BED_DEPTH_C: f64 = 0.27;', 'pub const BED_DEPTH_C: f64 = 0.28;'),
  ('a wall is cut under the bed beside it', T, 'let level = field[c].max(field[j])', 'let level = field[c].min(field[j])'),
  ('a wall is cut down to the sea', T, 'f32::from_bits(sea_bits + 1)', '0.0'),
  ('no corner is opened', T, 'if !corners {', 'if corners || !corners {'),
  ("the causal order carves by the reference's rule", L, 'traced, Causal(true), &mut st.geology', 'traced, Causal(false), &mut st.geology'),
  ("the causal order breaches by the reference's rule", L, 's.volcanic_field, Causal(true), &mut st.field', 's.volcanic_field, Causal(false), &mut st.field'),
  ("the reference's order carves by the causal rule", L, 'traced, Causal(false), &mut st.geology', 'traced, Causal(true), &mut st.geology'),
 ], 'record': [
  ('the height scale forgets the sea level', C, 'unit_m: p.peak_m / (1.0 - sea_level) }', 'unit_m: p.peak_m }'),
  ('a cell is measured by the rows', C, 'cell_km: p.map_width_km / gw as f64', 'cell_km: p.map_width_km / gh as f64'),
  ('the discharge counts double', C, 'let grade = RiverGrade { order: &order,', 'let flow: Vec<f32> = flow.iter().map(|q| q * 2.0).collect();\n            let grade = RiverGrade { order: &order,'),
 ]}[WHICH]
CMD = {'debug': [['cargo', 'test', '-j', '3', '-p', 'cartalith-hydrology', '-p', 'cartalith-terrain', '-p', 'cartalith-engine', '-p', 'cartalith-civ', '--no-fail-fast', '--lib', '--test', 'stage_graph', '--test', 'stage_reference', '--test', 'civ_it', '--', '--test-threads', '3',
                  'river', 'valley', 'mouth', 'canyon', 'breach', 'carve', 'causal_no_river_bed', 'the_placements', 'the_planner_and']],
       'record': [['cargo', 'test', '-j', '3', '--config', 'profile.lc31.inherits="release"', '--config', 'profile.lc31.lto=false', '--config', 'profile.lc31.codegen-units=16', '--profile', 'lc31', '-p', 'cartalith-engine', '--features', 'stage-trace', '--test', 'stage_reference', '--', '--include-ignored', '--test-threads', '3', 'stage_reference_worlds_causal']]}[WHICH]
def run():
    out = []
    for c in CMD:
        r = subprocess.run(c, cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace'); t = r.stdout + r.stderr
        if 'could not compile' in t: return ['BUILD ERROR ' + ' / '.join(re.findall(r'^error.*', t, re.M))[:300]]
        assert 'test result' in t, t[-1500:]
        out += re.findall(r'^test (\S+) \.\.\. FAILED', t, re.M)
    return sorted(set(out))
base = run(); print('control before:', base, flush=True); bad = 0
for name, f, a, b in M:
    raw = open(W + f, 'rb').read(); crlf = b'\r\n' in raw; t = raw.decode().replace('\r\n', '\n'); assert t.count(a) == 1, (name, t.count(a))
    try:
        t = t.replace(a, b); open(W + f, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode()); red = [x for x in run() if x not in base]
    finally: open(W + f, 'wb').write(raw)
    v = 'BUILD ERROR' if red and red[0].startswith('BUILD') else 'KILLED' if red else 'SURVIVED'; bad += v != 'KILLED'
    print(f'{v:9} {name} -- {", ".join(red)[:400]}', flush=True)
print('control after:', run()); print(len(M), 'mutants,', bad, 'not killed')
