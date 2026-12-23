//! C-9 verifier, item 1: a digest of the whole app world (heights, sea level, water map, towns, roads, sea lanes, channels) with the switch NOT touched,
//! so the same file builds on the base (`212c0a06c`, which has no such switch) and on the head. `C9V|DIG|<tag>|<hex>` lines, compared by script.
use super::c9v_common::*;
#[test]
#[ignore]
fn c9v_digest() {
    for (tag, seed, km, arche, planet) in list(&[]) {
        let p = world(seed, km, &arche, gw(), planet);
        let (ws, c) = make(&p);
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        ws.field.iter().for_each(|v| fnv(&mut h, &v.to_bits().to_le_bytes()));
        fnv(&mut h, &ws.sea_level.to_bits().to_le_bytes());
        fnv(&mut h, &c.water_bodies);
        for s in &c.settlements { fnv(&mut h, &(s.placement.x as f64).to_bits().to_le_bytes()); fnv(&mut h, &(s.placement.y as f64).to_bits().to_le_bytes()); }
        for w in &c.ways { for &(x, y) in &w.pts { fnv(&mut h, &x.to_bits().to_le_bytes()); fnv(&mut h, &y.to_bits().to_le_bytes()); } }
        for w in &c.sea_routes { for &(x, y) in &w.pts { fnv(&mut h, &x.to_bits().to_le_bytes()); fnv(&mut h, &y.to_bits().to_le_bytes()); } }
        if let Some(cn) = ws.channels.as_ref() { fnv(&mut h, &cn.chan); cn.recv.iter().for_each(|r| fnv(&mut h, &r.to_le_bytes())); }
        println!("C9V|DIG|{tag}|{h:016x}|towns {}|ways {}|lanes {}", c.settlements.len(), c.ways.len(), c.sea_routes.len());
    }
}
