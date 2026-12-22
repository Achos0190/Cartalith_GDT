//! The verifier's check of item 6: what a user does after generation, on a world of either order. Included by `c2v.rs`.
use super::*;
use cartalith_engine::staleness::{pipeline_stage_graph, recompute_stale, PipelineStage};
use std::sync::Arc;

fn eq(a: &WorldState, b: &WorldState) -> [bool; 4] {
    [a.field == b.field, a.temperature == b.temperature, a.rainfall == b.rainfall, a.flow_discharge == b.flow_discharge]
}
fn off(a: &[f32], b: &[f32]) -> usize { a.iter().zip(b).filter(|(x, y)| x != y).count() }

/// Prints, per order: whether each edit and its undo gives the generated world back; whether a save and a regenerate from what the save's
/// parameters say give the same world; what a sculpt stroke far from a river does to the rivers.
#[test]
#[ignore = "the verifier's check; run by hand"]
fn c2v_edits() {
    let gw = 640;
    for (tag, seed, km, wrap, ice) in [("region", 24601, 800.0, false, true), ("planet", 2718, 40_075.0, true, true), ("no ice", 404, 800.0, false, false)] {
        for causal in [false, true] {
            let mut p = crate::with_call_args(crate::params::defaults(), seed, km, gw, crate::reference_grid_h(gw, wrap));
            (p.world, p.use_gpu, p.causal_tail, p.passes.glacial) = (wrap, false, causal, ice);
            cartalith_engine::resolve_peak(&mut p);
            let made = cartalith_engine::generate_terrain(&p);
            let civ = civ_of(&made, &p);
            let say = |what: &str, r: String| println!("E|{tag}|causal={causal}|{what}|{r}");
            let t = crate::sculpt_bridge::SCULPT_TILE_SIZE;
            let graph = || pipeline_stage_graph(p.gw.div_ceil(t) * p.gh.div_ceil(t));
            let all: Vec<usize> = (0..graph().tile_count()).collect();

            // 1. Erode, undo (the height field alone), recompute.
            let mut ws = cartalith_engine::generate_terrain(&p);
            let mut g = graph();
            let (s, _) = crate::erode_bridge::erode_with_recompute_for_tests(&mut g, &p, &mut ws, &cartalith_engine::erode_op::ErodeOpts::default());
            let moved = s.cells_changed;
            ws.field = made.field.clone();
            g.mark_changed_tiles(PipelineStage::Height.id(), all.iter().copied(), "undo");
            recompute_stale(&mut g, &p, &mut ws);
            say("erode+undo", format!("moved {moved}; field/temp/rain/flow equal {:?}; flow cells off {}", eq(&ws, &made), off(&ws.flow_discharge, &made.flow_discharge)));

            // 2. The live sea level up and back down, recomputed each time.
            let mut ws = cartalith_engine::generate_terrain(&p);
            let mut g = graph();
            for level in [made.sea_level + 0.01, made.sea_level] {
                ws.sea_level = level;
                crate::sea_live_bridge::mark_sea_move(&mut g);
                recompute_stale(&mut g, &p, &mut ws);
            }
            say("sea up+down", format!("equal {:?}; temp cells off {}", eq(&ws, &made), off(&ws.temperature, &made.temperature)));

            // 3. "Recompute now" with nothing edited (what a climate dial moved and moved back does).
            let mut ws = cartalith_engine::generate_terrain(&p);
            let mut g = graph();
            g.mark_changed_tiles(PipelineStage::Hydrology.id(), all.iter().copied(), "dial");
            recompute_stale(&mut g, &p, &mut ws);
            say("recompute", format!("equal {:?}; temp off {} rain off {} flow off {}", eq(&ws, &made), off(&ws.temperature, &made.temperature), off(&ws.rainfall, &made.rainfall), off(&ws.flow_discharge, &made.flow_discharge)));
            let civ2 = civ_of(&ws, &p);
            let at = |c: &crate::CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
            say("recompute, then towns placed anew", format!("the same towns: {}", at(&civ) == at(&civ2)));

            // 4. A mountain stroke, committed as the app commits it: what happens to river cells it did not touch.
            let mut ws = cartalith_engine::generate_terrain(&p);
            let mut ed = crate::sculpt_bridge::SculptEditor::new(p.gw, p.gh, ws.river_mask.clone(), ws.river_floor.clone(), p.tect.seed as u32);
            ed.begin_stroke(Default::default()).expect("stroke");
            for k in 0..4 { ed.add_point(cartalith_terrain::sculpt::Point { x: 40.0 + f64::from(k), y: 40.0 }, None); }
            ed.end_stroke(ws.sea_level).expect("points");
            let sea = ws.sea_level;
            let sum = ed.commit(Arc::make_mut(&mut ws.field).as_mut_slice(), sea, "sculpt");
            let touched: std::collections::HashSet<usize> = sum.pass.tiles_marked.iter().copied().collect();
            let tw = p.gw.div_ceil(t);
            let elsewhere: Vec<usize> = (0..p.gw * p.gh).filter(|&i| ws.field[i] != made.field[i] && !touched.contains(&((i / p.gw / t) * tw + i % p.gw / t))).collect();
            let to_sea = elsewhere.iter().filter(|&&i| f64::from(made.field[i]) > sea && f64::from(ws.field[i]) <= sea).count();
            say("sculpt stroke", format!("tiles {}; cells moved outside them {}; of them land that is sea now {to_sea}", touched.len(), elsewhere.len()));

            // 5. Save, reopen, regenerate from the reopened parameters.
            let back = crate::project_bridge::save_and_reopen_for_tests(&p, &made, Some(&civ));
            let ws = back.ws.expect("substrate");
            let mut q = back.params.clone();
            (q.gw, q.gh, q.tect.seed, q.map_width_km, q.world, q.use_gpu) = (p.gw, p.gh, seed, km, wrap, false);
            cartalith_engine::resolve_peak(&mut q);
            let again = cartalith_engine::generate_terrain(&q);
            say("save+reopen", format!("world equal {:?}; towns equal {}; reopened causal_tail={}; regenerated equal {:?}; warnings {}", eq(&ws, &made), at(&civ) == at(back.civ.as_ref().unwrap()), q.causal_tail, eq(&again, &made), back.warnings.len()));
            let mut ws = ws;
            let mut g = graph();
            g.mark_changed_tiles(PipelineStage::Hydrology.id(), all.iter().copied(), "dial");
            let mut q2 = q.clone();
            q2.peak_m = p.peak_m;
            recompute_stale(&mut g, &q2, &mut ws);
            say("save+reopen+recompute", format!("equal {:?}", eq(&ws, &made)));

            // 6. A forced lake: the mask over the generated classification.
            let mut mask = vec![0u8; p.gw * p.gh];
            let land: Vec<usize> = (0..mask.len()).filter(|&i| civ.water_bodies[i] == 0).collect();
            let c = land[land.len() / 2];
            for d in 0..6 { if c + d < mask.len() { mask[c + d] = 1; } }
            let wb = crate::sea_live_bridge::water_bodies_at(&made.field, &made.rainfall, p.gw, p.gh, made.sea_level, p.world, Some(&mask), made.volcanoes.as_deref().map(|v| v.as_slice()), crate::render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&made.flow_discharge), &made.temperature)).classification;
            say("forced lake", format!("all six cells water: {}; other cells changed: {}", (0..6).all(|d| wb[c + d] == 2), (0..mask.len()).filter(|&i| mask[i] == 0 && wb[i] != civ.water_bodies[i]).count()));
        }
    }
}
