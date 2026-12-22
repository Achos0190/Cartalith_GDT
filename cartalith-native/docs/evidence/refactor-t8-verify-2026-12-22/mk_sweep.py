"""Writes the verifier's sweep test: the lane's stage_reference.rs helpers plus a seeded random walk over every terrain
switch. Argument 1: the crate's tests folder."""
import re,sys
from tok import *
D=sys.argv[1]
src=open(f'{D}/stage_reference.rs',encoding='utf8').read().replace('\r\n','\n')
s=strip(open('old_lib.rs',encoding='utf8').read())
B=[]
for st,pre in [('TectonicParams','tect.'),('VolcanismParams','volc.'),('CraterParams','crater.'),('ClimateInputParams','climate.'),('ErosionPassParams','passes.'),('StreakSpikeParams','streak.'),('WorldParams','')]:
    m=re.search(r'pub struct '+st+r' \{(.*?)\n\}',s,re.S)
    B+=[pre+f for f in re.findall(r'pub (\w+): bool',m[1])]
skip=re.compile(r'^(urban_|labels_|landmark_|improved_|name_|lake_|glacier_ela_draw|world$|use_gpu|ws_tect)')
B=[b for b in B if not skip.match(b)]
rows='\n'.join(f'        flip!(p.{b});' for b in B)
code=f'''
/// VERIFIER ONLY (never committed): worlds drawn at random over all {len(B)} terrain switches, printed line by line, a panic printed as its text.
#[cfg(feature = "stage-trace")]
#[test]
#[ignore = "t8 verification sweep"]
fn t8v_sweep() {{
    let n: u64 = std::env::var("T8V_N").ok().and_then(|v| v.parse().ok()).unwrap_or(50);
    for k in 0..n {{
        let mut s = 0x9E37_79B9_7F4A_7C15u64.wrapping_mul(k + 1);
        let mut r = move || {{ s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s >> 11) as f64 / (1u64 << 53) as f64 }};
        for _ in 0..8 {{ r(); }}
        let seed = 1 + (r() * 999_999.0) as i32;
        let km = [150.0, 400.0, 800.0, 1600.0, 3200.0, 8000.0][(r() * 6.0) as usize];
        let base = r();
        let mut p = if base < 0.2 {{ golden(seed) }} else if base < 0.45 {{ app(seed, km) }} else {{ app_ws(seed, km) }};
        p.map_width_km = km;
        let rate = [0.05, 0.15, 0.35][(r() * 3.0) as usize];
        macro_rules! flip {{ ($e:expr) => {{ if r() < rate {{ $e = !$e; }} }}; }}
{rows}
        if r() < 0.35 {{ p.world_structure = earth_like(); }}
        p.world_structure.continentality = 0.15 + 0.6 * r();
        p.world_structure.tectonic_energy = r();
        p.world_structure.hotspot_density = r();
        p.use_gpu = r() < 0.4;
        if r() < 0.15 {{ (p.gw, p.gh, p.world, p.map_width_km) = (PLANET.0, PLANET.1, true, 40_075.0); (p.climate.lat_n, p.climate.lat_s) = (90.0, -90.0); }}
        p.tect.warp = [0.0, 0.45, 0.9][(r() * 3.0) as usize];
        p.tect.lloyd = (r() * 4.0) as usize;
        p.volc.count = (r() * 40.0) as i32;
        p.volc.age = r();
        p.crater.count = (r() * 200.0) as i32;
        p.stream.uplift = if r() < 0.3 {{ 0.002 }} else {{ 0.0 }};
        p.passes.evolve_cycles = if r() < 0.2 {{ 2 }} else {{ 0 }};
        p.geo_age = [0.5, 1.0, 2.0][(r() * 3.0) as usize];
        p.sea_level = 0.3 + 0.25 * r();
        resolve_peak(&mut p);
        println!("== {{k}} gpu={{}} ws={{}} world={{}} km={{}} procs={{}} carve={{}}", p.use_gpu, p.world_structure.enabled, p.world, p.map_width_km, p.geology_processes, p.carve_rivers);
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cartalith_terrain::stage_trace::capture(|| generate_terrain(&p))));
        match out {{
            Ok((ws, trace)) => {{ for l in trace.iter().chain(&world_lines(&ws)) {{ println!("{{l}}"); }} println!("GPU_STAGES {{:?}}", ws.gpu_stages_used); }}
            Err(e) => println!("PANIC {{}}", e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()),
        }}
    }}
}}
/// VERIFIER ONLY: one app world (`T8V_GW` wide, `T8V_KM`, `T8V_GPU`), terrain only, for a peak-memory reading from outside.
#[test]
#[ignore = "t8 verification peak"]
fn t8v_peak() {{
    let e = |k: &str, d: f64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let km = e("T8V_KM", 3200.0);
    let mut p = if e("T8V_WS", 1.0) == 1.0 {{ app_ws(12345, km) }} else {{ app(12345, km) }};
    p.gw = e("T8V_GW", 4096.0) as usize;
    p.gh = if km > 40_000.0 {{ p.gw / 2 }} else {{ p.gw * 1311 / 2048 }};
    p.world = km > 40_000.0;
    p.use_gpu = e("T8V_GPU", 0.0) == 1.0;
    resolve_peak(&mut p);
    let ws = generate_terrain(&p);
    let h = ws.field.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, v| (h ^ u64::from(v.to_bits())).wrapping_mul(0x0000_0100_0000_01b3));
    println!("T8V_PEAK {{}}x{{}} field={{h:016x}} gpu={{:?}}", p.gw, p.gh, ws.gpu_stages_used);
}}
'''
open(f'{D}/t8v_sweep.rs','w',encoding='utf8',newline='\n').write(src+code)
print(len(B),'switches')
