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
