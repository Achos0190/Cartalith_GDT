"""Eight mutants of this check's own on C-7's code, run with the builder's runner (`mutants.py`): his table is replaced by this one.
own_mutants.py <workspace> <log> [name ...]   CARGO_TARGET_DIR set; no other cargo run on this tree; every file is put back and compared by the runner."""
import os, sys
B = os.path.dirname(os.path.abspath(__file__)) + '/../../refactor-r1.5-c7-2026-12-26/tools/mutants.py'
s = open(B, encoding='utf-8').read()
a, b = s.index('M = ['), s.index('def run(tests):')
MINE = '''ALL = UNIT + LATE + WORLD + GRAPH
M = [
 ('own: laid youngest first', Y, '    for &k in which {\\n        let e = &rows[k];', '    for &k in which.iter().rev() {\\n        let e = &rows[k];', ALL),
 ('own: every cone on the ground before the first', Y, [('    for &k in which {\\n        let e = &rows[k];', '    let first = field.to_vec();\\n    for &k in which {\\n        let e = &rows[k];'), ('let base = Smooth::under(field, e, s);', 'let base = Smooth::under(&first, e, s);')], None, ALL),
 ('own: the summit crater forgotten', Y, '(Some(shape), Some(kind)) = (stamped_shape(e), e.kind)', '(Some(shape), Some(kind)) = (e.kind.map(crate::edifice_shape), e.kind)', ALL),
 ('own: the disc one row short in the south', Y, '.min(self.gh as i64 - 1) {', '.min(self.gh as i64 - 2) {', ALL),
 ('own: kilometres of a cell by the height', L, 'cell_km: p.map_width_km / p.gw as f64,', 'cell_km: p.map_width_km / p.gh as f64,', ALL),
 ('own: the model without its age law in K7 and K8', L, 'model: super::relief::edifice_model(p, || p.sea_level),', 'model: super::relief::edifice_model(&WorldParams { volc: cartalith_engine_volc(p), ..p.clone() }, || p.sea_level),', ALL),
 ('own: the coast of the land without the young cones', T, OFF, OFF + '    let land_at_remap = land_at_remap.map(|v| v.iter().zip(&st.field).map(|(l, h)| *l && f64::from(*h) > s.sea_level).collect::<Vec<bool>>());\\n', ALL),
 ('own: a summit at the top of the world counted as the ground', Y, 'field[i] = (soft_ceiling_to(soft_ceiling_undone(f64::from(field[i]), s.top) - add, s.top) as f32).max(0.0);', 'if f64::from(field[i]) < 0.98 * s.top { field[i] = (soft_ceiling_to(soft_ceiling_undone(f64::from(field[i]), s.top) - add, s.top) as f32).max(0.0); }', ALL),
]
'''
MINE = MINE.replace("super::relief::edifice_model(&WorldParams { volc: cartalith_engine_volc(p), ..p.clone() }, || p.sea_level)", "{ let mut q = p.clone(); q.volc.age_weathering = !q.volc.age_weathering; super::relief::edifice_model(&q, || p.sea_level) }")
exec(compile(s[:a] + MINE + s[b:], 'own', 'exec'))
