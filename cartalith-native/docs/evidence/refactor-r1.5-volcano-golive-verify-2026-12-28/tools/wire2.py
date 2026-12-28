"""The recheck's harness. wire2.py h|a|r <tree> <exe out>: h only prints what worlds are, a their acid lakes; r also gives the pile rule its old arm (G_OLD), its other orders (G_SHUF) and a count of heights over the limit (G_STAT). Sources are written back."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
what, R = sys.argv[1], sys.argv[2] + '/cartalith-native'; H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); C = R + '/crates/'
GOD, PIT, PIL = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-terrain/src/edifice_pits.rs', C + 'cartalith-terrain/src/volcano_piles.rs'
files = (GOD,) if what in 'ha' else (GOD, PIT, PIL)
orig = {f: open(f, 'rb').read() for f in files}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/{what}.rs"]\nmod {what}v;\n')
if what == 'r':
    sub(PIT, 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n', 'pub const DRY_FLOOR_SHARE: f64 = 0.5;\n#[allow(warnings)]\npub static G_SEEN: std::sync::Mutex<Option<(Vec<f32>, Vec<f32>)>> = std::sync::Mutex::new(None);\n')
    sub(PIT, '    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n    let margin', '    let g_before = field[..n].to_vec(); let g_new = !crate::volcano_piles::G_OLD.load(std::sync::atomic::Ordering::SeqCst);\n    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);\n    let margin')
    sub(PIT, '                if crater_only {\n', '                if crater_only && g_new {\n')
    sub(PIT, '(crater_only || (field[i] as f64) >= sea_level)', '(crater_only && g_new || (field[i] as f64) >= sea_level)')
    sub(PIT, '    out.craters = dried.iter().filter(|&&d| d).count();\n    out\n', '    out.craters = dried.iter().filter(|&&d| d).count();\n    *G_SEEN.lock().unwrap() = Some((g_before, field[..n].to_vec()));\n    out\n')
    sub(PIL, '/// `a` and `b` in a `room`: the module\'s rule.', '''#[allow(warnings)] pub static G_OLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[allow(warnings)] pub static G_SHUF: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Most over the limit of the highest kind on a cell, and most that another order moves a cell; metres.
#[allow(warnings)] pub static G_STAT: std::sync::Mutex<[f64; 3]> = std::sync::Mutex::new([f64::MIN, 0.0, f64::MIN]);
fn g_old() -> bool { G_OLD.load(std::sync::atomic::Ordering::Relaxed) }
/// The height of the pile of `v` over the disc of its row `k`, metres, and the width of that window.
#[allow(warnings)] pub fn g_probe(v: &[PlacedEdifice], k: usize, gw: usize, gh: usize, wrap: bool, m: f64) -> (Vec<f64>, usize) {
    let room = Room { cinder: HIGHEST_CINDER_M / m, strato: HIGHEST_STRATO_M / m, shield: HIGHEST_SHIELD_M / m }; let e = &v[k];
    let (x0, x1, y0, y1) = ((e.cx - e.r).max(0.0) as usize, ((e.cx + e.r) as usize).min(gw - 1), (e.cy - e.r).max(0.0) as usize, ((e.cy + e.r) as usize).min(gh - 1)); let wide = x1 - x0 + 1; let mut p = vec![Pile::default(); wide * (y1 - y0 + 1)];
    for c in v.iter().filter_map(|e| Cone::of(e, true, None)) { for y in y0..=y1 { for (x, at, t) in c.row(y, gw, wrap) { if (x0..=x1).contains(&x) { p[(y - y0) * wide + x - x0].add(&c, c.at(at, y, t), &room); } } } }
    (p.iter().map(|p| p.height(&room) * m).collect(), wide)
}

/// `a` and `b` in a `room`: the module's rule.''')
    sub(PIL, '        *part = part.join(if c.old {', '        *part = part.join(if c.old && !g_old() {')
    sub(PIL, '    fn under(self, over: Part, room: f64) -> Part {\n', '    fn under(self, over: Part, room: f64) -> Part {\n        if g_old() { return self; }\n')
    sub(PIL, '        self.strato.join(self.shield, room.shield).filled + self.cinder.filled - self.hollow(room)\n', '        if g_old() { let big = self.strato.join(self.shield, room.shield); return big.filled - big.young + self.cinder.filled - self.cinder.young; }\n        self.strato.join(self.shield, room.shield).filled + self.cinder.filled - self.hollow(room)\n')
    sub(PIL, '    fn hollow(&self, room: &Room) -> f64 {\n', '    fn hollow(&self, room: &Room) -> f64 {\n        if g_old() { return self.cinder.young + self.strato.young + self.shield.young; }\n')
    sig = 'pub(crate) fn change(gw: usize, gh: usize, wrap: bool, room: Room, stay: &[Cone], before: &[Cone], after: &[Cone], mut f: impl FnMut(usize, f64, bool)) {\n'
    sub(PIL, sig, sig.replace('mut f', 'mut g_f').rstrip('\n') + ''' let g_n = G_SHUF.load(std::sync::atomic::Ordering::SeqCst); let mut g_first = vec![];
    change_in(gw, gh, wrap, room, stay, before, after, 0, |i, r, d| { if g_n > 0 { g_first.push(r); } g_f(i, r, d) });
    for s in 1..=g_n { let mut k = 0; let mut most = 0f64; change_in(gw, gh, wrap, room, stay, before, after, s, |_, r, _| { most = most.max((r - g_first[k]).abs()); k += 1; }); let mut st = G_STAT.lock().unwrap(); st[1] = st[1].max(most * HIGHEST_STRATO_M / room.strato); }
}
/// `v` in the order `s`: 0 as it is, 1 back to front, else shuffled.
fn g_order(v: &[Cone], s: u64) -> Vec<&Cone> { let mut o: Vec<&Cone> = v.iter().collect(); if s == 1 { o.reverse(); } else if s > 1 { let mut q = s * 0x9E37_79B9_7F4A_7C15; for i in (1..o.len()).rev() { q ^= q << 13; q ^= q >> 7; q ^= q << 17; o.swap(i, (q % (i as u64 + 1)) as usize); } } o }
#[allow(warnings)]
fn change_in(gw: usize, gh: usize, wrap: bool, room: Room, stay: &[Cone], before: &[Cone], after: &[Cone], g_s: u64, mut f: impl FnMut(usize, f64, bool)) { let (stay, before, after) = (g_order(stay, g_s), g_order(before, g_s), g_order(after, g_s)); let mut g_over = f64::MIN;
''')
    sub(PIL, 'in [before, after].into_iter().enumerate() {\n            for c in cones {', 'in [&before, &after].into_iter().enumerate() {\n            for &c in cones.iter() {')
    sub(PIL, '        for c in stay {\n', '        for &c in &stay {\n')
    sub(PIL, '            f(y * gw + x, a.height(&room) - b.height(&room), a.hollow(&room) > b.hollow(&room));\n        }\n    }\n', '''            if g_s == 0 { let lim = if a.shield.filled > 0.0 { room.shield } else if a.strato.filled > 0.0 { room.strato } else { 0.0 } + if a.cinder.filled > 0.0 { room.cinder } else { 0.0 }; if lim > 0.0 { g_over = g_over.max(a.height(&room) - lim); } }
            f(y * gw + x, a.height(&room) - b.height(&room), a.hollow(&room) > b.hollow(&room));\n        }\n    }
    if g_s == 0 { let mut st = G_STAT.lock().unwrap(); st[0] = st[0].max(g_over * HIGHEST_STRATO_M / room.strato); }\n''')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    assert R[:-len('/cartalith-native')].replace('/', '\\') + '\\' in r.stderr, 'another tree was taken for fresh'
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[3]); print('built', sys.argv[3])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b
