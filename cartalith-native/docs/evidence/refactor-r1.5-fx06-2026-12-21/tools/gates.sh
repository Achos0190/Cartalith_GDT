#!/bin/sh
# FX-06 gates (REFACTOR_PLAN.md §2), one after another, from cartalith-native/.
cd C:/cw/fx06/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx06-target CARGO_BUILD_JOBS=3
O=C:/cw/fx06s/g; mkdir -p $O; R=docs/evidence/refactor-r2-0-2026-12-21
python -I tools/par_test.py --out $O/par_logs > $O/par.log 2>&1; echo "par exit $?"; grep par_test: $O/par.log | tail -2
cargo test --workspace --no-fail-fast -- --list > $O/names_raw.txt 2>&1
python -I $R/lane-c/tools/namediff.py docs/evidence/refactor-r0-2026-12-21/baseline/1b_test_names_by_binary.tsv $O/names_raw.txt > $O/names.txt; head -1 $O/names.txt; grep GONE $O/names.txt
cargo test -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1 > $O/switch.log 2>&1; echo "switch exit $?"; sh $R/lane-a/gt_switch_hashes.sh $O/switch.log | tee $O/switch.sha256
cargo test -p cartalith-godot --test resave_gate -- --nocapture > $O/save.log 2>&1; grep "test result" $O/save.log
cargo test -p cartalith-engine --test layering > $O/layer.log 2>&1; grep "test result" $O/layer.log
sh tools/has_func_join.sh > $O/has.txt 2>&1; echo "has exit $?"; wc -l < $O/has.txt
cargo clippy --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err; echo "clippy exit $?"
cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $O/world.log 2>&1; echo "world exit $?"
SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1 > $O/bench.log 2>&1; echo "bench exit $?"; grep -o "terrain=.*" $O/bench.log | sort | uniq -c
echo ALLDONE
