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

// One grouped `use` with the Godot imports: the layering ratchet counts per top-level item, and this file is glue.
use {
    crate::WorldGen,
    cartalith_civ::belief::{religion_index, religion_key, CIV_RELIGION_COUNT},
    cartalith_civ::belief_map::{custom_remap, encode_node, picture_key, Claim, Lattice, Model, Town, MAX_CUSTOM},
    cartalith_civ::religion_library::ReligionChoice,
    godot::classes::{image::Format, Image, ImageTexture},
    godot::prelude::*,
};

fn image_texture(w: usize, h: usize, fmt: Format, bytes: Vec<u8>) -> Option<Gd<ImageTexture>> {
    let img = Image::create_from_data(w as i32, h as i32, false, fmt, &PackedByteArray::from(bytes))?;
    ImageTexture::create_from_image(&img)
}

#[godot_api(secondary)]
impl WorldGen {
    /// The custom religions some nation holds, in id order and at most `MAX_CUSTOM`: `(id, name, colour, base index)`.
    /// Slot `k` of the layer is `CIV_RELIGION_COUNT + k`. Not a `#[func]`.
    fn religion_customs(&self) -> Vec<(u32, String, [f32; 3], usize)> {
        let Some(civ) = self.civ.as_ref() else { return Vec::new() };
        let mut out: Vec<(u32, String, [f32; 3], usize)> = Vec::new();
        for e in civ.faction_roster.0.iter() {
            if let ReligionChoice::Custom(d) = civ.religions.choice(&e.religion) {
                if !out.iter().any(|c| c.0 == d.id) {
                    let c = d.colour;
                    out.push((d.id, d.name.clone(), [c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0], religion_index(&d.base_key).unwrap_or(0)));
                }
            }
        }
        out.sort_by_key(|c| c.0);
        out.truncate(MAX_CUSTOM);
        out
    }

    /// Settlements as [`Town`]s (cell centres in km) for the layer, or `None` unless a belief run that fits the world
    /// exists (`belief_current`, the gate `get_settlements` uses). A town of a nation holding a custom religion whose
    /// base leads in it is put under the custom religion (`belief_map::custom_remap`). Not a `#[func]`.
    fn religion_towns(&self, cell_km: f64) -> Option<Vec<Town>> {
        let civ = self.civ.as_ref()?;
        let belief = civ.belief_current()?;
        let customs = self.religion_customs();
        Some(
            civ.settlements
                .iter()
                .zip(belief)
                .map(|(s, b)| {
                    let mut share = [0.0; cartalith_civ::belief_map::N];
                    share[..CIV_RELIGION_COUNT].copy_from_slice(&b.share);
                    let held = civ.faction_roster.0.get(s.placement.faction.max(0) as usize).and_then(|e| match civ.religions.choice(&e.religion) {
                        ReligionChoice::Custom(d) => customs.iter().position(|c| c.0 == d.id),
                        _ => None,
                    });
                    if let Some(k) = held {
                        custom_remap(&mut share, customs[k].3, k);
                    }
                    Town::at_cell(s.placement.x, s.placement.y, s.pop, share, cell_km)
                })
                .collect(),
        )
    }

    /// Claimed land (`territory > 0` on land) for the wash to go on in, or `None` when the grids do not fit. Not a `#[func]`.
    fn religion_claim(&self, cell_km: f64) -> Option<Claim> {
        let civ = self.civ.as_ref()?;
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if civ.territory.len() != gw * gh || civ.water_bodies.len() != gw * gh {
            return None;
        }
        Some(Claim { gw, gh, cell_km, mask: civ.territory.iter().zip(&civ.water_bodies).map(|(&t, &w)| t > 0 && w == 0).collect() })
    }

    /// The model the wash and the hover both read: the towns, the claimed land. Not a `#[func]`.
    fn religion_model(&self, towns: Vec<Town>, cell_km: f64) -> Model {
        let gh = self.gh.max(0) as usize;
        let m = Model::build(towns, self.map_width_km, cell_km * gh as f64, self.world);
        match self.religion_claim(cell_km) {
            Some(c) => m.with_claim(c),
            None => m,
        }
    }

