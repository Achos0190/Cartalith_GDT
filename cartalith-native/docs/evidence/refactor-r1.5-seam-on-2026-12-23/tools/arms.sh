#!/bin/bash
# Every record from one binary, in the arms off (both switches off: must give the records of SW-1) and on, s and l (that one alone off).
# arms.sh <workspace> <dir with wire.py's binaries> "<gates>" "<arms>"
export RAYON_NUM_THREADS=3; R=$2; X="--ignored --nocapture --test-threads 1"; B=$R/cartalith_godot.exe; cd $1/crates/cartalith-godot
for arm in $4; do
  case $arm in off) O=sl;; on) O=;; s) O=s;; l) O=l;; esac; export SEAM_OFF=$O
  for g in $3; do f=$R/${g}_$arm.txt
    case $g in
      bench) SNAP_REPS=1 $B device_stage_bench $X > $f 2>&1;;
      gpu) SNAP_GPU=1 SNAP_REPS=1 $B device_stage_bench $X > $f 2>&1;;
      planet) SNAP_WORLD=1 SNAP_REPS=1 $B device_stage_bench $X > $f 2>&1;;
      world) $B world_digest::world_digest --exact $X > $f 2>&1; grep -o 'WDIG|.*' $f | tr -d '\r' > $R/world_lines_$arm.txt;;
      lod) TILE_REPS=1 TILE_DIGESTS=$R/lodd_$arm.txt $B lod_tile_bench $X > $f 2>&1;;
      export) $B export_digest $X > $f 2>&1;;
      info) $B info_tile_digest $X > $f 2>&1;;
      fh) $B fh_r2_baseline $X > $f 2>&1;;
      g1) $B g1_baseline $X > $f 2>&1;;
      coast) COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" $R/coast_detail.exe $X > $f 2>&1;;
    esac
    echo "$(date +%H:%M:%S) $arm $g $(grep -oE 'DIGEST.*|digest-of-digests.*|test result: [a-zA-Z]*. [0-9]* passed; [0-9]* failed' $f | sort -u | tr '\r\n' '  ')" | tee -a $R/log.txt
  done
done
echo arms done
