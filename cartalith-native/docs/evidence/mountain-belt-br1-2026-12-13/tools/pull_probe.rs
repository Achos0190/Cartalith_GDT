//! BR-1 crust-pull probe (`probe_pull.txt`): the planet window's plate pairs over 60 seeds of 800 km windows, then, per
//! seed at 800 and 12 800 km on 512 x 328, the margin cells typed subduction and those where an ocean-continent plate
//! pair's crust differs. Run as the `main.rs` of a scratch bin crate with `cartalith-terrain` as a path dependency
//! (`cargo run --release`); the ablation edits `PLATE_CRUST_PULL` to 0.0 and restores it.
use cartalith_terrain::planet_window::*;
use cartalith_terrain::*;
fn main() {
    let (mut co, mut cc, mut oo, mut multi) = (0, 0, 0, 0);
    for seed in 1000..1060 {
        let (pl, id) = window_plates(128, 82, 800.0, seed, 16, 1, 0.45);
        let mut seen: Vec<u16> = id.clone(); seen.sort_unstable(); seen.dedup();
        let oc = seen.iter().filter(|&&k| pl[k as usize].base < 0.0).count();
        if seen.len() != 2 { multi += 1; continue; }
        match oc { 0 => cc += 1, 1 => co += 1, _ => oo += 1 }
    }
    println!("60 seeds, 2-plate windows: C-C {cc}, C-O {co}, O-O {oo}; other plate counts {multi}");
    let (gw, gh) = (512usize, 328usize);
    for &km in &[800.0, 12800.0] {
    for seed in [12345, 31337, 4242, 810621, 71077345] {
        let (pl, id) = window_plates(gw, gh, km, seed, 16, 1, 0.45);
        let cf = generate_continentality_field(gw, gh, false, seed, 0.30, 0.50);
        let crust = window_crust(&cf, &id, &pl, 0.30, 0.60);
        let st = compute_stress_typed(gw, gh, false, &id, &pl, 1.2, 3.0, Some(&crust));
        let mut pair_co = 0; let mut pair_co_sub = 0; let mut conv = 0; let mut sub = 0;
        for y in 0..gh { for x in 0..gw-1 { let i = y*gw+x; let j = i+1; if id[i]!=id[j] {
            let (a,b) = (pl[id[i] as usize].base<0.0, pl[id[j] as usize].base<0.0);
            let t = st.boundary_type[i];
            if t==btype::COLLISION||t==btype::SUBDUCTION_OC||t==btype::ARC_OO { conv+=1; if t==btype::SUBDUCTION_OC {sub+=1;} }
            if a!=b { pair_co+=1; if (crust[i]<0.0)!=(crust[j]<0.0) {pair_co_sub+=1;} }
        }}}
        let mut seen: Vec<u16> = id.clone(); seen.sort_unstable(); seen.dedup();
        let kinds: String = seen.iter().map(|&k| if pl[k as usize].base < 0.0 {'O'} else {'C'}).collect();
        println!("{km} km seed {seed}: plates {kinds}; convergent edge cells {conv}, subduction {sub}; C-O plate-pair edges {pair_co}, crust differs on {pair_co_sub}");
    }}
}
