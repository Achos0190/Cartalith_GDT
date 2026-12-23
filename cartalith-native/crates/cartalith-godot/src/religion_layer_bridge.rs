//! The religion layer's `#[func]` surface (Ruling LC item 56): the wash's two
//! textures and the legend, the hover reading, and a key that says when either
//! has gone stale. The maths is `cartalith_civ::belief_map`; this file only
//! gathers what it needs from [`CivData`] and marshals the answer.
//!
//! # Nothing is stored
//!
//! Every call recomputes from `CivData::belief_current()`, the same gate
//! `get_settlements` uses, so a layer that does not fit the world (never run,
//! or a settlement or a faction's religion changed since) answers
//! `state = "no_layer"` and **never** an old picture. No field was added to
//! `CivData`: its literal is built in many files and `world_digest.rs` lists it.
//!
//! # What it never does
//!
//! It never invents data: with no run there is no texture and no shares, and
//! the shell says so in one sentence. It never reads the faction colours: the
//! shell passes the one religion palette in.

use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture};
use godot::prelude::*;

use cartalith_civ::belief::{religion_key, CIV_RELIGION_COUNT};
use cartalith_civ::belief_map::{encode_node, Lattice, Model, Town};

use crate::{CivData, WorldGen};

/// Settlement people and shares for [`Model::build`], with positions at cell
/// centres in km. `None` unless a belief layer that fits the world exists.
fn towns_of(civ: &CivData, cell_km: f64) -> Option<Vec<Town>> {
    let belief = civ.belief_current()?;
    Some(
        civ.settlements
            .iter()
            .zip(belief)
            .map(|(s, b)| Town {
                x_km: (s.placement.x as f64 + 0.5) * cell_km,
                y_km: (s.placement.y as f64 + 0.5) * cell_km,
                people: s.pop as f64,
                share: b.share,
            })
            .collect(),
    )
}

/// FNV-1a over the numbers the picture depends on: grid, settlement cells,
/// people and every share. Equal keys mean an equal picture.
fn layer_key(civ: &CivData, gw: usize, gh: usize, km: f64, world: bool) -> Option<u64> {
    let belief = civ.belief_current()?;
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |v: u64| {
        for b in v.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    };
    put(gw as u64);
    put(gh as u64);
    put(km.to_bits());
    put(world as u64);
    put(civ.water_bodies.iter().filter(|&&w| w == 0).count() as u64);
    for (s, b) in civ.settlements.iter().zip(belief) {
        put(s.placement.x as u64);
        put(s.placement.y as u64);
        put(s.pop as u64);
        for v in b.share {
            put((v as f32).to_bits() as u64);
        }
    }
    Some(h)
}

fn image_texture(w: usize, h: usize, fmt: Format, bytes: Vec<u8>) -> Option<Gd<ImageTexture>> {
    let img = Image::create_from_data(w as i32, h as i32, false, fmt, &PackedByteArray::from(bytes))?;
    ImageTexture::create_from_image(&img)
}

#[godot_api(secondary)]
impl WorldGen {
    /// A string that changes whenever the religion picture would: empty when
    /// there is no layer that fits the world. The shell compares it to know
    /// when to rebuild and when to drop the wash, instead of listing the events
    /// (a run, an edit, a regenerate, an undo, an opened project) by hand.
    #[func]
    fn religion_layer_key(&self) -> GString {
        let (Some(civ), gw, gh) = (self.civ.as_ref(), self.gw.max(0) as usize, self.gh.max(0) as usize) else {
            return GString::new();
        };
        layer_key(civ, gw, gh, self.map_width_km, self.world).map_or_else(GString::new, |k| GString::from(format!("{k:016x}").as_str()))
    }

