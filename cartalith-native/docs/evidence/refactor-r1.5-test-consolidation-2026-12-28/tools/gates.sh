#!/bin/bash
# gates.sh build | <gate...>: the volcano switch-on's gates on the tree in C:/cw/t8, with its commands (its tools/build.sh and gates.sh, other paths).
O=C:/cw/t8run/gates; E=C:/cw/t8/cartalith-native/docs/evidence/refactor-r1.5-volcano-golive-2026-12-27; export RAYON_NUM_THREADS=3
if [ "$1" = build ]; then
  export CARGO_TARGET_DIR=C:/cw/t8-target; cd C:/cw/t8/cartalith-native
  Q=(--config 'profile.quick.inherits="release"' --config 'profile.quick.lto=false' --config 'profile.quick.codegen-units=16' --profile quick)
  cargo test -j 3 "${Q[@]}" -p cartalith-godot --lib --no-run > $O/build.txt 2>&1 || { tail -30 $O/build.txt; exit 1; }
  cp "$(grep -o "(.*cartalith_godot-[0-9a-f]*\.exe)" $O/build.txt | tr -d '()' | tr '\\' '/')" $O/cartalith_godot.exe
  cargo test -j 3 "${Q[@]}" -p cartalith-engine --features stage-trace --test stage_reference --no-run > $O/build_ref.txt 2>&1 || { tail -30 $O/build_ref.txt; exit 1; }
  cp "$(grep -o "(.*stage_reference-[0-9a-f]*\.exe)" $O/build_ref.txt | tr -d '()' | tr '\\' '/')" $O/stage_reference.exe; ls -la $O; exit
fi
L=$O/cartalith_godot.exe; cd C:/cw/t8/cartalith-native/crates/cartalith-godot
X="--ignored --nocapture --test-threads 1"
res() { grep -E "^test result" $1 | awk '{p+=$4; f+=$6; i+=$8} END {print p" passed, "f" failed"}'; }
dig() { grep -o "$1.*" $2 | sort -u | tr -d '\r'; }
for g in "$@"; do case $g in
 bench) SNAP_REPS=1 $L device_stage_bench $X > $O/bench.txt 2>&1; echo "bench CPU [$(res $O/bench.txt)]: $(dig DIGEST $O/bench.txt)";;
 gpu) SNAP_GPU=1 SNAP_REPS=1 $L device_stage_bench $X > $O/gpu.txt 2>&1; echo "bench GPU [$(res $O/gpu.txt)]: $(dig DIGEST $O/gpu.txt)";;
 planet) SNAP_WORLD=1 SNAP_REPS=1 $L device_stage_bench $X > $O/planet.txt 2>&1; echo "bench planet [$(res $O/planet.txt)]: $(dig DIGEST $O/planet.txt)";;
 lod|export|info) case $g in lod) t=lod_tile_bench;; export) t=export_digest;; info) t=info_tile_digest;; esac
   TILE_REPS=1 $L $t $X > $O/$g.txt 2>&1; echo "$g [$(res $O/$g.txt)]: $(dig digest-of-digests $O/$g.txt)";;
 world) $L world_digest::world_digest --exact $X > $O/world.txt 2>&1; grep -o 'WDIG|.*' $O/world.txt | tr -d '\r' > $O/world_lines.txt; W=$E/world_lines.txt
   echo "world [$(res $O/world.txt)]: $(wc -l < $O/world_lines.txt) lines, $(diff <(tr -d '\r' < $W) $O/world_lines.txt | grep -c '^[<>]') differ from the switch-on";;
 refs) ( cd ../cartalith-engine; CARGO_MANIFEST_DIR='C:\cw\t8\cartalith-native\crates\cartalith-engine' $O/stage_reference.exe --ignored > $O/refs.txt 2>&1 ); echo "stage references: $(res $O/refs.txt)";;
 fh) $L fh_r2_baseline $X > $O/fh.txt 2>&1; echo "fh_r2: $(res $O/fh.txt)";;
 g1) $L g1_baseline $X > $O/g1.txt 2>&1; echo "g1: $(res $O/g1.txt)";;
 know) $L committed_fixture_worlds_equal --nocapture > $O/know.txt 2>&1; echo "knowledge fixtures: $(res $O/know.txt) $(grep -o 'seed [0-9]*: the committed.*' $O/know.txt | head -3)";;
esac; done
