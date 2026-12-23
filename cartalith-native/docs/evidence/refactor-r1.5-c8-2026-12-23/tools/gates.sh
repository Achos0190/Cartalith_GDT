#!/bin/bash
# C-8's gates with both switches off. gates.sh <out dir>; CARGO_TARGET_DIR as for any build. The digests come from the quick profile (release
# without the whole-program pass; they do not depend on it).
O=$1; mkdir -p $O; W=$(cd "$(dirname "$0")/../../../.." && pwd); cd $W; export RAYON_NUM_THREADS=3
Q=(--config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick)
say() { echo "$*" | tee -a $O/gates.txt; }
sum() { grep -E '^test result' $1 | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; }
rm -f $O/gates.txt; say "HEAD $(git rev-parse --short HEAD), crates tree of the index $(git write-tree --prefix=cartalith-native/crates/)"
cargo test -q -j 3 --no-fail-fast -p cartalith-terrain -p cartalith-engine -p cartalith-civ -p cartalith-godot -- --test-threads 3 > $O/tests.txt 2>&1; say "tests of terrain, engine, civ, godot: $(sum $O/tests.txt)"
grep -E '^    [a-z_:0-9]+$|--- FAILED' $O/tests.txt | sort -u | head -20 | tee -a $O/gates.txt
cargo test -q -j 3 -p cartalith-engine --features stage-trace --test stage_graph > $O/graph.txt 2>&1; say "GT-trace, the graph: $(sum $O/graph.txt)"
cargo test -q -j 3 "${Q[@]}" -p cartalith-engine --features stage-trace --test stage_reference -- --ignored --test-threads 1 > $O/reference.txt 2>&1; say "GT-trace, the recorded worlds: $(sum $O/reference.txt)"
cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --no-run > $O/build.txt 2>&1
L=$(grep -o '(.*cartalith_godot-[0-9a-f]*\.exe)' $O/build.txt | tr -d '()' | tr '\\' '/'); cd crates/cartalith-godot; X="--ignored --nocapture --test-threads 1"
SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU: $(grep -o 'DIGEST.*' $O/bench.txt | sort -u)"
$L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; say "GT-world: $(wc -l < $O/world_lines.txt) lines"
$L fh_r2_baseline $X > $O/fh.txt 2>&1; say "fh_r2_baseline: $(sum $O/fh.txt)"
$L g1_baseline $X > $O/g1.txt 2>&1; say "g1_baseline: $(sum $O/g1.txt)"
say done
