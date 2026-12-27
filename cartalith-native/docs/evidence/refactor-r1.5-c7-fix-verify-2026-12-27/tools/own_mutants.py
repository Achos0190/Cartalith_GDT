"""This check's own mutants of C-7's mended code, none of them in the builder's list, run with the builder's runner (`mutants.py`): his table is replaced by this one.
own_mutants.py <workspace> <log> [name ...]   CARGO_TARGET_DIR set; no other cargo run on this tree; every file is put back and compared by the runner."""
import os, sys
B = os.path.dirname(os.path.abspath(__file__)) + '/../../refactor-r1.5-c7-fix-2026-12-27/tools/mutants.py'
s = open(B, encoding='utf-8').read()
a, b = s.index('M = ['), s.index('def run(tests):')
MINE = '''ALL = UNIT + HYPS + LATE + WORLD + GRAPH
M = [
 ('own: the ground goes on over the north and south edge', Y, '(y0 + j / w as i64).clamp(0, s.gh as i64 - 1)', '(y0 + j / w as i64).rem_euclid(s.gh as i64)', ALL),
 ('own: a region goes round in the valleys', Y, 'if s.wrap { x.rem_euclid(gw) } else { x.clamp(0, gw - 1) }', '{ let _ = s.wrap; x.rem_euclid(gw) }', ALL),
 ('own: the fill a tenth less', Y, 'let valley = (shoulders.at(i) - g).min(add);', 'let valley = (shoulders.at(i) - g).min(0.9 * add);', ALL),
 ('own: the disc told the column, not its place past the date line', Y, 'f(y as usize * self.gw + x, d / e.r, (at as f64, y as f64));', 'f(y as usize * self.gw + x, d / e.r, (x as f64, y as f64));', ALL),
 ('own: the last claim, not the largest', Y, 'marks[i] = marks[i].max(claim(e, t))', 'marks[i] = claim(e, t)', ALL),
 ('own: a cone of 1 000 years is the youngest that waits', Y, 'e.years.is_some_and(|y| y < FRESH_YEARS)', 'e.years.is_some_and(|y| (1000.0..FRESH_YEARS).contains(&y))', ALL),
 ('own: K10 without the early sea level', RL, 'under_top(p, early_sea, &mut ground);', '{ let _ = early_sea; under_top(p, None, &mut ground); }', ALL),
 ('own: the ground only where it lies lower', RL, '.filter(|(_, (f, g))| f != g)', '.filter(|(_, (f, g))| f > g)', ALL),
 ('own: the collapse by a table without the young ones', RL, 'collapse(p, sea_level, world_top, table, site, &mut ground,', 'let _ = table; collapse(p, sea_level, world_top, &others, site, &mut ground,', ALL),
 ('own: the ground not levelled', RL, 'LandFit::As(land_curve), &mut ground)', '{ let _ = land_curve; LandFit::As(None) }, &mut ground)', ALL),
 ('own: K8 forgets the rock under the lava', L, '= (col.rock_top[i], lava, g, 0.0);', '= (NO_LAYER, lava, g, 0.0);', ALL),
 ('own: K7 takes off only what is laid higher', L, '(f64::from(field[i]) - lift)', '(f64::from(field[i]) - lift.max(0.0))', ALL),
]
'''
exec(compile(s[:a] + MINE + s[b:], 'own', 'exec'))
