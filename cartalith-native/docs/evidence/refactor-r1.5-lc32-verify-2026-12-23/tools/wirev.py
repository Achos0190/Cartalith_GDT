"""wirev.py <out.exe> [trace] [file@@old@@new ...]: builds cartalith-godot's lib test (quick profile) with lcv.rs and the scratch patches, copies it out, puts the sources back."""
import re,shutil,subprocess,sys
W='C:/cw/c6b/cartalith-native/crates/'; OUT=sys.argv[1]; TR='trace' in sys.argv[2:]
T,S,G,ST=W+'cartalith-terrain/src/lib.rs',W+'cartalith-engine/src/stages/substrate.rs',W+'cartalith-godot/src/lib.rs',W+'cartalith-terrain/src/stage_trace.rs'
P=[(S,'build_age_field(gw, gh, &stress.boundary_mask, p.world && p.seam_fit)','build_age_field(gw, gh, &stress.boundary_mask, p.world && p.seam_fit && std::env::var_os("LCV_NOAGE").is_none())'),
 (S,'p.map_width_km, world, p.seam_fit, age_field','p.map_width_km, world, p.seam_fit && std::env::var_os("LCV_NONOISE").is_none(), age_field'),
 (T,'    d.iter().map(|&v| ((v as f64 / maxd)','    let maxd = lcv_hold(maxd);\n    d.iter().map(|&v| ((v as f64 / maxd)'),
 (T,'    for v in &mut out {\n        *v = (*v as f64 / mx) as f32;','    let mx = lcv_hold(mx);\n    for v in &mut out {\n        *v = (*v as f64 / mx) as f32;'),
 (T,'    let range = mx - mn;\n    let range = if range == 0.0 { 1.0 }','    let (mn, mx) = (lcv_hold(mn), lcv_hold(mx));\n    let range = mx - mn;\n    let range = if range == 0.0 { 1.0 }')]
A=[(T,'''
/// lcv: stores a planet-wide scale in one run and hands it back in the next.
fn lcv_hold(v: f64) -> f64 {
    static S: std::sync::Mutex<(Vec<f64>, usize)> = std::sync::Mutex::new((Vec::new(), 0));
    static LAST: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let k = std::env::var("LCV_KEEP").unwrap_or_default();
    let mut s = S.lock().unwrap();
    let mut l = LAST.lock().unwrap();
    if *l != k { if k == "store" { s.0.clear(); } s.1 = 0; *l = k.clone(); }
    match k.as_str() { "store" => { s.0.push(v); v } "use" => { s.1 += 1; s.0.get(s.1 - 1).copied().unwrap_or(v) } _ => v }
}
'''),(G,'\n#[cfg(test)]\n#[path = "C:/cw/lcv/lcv.rs"]\nmod lcv;\n')]
P+=[(W+'cartalith-engine/src/stages/carve.rs','    let mut rmask = vec![0u8; gw * gh];\n','    if std::env::var_os("LCV_HW").is_some() { println!("HALF|gw {gw}|km {}|widest valley {:.2} cells", p.map_width_km, half_ws.iter().cloned().fold(0f64, f64::max)); }\n    let mut rmask = vec![0u8; gw * gh];\n')]
P+=[(W+'cartalith-hydrology/src/lib.rs','            let r = half_w.ceil() as i64;\n            let y0 = (py as i64 - r).max(0) as usize;\n            let y1 = (py as i64 + r).min(h as i64 - 1) as usize;\n            for y in y0..=y1 {\n                // `at`','            let r = half_w.ceil() as i64;\n            let y0 = (py as i64 - r).max(0) as usize;\n            let y1 = (py as i64 + r).min(h as i64 - 1) as usize;\n            let r = if disc_wraps && std::env::var_os("LCV_ONCE").is_some() { r.min((w as i64 - 1) / 2) } else { r };\n            for y in y0..=y1 {\n                // `at`')]
if TR:
    P=P[:2]+[(ST,'impl TraceValue for [f32] {\n    fn trace_value(&self) -> String {\n','impl TraceValue for [f32] {\n    fn trace_value(&self) -> String {\n        if let Some(s) = lcv_step(self) { return s; }\n')]
    A=[A[1],(ST,'''
/// lcv: the step at the date line, the mean of the others, the share stepping more; and the same over pairs of cells that both stand over a quarter of the range.
fn lcv_step(v: &[f32]) -> Option<String> {
    let gw: usize = std::env::var("LCV_GW").ok()?.parse().ok()?;
    let gh = v.len() / gw;
    if gh * gw != v.len() || gh < gw / 4 { return None; }
    let (lo, hi) = v.iter().filter(|x| x.is_finite()).fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    let cut = lo + 0.25 * (hi - lo);
    let (mut d, mut hl, mut ho) = (vec![0f64; gw], (0f64, 0usize), (0f64, 0usize));
    for y in 0..gh { for x in 0..gw {
        let (a, b) = (v[y * gw + x], v[y * gw + (x + 1) % gw]);
        let q = f64::from((a - b).abs());
        d[x] += q / gh as f64;
        if a > cut && b > cut { if x == gw - 1 { hl = (hl.0 + q, hl.1 + 1) } else { ho = (ho.0 + q, ho.1 + 1) } }
    } }
    let l = d.pop().unwrap();
    Some(format!("[{l:e} {:e} {:.4} {:e} {} {:e} {}]", d.iter().sum::<f64>() / (gw - 1) as f64, d.iter().filter(|&&q| q > l).count() as f64 / (gw - 1) as f64, hl.0, hl.1, ho.0, ho.1))
}
''')]
if 'smv' in sys.argv[2:]: A.append((W+'cartalith-godot/src/world_digest.rs','\n#[path = "C:/cw/lcv/smv.rs"]\nmod smv;\n'))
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
