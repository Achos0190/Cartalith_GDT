"""The checker's own reverts of the sea floor's rules, each beside a green control; every source is written back to the byte.  CARGO_TARGET_DIR must be set."""
import hashlib, re, subprocess
R = 'C:/cw/sea/cartalith-native/crates/'; F, E, G = R + 'cartalith-terrain/src/sea_floor.rs', R + 'cartalith-engine/src/stages/relief.rs', R + 'cartalith-godot/src/render.rs'
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
def test(crate, name, it=None):
    r = subprocess.run(['cargo', 'test', *(['--test', it] if it else ['--lib']), '-j', '2', *Q, '-p', crate, name], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace'); o = r.stdout + r.stderr
    m = re.search(r'test result: \w+\. (\d+) passed; (\d+) failed', o); return f'{m[1]} passed, {m[2]} failed {re.findall(r"test (\S+) \.\.\. FAILED", o)}' if m else 'BUILD ERROR ' + o[-600:]
W = b'    volcanism(&q, sea, volc_count, stress, plate_id, plates, &mut drawn, &mut marks);'
for f, a, b, crate, name, it, what in (
    (F, b'TRENCH_M + past / (1.0 + self.bend * past)', b'TRENCH_M + past.min(4935.0)', 'cartalith-terrain', 'sea_floor', None, 'the trenches cut off flat instead of bent'),
    (F, b'.min(shore);', b';', 'cartalith-terrain', 'sea_floor', None, 'the shore not held under the sea'),
    (E, b'    sea.settled = Some(level);', b'    let _ = level;', 'cartalith-engine', 'a_lower_volcano_moves_its_own_ground_only', 'engine_it', 'the sea level solved again after the volcanoes'),
    (E, b'    Some(LandFit::As(curve))', b'    { let _ = curve; None }', 'cartalith-engine', 'a_lower_volcano_moves_its_own_ground_only', 'engine_it', 'the land curve fitted again after the volcanoes'),
    (E, b'    q.volc.height_limit = false;', b'', 'cartalith-engine', 'a_lower_volcano_moves_its_own_ground_only', 'engine_it', 'the frame taken from the lowered volcanoes'),
    (G, b'darkest_depth(self.sea_level, self.appearance.npr.sea_floor);', b'darkest_depth(self.sea_level, false);', 'cartalith-godot', 'natural_vibrant_sea', 'render_it', 'the looks read a settled floor as an old one')):
    raw = open(f, 'rb').read(); assert raw.count(a) == 1, what
    print(what, '| control:', test(crate, name, it), flush=True)
    try:
        open(f, 'wb').write(raw.replace(a, b)); print(what, '| reverted:', test(crate, name, it), flush=True)
    finally:
        open(f, 'wb').write(raw); assert hashlib.sha256(open(f, 'rb').read()).digest() == hashlib.sha256(raw).digest()
