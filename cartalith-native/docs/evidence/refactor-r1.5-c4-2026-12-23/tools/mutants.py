"""C-4's mutants: each a literal that must occur once, built and tested alone, the file written back in `finally`. mutants.py <workspace> [names]"""
import subprocess, sys
W = sys.argv[1] + '/crates/'; C, L, R = 'cartalith-terrain/src/country.rs', 'cartalith-engine/src/lib.rs', 'cartalith-engine/src/stages/relief.rs'
T = ['-p', 'cartalith-terrain', '--lib', '--', 'country']; E = ['-p', 'cartalith-engine', '--test', 'engine_it', '--', 'the_country_outside']
M = {
 'less wear': (C, 'pub const WEAR: f64 = 0.2;', 'pub const WEAR: f64 = 0.13;', T),
 'more wear': (C, 'pub const WEAR: f64 = 0.2;', 'pub const WEAR: f64 = 0.28;', T),
 'one rock for all': (C, '(1.0 - edge[i]) * f[i] / ROUNDS', '(1.0 - edge[i]) / ROUNDS', T),
 'one bed only': (C, 'const ROUNDS: usize = 4;', 'const ROUNDS: usize = 1;', T),
 'the wear is not told between rounds': (C, 'gone[i] += d;', 'gone[i] += 0.0 * d;', T),
 'worn to the sea': (C, 'let base = f64::from(low[i]).max(floor);', 'let base = floor;', T),
 'no floor': (C, 'let base = f64::from(low[i]).max(floor);', 'let base = f64::from(low[i]) - 0.05;', T),
 'the belts wear': (C, ' && c.zone[i] == crate::belt::zone::NONE)', ')', T),
 'the sea wears': (C, 'f64::from(field[i]) >= c.sea && ', '', T),
 'the wear does not fade at a belt (the check, fault 1)': (C, '-WEAR * (1.0 - edge[i]) * f[i]', '-WEAR * f[i]', T),
 'the rise does not fade': (C, '.max(1e-6) * (1.0 - edge[i]);', '.max(1e-6);', T),
 'no fade at the sea': (C, ' || f64::from(field[i]) < c.sea);', ');', T),
 'no fade at a belt': (C, 'c.zone[i] != crate::belt::zone::NONE || f64::from(field[i]) < c.sea', 'f64::from(field[i]) < c.sea', T),
 'the sea floor is low ground (the check, fault 2)': (C, 'v.max(c.sea as f32)', 'v', T),
 'all of the loss comes back': (C, 'pub const REBOUND: f64 = 0.8;', 'pub const REBOUND: f64 = 1.0;', T),
 'what the fade takes is lost': (C, 'REBOUND * worn / risen * swell', 'REBOUND * swell', T),
 'the rise in the shape of the district': (C, 'pub const REBOUND_KM: f64 = 200.0;', 'pub const REBOUND_KM: f64 = 8.0;', T),
 'the map edge repeated': (C, '.filter(|&i| !rim(i))', '', T),
 'the cut kept back': (C, 'cut.iter_mut().zip(&lost).for_each(|(c, &l)| *c += l);', 'let _ = cut;', T),
 'the columns not searched': (C, 'let low = turned(&low_rows(&turned(&low_rows(&dry, c.gw, r, c.world), c.gw), c.gh, r, false), c.gh);', 'let low = low_rows(&dry, c.gw, r, c.world);', T),
 'the date line a wall': (C, 'low_rows(&dry, c.gw, r, c.world)', 'low_rows(&dry, c.gw, r, false)', T),
 'the rise stops at the date line': (C, 'crate::gauss_blur(v, REBOUND_KM / c.cell_km, c.gw, c.gh, c.world)', 'crate::gauss_blur(v, REBOUND_KM / c.cell_km, c.gw, c.gh, false)', T),
 'a window one cell short': (C, 'back[x].min(fore[x + 2 * r])', 'back[x].min(fore[x + (2 * r).max(1) - 1])', T),
 'near in cells': (C, '(NEAR_KM / c.cell_km).max(NEAR_CELLS)', '40.0f64', T),
 'the switch not wired': (R, 'country: p.relief_reads_rock', 'country: false', E),
 'always on': (R, 'country: p.relief_reads_rock', 'country: true', E),
 'the cut not handed on': (L, '                &mut cut,\n                rock,', '                &mut cut.clone(),\n                rock,', E),
}
alive = []
for name, (f, a, b, t) in M.items():
    if len(sys.argv) > 2 and name not in sys.argv[2:]: continue
    raw = open(W + f, 'rb').read(); s = raw.decode().replace('\r\n', '\n'); assert s.count(a) == 1, (name, s.count(a))
    try:
        open(W + f, 'wb').write(s.replace(a, b).encode())
        r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *t], cwd=W + '..', capture_output=True, text=True, encoding='utf-8', errors='replace')
    finally: open(W + f, 'wb').write(raw)
    ran = 'test result' in r.stdout; dead = ran and r.returncode != 0
    print(('killed' if dead else 'SURVIVED' if ran else 'DOES NOT BUILD') + ': ' + name, flush=True); alive += [] if dead else [name]
print(f'{len(M) - len(alive)} of {len(M)} killed')
