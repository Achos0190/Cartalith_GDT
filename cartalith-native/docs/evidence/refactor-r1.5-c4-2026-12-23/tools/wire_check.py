"""The check's reader (`refactor-r1.5-c4-verify-2026-12-24/tools/wire.py`) with the step's constants by environment (K_WEAR, K_REBOUND), and the grain of soft plains also where no hard rock
lies beside (`flat` line, "off contacts").  wire_check.py on <exe out>"""
import os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); f = HERE + '/../../refactor-r1.5-c4-verify-2026-12-24/tools/wire.py'
t = open(f, encoding='utf-8').read(); H = os.path.dirname(os.path.abspath(f)).replace('\\', '/')
def sub(a, b):
    global t; assert t.count(a) == 1, (t.count(a), a); t = t.replace(a, b)
sub("H = os.path.dirname(os.path.abspath(__file__)).replace('\\\\', '/')", f'H = {H!r}')
sub("open(src, 'w',", '''a = 'pl.len(), gr(&s.before), gr(&s.after)));'; assert t.count(a) == 1
t = t.replace(a, a + """
                let pl: Vec<usize> = pl.iter().copied().filter(|&i| near(i, gw, gh, wrap).all(|j| soft(s.rock[j]) && zn[j] == zone::NONE)).collect();
                let gr = |f: &[f32]| { let mut v: Vec<f64> = pl.iter().map(|&i| (4.0 * m(f[i]) - m(f[i - 1]) - m(f[i + 1]) - m(f[i - gw]) - m(f[i + gw])).abs() / 4.0).collect(); (q(&mut v, 0.5), q(&mut v, 0.99)) };
                say("calm", format!("{} off contacts {:.2?} > {:.2?} m", pl.len(), gr(&s.before), gr(&s.after)));""")
for n in ('WEAR', 'REBOUND'):
    h, b = cur[CO].split(f'pub const {n}: f64 = ', 1); b = re.sub(r'(?<![\\w`\\[])' + n + r'(?![\\w`\\]])', f'std::env::var("K_{n}").map_or({n}, |v| v.parse().unwrap())', b); cur[CO] = h + f'pub const {n}: f64 = ' + b
open(src, 'w',''')
exec(compile(t, f, 'exec'))
