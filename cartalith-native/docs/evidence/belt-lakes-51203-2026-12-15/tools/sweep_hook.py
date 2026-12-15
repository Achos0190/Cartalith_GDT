"""Scratch sweep hook for the KQ (d) lane: env knobs in the remap fit and the breach. Never committed."""
import re,sys
R='C:/cw/lk/cartalith-native/crates/'
def sub(f,a,b):
    s=open(R+f,newline='',encoding='utf-8').read(); nl='\r\n' if '\r\n' in s else '\n'
    a=a.replace('\n',nl); b=b.replace('\n',nl); assert s.count(a)==1,(f,a,s.count(a))
    open(R+f,'w',newline='',encoding='utf-8').write(s.replace(a,b))
H='cartalith-terrain/src/hypsometry.rs'
sub(H,'''    let median = |gamma: f64| {
        let mut v: Vec<f64> = sample.iter().map(|&(ui, d, w)| remap(ui, d, w, gamma)).collect();''','''    let env = |k: &str| std::env::var(k).ok().filter(|s| !s.is_empty());
    let fit = env("LK_FIT").unwrap_or_default();
    let gmax = env("LK_GMAX").and_then(|s| s.parse().ok()).unwrap_or(GAMMA_MAX);
    let full = sample.len();
    let mw = sample.iter().map(|s| s.2).sum::<f64>() / full as f64;
    let fp = sample.iter().filter(|s| s.2 >= 1.0).count() as f64 / full as f64;
    let all = sample.clone();
    let sample: Vec<(f64, f64, f64)> = sample.into_iter().filter(|s| match fit.as_str() { "unp0" => s.2 <= 0.0, "unp1" => s.2 < 1.0, "half" => s.2 < 0.5, _ => true }).collect();
    if sample.is_empty() { return 1.0; }
    let median = |gamma: f64| {
        let mut v: Vec<f64> = sample.iter().map(|&(ui, d, w)| remap(ui, d, w, gamma)).collect();''')
sub(H,'''    let gamma = if median(GAMMA_MAX) >= target {
        GAMMA_MAX''','''    let gamma = if median(gmax) >= target {
        gmax''')
sub(H,"let (mut lo, mut hi) = (1.0, GAMMA_MAX);","let (mut lo, mut hi) = (1.0, gmax);")
sub(H,'''    // Ruling KI: the lift's bound in `u` units;''','''    {
        let mut v: Vec<f64> = all.iter().map(|&(ui, d, w)| remap(ui, d, w, gamma)).collect();
        let k = v.len() / 2;
        println!("FIT gamma {gamma:.3} mean_w {mw:.3} full {fp:.3} curve_median_m {:.0} deep_in {}", *v.select_nth_unstable_by(k, f64::total_cmp).1 * peak_m,
            land.iter().filter(|&&i| depth(i) * span > 0.004).count());
    }
    // Ruling KI: the lift's bound in `u` units;''')
E='cartalith-engine/src/lib.rs'
sub(E,'''        let max_depth = cartalith_terrain::geology::m_to_norm(tune.breach_max_depth_m, sea_level, p.peak_m);
''','''        let max_depth = cartalith_terrain::geology::m_to_norm(tune.breach_max_depth_m, sea_level, p.peak_m);
        let max_depth = std::env::var("LK_CAP").ok().and_then(|s| s.parse::<f64>().ok()).map_or(max_depth, |k| max_depth.max(k * 0.004));
''')
G='cartalith-godot/src/peak_refit_harness.rs'
sub(G,'''    let mut parts = spec.split('/');
    let (earth, ii, ij, il, ki)''','''    println!("ARM {spec}");
    for k in ["LK_FIT", "LK_GMAX", "LK_CAP"] {
        unsafe { std::env::set_var(k, "") };
    }
    let mut parts = spec.split('/');
    let (earth, ii, ij, il, ki)''')
sub(G,'''            other => panic!("unknown arm change {other}"),''','''            kv if kv.contains('=') => {
                let (k, v) = kv.split_once('=').unwrap();
                unsafe { std::env::set_var(format!("LK_{}", k.to_uppercase()), v) };
            }
            other => panic!("unknown arm change {other}"),''')
