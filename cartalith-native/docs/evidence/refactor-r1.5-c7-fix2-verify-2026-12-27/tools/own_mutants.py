"""This check's mutants of C-7 with the bare thickness: twelve new ones, in no earlier list, and the second check's two survivors that still name code (its third went with the closing). Run with the builder's runner (`mutants.py`): his table is replaced by this one.
own_mutants.py <workspace> <log> [name ...]   CARGO_TARGET_DIR set; no other cargo run on this tree; every file is put back and compared by the runner."""
import os, sys
B = os.path.dirname(os.path.abspath(__file__)) + '/../../refactor-r1.5-c7-fix2-2026-12-27/tools/mutants.py'
s = open(B, encoding='utf-8').read()
a, b = s.index('M = ['), s.index('def run(tests):')
MINE = '''M = [
 ('own: a dip at the foot laid as a hump', Y, 's.top) + add, s.top)', 's.top) + add.abs(), s.top)', ALL),
 ('own: the outer tenth of the disc left out', Y, 'if d <= e.r {', 'if d <= 0.9 * e.r {', ALL),
 ('own: a cone is no thicker than the ground is high', Y, 's.top) + add, s.top)', 's.top) + add.min(f64::from(field[i])), s.top)', ALL),
 ('own: gorges get a tenth less', Y, 's.top) + add, s.top)', 's.top) + if field[i] < 0.3 { 0.9 * add } else { add }, s.top)', ALL),
 ('own: lifted off a hundredth short', Y, '(f64::from(raw[i]) - add) as f32', '(f64::from(raw[i]) - 0.99 * add) as f32', ALL),
 ('own: the oldest that waits never laid', L, 'lay_down(field, table, &young.rows, &stamped', 'lay_down(field, table, &young.rows[1.min(young.rows.len())..], &stamped', ALL),
 ('own: K8 told the ground after the cone', L, [('    let ground: Vec<f32> = young.rock.iter().map(|c| field[c.0]).collect();\\n', ''), ('&young.rows, &stamped(p, world_top));\\n', '&young.rows, &stamped(p, world_top));\\n    let ground: Vec<f32> = young.rock.iter().map(|c| field[c.0]).collect();\\n')], None, ALL),
 ('own: K8 laid under a top of 1', L, 'lay_down(field, table, &young.rows, &stamped(p, world_top));', 'lay_down(field, table, &young.rows, &stamped(p, world_top.min(1.0)));', ALL),
 ('own: K7 and the lava only where the land drops', L, '    for &(i, lift) in &ground.lift {\\n', '    for &(i, lift) in ground.lift.iter().filter(|c| c.1 > 0.01) {\\n', ALL),
 ('own: marks without the date line', Y, 'let mut marks = vec![0f32; s.gw * s.gh];\\n', 'let mut marks = vec![0f32; s.gw * s.gh];\\n    let s = &Stamped { wrap: false, ..*s };\\n', ALL),
 ('own: K10 forgets the calderas, by every test', RL, 'cut_calderas(p, world_top, &mut others, &mut ground);\\n    if let Some(site)', 'let _ = &mut others;\\n    if let Some(site)', ALL),
 ('own: the ceiling undone a little early', O, 'let squeezed = ((v - k) / (top - k)).min(', 'let squeezed = (0.98 * (v - k) / (top - k)).min(', ALL),
 ('check 2, survivor: the last claim, not the largest', Y, 'marks[i] = marks[i].max(claim(e, t))', 'marks[i] = claim(e, t)', ALL),
 ('check 2, survivor: K7 takes off only what is laid higher', L, '(f64::from(field[i]) - lift)', '(f64::from(field[i]) - lift.max(0.0))', ALL),
]
'''
exec(compile(s[:a] + MINE + s[b:], 'own', 'exec'))
