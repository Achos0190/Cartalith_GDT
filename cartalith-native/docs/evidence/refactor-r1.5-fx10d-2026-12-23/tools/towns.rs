
// FX-10c's before/after record (`REFACTOR_PLAN.md`, 2026-12-22): one line per town of a generated and of an imported
// world, with `urban_snap_inputs` on and off, holding the rotation's bits, the layout's hash with and without them, and the site digest. Run
// it on two commits and compare the lines: a changed one is a town whose streets, rotation or freeze warning moved.
// The imported world is seed 483920's own heights read back through `infer_tectonics`, as a heightmap import does; it
// has no river network, which is the one case where a town is rotated. On the raw river trace, as the census above.
// Run: `… --lib town_layout_lines -- --ignored --nocapture --test-threads 1`, and keep the lines starting `LAY|`.
#[test]
#[ignore = "measurement: prints one line per town for a before/after comparison; run in release"]
fn fx_town_lines() {
    for (seed, km) in [(55_501, 800.0), (90_210, 1600.0), (7_701, 400.0)] {
    let (made, civ, gh, p) = crate::fh_r2_baseline::generate_world(seed, km, 6, 512);
    let gw = 512usize;
    let mut q = p.clone();
    q.hypsometry_climate = false; // as `import::import_heightmap` sets it
    let read = cartalith_engine::import::infer_tectonics(made.field.to_vec(), &q);
    let (o, w) = crate::coarse_ocean_wind_fields(&read.field, gw, gh, q.world, read.sea_level, &q);
    let read_civ = crate::compute_civilisation(
        &read, gw, gh, q.world, q.map_width_km, q.peak_m, q.river_density, &q.civ, &[], None, (&o, &w), None, q.lake_balance, q.lake_inflow_fill,
    );
    let mut rotated = 0;
    for (world, ws, civ, p) in [("made", &made, &civ, &p), ("imported", &read, &read_civ, &q)] {
        let river_polys = match (ws.stream_order.as_ref(), ws.channels.as_ref()) {
            (Some(order), Some(ch)) => cartalith_hydrology::trace_river_polylines(order, &ch.recv, gw, gh, 1),
            _ => Vec::new(),
        };
        let uw = UrbanWorld {
            field: &ws.field,
            flow: &ws.flow_discharge,
            water_bodies: &civ.water_bodies,
            order: ws.stream_order.as_deref(),
            river_polys: &river_polys,
            gw,
            gh,
            sea_level: ws.sea_level,
            map_width_km: p.map_width_km,
            flow_thresh: cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km),
            world_seed: seed,
            river_kind_from_map: p.urban_river_kind_map,
            map_water: None,
        };
        let others: Vec<(f64, f64, f64)> = civ.settlements.iter().map(|o| (o.placement.x as f64, o.placement.y as f64, o.pop as f64)).collect();
        for snap in [true, false] {
            for s in &civ.settlements {
                let over = PlaceOverrides {
                    faith: civ.town_faith(s),
                    wall_hug: p.urban_wall_hug,
                    riverbank: p.urban_riverbank,
                    street_village: p.urban_street_village,
                    market_scale: p.urban_market_scale,
                    harbour_front: p.urban_harbour_front,
                    river_stretch: p.urban_river_stretch.then_some(others.as_slice()),
                    burgage: p.urban_burgage,
                    market_road_bank: p.urban_market_road_bank,
                    water_widen: p.urban_growth_water_widen,
                    town_bridge_search: p.urban_town_bridge_search,
                    parallel_streets: p.urban_parallel_streets,
                    snap_inputs: snap,
                    ..Default::default()
                };
                let ctx = um_place_context_with(&uw, s, &civ.ways, &over);
                rotated += usize::from(ctx.orient != 0.0);
                // Two hashes: the town as stored, and without its rotation, which is the one real stored to the last bit.
                let (hash, unrotated) = run_layout(&ctx, None).map_or_else(Default::default, |l| {
                    let mut e = tf::encode(&l);
                    let whole = tf::layout_hash(&e);
                    e["orient"] = Value::Null;
                    // `LAY_DUMP=imported:false:8` writes that town's stored geometry to `LAY_DUMP_TO`, for a picture.
                    if std::env::var("LAY_DUMP").is_ok_and(|w| w == format!("{world}:{snap}:{}", s.tid)) {
                        std::fs::write(std::env::var("LAY_DUMP_TO").expect("LAY_DUMP_TO"), tf::canonical(&e)).expect("writes");
                    }
                    (whole, tf::layout_hash(&e))
                });
                let site = tf::site_hash(&ctx);
                println!("LAY|{seed}-{world}|snap={snap}|{}|({},{})|pop {}|orient {:016x}|{hash}|{unrotated}|{site}", s.tid, s.placement.x, s.placement.y, s.pop, ctx.orient.to_bits());
            }
        }
    }
    println!("LAYROT|{seed}|{rotated}");
    }
    assert!(true, "no rotated town: the comparison proves nothing about the rotation");
}
