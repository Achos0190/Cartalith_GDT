//! `exportGeoJSON`'s Godot boundary, and the import direction alongside it
//! — `GUI_GAP_REGISTER.md` DM-03, `PARITY_AUDIT.md` §3.1.
//!
//! `cartalith_engine::geojson` has been fully ported and golden-verified
//! (nine reference functions, `golden_parity_geojson.rs`) since milestone E2
//! with **no caller at all**: `FUNCTIONAL_CONTRACT.md` therefore read the
//! capability as "Absent" when only the boundary was missing.
//! `data_manager_window.gd`'s own Export ▸ GIS row named the size of the gap
//! exactly — *"one `#[func]` plus assembling a `GeoJsonWorld`"*. This module
//! is that, and nothing more; every number it emits comes out of
//! `cartalith_engine::geojson`, which is where the parity lives.
//!
//! ## What this world can put in the document, and what it cannot
//!
//! Three of the reference's inputs have no equivalent in this port, and the
//! document says so by *omission* rather than by inventing a value:
//!
//! - **POIs.** `CIV_POI_KEYS` classifies a `state.places` entry as a
//!   point-of-interest rather than a settlement. This port's civ layer has no
//!   POI concept at all — `SettlementKind` is the six settlement tiers and
//!   nothing else — so every place is emitted through the `settlement`
//!   branch. There is no `poi` layer here because there is nothing that could
//!   populate one.
//! - **`w.sea`.** The reference's `civWays` is one flat array holding both
//!   land ways and sea lanes, and `sea` distinguishes them. This port keeps
//!   them as two typed collections (`CivData::ways`/`::sea_routes`), so the
//!   flag is *derived* from which collection a way came out of rather than
//!   read off a shared record — the same information, recovered at the one
//!   place that needs it flat again.
//! - **Rivers.** `_riverNet` is a lazily-built cache on the reference's
//!   global scope; here the receiver tree and Strahler orders are already on
//!   `WorldState`, so the polylines are re-traced from them
//!   (`trace_river_polylines`, exactly as `urban_bridge` does) rather than
//!   cached. `min_order` is the reference's own `2` for this export — not the
//!   `1` the carve pipeline traces with.
//!
//! Everything else — settlements, ways, sea lanes, territory, provinces — is
//! real data off `CivData`, which means the interesting layers only exist for
//! a **freshly generated** world. A loaded save carries no civ data at all
//! (`SAVEFILE_COMPAT.md`, and `CivData`'s own doc comment), so exporting one
//! produces a valid document whose feature list is rivers and nothing else.
//!
//! ## The other direction
//!
//! `geojson_inspect` reads a document back and reports what is in it. The
//! parser it calls is `cartalith_io::geojson_import`, not `cartalith_engine`:
//! parsing text needs no world state, and reading an outside file is what
//! `cartalith-io` is for. It **could** have gone next to the writer, and the
//! price of not doing so is real and recorded at
//! `cartalith-io/tests/io_it/reference_geojson_round_trip.rs` -- a test in that
//! crate cannot call `export_geojson`, because `cartalith-engine` depends on
//! `cartalith-io` and not the reverse, so its round-trip fixture is a copy of
//! the exporter golden rather than a live call.
//!
//! It **validates and summarises; it does not apply**. What an imported
//! feature should do to a world is a product decision this port has not taken
//! — see that function's own doc comment for the three questions — and no
//! `godot-project/` file named it when it was written.

use godot::prelude::*;

use cartalith_engine::geojson::{
    export_geojson, GeoFaction, GeoJsonWorld, GeoPlace, GeoProvince, GeoWay,
};

use crate::{geojson_apply, journey_bridge, WorldGen, WorldSource};

/// The reference's `_riverNet` min-order for the export path (reference line
/// 12599's `traceRiverPolylines(..., 2)`), not the `1` `generate_terrain`
/// carves with.
const EXPORT_MIN_RIVER_ORDER: i32 = 2;

