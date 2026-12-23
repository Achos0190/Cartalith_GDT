"""Throw-away instrument of the C-8 check (never committed in the sources; this file is its record).
probe.py <workspace> on|off. `on` keeps the originals under <CARGO_TARGET_DIR>/c8v_keep and adds `cartalith_engine::c8v`:
the land the rock column was made from, the land after each rebound with what it did to the beds, a nudge after the light
erosion, and a river trace that can be held from one run to the next. `off` writes the originals back byte for byte."""
import os, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__)) + '/'; W = sys.argv[1] + '/'; S = os.environ['CARGO_TARGET_DIR'] + '/c8v_keep/'
F = ['crates/cartalith-engine/src/lib.rs', 'crates/cartalith-engine/src/stages/carve.rs', 'crates/cartalith-engine/src/stages/surface.rs', 'crates/cartalith-engine/src/tails.rs']
T = [W + 'crates/cartalith-godot/tests/' + t for t in ('v_c8_beds.rs', 'v_c8_rock.rs')]
if sys.argv[2] == 'off':
    for f in F: shutil.copyfile(S + os.path.basename(f), W + f)
    for t in T: os.path.exists(t) and os.remove(t)
    shutil.rmtree(S); sys.exit()
if not os.path.exists(S):
    os.makedirs(S)
    for f in F: shutil.copyfile(W + f, S + os.path.basename(f))
def edit(f, pairs):
    b = open(S + os.path.basename(f), 'rb').read(); crlf = b'\r\n' in b; t = b.decode().replace('\r\n', '\n')
    for a, r in pairs:
        assert t.count(a) == 1, (f, a[:60], t.count(a)); t = t.replace(a, r)
    open(W + f, 'wb').write((t.replace('\n', '\r\n') if crlf else t).encode())
edit(F[0], [('\nmod stages;\nmod tails;\n', '''
mod stages;
mod tails;
/// TEMP: the C-8 check's instrument.
#[allow(missing_docs)]
pub mod c8v {
    use std::sync::Mutex;
    pub static PRE: Mutex<Vec<f32>> = Mutex::new(Vec::new());
    pub static NUDGE: Mutex<Vec<(usize, f32)>> = Mutex::new(Vec::new());
    /// Per rebound: cells with a bed, cells lifted, largest |bed lift - land lift|, largest land lift, land cells risen.
    pub static LIFTS: Mutex<Vec<(usize, usize, f64, f64, usize)>> = Mutex::new(Vec::new());
    /// 0 nothing, 1 keep this run's river trace, 2 use the kept one.
    pub static HOLD: Mutex<u8> = Mutex::new(0);
    /// The land just before the river carve.
    pub static UNCUT: Mutex<Vec<f32>> = Mutex::new(Vec::new());
    /// The land just after the river carve.
    pub static CUT: Mutex<Vec<f32>> = Mutex::new(Vec::new());
    /// The land before and after the belt breach.
    pub static BREACH: Mutex<[Vec<f32>; 2]> = Mutex::new([Vec::new(), Vec::new()]);
}
'''),
('''                let before = field.to_vec();
                isostatic_rebound(field, pre, gw, gh, blur_r, world);
                cartalith_erosion::lift_column(column, &before, field);
''', '''                let before = field.to_vec();
                let was = column.contact.clone();
                isostatic_rebound(field, pre, gw, gh, blur_r, world);
                cartalith_erosion::lift_column(column, &before, field);
                let mut r = (0usize, 0usize, 0f64, 0f64, 0usize);
                for i in 0..field.len() {
                    let land = field[i] as f64 - before[i] as f64;
                    r.3 = r.3.max(land.abs()); r.4 += usize::from(land != 0.0);
                    if was[i].is_nan() { assert!(column.contact[i].is_nan()); continue; }
                    r.0 += 1; r.1 += usize::from(column.contact[i] != was[i]);
                    r.2 = r.2.max((column.contact[i] as f64 - was[i] as f64 - land).abs());
                }
                crate::c8v::LIFTS.lock().unwrap().push(r);
''')])
edit(F[1], [('''&pre, &mut st.geology, &mut st.field);
    threshold_hillslope(''', '''&pre, &mut st.geology, &mut st.field);
    for &(i, d) in crate::c8v::NUDGE.lock().unwrap().iter() { st.field[i] += d; }
    threshold_hillslope('''),
('/// What [`river_trace`] hands [`river_carve`]', '''static KEPT: std::sync::Mutex<Option<TracedRivers>> = std::sync::Mutex::new(None);
impl TracedRivers {
    fn copy(&self) -> Self {
        TracedRivers { ch: ChannelResult { recv: self.ch.recv.clone(), chan: self.ch.chan.clone(), slope: self.ch.slope.clone(), intensity: self.ch.intensity.clone() }, order: self.order.clone(), polys: self.polys.clone(), half_ws: self.half_ws.clone(), lake_surface: self.lake_surface.clone(), flow: self.flow.clone() }
    }
}
/// What [`river_trace`] hands [`river_carve`]'''),
('    TracedRivers { ch, order, polys, half_ws, lake_surface, flow: flow_for_network }\n', '''    let t = TracedRivers { ch, order, polys, half_ws, lake_surface, flow: flow_for_network };
    match *crate::c8v::HOLD.lock().unwrap() {
        1 => *KEPT.lock().unwrap() = Some(t.copy()),
        2 => return KEPT.lock().unwrap().as_ref().unwrap().copy(),
        _ => {}
    }
    t
'''),
('    let mut rmask = vec![0u8; gw * gh];\n', '    *crate::c8v::UNCUT.lock().unwrap() = field.to_vec();\n    let mut rmask = vec![0u8; gw * gh];\n'),
('    rock.strip(geology, pre_carve.as_deref(), field);\n    drop((lake_surface, flow));\n', '    rock.strip(geology, pre_carve.as_deref(), field);\n    *crate::c8v::CUT.lock().unwrap() = field.to_vec();\n    drop((lake_surface, flow));\n')])
edit(F[2], [('    let geology = if p.geology_model {\n', '    *crate::c8v::PRE.lock().unwrap() = field.to_vec();\n    let geology = if p.geology_model {\n')])
br = lambda c: f'    late::late_belt_breach(p, s.sea_level, s.causal_sea, orogen_belt, s.volcanic_field, Causal({c}), &mut st.field);\n'
edit(F[3], [(br(c), '    crate::c8v::BREACH.lock().unwrap()[0] = st.field.clone();\n' + br(c) + '    crate::c8v::BREACH.lock().unwrap()[1] = st.field.clone();\n') for c in ('false', 'true')])
for t in T: shutil.copyfile(HERE + os.path.basename(t), t)
