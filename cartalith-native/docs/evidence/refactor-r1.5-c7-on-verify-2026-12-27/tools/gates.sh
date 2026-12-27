#!/bin/bash
# gates.sh <tag> <gate...>: runs gates from the copied binary, printing digests and test results.
O=C:/cw/c7on_v/gates_$1; L=C:/cw/c7on_v/bin_$1/cartalith_godot.exe; mkdir -p $O; shift
cd C:/cw/c5/cartalith-native/crates/cartalith-godot; export RAYON_NUM_THREADS=3
X="--ignored --nocapture --test-threads 1"
res() { grep -E "^test result" $1 | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed"}'; }
dig() { grep -o "$1.*" $2 | sort -u | tr -d '\r'; }
for g in "$@"; do case $g in
 bench) SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; echo "bench CPU [$(res $O/bench.txt)]: $(dig DIGEST $O/bench.txt)";;
 gpu) SNAP_GPU=1 SNAP_REPS=1 $L device_stage_bench $X > $O/gpu.txt 2>&1; echo "bench GPU [$(res $O/gpu.txt)]: $(dig DIGEST $O/gpu.txt)";;
 planet) SNAP_WORLD=1 SNAP_REPS=1 $L device_stage_bench $X > $O/planet.txt 2>&1; echo "bench planet [$(res $O/planet.txt)]: $(dig DIGEST $O/planet.txt)";;
 lod|export|info) case $g in lod) t=lod_tile_bench;; export) t=export_digest;; info) t=info_tile_digest;; esac
   TILE_REPS=1 $L $t $X > $O/$g.txt 2>&1; echo "$g [$(res $O/$g.txt)]: $(dig digest-of-digests $O/$g.txt)";;
 fh) $L fh_r2_baseline $X > $O/fh.txt 2>&1; echo "fh_r2: $(res $O/fh.txt)";;
 g1) $L g1_baseline $X > $O/g1.txt 2>&1; echo "g1: $(res $O/g1.txt)";;
 know) $L committed_fixture_worlds_equal --nocapture > $O/know.txt 2>&1; echo "knowledge fixtures: $(res $O/know.txt) $(grep -o 'seed [0-9]*: the committed.*' $O/know.txt | head -3)";;
esac; done