#[godot_api(secondary)]
impl WorldGen {
    /// `exportGeoJSON()` (reference HTML line 12576) minus the browser
    /// download: the whole world as one GeoJSON `FeatureCollection`, as a
    /// `String` ready for `FileAccess.store_string`.
    ///
    /// Coordinates are **local planar kilometres (east, north)** at this
    /// world's own scale, not WGS84 — the document's own `note` property says
    /// so, verbatim from the reference. North is up, so the grid's Y-down
    /// rows are flipped on the way out.
    ///
    /// Returns `""` before the first `generate()`/`load_save()` call (there is
    /// no world to describe). A world with no civilisation layer still
    /// exports: the result is a valid `FeatureCollection` carrying the river
    /// features and the world's own seed/scale properties.
    #[func]
    fn export_geojson(&self) -> GString {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        if gw == 0 || gh == 0 || self.source.is_none() {
            return GString::new();
        }

        // --- rivers ---------------------------------------------------
        // Only a complete world holds the receiver tree and Strahler orders
        // these need: a generated one, or a project saved with its substrate
        // (`SAVEFILE_COMPAT.md` §8.3). A `Loaded` world -- a legacy `.zip`, or
        // a project saved before 2026-09-24 -- has no receiver tree, so it
        // exports its settlements, roads and borders without rivers.
        let river_polys = match self.source.as_ref() {
            Some(WorldSource::Generated(ws)) => match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
                (Some(order), Some(ch)) => {
                    let traced = cartalith_hydrology::trace_river_polylines(
                        order,
                        &ch.recv,
                        gw,
                        gh,
                        EXPORT_MIN_RIVER_ORDER,
                    );
                    // The reference's own comment: no lake predicate here (a
                    // lake reach is real hydrology and belongs in the exported
                    // geometry), only the unrepresentable seam jump is cut.
                    let split = cartalith_hydrology::split_river_polylines(&traced, gw, None);
                    split
                        .into_iter()
                        .map(|poly| {
                            // `maxOrder`: the reference rescans the polyline
                            // rather than trusting the source cell's order.
                            let max_order = poly
                                .iter()
                                .map(|&(x, y)| {
                                    let idx = (y as usize) * gw + (x as usize);
                                    order.get(idx).copied().unwrap_or(0) as i32
                                })
                                .max()
                                .unwrap_or(0);
                            (poly, max_order)
                        })
                        .collect::<Vec<_>>()
                }
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        let rivers: Vec<cartalith_engine::geojson::GeoRiver<'_>> = river_polys
            .iter()
            .map(|(pts, o)| cartalith_engine::geojson::GeoRiver { pts, strahler_order: *o })
            .collect();

        // --- the civ layers -------------------------------------------
        // Every borrowed String below has to outlive the `GeoJsonWorld`, so
        // the owned intermediates (way names, faction names, traits) are
        // materialised here rather than inside the builders.
        // Declared before their borrowers: Rust drops in reverse declaration
        // order, so a `Vec<String>` a `GeoWay`/`GeoPlace` points into has to
        // be introduced first or it dies while still borrowed.
        let civ = self.civ.as_ref();
        let traits: Vec<Vec<String>> = civ
            .map(|c| c.settlements.iter().map(|s| c.place_extras.get(s.tid).traits).collect())
            .unwrap_or_default();
        // Sea lanes carry no `WayType`; the reference's own `w.type || 'road'`
        // default is what a record without one gets, and the `sea` flag is
        // what actually distinguishes them.
        let sea_names: Vec<String> = civ
            .map(|c| c.sea_routes.iter().map(|r| r.name.clone()).collect())
            .unwrap_or_default();
        let (places, ways, factions, provs, territory, province_raster);
        match civ {
            Some(civ) => {
                places = civ
                    .settlements
                    .iter()
                    .zip(&traits)
                    .map(|(s, t)| GeoPlace {
                        x: s.placement.x as f64,
                        y: s.placement.y as f64,
                        name: s.name.as_str(),
                        kind: journey_bridge::settlement_kind_key(s.placement.kind),
                        // No POI concept in this port — see the module doc.
                        is_poi: false,
                        pop: s.pop as i64,
                        faction: s.placement.faction,
                        faction_name: faction_name(&civ.faction_roster, s.placement.faction),
                        traits: t.as_slice(),
                    })
                    .collect::<Vec<_>>();

                ways = civ
                    .ways
                    .iter()
                    .filter(|w| !w.hidden)
                    .map(|w| GeoWay {
                        pts: &w.pts,
                        way_type: match w.way_type {
                            cartalith_civ::WayType::Highway => "highway",
                            cartalith_civ::WayType::Regional => "regional",
                            cartalith_civ::WayType::Road => "road",
                            cartalith_civ::WayType::Track => "track",
                            cartalith_civ::WayType::Ancient => "ancient",
                        },
                        name: w.name.as_str(),
                        km: w.km,
                        sea: false,
                    })
                    .chain(civ.sea_routes.iter().zip(&sea_names).map(|(r, n)| GeoWay {
                        pts: &r.pts,
                        way_type: "road",
                        name: n.as_str(),
                        km: r.km,
                        sea: true,
                    }))
                    .collect::<Vec<_>>();

                factions = (1..civ.faction_roster.0.len())
                    .map(|fid| {
                        // R1: `religion` is the engine key (a custom religion's
                        // base), never a project-local `custom:<id>` that means
                        // nothing outside this project; the custom religion's
                        // own name rides beside it as `religionName`, only when
                        // there is one (see `geo_religion_fields`).
                        let (religion, religion_name) =
                            geo_religion_fields(&civ.religions, &civ.faction_roster.0[fid].religion);
                        GeoFaction {
                            fid: fid as i32,
                            name: civ.faction_roster.0[fid].name.as_str(),
                            religion,
                            religion_name,
                        }
                    })
                    .collect::<Vec<_>>();
                provs = civ
                    .province_list
                    .iter()
                    .map(|p| GeoProvince {
                        id: p.id,
                        faction: p.faction,
                        name: p.name.as_str(),
                        faction_name: faction_name(&civ.faction_roster, p.faction),
                    })
                    .collect::<Vec<_>>();
                territory = civ.territory.as_slice();
                province_raster = civ.provinces.as_slice();
            }
            None => {
                places = Vec::new();
                ways = Vec::new();
                factions = Vec::new();
                provs = Vec::new();
                territory = &[][..];
                province_raster = &[][..];
            }
        }

        let world = GeoJsonWorld {
            gw,
            gh,
            map_width_km: self.map_width_km,
            // The reference writes its own `VERSION` global here. That is a
            // shell concern in this port (`GeoJsonWorld::version`'s own doc
            // comment says so), and this crate's package version is the only
            // build identity that exists — `region_export_tiles` makes the
            // same call with its own `"cartalith-native"` default.
            version: concat!("cartalith-native ", env!("CARGO_PKG_VERSION")),
            seed: self.seed,
            places: &places,
            ways: &ways,
            rivers: &rivers,
            // The reference's `typeof civTerritory !== 'undefined' &&
            // civTerritory` guard: no civ layer, no layer in the document.
            territory: (!territory.is_empty()).then_some((territory, factions.as_slice())),
            provinces: (!province_raster.is_empty()).then_some((province_raster, provs.as_slice())),
        };
        GString::from(export_geojson(&world).as_str())
    }

    /// Reads a GeoJSON `FeatureCollection` and reports what is in it, without
    /// changing this world in any way.
    ///
    /// # Why this validates and summarises rather than importing
    ///
    /// Parsing a document is settled and lives in `cartalith_io::parse_geojson`,
    /// which this calls. *Applying* one is not settled, and the questions are
    /// product decisions rather than engineering ones: an imported settlement
    /// names a `faction` and a `factionName` this world may not have; an
    /// imported `territory` is a polygon outline where `CivData::territory` is a
    /// per-cell raster; an imported `way` carries a type string with no
    /// `WayType` behind it. Rather than choose quietly, this entry point stops
    /// where the answer is known and hands the caller everything it needs to
    /// show a preview and ask.
    ///
    /// **No `godot-project/` file calls this function.** The Data manager's
    /// Import ▸ GIS / GeoJSON row landed on `apply_geojson_document`
    /// instead (`d79d776`), which applies with no preview step; this
    /// inspector is kept for a preview that does not exist yet.
    ///
    /// # What comes back
    ///
    /// Always `ok`. On a refusal, `error` carries a message naming the fault and
    /// where it is, plus `feature` when the fault is inside one particular
    /// feature. On success:
    ///
    /// * `features` — how many were read;
    /// * `crs` — `"planar_km"` when the document carries the export's own CRS
    ///   note, `"unstated"` when it says nothing. **There is no third value and
    ///   no default**: a document that names a reference system is refused, and
    ///   "unstated" is not a claim that the coordinates are kilometres. A
    ///   caller that treats `unstated` as `planar_km` is making that decision
    ///   itself;
    /// * `layers` and `geometry_types` — counts keyed by `properties.layer` and
    ///   by GeoJSON geometry type. A feature with no `layer` is left out of
    ///   `layers` rather than filed under an invented name, and counted by the
    ///   separate `unlabelled` key, which is **omitted when there are none**;
    /// * `elevation_ignored` — a third coordinate was present and dropped;
    /// * `bounds_km` — `[min_east, min_north, max_east, max_north]`, **omitted
    ///   entirely** when the document holds no positions, because an empty
    ///   collection has no extent and `[0,0,0,0]` is a real one;
    /// * `seed`, `map_width_km`, `generator`, `version` — each **omitted** when
    ///   the document does not carry it. A foreign file has none of them, and
    ///   that is information, not a zero.
    #[func]
    fn geojson_inspect(&self, text: GString) -> VarDictionary {
        let doc = match cartalith_io::parse_geojson(&text.to_string()) {
            Ok(doc) => doc,
            Err(e) => {
                let mut out = vdict! { "ok" => false, "error" => e.to_string() };
                if let cartalith_io::GeoJsonError::Feature { index, .. } = &e {
                    out.set("feature", *index as i64);
                }
                return out;
            }
        };

        let mut layers = VarDictionary::new();
        let mut geometry_types = VarDictionary::new();
        let mut unlabelled = 0i64;
        for f in &doc.features {
            // A feature with no `properties.layer` is counted outside `layers`,
            // not under a stand-in key: a foreign document has no `layer`
            // convention at all, and any name invented for it -- "unlabelled"
            // included -- is a string some other writer could legitimately use
            // as a real layer, which would silently merge the two counts.
            match f.layer() {
                Some(layer) => bump(&mut layers, &layer.to_string()),
                None => unlabelled += 1,
            }
            bump(&mut geometry_types, f.geometry.type_name());
        }

        let mut out = vdict! {
            "ok" => true,
            "features" => doc.features.len() as i64,
            "crs" => match doc.crs {
                cartalith_io::CrsClaim::PlanarKm => "planar_km",
                cartalith_io::CrsClaim::Unstated => "unstated",
            },
            "elevation_ignored" => doc.elevation_ignored,
            "layers" => &layers,
            "geometry_types" => &geometry_types,
        };

        // Omitted, not zeroed: `has("unlabelled")` distinguishes "every feature
        // carried a layer" from "this reader did not look".
        if unlabelled > 0 {
            out.set("unlabelled", unlabelled);
        }

        if let Some((min_e, min_n, max_e, max_n)) = doc.bounds() {
            let extent: PackedFloat64Array = [min_e, min_n, max_e, max_n].into_iter().collect();
            out.set("bounds_km", &extent);
        }

        if let Some(props) = doc.properties.as_ref() {
            if let Some(v) = props.get("seed").and_then(serde_json::Value::as_i64) {
                out.set("seed", v);
            }
            if let Some(v) = props.get("mapWidthKm").and_then(serde_json::Value::as_f64) {
                out.set("map_width_km", v);
            }
            for (json_key, out_key) in [("generator", "generator"), ("version", "version")] {
                if let Some(v) = props.get(json_key).and_then(serde_json::Value::as_str) {
                    out.set(out_key, v);
                }
            }
        }
        out
    }

    /// Applies an imported GeoJSON document to this (generated) world —
    /// `geojson_inspect`'s own doc comment named this as unbuilt, and
    /// `LARGE_ITEM_RULINGS.md` Ruling V (2026-09-21) settled the question
    /// that was blocking it: an imported feature naming a faction this
    /// world doesn't have creates it. See `crate::geojson_apply`'s module
    /// doc for exactly what this places (`settlement`, `territory`) and
    /// what it reads but leaves unapplied (`poi`, `way`, `river`,
    /// `province`), and why each of those is a real reason rather than a
    /// gap.
    ///
    /// Refuses (`ok: false`, unchanged world) for the same parse faults
    /// `geojson_inspect` reports, plus one more: no complete world with a
    /// civilisation layer to apply anything to (before the first
    /// `generate()`, a legacy `.zip` or a project saved before 2026-09-24,
    /// which open without the world substrate -- `SAVEFILE_COMPAT.md` §8.3 --
    /// or a world with no civ layer). A project saved since reopens complete,
    /// with its territory editor, and imports as a generated world does.
    ///
    /// On success, `ok: true` plus counts of what happened — see this
    /// method's own field-by-field construction below for which keys are
    /// **omitted** rather than zeroed when they don't apply (`MISTAKES.md`:
    /// "omit the key; callers use has()").
    #[func]
    fn apply_geojson_document(&mut self, text: GString) -> VarDictionary {
        let doc = match cartalith_io::parse_geojson(&text.to_string()) {
            Ok(doc) => doc,
            Err(e) => {
                let mut out = vdict! { "ok" => false, "error" => e.to_string() };
                if let cartalith_io::GeoJsonError::Feature { index, .. } = &e {
                    out.set("feature", *index as i64);
                }
                return out;
            }
        };

        let gw = self.gw.max(0) as usize;
        let gh = self.gh.max(0) as usize;
        let sea = self.sea_level;
        let map_width_km = self.map_width_km;
        let world = self.world;
        // Three different absences, said as what they are. The third is
        // defensive: `absorb` and, since 2026-09-24, `project_open` both build
        // the territory editor beside every civ layer they install, so no path
        // reaches it today.
        let refusal: &str = match (&self.source, &self.civ, &self.civ_tools) {
            (Some(WorldSource::Generated(_)), Some(_), None) => {
                "this world has no territory editor -- regenerate to import borders"
            }
            _ => self.full_world_refusal(),
        };
        let (Some(civ), Some(WorldSource::Generated(ws)), Some(tools)) =
            (self.civ.as_mut(), self.source.as_mut(), self.civ_tools.as_mut())
        else {
            return vdict! {
                "ok" => false,
                "error" => refusal
            };
        };

        let ctx = geojson_apply::ApplyCtx {
            gw,
            gh,
            map_width_km,
            sea,
            world,
            field: &ws.field,
            water_bodies: &civ.water_bodies,
        };
        let report = geojson_apply::apply_geojson(
            &doc,
            &ctx,
            &mut civ.settlements,
            &mut civ.next_tid,
            &mut tools.name_rng,
            &mut tools.territory_paint,
            &mut civ.faction_roster,
        );
        // An imported territory polygon is written into the Territory tool's
        // accumulated override layer, not the claim grid, so a recompute
        // re-anchors it (`CivTools::rebase`) instead of erasing it. The grid
        // is then recomposed exactly as a paint commit recomposes it, and the
        // provinces follow it the same way (`crate::civ_reprovince`) rather
        // than crossing it until a recompute.
        let territory_applied = report.territory_features_applied() > 0;
        if territory_applied {
            tools.recompose(&mut civ.territory);
            crate::civ_reprovince(civ, gw, gh);
        }
        let placed = report.settlements_placed();
        // SG-01, the same note `civ_drop_settlement` carries: roads,
        // territory (the parts this call didn't itself paint) and trade
        // balances were all derived before any of this existed.
        self.civ_dirty = true;
        // ED-02, recorded and not reversible -- the same entry kind a
        // Territory commit records, for the same reason: the pre-import claim
        // grid and settlement list are not retained.
        if territory_applied || placed > 0 {
            self.ledger.record(
                "civ",
                "GeoJSON import",
                format!(
                    "{placed} settlement(s) placed, {} territory cell(s) claimed",
                    report.territory_cells_painted()
                ),
                crate::undo::EntryKind::Recorded(
                    "the pre-import claim grid and settlement list are not retained; imported borders live in the Territory paint layer, so a Territory subtract stroke over them restores the computed owner",
                ),
            );
        }

        let factions_created: PackedStringArray =
            report.factions_created.iter().map(GString::from).collect();
        let mut out = vdict! {
            "ok" => true,
            "features" => doc.features.len() as i64,
            "settlements_placed" => report.settlements_placed() as i64,
            "settlements_skipped" => report.settlements_skipped() as i64,
            "territory_features_applied" => report.territory_features_applied() as i64,
            "territory_cells_painted" => report.territory_cells_painted() as i64,
            "factions_created" => &factions_created,
        };

        let unsupported = report.unsupported_layer_counts();
        if !unsupported.is_empty() {
            let mut d = VarDictionary::new();
            for (layer, count) in unsupported {
                // A feature with no `layer` at all reports here under the
                // empty string -- `geojson_inspect`'s own `unlabelled`
                // counter is the precedent for a separate bucket rather
                // than an invented name.
                d.set(layer.as_str(), count as i64);
            }
            out.set("unsupported_layers", &d);
        }
        if report.crs_unstated {
            out.set("crs_unstated", true);
        }
        // Omitted, not zeroed. A territory polygon naming no faction lands
        // here: the override layer it is written into cannot say "unclaimed"
        // (`geojson_apply.rs`'s module doc).
        let territory_skipped = report.territory_features_skipped();
        if territory_skipped > 0 {
            out.set("territory_features_skipped", territory_skipped as i64);
        }
        out
    }
}

/// `civFactionNames[f] || CIV_FACTIONS[f][0] || 'Unclaimed'`, resolved
/// against this world's live roster. Out-of-range (and faction `0`, whose
/// roster row *is* "Unclaimed") both fall through to the same literal, which
/// is what the reference's `||` chain does.
fn faction_name(roster: &crate::civ_roster_bridge::FactionRoster, fid: i32) -> &str {
    match usize::try_from(fid).ok().and_then(|i| roster.0.get(i)) {
        Some(e) if !e.name.is_empty() => e.name.as_str(),
        _ => "Unclaimed",
    }
}

/// One more of `key` in a count dictionary, starting at one when it is new.
fn bump(counts: &mut VarDictionary, key: &str) {
    let now = counts.get(key).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(0);
    counts.set(key, now + 1);
}

/// What the GeoJSON territory layer writes for a faction's stored religion:
/// `(religion, religion_name)`.
///
/// `religion` is the **engine key** ([`ReligionLibrary::engine_key`]: a custom
/// religion's base, `"none"` for a dangling `custom:` reference, a built-in
/// unchanged) -- the exported vocabulary key stays what it was, because a
/// project-local `custom:<id>` means nothing outside this project. The second
/// element is the custom religion's **own name**, present only for a stored
/// `custom:<id>` that resolves (FH-R1 display half): `None` for a built-in, a
/// legacy unknown key, or a dangling reference, so the writer emits no
/// `religionName` and a project with no custom religion exports exactly what it
/// did before. Display only -- nothing here feeds a simulation input.
fn geo_religion_fields<'a>(
    religions: &'a cartalith_civ::religion_library::ReligionLibrary,
    stored: &'a str,
) -> (&'a str, Option<&'a str>) {
    (religions.engine_key(stored), crate::civ_religion_bridge::custom_religion_name(religions, stored))
}

