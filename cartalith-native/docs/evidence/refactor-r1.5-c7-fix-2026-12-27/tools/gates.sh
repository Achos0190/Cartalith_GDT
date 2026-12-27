#!/bin/bash
# gates.sh <tag>: the gates that run from the copied binaries, compared with C-4-on's values
O=C:/cw/c7f_run/gates_$1; B=C:/cw/c7f_run/bin_$1; mkdir -p $O; rm -f $O/gates.txt; cd C:/cw/c5/cartalith-native; export RAYON_NUM_THREADS=3
E=C:/cw/c5/cartalith-native/docs/evidence/refactor-r1.5-c4-on-2026-12-26
M=C:/cw/c5/cartalith-native/docs/evidence/refactor-r1.5-merge10-2026-12-23
say() { echo "$*" | tee -a $O/gates.txt; }
sum() { grep -E "^test result" $1 | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed, "i" ignored in "NR" binaries"}'; }
is() { if [ "$2" = "$3" ]; then say "EQUAL  $1: $2"; else say "DIFFERS $1: $2 want $3"; fi; }
dig() { grep -o "$1.*" $2 | sort -u | tr -d '\r'; }
L=$B/cartalith_godot.exe; C=$B/coast_detail.exe; X="--ignored --nocapture --test-threads 1"
( cd crates/cartalith-engine; CARGO_MANIFEST_DIR='C:\cw\c5\cartalith-native\crates\cartalith-engine' $B/stage_reference.exe --ignored > $O/refs.txt 2>&1 ); say "GT-trace references: $(sum $O/refs.txt)"
cd crates/cartalith-godot
SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; say "GT-bench CPU: $(dig DIGEST $O/bench.txt)"
SNAP_GPU=1 SNAP_REPS=1 $L device_stage_bench $X > $O/bench_gpu.txt 2>&1; say "GT-bench GPU: $(dig DIGEST $O/bench_gpu.txt)"
SNAP_WORLD=1 SNAP_REPS=1 $L device_stage_bench $X > $O/bench_world.txt 2>&1; say "GT-bench planet: $(dig DIGEST $O/bench_world.txt)"
for g in "GT-lod lod_tile_bench" "GT-export export_digest" "GT-info info_tile_digest"; do set -- $g; TILE_REPS=1 $L $2 $X > $O/$2.txt 2>&1; say "$1: $(dig digest-of-digests $O/$2.txt)"; done
$L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt
if diff -q <(tr -d '\r' < $E/world_lines.txt) $O/world_lines.txt > /dev/null; then say "EQUAL  GT-world: $(wc -l < $O/world_lines.txt) lines"; else say "DIFFERS GT-world: $(diff <(tr -d '\r' < $E/world_lines.txt) $O/world_lines.txt | grep -c '^[<>]') lines of $(wc -l < $O/world_lines.txt)"; fi
$L fh_r2_baseline $X > $O/fh.txt 2>&1; say "fh_r2_baseline: $(sum $O/fh.txt)"
$L g1_baseline $X > $O/g1.txt 2>&1; say "g1_baseline: $(sum $O/g1.txt)"
COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $C $X > $O/coast.txt 2>&1; say "GT-coast: $(sum $O/coast.txt)"
say done