    /// The picture's key (see `belief_map::picture_key`), or `None` with no layer. Not a `#[func]`.
    fn religion_key_u64(&self) -> Option<u64> {
        let civ = self.civ.as_ref()?;
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let cell_km = self.map_width_km / gw.max(1) as f64;
        let towns = self.religion_towns(cell_km)?;
        let land = civ.water_bodies.iter().filter(|&&w| w == 0).count();
        let claimed = self.religion_claim(cell_km).map_or(0, |c| c.mask.iter().filter(|&&m| m).count());
        let mut extra: u64 = 0xcbf2_9ce4_8422_2325;
        for (id, name, col, base) in self.religion_customs() {
            for b in id.to_le_bytes().into_iter().chain(name.bytes()).chain(col.iter().flat_map(|c| c.to_le_bytes())).chain((base as u64).to_le_bytes()) {
                extra = (extra ^ b as u64).wrapping_mul(0x100_0000_01b3);
            }
        }
        Some(picture_key(gw, gh, self.map_width_km, self.world, land, claimed, extra, &towns))
    }

    /// One row of a legend or a reading: the religion's key, its slot, its share, and for a custom religion its own
    /// name and colour. Not a `#[func]`.
    fn religion_row(&self, i: usize, share: f64, customs: &[(u32, String, [f32; 3], usize)]) -> VarDictionary {
        match i.checked_sub(CIV_RELIGION_COUNT).and_then(|k| customs.get(k)) {
            Some(c) => vdict! { "key" => format!("custom:{}", c.0).as_str(), "index" => i as i64, "share" => share, "name" => c.1.as_str(), "colour" => Color::from_rgb(c.2[0], c.2[1], c.2[2]) },
            None => vdict! { "key" => religion_key(i).unwrap_or("none"), "index" => i as i64, "share" => share },
        }
    }

    /// A string that changes whenever the religion picture would: empty when
    /// there is no layer that fits the world. The shell compares it to know
    /// when to rebuild and when to drop the wash, instead of listing the events
    /// (a run, an edit, a regenerate, an undo, an opened project) by hand.
    #[func]
    fn religion_layer_key(&self) -> GString {
        self.religion_key_u64().map_or_else(GString::new, |k| GString::from(format!("{k:016x}").as_str()))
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
        let Some(towns) = self.religion_towns(cell_km) else { return state("no_layer") };
        if civ.water_bodies.len() != gw * gh {
            return state("no_land");
        }
        let customs = self.religion_customs();
        let model = self.religion_model(towns, cell_km);
        let lattice = Lattice::build(&model);
        let mut pal: Vec<[f32; 3]> = palette.as_slice().iter().take(CIV_RELIGION_COUNT).map(|c| [c.r, c.g, c.b]).collect();
        pal.resize(CIV_RELIGION_COUNT, [0.5; 3]);
        pal.extend(customs.iter().map(|c| c.2));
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
            legend.push(&self.religion_row(i, v, &customs));
        }
        let people: f64 = model.towns().iter().map(|t| t.people).sum();
        let key = self.religion_key_u64().map_or_else(String::new, |k| format!("{k:016x}"));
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
        let Some(towns) = self.religion_towns(cell_km) else { return state("no_layer") };
        if civ.water_bodies.len() != gw * gh {
            return state("no_land");
        }
        let (cx, cy) = (gx as usize, gy as usize);
        let mut d = state("ok");
        if civ.water_bodies[cy * gw + cx] != 0 {
            d.set("water", true);
            return d;
        }
        let customs = self.religion_customs();
        let model = self.religion_model(towns, cell_km);
        let Some(mix) = model.mix_at((cx as f64 + 0.5) * cell_km, (cy as f64 + 0.5) * cell_km) else {
            d.set("covered", false);
            return d;
        };
        let mut rows: Vec<(usize, f64)> = mix.shares.iter().copied().enumerate().filter(|&(_, v)| v > 0.0).collect();
        rows.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal).then(x.0.cmp(&y.0)));
        let mut shares = Array::<VarDictionary>::new();
        for (i, v) in rows {
            shares.push(&self.religion_row(i, v, &customs));
        }
        d.set("covered", true);
        d.set("shares", &shares);
        d.set("coverage", mix.coverage);
        d
    }
}
