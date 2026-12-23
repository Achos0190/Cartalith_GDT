cd /c/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target CARGO_BUILD_JOBS=3 RAYON_NUM_THREADS=6
until grep -q "ANDR rc" /c/cw/m7/andr.txt; do sleep 3; done
echo "== bench"; SNAP_REPS=1 cargo test -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 2>&1 | grep -E "terrain=|test result|error" 
echo "== bench planet"; SNAP_WORLD=1 SNAP_REPS=1 cargo test -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 2>&1 | grep -E "terrain=|test result|error"
echo "== world"; cargo test -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > /c/cw/m7/world_raw.txt 2>&1; grep "test result" /c/cw/m7/world_raw.txt; wc -l /c/cw/m7/world_raw.txt
echo "== save"; cargo test -p cartalith-godot --test resave_gate 2>&1 | grep -E "test result|FAILED|panicked"
echo "== has"; sh tools/has_func_join.sh; echo "has rc $?"
echo RUSTDONE
