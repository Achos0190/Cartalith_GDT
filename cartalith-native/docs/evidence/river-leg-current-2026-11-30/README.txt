Ruling IM, IM-0 (2026-11-30): output of cartalith-godot's ignored harness
river_leg_current_census::measure_river_leg_current, read by RIVER_LEG_CURRENT_SCOPE.md section 2.

Run from cartalith-native/crates/cartalith-godot, release, alone:
  cargo test --release -p cartalith-godot --lib river_leg_current_census -- --ignored --nocapture --test-threads 1

run_384_800km.txt         IM_ROUTES=30 (five seeds, 384 x 246, 800 km); first version of the harness
run_2048_800km.txt        IM_SEEDS=483920,912345 IM_GW=2048 IM_ROUTES=12; first version
run2_*.txt                same two runs; adds the 20 km reach slope and the within-one-cell match
run3_*_reach50km.txt      run2 with IM_REACH_KM=50
run3_*_reach100km.txt     run2 with IM_REACH_KM=100
run4_*.txt                same as run2 plus the "of the flat steps" line (why a step reads level)

Worlds: params::defaults() through fh_r2_baseline::generate_world (Ruling IL on), tree origin/main 389d5965 plus the
harness. Nothing is pinned; numbers are observations.

IM-1 to IM-6 (built 2026-11-30, Ruling IN item 2; switch civ.jp_river_current_im):
im1_q8_level_flats_2048.txt  river_leg_current_census::measure_level_flats (IM_SEEDS default 483920,912345, IM_GW 2048):
                             why the navigable network reads level, with Ruling IH's remap on and off, and the share of
                             km still <= 0 under the reach, mouth and bank readings. Every exactly level step is carved.
im6_384_800km.txt            river_leg_current_census::measure_current_model_im6, IM_ROUTES=30 (five seeds, 384 x 246)
im6_2048_800km.txt           the same, IM_SEEDS=483920,912345 IM_GW=2048 IM_ROUTES=12. Bars B1-B7 with the switch on,
                             through the planner's own code (JpWorld::cell_current, jp_river_offers, jp_plan).
im6_b8_switch_off_384_800km.txt  measure_river_leg_current re-run on the IM tree (IM_ROUTES=30): byte-identical to
                             run4_384_800km.txt (diff of every line but the timing), so with the switch off (every
                             JpPlan::default()) nothing the IM-0 harness prints moved: B8.
Run with --exact (measure_river_leg_current is a prefix of nothing else, but the IM-6 name is explicit).
frames/imrv_{desktop,phone}_*.png  _imriver_probe.gd (IM-5), desktop 1600 x 1000 and phone 450 x 975 at density 1.094,
                             debug dll built after the last rebase: the offer note with the current in km/h, the
                             accepted leg on the drawn river, the leg stage's inspector footer and calculation trace.
