"""wirev.py <out.exe> [trace] [file@@old@@new ...]: builds cartalith-godot's lib test (quick profile) with lcv.rs and the scratch patches, copies it out, puts the sources back."""
import re,shutil,subprocess,sys
W='C:/cw/c6b/cartalith-native/crates/'; OUT=sys.argv[1]; TR='trace' in sys.argv[2:]
T,S,G,ST=W+'cartalith-terrain/src/lib.rs',W+'cartalith-engine/src/stages/substrate.rs',W+'cartalith-godot/src/lib.rs',W+'cartalith-terrain/src/stage_trace.rs'
P=[]; A=[]
if 'smv' in sys.argv[2:]: A.append((W+'cartalith-godot/src/world_digest.rs','\n#[path = "C:/cw/ogv/smv.rs"]\nmod smv;\n'))
if 'ogv' in sys.argv[2:]:
    A.append((G,'\n#[cfg(test)]\n#[path = "C:/cw/ogv/ogv.rs"]\nmod ogv;\n'))
    L=W+'cartalith-engine/src/stages/late.rs'
    P+=[(L,'fill_edifice_pits(gw, gh, p.world && p.seam_fit, field','fill_edifice_pits(gw, gh, p.world && p.seam_fit && !ogv_old(), field'),
     (L,'    if p.world { p.seam_fit } else { p.largest_sea_open }','    !ogv_old() && if p.world { p.seam_fit } else { p.largest_sea_open }'),
     (L,'p.gw, p.gh, p.world && p.seam_fit, largest_is_open(p)))','p.gw, p.gh, p.world && p.seam_fit && !ogv_old(), largest_is_open(p)))'),
     (L,'    let wrap = p.world && p.seam_fit;\n    // Ruling CU item 1, the late drain','    let wrap = p.world && p.seam_fit && !ogv_old();\n    ogv_look("before the breach", field, sea_level, p.peak_m, gw, orogen_belt.as_deref(), Some(volcanic_field));\n    // Ruling CU item 1, the late drain'),
     (L,'    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach"','    ogv_look("after the breach", field, sea_level, p.peak_m, gw, None, None);\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S22 late belt breach"'),
     (L,"if let (Some(belt), Some(open_sea)) = (orogen_belt, open_sea) {","if let (Some(belt), Some(open_sea)) = (orogen_belt.clone(), open_sea) {")]
    P+=[(L,'    if p.volc.dry_active_craters\n        && let Some(v) = volcanoes\n','    if let (Some(o), true) = (open_sea, std::env::var_os("OGV_MOMENT").is_some()) {\n        let now = cartalith_terrain::open_sea::open_sea(field, sea_level, gw, gh, world && p.seam_fit && !ogv_old(), largest_is_open(p));\n        let under = |i: usize| f64::from(field[i]) < sea_level;\n        println!("MOMENT|causal {}|under the sea and open then, not now {}|open now, not then {}", p.causal_tail, (0..gw * gh).filter(|&i| under(i) && o[i] && !now[i]).count(), (0..gw * gh).filter(|&i| under(i) && !o[i] && now[i]).count());\n    }\n    if p.volc.dry_active_craters\n        && let Some(v) = volcanoes\n')]
    A.append((L,'''
/// ogv: the rows' old behaviour with `seam_fit` on.
fn ogv_old() -> bool { std::env::var_os("OGV_OLD").is_some() }
/// ogv: the ground round the cell `OGV_AT` (x,y), in metres over the sea; `b` belt, `v` volcano.
fn ogv_look(what: &str, f: &[f32], sea: f64, peak: f64, gw: usize, belt: Option<&[u8]>, vol: Option<&[f32]>) {
    let Ok(at) = std::env::var("OGV_AT") else { return };
    let (x, y) = at.split_once(',').unwrap();
    let (x, y): (i64, i64) = (x.parse().unwrap(), y.parse().unwrap());
    println!("LOOK|{what}|old {}", ogv_old());
    for yy in y - 5..=y + 5 {
        println!("LOOK|{yy}|{}", (x - 7..=x + 7).map(|q| { let i = yy as usize * gw + q.rem_euclid(gw as i64) as usize; format!("{:>6.0}{}{}", (f64::from(f[i]) - sea) * peak / (1.0 - sea), if belt.is_some_and(|b| b[i] != 0) { "b" } else { " " }, if vol.is_some_and(|v| v[i] > 0.0) { "v" } else { " " }) }).collect::<Vec<_>>().join(""));
    }
}
'''))
P+=[tuple([W+m.split('@@')[0]]+m.split('@@')[1:]) for m in sys.argv[2:] if '@@' in m]
F={p[0] for p in P}|{a[0] for a in A}; raw={f:open(f,'rb').read() for f in F}; cur={f:b.decode().replace('\r\n','\n') for f,b in raw.items()}
for f,o,n in P: assert cur[f].count(o)==1,(f,cur[f].count(o),o); cur[f]=cur[f].replace(o,n)
for f,t in A: cur[f]+=t
C=['cargo','test','-j','3']+[x for k in ('inherits="release"','lto=false','codegen-units=16') for x in ('--config','profile.lc32.'+k)]+['--profile','lc32','-p','cartalith-godot','--lib','--no-run']+(['--features','cartalith-engine/stage-trace'] if TR else [])
try:
    for f,t in cur.items(): open(f,'wb').write((t.replace('\n','\r\n') if b'\r\n' in raw[f][:4000] else t).encode())
    r=subprocess.run(C,cwd=W+'..',capture_output=True,text=True,encoding='utf-8',errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)',r.stderr))[:6000] or r.stderr[-1500:]); sys.exit(1)
    e=re.search(r'Executable.*\((.*?\.exe)\)',r.stderr)[1]; e=e if ':' in e[:3] else W+'../'+e; shutil.copy2(e,OUT); print('built',OUT)
finally:
    for f,b in raw.items(): open(f,'wb').write(b)
