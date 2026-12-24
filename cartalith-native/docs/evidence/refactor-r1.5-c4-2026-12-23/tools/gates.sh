#!/bin/bash
# C-4's gates, `relief_reads_rock` off, against the values in refactor-r1.5-merge10-2026-12-23/README.md. gates.sh <out dir>. The digests come from the
# quick profile (release without the whole-program pass; they do not depend on it).
: "${CARGO_TARGET_DIR:?set the build folder first (without it a new one of 21 GB grows in the tree)}"
O=$1; mkdir -p $O; W=$(cd "$(dirname "$0")/../../../.." && pwd); cd $W; export RAYON_NUM_THREADS=3
Q=(--config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick)
say() { echo "$*" | tee -a $O/gates.txt; }
sum() { grep -E '^test result' $1 | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; }
rm -f $O/gates.txt; say "HEAD $(git rev-parse --short HEAD), crates tree of the index $(git write-tree --prefix=cartalith-native/crates/)"
cargo test -q -j 3 --no-fail-fast -p cartalith-terrain -p cartalith-engine -p cartalith-civ -p cartalith-godot -- --test-threads 3 > $O/tests.txt 2>&1; say "tests of terrain, engine, civ, godot: $(sum $O/tests.txt)"
grep -E '^    [a-z_:0-9]+$|--- FAILED' $O/tests.txt | sort -u | head -20 | tee -a $O/gates.txt
cargo test -q -j 3 -p cartalith-engine --features stage-trace --test stage_graph > $O/graph.txt 2>&1; say "GT-trace, the graph: $(sum $O/graph.txt)"
cargo test -q -j 3 "${Q[@]}" -p cartalith-engine --features stage-trace --test stage_reference -- --ignored --test-threads 1 > $O/reference.txt 2>&1; say "GT-trace, the recorded worlds: $(sum $O/reference.txt)"
cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --test coast_detail --no-run > $O/build.txt 2>&1
exe() { grep -o "(.*$1-[0-9a-f]*\.exe)" $O/build.txt | tr -d '()' | tr '\\' '/' | sed "s#^target#$W/target#"; }
L=$(exe cartalith_godot); C=$(exe coast_detail); cd crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU: $(grep -o 'DIGEST.*' $O/bench.txt | sort -u)"
SNAP_GPU=1 SNAP_REPS=1 $L device_stage_bench $X > $O/bench_gpu.txt 2>&1; say "GT-bench GPU: $(grep -o 'DIGEST.*' $O/bench_gpu.txt | sort -u)"
SNAP_WORLD=1 SNAP_REPS=1 $L device_stage_bench $X > $O/bench_world.txt 2>&1; say "GT-bench planet: $(grep -o 'DIGEST.*' $O/bench_world.txt | sort -u)"
for g in "GT-lod lod_tile_bench" "GT-export export_digest" "GT-info info_tile_digest"; do set -- $g; TILE_REPS=1 $L $2 $X > $O/$2.txt 2>&1; say "$1: $(grep -o 'digest-of-digests.*' $O/$2.txt | sort -u)"; done
$L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; say "GT-world: $(wc -l < $O/world_lines.txt) lines"
$L fh_r2_baseline $X > $O/fh.txt 2>&1; say "fh_r2_baseline: $(sum $O/fh.txt)"
$L g1_baseline $X > $O/g1.txt 2>&1; say "g1_baseline: $(sum $O/g1.txt)"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $C $X > $O/coast.txt 2>&1; say "GT-coast: $(sum $O/coast.txt)"
say done
