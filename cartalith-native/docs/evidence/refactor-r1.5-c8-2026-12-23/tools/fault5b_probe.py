"""Throw-away instrument of C-8's part 1 (never committed in the sources; this file is its record).
`fault5b_probe.py <workspace> on` adds `cartalith_engine::c8` (a snapshot of the land after every stage of both tails, and a nudge of single
cells after the light erosion's rebound) and the test `tests/tmp_c8.rs`
(`fault5b.rs`); `off` writes the three files back byte for byte."""
import os, re, sys, shutil
HERE=os.path.dirname(os.path.abspath(__file__))+'/'; W=sys.argv[1]+'/'; S=W+'target/c8_keep/'
F=['crates/cartalith-engine/src/lib.rs','crates/cartalith-engine/src/tails.rs','crates/cartalith-engine/src/stages/carve.rs']
T=W+'crates/cartalith-godot/tests/tmp_c8.rs'
def rd(f): return open(W+f,'rb').read().decode().replace('\r\n','\n')
def wr(f,t): open(W+f,'wb').write(t.replace('\n','\r\n').encode())
if sys.argv[2]=='off':
    for f in F: shutil.copyfile(S+os.path.basename(f), W+f)
    os.path.exists(T) and os.remove(T); shutil.rmtree(S); sys.exit()
assert not os.path.exists(S); os.makedirs(S)
for f in F: shutil.copyfile(W+f, S+os.path.basename(f))
t=rd(F[0]); m='\nmod stages;\nmod tails;\n'; assert t.count(m)==1
t=t.replace(m, m+'''/// TEMP
pub mod c8 {
    use std::sync::Mutex;
    pub static SNAPS: Mutex<Option<Vec<(String, Vec<f32>)>>> = Mutex::new(None);
    /// Cells raised by so many units right after the light erosion's rebound.
    pub static NUDGE: Mutex<Vec<(usize, f32)>> = Mutex::new(Vec::new());
    pub fn snap(n: &str, f: &[f32]) {
        if let Some(s) = SNAPS.lock().unwrap().as_mut() { s.push((n.to_string(), f.to_vec())); }
    }
    pub fn nudge(f: &mut [f32]) {
        for &(i, d) in NUDGE.lock().unwrap().iter() { f[i] += d; }
    }
}
'''); wr(F[0],t)
t=rd(F[2])
a='    light_erosion(p, s.sea_level, &s.rock, s.constructed, s.stress_field, &st.resistance_field, &st.rainfall, &pre, &mut st.geology, &mut st.field);\n'
b='    threshold_hillslope(p, s.sea_level, &s.rock, &mut st.geology, &mut st.field);\n    karst(p, s.sea_level, &s.rock, &st.rainfall, &mut st.geology, &mut st.field);\n'
assert t.count(a)==1 and t.count(b)==1
t=t.replace(a,a+'    crate::c8::nudge(&mut st.field);\n    crate::c8::snap("S19a light erosion", &st.field);\n').replace(b,b+'    crate::c8::snap("S19c karst", &st.field);\n'); wr(F[2],t)
t=rd(F[1]); out=[]; name=None; n=0
# after every statement `passes::x(..);`, `late::x(..);`, `carve::x(..);`, `let river = carve::river_carve(..);` at depth of a driver
for l in t.split('\n'):
    out.append(l)
    g=re.match(r'^(\s+)(?:let \w+ = )?(passes|late|carve)::(\w+)\(', l)
    if g and name is None: name=(g.group(1), g.group(3))
    if name and re.match(r'^'+name[0]+r'(?:\)|(?:let \w+ = )?(?:passes|late|carve)::\w+\(.*\));$', l):
        if name[1] not in ('light_block','supervolcano_row','water_sites','vent_ground','land_to_trace','flood_basalt_row','river_trace','closing_refresh','passes_refresh','postcarve_refresh','climate_on_eroded','carve_lithology'):
            out.append(f'{name[0]}crate::c8::snap("{name[1]}", &st.field);'); n+=1
        name=None
wr(F[1],'\n'.join(out)); print('snaps',n)
shutil.copyfile(HERE+'fault5b.rs', T)
