#!/bin/bash
# The C-2 preparation's gates, one after another, in C:/cw/t8 with C:/cw/t8-target. Output in C:/cw/c2p/g.
O=/c/cw/c2p/g; OW=C:/cw/c2p/g; cd /c/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target; EV=docs/evidence
R0=$EV/refactor-r0-2026-12-21/baseline; A=$EV/refactor-r2-0-2026-12-21/lane-a; MV=$EV/refactor-merge-verify-2026-12-21
G="cargo test --release -j 4 -p cartalith-godot"; X="-- --ignored --nocapture --test-threads 1"
say() { echo "$(date +%H:%M) $*" | tee -a $O/gates.txt; }
say "tree $(git write-tree)"
cargo test -j 4 -p cartalith-engine --test stage_graph > $O/graph.txt 2>&1; say "stage_graph $(grep 'test result' $O/graph.txt)"
cargo test --release -j 4 -p cartalith-engine --features stage-trace --test stage_reference --test stage_graph -- --include-ignored --nocapture > $O/ref_on.txt 2>&1
say "GT-trace, feature on: traces $(grep -c '^STAGE_REFERENCE_TRACE .* ok' $O/ref_on.txt)/19, worlds $(grep -c '^STAGE_REFERENCE .* ok' $O/ref_on.txt)/19; through the causal tail: traces $(grep -c '^STAGE_REFERENCE_CAUSAL_TRACE .* ok' $O/ref_on.txt)/19, worlds $(grep -c '^STAGE_REFERENCE_CAUSAL .* ok' $O/ref_on.txt)/19 $(grep 'test result' $O/ref_on.txt | tr '\n' ' ')"
SNAP_REPS=5 $G --lib device_stage_bench $X > $O/bench_cpu.txt 2>&1; say "GT-bench CPU $(grep -o 'DIGEST.*' $O/bench_cpu.txt | sort -u)"
SNAP_GPU=1 SNAP_REPS=2 $G --lib device_stage_bench $X > $O/bench_gpu.txt 2>&1; say "GT-bench GPU $(grep -o 'DIGEST.*' $O/bench_gpu.txt | sort -u)"
$G --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $O/world.txt 2>&1
grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; say "GT-world lines $(wc -l < $O/world_lines.txt) sha256 $(sha256sum < $O/world_lines.txt | cut -d' ' -f1)"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $G --test coast_detail $X > $O/coast.txt 2>&1; say "GT-coast $(sh $A/gt_coast_cmp.sh $R0/3_coast_run1.log $O/coast.txt | tr '\n' ' ')"
python -I tools/par_test.py --workers 4 --out $OW/par_logs > $O/par.txt 2>&1; say "GT-par $(grep 'par_test:' $O/par.txt | tail -1)"
cargo test -j 4 --workspace --no-fail-fast -- --list > $O/names_raw.txt 2>&1; (cd $O && python -I C:/cw/t8/cartalith-native/$MV/names_diff.py C:/cw/t8/cartalith-native/$R0/1b_test_names_by_binary.tsv names_raw.txt) > $O/names.txt 2>&1; say "names: $(sed -n 1,2p $O/names.txt | tr '\n' ' ')"
cargo test -j 4 -p cartalith-godot --test switch_dump $X > $O/switch.txt 2>&1; sh $A/gt_switch_hashes.sh $O/switch.txt > $O/switch.sha256; say "GT-switch $(cut -c1-10 $O/switch.sha256 | tr '\n' ' ')"; cmp <(tr -d '\r' < $O/switch.sha256) <(tr -d '\r' < $A/final_gt_switch.sha256) > /dev/null && say "GT-switch full hashes equal lane A's"
say "GT-switch, the new key alone: $(python -I C:/cw/c2p/switch_key.py $OW/switch.txt $A/final_gt_switch.sha256 causal_tail | tr '\n' ';')"
cargo test -j 4 -p cartalith-godot --test resave_gate -- --nocapture > $O/save.txt 2>&1; say "GT-save io $(grep 'test result' $O/save.txt)"
cargo test -j 4 -p cartalith-engine --test layering > $O/layer.txt 2>&1; say "GT-layer $(grep 'test result' $O/layer.txt)"
cargo clippy -j 4 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err; python -I $MV/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/$R0/7_clippy_capped.json $OW/clippy.json > $O/lint.txt 2>&1; say "GT-lint $(sed -n 1,2p $O/lint.txt | tr '\n' ' ')"
cargo clippy -j 4 --workspace --all-targets > $O/clippy_cfg.txt 2>&1; say "clippy as configured exit $?"
GX=$(ls -t /c/cw/t8-target/release/deps/cartalith_godot-*.exe | head -1); CX=$(ls -t /c/cw/t8-target/release/deps/coast_detail-*.exe | head -1); B=C:/cw/c2p/base
python -I $EV/refactor-r1.5-c1-2026-12-22/peak.py 5 before=$B/$(ls /c/cw/c2p/base | grep godot),$B/$(ls /c/cw/c2p/base | grep coast) after=$(cygpath -m $GX),$(cygpath -m $CX) bench region3200 world40k > $O/peak.txt 2>&1; say "peak done $(grep -c '^=' $O/peak.txt)"
say done
