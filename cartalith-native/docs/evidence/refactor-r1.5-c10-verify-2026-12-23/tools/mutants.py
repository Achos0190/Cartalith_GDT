"""My mutants for the C-10 check. Each literal must occur once; tested alone; the file goes back in `finally`. mutants.py <workspace> [names]"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; C, G, S, U, V, P = ('cartalith-terrain/src/geology/cover.rs', 'cartalith-terrain/src/geology.rs', 'cartalith-engine/src/stages/surface.rs', 'cartalith-engine/src/stages/substrate.rs', 'cartalith-engine/src/preview.rs', 'cartalith-terrain/src/planet_window.rs')
T = ['-p', 'cartalith-terrain', '--lib', '--', 'geology', 'planet_window']; E = ['-p', 'cartalith-engine', '--lib', '--test', 'engine_it', '--', 'cover', 'preview', 'sediments', 'erosion_met']
M = {
 'fault 1 back': (C, 'f64::from(self.depth_m[i]).max(0.0) + cut_m', '(f64::from(self.depth_m[i]) + cut_m).max(0.0)', T),
 'S4k does not hand on the lift': (U, 'lift_m: &env_m,', 'lift_m: &[],', E),
 'the lift counts as old country too': (C, 'WORN_PER_M * (f64::from(dry[i]) - lift - FLOOD_M).max(0.0)', 'WORN_PER_M * (f64::from(dry[i]) - FLOOD_M).max(0.0)', T),
 'the cut counts twice': (G, 'c.cut_m.get(i).map_or(0.0, |&v| f64::from(v))));', 'c.cut_m.get(i).map_or(0.0, |&v| 2.0 * f64::from(v))));', T),
 'no date line in the margins': (C, 'if world {\n            dx -=', 'if false && world {\n            dx -=', T),
 'worn 1.7 a metre': (C, 'pub const WORN_PER_M: f64 = 1.2;', 'pub const WORN_PER_M: f64 = 1.7;', T),
 'a sea 100 m high': (C, 'pub const FLOOD_M: f64 = 200.0;', 'pub const FLOOD_M: f64 = 100.0;', T),
 'more shields': (C, 'pub const SHIELD_AT: f64 = 0.66;', 'pub const SHIELD_AT: f64 = 0.58;', E),
 'less limestone': (C, 'pub const LIME_AT: (f64, f64) = (0.80, 0.90);', 'pub const LIME_AT: (f64, f64) = (1.00, 1.10);', E),
 'the forearc wears 1 500 m': (C, 'pub const FOREARC_SAND_M: f64 = 400.0;', 'pub const FOREARC_SAND_M: f64 = 1500.0;', T),
 'volcanoes count as worn ground': (S, 'let ground = without_volcanoes(field, volcanic_field, volcano_trace.as_ref());', 'let ground = field.to_vec();', E),
 'S14 forgets the cut': (S, 'cut_m: cb7_rock.map_or(&[], |(_, cut_m)| cut_m.as_slice()),', 'cut_m: &[],', E),
 'the belt eroded without the cover': (U, 'cover: cover.as_ref().map(|cover| cartalith_terrain::geology::CoverRock { cover, cell_km: frame.cell_km, cut_m: &[] }),', 'cover: None,', E),
 'a region at the pole': (P, '(90.0 - lat_n.clamp(-90.0, 90.0)) / 180.0 * crate::foreland::PLANET_H_KM', '0.0 * lat_n * crate::foreland::PLANET_H_KM', T),
}
for name, (f, a, b, args) in M.items():
    if sys.argv[2:] and name not in sys.argv[2:]: continue
    raw = open(W + f, 'rb').read(); crlf = b'\r\n' in raw; t = raw.decode().replace('\r\n', '\n'); assert t.count(a) == 1, (name, t.count(a))
    try:
        t = t.replace(a, b); open(W + f, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode())
        for k, args in enumerate([args, E if args is T else T]):
            r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *args, '--test-threads', '4'], cwd=sys.argv[1], capture_output=True, text=True, encoding='utf-8', errors='replace')
            red = sorted({l.split(' ')[1].split('::')[-1] for l in r.stdout.splitlines() if l.startswith('---- ')})
            if r.returncode or k == 1: break
        print('DOES NOT COMPILE' if 'could not compile' in r.stderr else 'killed' if r.returncode else 'GREEN', '|', name, '|', ', '.join(red), flush=True)
    finally: open(W + f, 'wb').write(raw)
