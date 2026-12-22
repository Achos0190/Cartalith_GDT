#!/bin/bash
# The verifier's gates of C-2 with the switch off, on the merged tree, one after another. GT-par, GT-layer and GT-save's io route: the full suite's run before.
O=/c/cw/c2v/g; OW=C:/cw/c2v/g; mkdir -p $O; cd /c/cw/t8/cartalith-native; export CARGO_TARGET_DIR=C:/cw/t8-target; EV=docs/evidence
R0=$EV/refactor-r0-2026-12-21/baseline; A=$EV/refactor-r2-0-2026-12-21/lane-a; MV=$EV/refactor-merge-verify-2026-12-21; PREP=$EV/refactor-r1.5-c2-prep-2026-12-22; ME=$EV/refactor-r1.5-c2-2026-12-22
say() { echo "$(date +%H:%M) $*" | tee -a $O/gates.txt; }
say "HEAD $(git rev-parse --short HEAD) crates tree $(git rev-parse HEAD:cartalith-native/crates) dirty $(git status --short | grep -vc '??')"
# old.exe: the lib tests with the one bench line that turns the ice off by SNAP_NOICE=1, for quiet_time.py; the gates below run off it.
B=crates/cartalith-godot/src/device_stage_bench.rs
python -I -c "
p='$B'; b=open(p,'rb').read(); a=b'    if env_usize(\"SNAP_VILLAGES\", 1) == 0 {'; assert b.count(a)==1; open(p,'wb').write(b.replace(a,b'    if env_usize(\"SNAP_NOICE\", 0) == 1 { p.passes.glacial = false; }\n'+a))"
cargo test --release -j 4 -p cartalith-godot --lib --no-run > $O/old_build.txt 2>&1; git checkout -- $B
X=$(grep -o '(.*\.exe)' $O/old_build.txt | tr -d '()' | tr '\\' '/'); cp "$X" /c/cw/c2v/old.exe; say "old.exe built; dirty $(git status --short | grep -vc '??')"
cd crates/cartalith-godot; L=/c/cw/c2v/old.exe; X2="--ignored --nocapture --test-threads 1"; P=/c/cw/t8/cartalith-native
SNAP_REPS=1 $L device_stage_bench $X2 > $O/bench_cpu.txt 2>&1; say "GT-bench CPU $(grep -o 'DIGEST.*' $O/bench_cpu.txt | sort -u)"
SNAP_GPU=1 SNAP_REPS=1 $L device_stage_bench $X2 > $O/bench_gpu.txt 2>&1; say "GT-bench GPU $(grep -o 'DIGEST.*' $O/bench_gpu.txt | sort -u)"
$L world_digest::world_digest --exact $X2 > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt
cd $P; say "GT-world against the preparation: $(python -I $ME/world_cmp.py $PREP/world_lines.txt $OW/world_lines.txt | tr '\n' ' ')"
tr -d '\r' < $ME/world_lines.txt > $O/world_ref.txt; say "GT-world against C-2's own record: $(cmp $O/world_ref.txt $O/world_lines.txt && echo identical, $(wc -l < $O/world_lines.txt) lines)"
cd crates/cartalith-godot; TILE_REPS=1 TILE_DIGESTS=$OW/lod.txt $L lod_tile_bench $X2 > $O/lod_run.txt 2>&1; cd $P; say "GT-lod $(grep -io 'digest[^,]*' $O/lod_run.txt | tail -2 | tr '\n' ' ') $(grep 'test result' $O/lod_run.txt)"
cargo test --release -j 4 -p cartalith-engine --features stage-trace --test stage_reference --test stage_graph -- --include-ignored --nocapture > $O/ref_on.txt 2>&1
n() { grep -o "$1 [a-z0-9_]* ok" $O/ref_on.txt | wc -l; }
say "GT-trace: traces $(n STAGE_REFERENCE_TRACE)/19 worlds $(n STAGE_REFERENCE)/19; causal traces $(n STAGE_REFERENCE_CAUSAL_TRACE)/8 worlds $(n STAGE_REFERENCE_CAUSAL)/8 $(grep 'test result' $O/ref_on.txt | tr '\n' ' ')"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" cargo test --release -j 4 -p cartalith-godot --test coast_detail -- $X2 > $O/coast.txt 2>&1; say "GT-coast $(sh $A/gt_coast_cmp.sh $R0/3_coast_run1.log $O/coast.txt | tr '\n' ' ')"
cargo test -j 4 -p cartalith-godot --test switch_dump -- $X2 > $O/switch.txt 2>&1; say "GT-switch $(python -I $PREP/switch_key.py $OW/switch.txt $A/final_gt_switch.sha256 causal_tail | tr '\n' ';')"
cargo clippy -j 4 --workspace --all-targets --keep-going --message-format=json -- --cap-lints warn > $O/clippy.json 2> $O/clippy.err; python -I $MV/lint_compare.py C:/Users/Vincent/Cartalith_GDT/cartalith-native/$R0/7_clippy_capped.json $OW/clippy.json > $O/lint.txt 2>&1; say "GT-lint $(sed -n 1,2p $O/lint.txt | tr '\n' ' ')"
cargo clippy -j 4 --workspace --all-targets > $O/clippy_cfg.txt 2>&1; say "clippy as configured exit $?"
cargo build -j 4 -p cartalith-godot > $O/dll.txt 2>&1; say "debug dll exit $?"
python -I C:/cw/c2v/tools/muts.py C:/cw/t8/cartalith-native engine > $O/muts_engine.txt 2>&1; say "mutants $(tail -1 $O/muts_engine.txt)"
say "done; dirty $(git status --short | grep -vc '??')"
