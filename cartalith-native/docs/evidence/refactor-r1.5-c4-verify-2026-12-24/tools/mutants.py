"""Two mutants of the check, both the tests of `country` and its wiring; the file is written back in `finally`."""
import subprocess
W = 'C:/cw/c5/cartalith-native/'; F = W + 'crates/cartalith-terrain/src/country.rs'
for name, a, b in [('the low ground reads the sea floor', '.map(|&v| v.max(c.sea as f32)).collect();', '.map(|&v| v).collect();'), ('the rise fades over 100 km', 'spread(&country, FADE_KM)', 'spread(&country, WEAR_SMOOTH_KM)')]:
    raw = open(F, 'rb').read(); s = raw.decode(); assert s.count(a) == 1, name
    try:
        open(F, 'wb').write(s.replace(a, b).encode()); dead = []
        for t in (['-p', 'cartalith-terrain', '--lib', '--', 'country'], ['-p', 'cartalith-engine', '--test', 'engine_it', '--', 'the_country_outside']):
            r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *t], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
            assert 'test result' in r.stdout, r.stderr[-800:]; dead.append(r.returncode != 0)
            if any(dead): break
    finally: open(F, 'wb').write(raw)
    print('killed' if any(dead) else 'SURVIVED', name, flush=True)
