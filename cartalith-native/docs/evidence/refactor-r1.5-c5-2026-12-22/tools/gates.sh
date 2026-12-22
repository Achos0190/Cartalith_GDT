#!/bin/bash
# C-5's off-switch gates, from the test binaries build.sh copied to C:/cw/c5_run (the lane's own workspace crates: README, "Shared target").
O=C:/cw/c5_run/g; mkdir -p $O; W=C:/cw/c5/cartalith-native; EV=$W/docs/evidence; R=C:/cw/c5_run
R0=$EV/refactor-r0-2026-12-21/baseline; A=$EV/refactor-r2-0-2026-12-21/lane-a; MV=$EV/refactor-merge-verify-2026-12-21; P=$EV/refactor-r1.5-c2-prep-2026-12-22
export CARGO_TARGET_DIR=C:/cw/merge-target RUSTC_WORKSPACE_WRAPPER=$R/wrap/c5wrap.exe
X="--ignored --nocapture --test-threads 1"
say() { echo "$(date +%H:%M) $*" | tee -a $O/gates.txt; }
say "tree $(git -C $W write-tree) head $(git -C $W rev-parse --short HEAD)"
cd $W/crates/cartalith-engine
$R/stage.exe --include-ignored --nocapture > $O/stage.txt 2>&1; say "GT-trace, stage_reference: traces $(grep -c 'STAGE_REFERENCE_TRACE .* ok' $O/stage.txt), worlds $(grep -c 'STAGE_REFERENCE .* ok' $O/stage.txt), causal traces $(grep -c 'STAGE_REFERENCE_CAUSAL_TRACE .* ok' $O/stage.txt), causal worlds $(grep -c 'STAGE_REFERENCE_CAUSAL .* ok' $O/stage.txt); $(grep 'test result' $O/stage.txt)"
cd $W/crates/cartalith-godot
SNAP_REPS=5 $R/lib.exe device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU $(grep -o 'DIGEST.*' $O/bench.txt | sort -u)"
$R/lib.exe world_digest::world_digest --exact $X > $O/world.txt 2>&1
grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; say "GT-world $(wc -l < $O/world_lines.txt) lines; differing from the C-2 preparation's: $(diff <(tr -d '\r' < $P/world_lines.txt) $O/world_lines.txt | grep '^>' | sed -E 's/^> //; s/\|[^|]*$//' | tr '\n' ' ')"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $R/coast.exe $X > $O/coast.txt 2>&1; say "GT-coast $(sh $A/gt_coast_cmp.sh $R0/3_coast_run1.log $O/coast.txt | tr '\n' ' ')"
TILE_REPS=3 TILE_DIGESTS=$O/lod.txt $R/lib.exe lod_tile_bench $X > $O/lod_run.txt 2>&1; say "GT-lod $(grep -iE 'digest' $O/lod_run.txt | tail -2 | tr '\n' ' ')"
cd $W
cargo test -j 4 -p cartalith-godot --test switch_dump -- $X > $O/switch.txt 2>&1; say "GT-switch, the new key alone: $(python -I $P/switch_key.py $O/switch.txt $A/final_gt_switch.sha256 age_weathering | tr '\n' ';')"
cargo test -j 4 -p cartalith-godot --test resave_gate -- --nocapture > $O/save.txt 2>&1; say "GT-save io $(grep 'test result' $O/save.txt)"
cargo test -j 4 -p cartalith-engine --test layering > $O/layer.txt 2>&1; say "GT-layer $(grep 'test result' $O/layer.txt)"
unset RUSTC_WORKSPACE_WRAPPER; touch crates/*/src/lib.rs
cargo clippy -j 4 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err; python -I $MV/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/docs/evidence/refactor-r0-2026-12-21/baseline/7_clippy_capped.json $O/clippy.json > $O/lint.txt 2>&1; say "GT-lint $(sed -n 1,2p $O/lint.txt | tr '\n' ' ')"
say done