/// Tests of the GeoJSON bridge's religion handling: a custom religion exports its
/// own name beside the engine (base) key.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_civ::religion_library::{custom_religion_key, ReligionLibrary};

    /// Protects: FH-R1's GeoJSON display half -- a faction holding a custom
    /// religion exports the custom religion's own name (`religionName`) while
    /// `religion` stays the base vocabulary key; a built-in, a legacy unknown
    /// key and a dangling reference export no `religionName`. Mutation check:
    /// returning `None` for the name (the fall-back-to-the-base behaviour this
    /// row removes) turns the first assertion red.
    #[test]
    fn a_custom_religion_exports_its_own_name_beside_the_base_key() {
        let mut lib = ReligionLibrary::default();
        let id = lib.create("Church of the Tide", "sea_lords", (10, 20, 30), "").unwrap();
        let key = custom_religion_key(id);
        assert_eq!(geo_religion_fields(&lib, &key), ("sea_lords", Some("Church of the Tide")));
        assert_eq!(geo_religion_fields(&lib, "sun_cult"), ("sun_cult", None));
        assert_eq!(geo_religion_fields(&lib, "zen_legacy"), ("zen_legacy", None));
        assert_eq!(geo_religion_fields(&lib, "custom:99"), ("none", None), "dangling is not a name");

        // End to end through the writer, so the helper's output is what lands
        // in the document.
        let terr = [0, 0, 0, 0, 1, 1, 0, 1, 1];
        let (religion, religion_name) = geo_religion_fields(&lib, &key);
        let fs = [GeoFaction { fid: 1, name: "Aurelia", religion, religion_name }];
        let world = GeoJsonWorld {
            gw: 3, gh: 3, map_width_km: 3.0, version: "t", seed: 1,
            places: &[], ways: &[], rivers: &[],
            territory: Some((&terr, &fs)), provinces: None,
        };
        let doc = export_geojson(&world);
        assert!(doc.contains(r#""religion":"sea_lords","religionName":"Church of the Tide""#), "{doc}");
    }
}
