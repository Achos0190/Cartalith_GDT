// The measurement behind `planets.txt`: put into `mod tests` of `crates/cartalith-godot/src/label_bridge/lake.rs` to run it again.

    /// Measurement, no assertion (the owner's numbers in `docs/evidence/refactor-r1.5-og11d-2026-12-23/`): twenty planets at the
    /// app's settings, how many have a lake over the date line, how many lakes have another name by the new count, and how
    /// many are renamed by "Center landmasses" on an older project, on a new one, and as it was before.
    /// `cargo test -p cartalith-godot --lib lake::tests::measure -- --ignored --nocapture`.
    #[test]
    #[ignore = "measurement: generates twenty planets of 2048 x 1024 cells"]
    fn measure_lakes_over_the_date_line() {
        use cartalith_civ::labels::{lake_features_styled, LakeFeature, LAKE_LABEL_MIN_CELLS};
        for seed in 1..=20i32 {
            let mut p = crate::params::defaults();
            (p.gw, p.gh, p.tect.seed, p.map_width_km, p.world, p.use_gpu) = (2048, 1024, seed * 7919, 40_075.0, true, false);
            let (gw, gh) = (p.gw, p.gh);
            let mut ws = cartalith_engine::generate_terrain(&p);
            let (o, wind) = crate::coarse_ocean_wind_fields(&ws.field, gw, gh, true, ws.sea_level, &p);
            let civ = crate::compute_civilisation(
                &ws, gw, gh, true, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &wind), None, p.lake_balance, p.lake_inflow_fill,
            );
            let w = civ.water_bodies;
            let count = |w: &[u8], wrap| lake_features_styled(w, gw, gh, LAKE_LABEL_MIN_CELLS, None, wrap);
            // Labels of `a` whose lake, `off` columns on, has another name in `b`.
            let renamed = |a: &[LakeFeature], w: &[u8], b: &[LakeFeature], wrap: bool, off: usize| {
                let cell = |l: &LakeFeature, off: usize| l.cy.round() as usize * gw + (l.cx.round() as usize + gw - off) % gw;
                a.iter()
                    .filter(|l| {
                        let body = lake_cells(w, gw, gh, cell(l, off), wrap);
                        !b.iter().any(|n| n.name == l.name && body.binary_search(&cell(n, 0)).is_ok())
                    })
                    .count()
            };
            let (old, new) = (count(&w, false), count(&w, true));
            let distinct = new.iter().map(|l| &l.name).collect::<BTreeSet<_>>().len();
            let over: Vec<Vec<usize>> = distinct_names(&new).into_iter().filter_map(|n| {
                let l = new.iter().find(|l| l.name == n)?;
                let i = l.cy.round() as usize * gw + l.cx.round() as usize;
                let (whole, part) = (lake_cells(&w, gw, gh, i, true), lake_cells(&w, gw, gh, i, false));
                (whole.len() > part.len()).then(|| vec![whole.len(), part.len()])
            }).collect();
            let off = cartalith_engine::center::center_landmasses(&mut ws, gw, gh, true).map_or(0, |r| r.offset as usize);
            let mut t = w.clone();
            cartalith_engine::center::turn_grid(&mut t, gw, gh, off as isize);
            let (told, tnew) = (count(&t, false), count(&t, true));
            println!(
                "OG11D seed {} labels {} lakes {distinct} over the line [whole, largest part] {over:?} renamed by the count {} | turn {off}: old project {} new project {} as before {}",
                p.tect.seed, old.len(), renamed(&old, &w, &new, true, 0), renamed(&old, &t, &tnew, true, off), renamed(&new, &t, &tnew, true, off), renamed(&old, &t, &told, false, off),
            );
        }
    }

    /// The names of `f`, each once, in order.
    fn distinct_names(f: &[cartalith_civ::labels::LakeFeature]) -> Vec<String> {
        let mut seen = BTreeSet::new();
        f.iter().filter(|l| seen.insert(l.name.clone())).map(|l| l.name.clone()).collect()
    }
