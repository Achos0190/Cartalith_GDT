#!/bin/bash
# C-2's gates with the switch off, one after another, in C:/cw/t8 with C:/cw/t8-target. Output in C:/cw/c2/g.
O=/c/cw/c2/g; OW=C:/cw/c2/g; mkdir -p $O; cd /c/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target; EV=docs/evidence
R0=$EV/refactor-r0-2026-12-21/baseline; A=$EV/refactor-r2-0-2026-12-21/lane-a; MV=$EV/refactor-merge-verify-2026-12-21; PREP=$EV/refactor-r1.5-c2-prep-2026-12-22; ME=$EV/refactor-r1.5-c2-2026-12-22
G="cargo test --release -j 4 -p cartalith-godot"; X="-- --ignored --nocapture --test-threads 1"
say() { echo "$(date +%H:%M) $*" | tee -a $O/gates.txt; }
say "HEAD $(git rev-parse --short HEAD) tree $(git rev-parse HEAD^{tree}) dirty $(git status --short | grep -vc '??')"
cargo test --release -j 4 -p cartalith-engine --features stage-trace --test stage_reference --test stage_graph -- --include-ignored --nocapture > $O/ref_on.txt 2>&1
n() { grep -o "$1 [a-z0-9_]* ok" $O/ref_on.txt | wc -l; }
say "GT-trace, feature on: traces $(n STAGE_REFERENCE_TRACE)/19, worlds $(n STAGE_REFERENCE)/19; causal record: traces $(n STAGE_REFERENCE_CAUSAL_TRACE)/8, worlds $(n STAGE_REFERENCE_CAUSAL)/8 $(grep 'test result' $O/ref_on.txt | tr '\n' ' ')"
SNAP_REPS=5 $G --lib device_stage_bench $X > $O/bench_cpu.txt 2>&1; say "GT-bench CPU $(grep -o 'DIGEST.*' $O/bench_cpu.txt | sort -u)"
SNAP_GPU=1 SNAP_REPS=2 $G --lib device_stage_bench $X > $O/bench_gpu.txt 2>&1; say "GT-bench GPU $(grep -o 'DIGEST.*' $O/bench_gpu.txt | sort -u)"
$G --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $O/world.txt 2>&1
grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; say "GT-world by name against the preparation's record: $(python -I $ME/world_cmp.py $PREP/world_lines.txt $OW/world_lines.txt | tr '\n' ' ')"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $G --test coast_detail $X > $O/coast.txt 2>&1; say "GT-coast $(sh $A/gt_coast_cmp.sh $R0/3_coast_run1.log $O/coast.txt | tr '\n' ' ')"
python -I tools/par_test.py --workers 4 --out $OW/par_logs > $O/par.txt 2>&1; say "GT-par $(grep 'par_test:' $O/par.txt | tail -1)"
cargo test -j 4 --workspace --no-fail-fast -- --list > $O/names_raw.txt 2>&1; (cd $O && python -I C:/cw/t8/cartalith-native/$MV/names_diff.py C:/cw/t8/cartalith-native/$R0/1b_test_names_by_binary.tsv names_raw.txt) > $O/names.txt 2>&1; say "names: $(sed -n 1,2p $O/names.txt | tr '\n' ' ')"
cargo test -j 4 -p cartalith-godot --test switch_dump $X > $O/switch.txt 2>&1; say "GT-switch, the new field alone: $(python -I $PREP/switch_key.py $OW/switch.txt $A/final_gt_switch.sha256 causal_tail | tr '\n' ';')"
cargo test -j 4 -p cartalith-godot --test resave_gate -- --nocapture > $O/save.txt 2>&1; say "GT-save io $(grep 'test result' $O/save.txt)"
cargo test -j 4 -p cartalith-engine --test layering > $O/layer.txt 2>&1; say "GT-layer $(grep 'test result' $O/layer.txt)"
cargo clippy -j 4 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err; python -I $MV/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/$R0/7_clippy_capped.json $OW/clippy.json > $O/lint.txt 2>&1; say "GT-lint $(sed -n 1,2p $O/lint.txt | tr '\n' ' ')"
cargo clippy -j 4 --workspace --all-targets > $O/clippy_cfg.txt 2>&1; say "clippy as configured exit $?"
say done
