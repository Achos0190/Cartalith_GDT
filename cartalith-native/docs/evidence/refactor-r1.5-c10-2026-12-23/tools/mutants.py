"""C-10's mutants: each a literal that must occur once, built and tested alone, the file written back in `finally`. A mutant is killed when its tests
fail; one that does not compile is reported as such.  mutants.py <workspace> [names]"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; COV, GEO, SUB, SUR = 'cartalith-terrain/src/geology/cover.rs', 'cartalith-terrain/src/geology.rs', 'cartalith-engine/src/stages/substrate.rs', 'cartalith-engine/src/stages/surface.rs'
PLA = 'cartalith-terrain/src/planet_window.rs'
S = ['-p', 'cartalith-engine', '--lib', '--', 'stages::surface']
T = ['-p', 'cartalith-terrain', '--lib', '--', 'geology', 'planet_window']
E = ['-p', 'cartalith-engine', '--test', 'engine_it', '--', 'platform_cover']
G = ['-p', 'cartalith-engine', '--features', 'stage-trace', '--test', 'stage_graph', '--']
M = {
 'a noise in cells': (COV, 'let noise = |lattice: f64, k: usize| planet_noise(xk + wx,', 'let noise = |lattice: f64, k: usize| planet_noise(x as f64 + wx,', T),
 'the margin in cells': (COV, 'inp.world, inp.plates) * inp.frame.cell_km);', 'inp.world, inp.plates));', T),
 'the noise range': (COV, 'pub const BASIN_NOISE: (f64, f64) = (0.23, 0.77);', 'pub const BASIN_NOISE: (f64, f64) = (0.33, 0.77);', T),
 'no bare shield': (COV, 'let thick = laid.min(feather).max(0.0);', 'let thick = laid.max(0.0);', T),
 'a steep shield edge': (COV, 'pub const FEATHER_M_PER_KM: f64 = 5.0;', 'pub const FEATHER_M_PER_KM: f64 = 20.0;', T),
 'the beds upside down': (COV, 'pub const BED_SHARE: [f64; 3] = [0.2, 0.4, 0.4];', 'pub const BED_SHARE: [f64; 3] = [0.4, 0.4, 0.2];', T),
 'the boundary from the top of the cover': (COV, 'Some((beds[k + j].0, beds[k + j - 1].1 - depth_m))', 'Some((beds[k + j].0, beds[k + j - 1].1))', T),
 'two beds of one rock': (COV, 'beds[k..].iter().position(|b| b.0 != rock)', 'beds[k..].iter().position(|b| b.0 != rock || b.1 > beds[k].1)', T),
 'the hills of a shield wear shale': (COV, 'f64::from(self.depth_m[i]).max(0.0) + cut_m', 'f64::from(self.depth_m[i]) + cut_m', T),
 'height alone strips': (COV, 'zone::NONE => f64::from(self.old[i]),', 'zone::NONE => 1.0,', T),
 'an arch is young': (COV, 'zone::BASEMENT_ARCHES => 1.0,', 'zone::BASEMENT_ARCHES => 0.0,', T),
 'no flood level': (COV, 'pub const FLOOD_M: f64 = 200.0;', 'pub const FLOOD_M: f64 = 0.0;', T),
 'an arch keeps its beds': (COV, '(high_m - FLOOD_M).max(0.0) + f64::from(self.arch_m[i])', '(high_m - FLOOD_M).max(0.0)', T),
 'the sea floor counts': (COV, '((f64::from(z) - g.sea).max(0.0) * g.m_per_unit) as f32', '((f64::from(z) - g.sea) * g.m_per_unit) as f32', T),
 'valleys rise in the beds': (COV, '+ h - f64::from(dry[i])) as f32', '+ f64::from(dry[i]) - h) as f32', T),
 'the forearc wears a platform': (COV, 'matches!(zone_at(i), zone::FOREARC | zone::TRENCH)', 'matches!(zone_at(i), zone::TRENCH)', T),
 'the depths set twice': (COV, 'if !self.depth_m.is_empty() {', 'if self.depth_m.len() == 1 {', T),
 'the cut does not count': (GEO, 'c.cover.deep_m(i, c.cut_m.get(i).map_or(0.0, |&v| f64::from(v)))', 'c.cover.deep_m(i, c.cut_m.get(i).map_or(0.0, |&v| 0.0 * f64::from(v)))', T),
 'the boundary over the ground': (GEO, 'sub = below.map(|(r, metres)| (base(r), surface - m(metres)));', 'sub = below.map(|(r, metres)| (base(r), surface + m(metres)));', T),
 'raised ocean crust is bare': (GEO, 'let raised = inp.cover.is_some() && surface >= inp.sea_level', 'let raised = inp.cover.is_some() && surface >= 9.0', T),
 'granite under ocean crust': (GEO, 'if oceanic && r.props().formation == Formation::Basement { Rock::OceanicBasalt } else { r }', 'if oceanic && surface > 9.0 { Rock::OceanicBasalt } else { r }', T),
 'widths in cells': (GEO, 'inp.cover.map_or(d < blurs * br, |c| d * c.cell_km < km)', 'inp.cover.map_or(d < blurs * br, |c| d * c.cell_km < km + 1e9 || d < blurs * br)', T),
 'half an orogen': (GEO, 'pub const OROGEN_KM: f64 = 50.0;', 'pub const OROGEN_KM: f64 = 25.0;', T),
 'half an arc': (GEO, 'pub const ARC_KM: f64 = 50.0;', 'pub const ARC_KM: f64 = 25.0;', T),
 'a wide transform': (GEO, 'pub const SHEAR_KM: f64 = 10.0;', 'pub const SHEAR_KM: f64 = 20.0;', T),
 'half a rift': (GEO, 'pub const RIFT_KM: f64 = 35.0;', 'pub const RIFT_KM: f64 = 17.5;', T),
 'the arc wears the cover': (GEO, '_ => bare = inp.cover.is_none() || bz == crate::belt::zone::CORE,', '_ => bare = inp.cover.is_none(),', T),
 'the cover does not reach the column': (SUR, 'cover: cover.as_ref().map(|cover|', 'cover: cover.as_ref().filter(|_| p.gw == 0).map(|cover|', E),
 'a stage out of its place': ('cartalith-engine/tests/stage_graph.txt', '    S4l platform cover < S14 geology | both |', '    S14 geology < S4l platform cover | both |', G),
 # The check's six survivors, then the mend of its fault 3.
 'S14 forgets the cut': (SUR, 'cut_m: cb7_rock.map_or(&[], |(_, cut_m)| cut_m.as_slice()),', 'cut_m: &[],', E),
 'the belt eroded without the cover': (SUB, 'cover: cover.as_ref().map(|cover| cartalith_terrain::geology::CoverRock { cover, cell_km: frame.cell_km, cut_m: &[] }),', 'cover: None,', E),
 'a cut counted from above a hill, in a world': (COV, 'f64::from(self.depth_m[i]).max(0.0) + cut_m', '(f64::from(self.depth_m[i]) + cut_m).max(0.0)', E),
 'volcanoes count as worn ground': (SUR, 'let Some(t) = trace else { return field.to_vec() };', 'let Some(t) = trace.filter(|t| t.edifices.len() > 1_000_000) else { return field.to_vec() };', S),
 'a region at the pole': (PLA, '(90.0 - lat_n.clamp(-90.0, 90.0)) / 180.0 * crate::foreland::PLANET_H_KM', '0.0 * lat_n * crate::foreland::PLANET_H_KM', T),
 'no date line in the margins': (COV, 'if world {\n            dx -=', 'if world && plates.is_empty() {\n            dx -=', T),
 'less limestone': (COV, 'pub const LIME_AT: (f64, f64) = (0.80, 0.90);', 'pub const LIME_AT: (f64, f64) = (1.00, 1.10);', T),
 'an arch worn a quarter as much': (COV, 'pub const WORN_PER_LIFT: f64 = 2.2;', 'pub const WORN_PER_LIFT: f64 = 0.5;', T),
 'an arch under a platform as thick as anywhere': (COV, 'self.thick_m[i] = self.thick_m[i].min(', 'self.thick_m[i] = self.thick_m[i].max(', T),
 'every zone is lifted': (COV, 'zone_at(i) == zone::BASEMENT_ARCHES && !g.lift_m.is_empty()', '!g.lift_m.is_empty()', T),
 'the country under an arch was never worn': (COV, 'WORN_PER_LIFT * lift + WORN_PER_M * (', 'WORN_PER_LIFT * lift + 0.0 * WORN_PER_M * (', T),
}
def run(args):
    r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *args, '--test-threads', '3'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
    failed = sorted({l.split(' ')[1].split('::')[-1] for l in r.stdout.splitlines() if l.startswith('---- ')})
    return r.returncode, failed, 'could not compile' in r.stderr, [l for l in r.stdout.splitlines() if l.startswith('test result')]
only = sys.argv[2:]
for args in ([] if only else [T, E, S, G]):
    code, failed, broken, res = run(args); print('control', args[1], 'GREEN' if code == 0 else f'RED {failed} {broken}', res, flush=True)
for name, (f, a, b, args) in M.items():
    if only and name not in only: continue
    orig = open(W + f, 'rb').read(); t = orig.decode(); nl = '\r\n' if '\r\n' in t else '\n'; t = t.replace('\r\n', '\n'); assert t.count(a) == 1, (name, t.count(a))
    try:
        open(W + f, 'wb').write(t.replace(a, b).replace('\n', nl).encode())
        code, failed, broken, _ = run(args)
        print(f"{'DOES NOT COMPILE' if broken else 'killed' if code else 'SURVIVED'}: {name}: {', '.join(failed)}", flush=True)
    finally:
        open(W + f, 'wb').write(orig)
