#!/bin/bash
# gates.sh <commit> <tag>: every T8 gate on one commit, in C:/cw/t8g, one after another. Output in C:/cw/t8s/gates_<tag>/.
O=/c/cw/t8v/gates; OW=C:/cw/t8v/gates; mkdir -p $O
cd /c/cw/t8g || exit 1
export CARGO_TARGET_DIR=C:/cw/t8g-target; cd cartalith-native; EV=docs/evidence
R0=$EV/refactor-r0-2026-12-21/baseline; A=$EV/refactor-r2-0-2026-12-21/lane-a
G="cargo test --release -j 5 -p cartalith-godot"
X="-- --ignored --nocapture --test-threads 1"
say() { echo "$(date +%H:%M) $*" | tee -a $O/summary.txt; }
say "commit $(git log -1 --format='%h %s')"
# feature off
SNAP_REPS=5 $G --lib device_stage_bench $X > $O/bench_cpu.txt 2>&1; say "GT-bench CPU $(grep -o 'DIGEST.*' $O/bench_cpu.txt); trace lines $(grep -c STAGE_TRACE $O/bench_cpu.txt)"
SNAP_GPU=1 SNAP_REPS=2 $G --lib device_stage_bench $X > $O/bench_gpu.txt 2>&1; say "GT-bench GPU $(grep -o 'DIGEST.*' $O/bench_gpu.txt)"
cp $(ls -t /c/cw/t8g-target/release/deps/cartalith_godot-*.exe | head -1) $O/godot.exe
$G --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1 > $O/world.txt 2>&1
grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; say "GT-world lines $(wc -l < $O/world_lines.txt) sha256 $(sha256sum < $O/world_lines.txt | cut -d' ' -f1)"
for n in 1 2 3; do TILE_REPS=7 TILE_DIGESTS=$OW/lod$n.txt $G --lib lod_tile_bench $X > $O/lod$n.log 2>&1; say "GT-lod $(grep -io 'digest-of-digests.*\|digest of digests.*' $O/lod$n.log | head -2 | tr '\n' ' ')"; done
$G --lib export_digest $X > $O/export.txt 2>&1; $G --lib info_tile_digest $X > $O/info.txt 2>&1; B=$EV/refactor-r2-0-2026-12-21/lane-b; e() { tr -d '\r' < "$1" | grep -oE "$2 .*"; }
cmp -s <(e $O/export.txt EXPORT) <(e $B/export_digest_run1.txt EXPORT) && r=IDENTICAL || r=DIFF; cmp -s <(e $O/info.txt INFO) <(e $B/info_tile_digest_run1.txt INFO) && q=IDENTICAL || q=DIFF
say "GT-export $(e $O/export.txt EXPORT | wc -l) lines $r; GT-info $(e $O/info.txt INFO | wc -l) lines $q"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $G --test coast_detail $X > $O/coast.txt 2>&1
cp $(ls -t /c/cw/t8g-target/release/deps/coast_detail-*.exe | head -1) $O/coast.exe
say "GT-coast $(sh $A/gt_coast_cmp.sh $R0/3_coast_run1.log $O/coast.txt | tr '\n' ' '); trace lines $(grep -c STAGE_TRACE $O/coast.txt)"
cargo test --release -j 5 -p cartalith-engine --test stage_reference -- --ignored --nocapture > $O/ref_off.txt 2>&1; say "reference worlds, feature off: $(grep -c '^STAGE_REFERENCE .* ok' $O/ref_off.txt)/17 $(grep 'test result' $O/ref_off.txt)"
# feature on
t() { tr -d '\r' < "$1" | grep -vE '\|S19g1 |\|S20[a-i] ' | grep -oE "STAGE_TRACE\|.*|COAST [a-z0-9]+ s[0-9]+ [a-z0-9]+: land [0-9.]+, height digest 0x[0-9a-f]+"; }
SNAP_REPS=1 SNAP_WARM=0 $G --lib --features cartalith-engine/stage-trace device_stage_bench $X > $O/bench_trace.txt 2>&1
cmp -s <(t $O/bench_trace.txt) <(t $A/stage_trace_bench.txt) && r=IDENTICAL || r=DIFF; say "GT-trace bench $(t $O/bench_trace.txt | wc -l) old lines of $(grep -c "STAGE_TRACE|" $O/bench_trace.txt) $r; $(grep -o 'DIGEST terrain=.*civ=[0-9a-f]*' $O/bench_trace.txt)"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $G --features cartalith-engine/stage-trace --test coast_detail $X > $O/coast_trace.txt 2>&1
cmp -s <(t $O/coast_trace.txt) <(t $A/stage_trace_coast.txt) && r=IDENTICAL || r=DIFF; say "GT-trace coast $(t $O/coast_trace.txt | wc -l) lines (lane A $(t $A/stage_trace_coast.txt | wc -l)) $r"
cargo test --release -j 5 -p cartalith-engine --features stage-trace --test stage_reference stage_reference -- --ignored --nocapture > $O/ref_on.txt 2>&1; say "reference traces, feature on: $(grep -c '^STAGE_REFERENCE_TRACE .* ok' $O/ref_on.txt)/17 $(grep 'test result' $O/ref_on.txt)"
cargo test --release -j 5 -p cartalith-terrain --features stage-trace --lib stage_trace > $O/tracefmt.txt 2>&1; say "trace format test: $(grep 'test result' $O/tracefmt.txt)"
# debug
python -I tools/par_test.py --workers 4 --out $OW/par_logs > $O/par.txt 2>&1; say "GT-par $(grep 'par_test:' $O/par.txt | tail -1)"
cargo test -j 5 --workspace --no-fail-fast -- --list > $O/names_raw.txt 2>&1; (cd $O && python -I C:/cw/t8g/cartalith-native/$EV/refactor-merge-verify-2026-12-21/names_diff.py C:/cw/t8g/cartalith-native/$R0/1b_test_names_by_binary.tsv names_raw.txt) > $O/names.txt 2>&1; say "names: $(sed -n 1,2p $O/names.txt | tr '\n' ' ')"
cargo test -j 5 -p cartalith-godot --test switch_dump $X > $O/switch.txt 2>&1; sh $A/gt_switch_hashes.sh $O/switch.txt > $O/switch.sha256; say "GT-switch $(cut -c1-10 $O/switch.sha256 | tr '\n' ' ')"
cargo test -j 5 -p cartalith-godot --test resave_gate -- --nocapture > $O/save.txt 2>&1; say "GT-save io $(grep 'test result' $O/save.txt)"
cargo test -j 5 -p cartalith-engine --test layering > $O/layer.txt 2>&1; say "GT-layer $(grep 'test result' $O/layer.txt)"
cargo clippy -j 5 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err; python -I $EV/refactor-merge-verify-2026-12-21/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/$R0/7_clippy_capped.json $OW/clippy.json > $O/lint.txt 2>&1; say "GT-lint $(sed -n 1,2p $O/lint.txt | tr '\n' ' ')"
cargo clippy -j 5 --workspace --all-targets > $O/clippy_cfg.txt 2>&1; say "clippy as configured exit $?"
cargo test --release -j 5 -p cartalith-engine --features stage-trace --test stage_graph -- --nocapture > $O/graph_on.txt 2>&1; say "stage_graph with the feature: $(grep 'test result' $O/graph_on.txt)"
cargo test -p cartalith-godot --lib fh_r2_baseline -j 5 -- --ignored --nocapture > $O/fh_r2.txt 2>&1; say "GT-base fh_r2 $(grep 'test result' $O/fh_r2.txt)"
cargo test -p cartalith-godot --lib g1_baseline -j 5 -- --ignored --nocapture --test-threads 1 > $O/g1.txt 2>&1; say "GT-base g1 $(grep 'test result' $O/g1.txt)"
cargo build -j 5 -p cartalith-godot > $O/dll.txt 2>&1; say "debug DLL exit $?"
say done
