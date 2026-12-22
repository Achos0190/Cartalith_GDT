# C-6b's gates with the switch off, one after the other in one target dir. Usage: sh gates_off.sh <cartalith-native> <out dir>
cd "$1" || exit 1; O="$2"; J="-j 4"
cargo test -p cartalith-terrain -p cartalith-engine $J --no-fail-fast -q > "$O/crate_tests.log" 2>&1
cargo test --release -p cartalith-engine $J --features stage-trace --test stage_reference -- --ignored > "$O/stage_reference.log" 2>&1
cargo test -p cartalith-engine $J --features stage-trace --test stage_graph -q > "$O/stage_graph.log" 2>&1
cargo test -p cartalith-godot $J --test switch_dump -- --ignored --nocapture --test-threads 1 > "$O/switch_dump.log" 2>&1
cargo test --release -p cartalith-godot $J --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > "$O/world_digest.log" 2>&1
SNAP_REPS=5 cargo test --release -p cartalith-godot $J --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > "$O/stage_bench.log" 2>&1
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot $J --test coast_detail -- --ignored --nocapture --test-threads 1 > "$O/coast.log" 2>&1
cargo clippy --workspace --all-targets --keep-going $J --message-format=json -- --cap-lints warn > "$O/clippy.json" 2> "$O/clippy.err"
echo done > "$O/done"
