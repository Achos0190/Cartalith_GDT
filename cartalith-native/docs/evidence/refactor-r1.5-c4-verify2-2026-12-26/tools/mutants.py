"""The second check's own mutants of C-4: each a literal that must occur once, tested by the tests of `country` and the wiring test; the file is written back in `finally`."""
import subprocess
W = 'C:/cw/c5/cartalith-native/'; F = W + 'crates/cartalith-terrain/src/country.rs'
M = [('a planet\'s low ground sought three cells off again (the first form\'s fault on planets)', 'pub const NEAR_CELLS: f64 = 1.0;', 'pub const NEAR_CELLS: f64 = 3.0;'),
     ('no fade on a coarse grid (a wall on planets)', 'FADE_KM.max(FADE_CELLS * c.cell_km)', 'FADE_KM'),
     ('the rise over 100 km again', 'pub const REBOUND_KM: f64 = 200.0;', 'pub const REBOUND_KM: f64 = 100.0;'),
     ('the belt\'s own cut forgotten', 'cut.iter().map(|&v| f64::from(v)).collect();', 'cut.iter().map(|_| 0.0).collect();'),
     ('fault 1 of the first check', '-WEAR * (1.0 - edge[i]) * f[i]', '-WEAR * f[i]')]
for name, a, b in M:
    raw = open(F, 'rb').read(); s = raw.decode().replace('\r\n', '\n'); assert s.count(a) == 1, name
    try:
        open(F, 'wb').write(s.replace(a, b).encode()); dead = []
        for t in (['-p', 'cartalith-terrain', '--lib', '--', 'country'], ['-p', 'cartalith-engine', '--test', 'engine_it', '--', 'the_country_outside']):
            r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *t], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
            assert 'test result' in r.stdout, r.stderr[-800:]; dead.append(r.returncode != 0)
            if any(dead): break
    finally: open(F, 'wb').write(raw)
    print('killed  ' if any(dead) else 'SURVIVED', name, flush=True)
