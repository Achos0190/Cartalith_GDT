#!/bin/bash
# The LC-31 verifier's gates with causal_tail off, on the merged tree, off binaries of the quick profile (release without the whole-program
# pass; the digests do not depend on it). Usage: gates_v.sh <workspace> <target dir> <out dir> [build|run]
W=$1; export CARGO_TARGET_DIR=$2 RAYON_NUM_THREADS=3; O=$3; MODE=${4:-run}; mkdir -p $O; cd $W
EV=docs/evidence; R0=$EV/refactor-r0-2026-12-21/baseline; A=$EV/refactor-r2-0-2026-12-21/lane-a; P=$EV/refactor-r1.5-c2-prep-2026-12-22
Q=(--config 'profile.lc31g.inherits="release"' --config 'profile.lc31g.lto=false' --config 'profile.lc31g.codegen-units=16' --profile lc31g)
X="--ignored --nocapture --test-threads 1"
say() { echo "$(date +%H:%M) $*" | tee -a $O/gates.txt; }
if [ "$MODE" = build ]; then
  cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --test coast_detail --no-run > $O/build.txt 2>&1
  grep -o '(.*\.exe)' $O/build.txt | tr -d '()' | tr '\\' '/' | grep -E 'cartalith_godot-|coast_detail-' > $O/exes.txt; cat $O/exes.txt; exit
fi
L=$(grep 'cartalith_godot-' $O/exes.txt | head -1); C=$(grep 'coast_detail-' $O/exes.txt | head -1)
say "HEAD $(git rev-parse --short HEAD), crates tree $(git rev-parse HEAD:cartalith-native/crates), uncommitted under crates: $(git status --short crates | wc -l)"
cd crates/cartalith-godot
SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU: $(grep -o 'DIGEST.*' $O/bench.txt | sort -u)"
SNAP_GPU=1 SNAP_REPS=1 $L device_stage_bench $X > $O/bench_gpu.txt 2>&1; say "GT-bench GPU: $(grep -o 'DIGEST.*' $O/bench_gpu.txt | sort -u)"
$L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt
tr -d '\r' < ../../$P/world_lines.txt > $O/world_ref.txt
say "GT-world: $(wc -l < $O/world_lines.txt) lines; by line name, differing from the C-2 preparation's: $(diff $O/world_ref.txt $O/world_lines.txt | grep '^>' | sed -E 's/^> //; s/\|[^|]*$//' | tr '\n' ' ')"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $C $X > $O/coast.txt 2>&1
cd ../..; say "GT-coast: $(sh $A/gt_coast_cmp.sh $R0/3_coast_run1.log $O/coast.txt | tr '\n' ' ')"
cd crates/cartalith-godot
$L export_digest $X > $O/export.txt 2>&1; say "GT-export: $(grep -c '^EXPORT' $O/export.txt) lines, $(grep -i 'digest-of-digests\|DIGEST' $O/export.txt | tail -1)"
TILE_REPS=3 TILE_DIGESTS=$O/lod.txt $L lod_tile_bench $X > $O/lod_run.txt 2>&1; say "GT-lod: $(grep -iE 'digest' $O/lod_run.txt | tail -2 | tr '\n' ' ')"
say done