    /// The wash. `palette` is the shell's religion colours in `CIV_RELIGIONS`
    /// order (`CivilizationWorkspace._religion_color`). `{state}` is `"ok"`,
    /// `"no_world"` (nothing to read), `"no_layer"` (no run that fits the world)
    /// or `"no_land"` (an opened world that carries no sea mask). With `"ok"`:
    /// `colour` and `second` (RGBA8 lattice textures, premultiplied, see
    /// `belief_map::encode_node`), `land` (grid-sized L8, 255 on land), `legend`
    /// (`{key, index, share}` of all people, largest first, none omitted),
    /// `people` (total) and `key` (as `religion_layer_key`).
    #[func]
    fn build_religion_layer(&self, palette: PackedColorArray) -> VarDictionary {
        let state = |s: &str| vdict! { "state" => s };
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let Some(civ) = self.civ.as_ref() else { return state("no_world") };
        if gw == 0 || gh == 0 || civ.settlements.is_empty() {
            return state("no_world");
        }
        let cell_km = self.map_width_km / gw as f64;
        let Some(towns) = towns_of(civ, cell_km) else { return state("no_layer") };
        if civ.water_bodies.len() != gw * gh {
            return state("no_land");
        }
        let model = Model::build(towns, self.map_width_km, cell_km * gh as f64, self.world);
        let lattice = Lattice::build(&model);
        let pal: Vec<[f32; 3]> = palette.as_slice().iter().map(|c| [c.r, c.g, c.b]).collect();
        let (mut a, mut b) = (Vec::with_capacity(lattice.nodes.len() * 4), Vec::with_capacity(lattice.nodes.len() * 4));
        for n in &lattice.nodes {
            let (pa, pb) = encode_node(n.as_ref(), &pal);
            a.extend_from_slice(&pa);
            b.extend_from_slice(&pb);
        }
        let land: Vec<u8> = civ.water_bodies.iter().map(|&w| if w == 0 { 255 } else { 0 }).collect();
        let (lw, lh) = (lattice.w, lattice.h);
        let (Some(t1), Some(t2), Some(t3)) = (image_texture(lw, lh, Format::RGBA8, a), image_texture(lw, lh, Format::RGBA8, b), image_texture(gw, gh, Format::L8, land)) else {
            return state("no_world");
        };
        let mut legend = Array::<VarDictionary>::new();
        let mut rows: Vec<(usize, f64)> = model.people_shares().map_or_else(Vec::new, |s| s.iter().copied().enumerate().filter(|&(_, v)| v > 0.0).collect());
        rows.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal).then(x.0.cmp(&y.0)));
        for (i, v) in rows {
            legend.push(&vdict! { "key" => religion_key(i).unwrap_or("none"), "index" => i as i64, "share" => v });
        }
        let people: f64 = model.towns().iter().map(|t| t.people).sum();
        let key = layer_key(civ, gw, gh, self.map_width_km, self.world).map_or_else(String::new, |k| format!("{k:016x}"));
        vdict! { "state" => "ok", "colour" => &t1, "second" => &t2, "land" => &t3, "legend" => &legend, "people" => people, "key" => key.as_str() }
    }

    /// What the religion layer says at grid position `(gx, gy)` (fractions
    /// allowed; the cell under it is read): `{state}` as `build_religion_layer`,
    /// and with `"ok"` `water` (true on sea and lakes, nothing else is added),
    /// or `covered` plus, when covered, `shares` (`{key, index, share}`, largest
    /// first, only religions held) and `coverage`. The same maths as the wash,
    /// at the cell's centre.
    #[func]
    fn religion_at(&self, gx: f64, gy: f64) -> VarDictionary {
        let state = |s: &str| vdict! { "state" => s };
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let Some(civ) = self.civ.as_ref() else { return state("no_world") };
        if gw == 0 || gh == 0 || civ.settlements.is_empty() || gx < 0.0 || gy < 0.0 || gx >= gw as f64 || gy >= gh as f64 {
            return state("no_world");
        }
        let cell_km = self.map_width_km / gw as f64;
        let Some(towns) = towns_of(civ, cell_km) else { return state("no_layer") };
        if civ.water_bodies.len() != gw * gh {
            return state("no_land");
        }
        let (cx, cy) = (gx as usize, gy as usize);
        let mut d = state("ok");
        if civ.water_bodies[cy * gw + cx] != 0 {
            d.set("water", true);
            return d;
        }
        let model = Model::build(towns, self.map_width_km, cell_km * gh as f64, self.world);
        let Some(mix) = model.mix_at((cx as f64 + 0.5) * cell_km, (cy as f64 + 0.5) * cell_km) else {
            d.set("covered", false);
            return d;
        };
        let mut rows: Vec<(usize, f64)> = (0..CIV_RELIGION_COUNT).map(|i| (i, mix.shares[i])).filter(|&(_, v)| v > 0.0).collect();
        rows.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal).then(x.0.cmp(&y.0)));
        let mut shares = Array::<VarDictionary>::new();
        for (i, v) in rows {
            shares.push(&vdict! { "key" => religion_key(i).unwrap_or("none"), "index" => i as i64, "share" => v });
        }
        d.set("covered", true);
        d.set("shares", &shares);
        d.set("coverage", mix.coverage);
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civ_timeline_tests::{empty_civ, mk_settlement};

    /// Protects: with no belief run, `towns_of` and `layer_key` say "no layer" (`None`), never an empty picture.
    #[test]
    fn no_run_means_no_layer_and_no_key() {
        let civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![]);
        assert!(towns_of(&civ, 1.0).is_none());
        assert!(layer_key(&civ, 10, 10, 100.0, false).is_none());
    }

    /// Protects: the key moves with the numbers the picture depends on and with nothing else.
    #[test]
    fn the_key_follows_the_picture() {
        let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![]);
        civ.civ_belief_run(0, &[]);
        let k0 = layer_key(&civ, 10, 10, 100.0, false).expect("a run exists");
        assert_eq!(k0, layer_key(&civ, 10, 10, 100.0, false).unwrap());
        assert_ne!(k0, layer_key(&civ, 11, 10, 100.0, false).unwrap(), "grid");
        assert_ne!(k0, layer_key(&civ, 10, 10, 100.0, true).unwrap(), "planet");
        civ.settlements[0].pop += 1;
        assert_ne!(k0, layer_key(&civ, 10, 10, 100.0, false).unwrap(), "people");
        let towns = towns_of(&civ, 2.0).unwrap();
        assert_eq!((towns[0].x_km, towns[0].y_km), (11.0, 1.0), "cell centres in km");
    }
}
