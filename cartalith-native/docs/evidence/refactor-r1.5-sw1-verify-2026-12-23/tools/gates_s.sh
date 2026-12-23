#!/bin/bash
# SW-1 check: every old record in the verifier's own binary (C:/cw/sw1v/sv.exe), all three switches off by SVV_OFF=ckv, and the new ones with none.
# Usage: gates_s.sh "<gates>" "<arms>"   (arms: off on c k v). One job at a time, three threads.
export RAYON_NUM_THREADS=3; R=C:/cw/sw1v/r; X="--ignored --nocapture --test-threads 1"; B=/c/cw/sw1v/sv.exe
cd /c/cw/t8/cartalith-native/crates/cartalith-godot
for arm in ${2:-off on}; do
  case $arm in off) O=ckv;; on) O=;; c) O=kv;; k) O=cv;; v) O=ck;; esac; export SVV_OFF=$O
  for g in $1; do f=$R/${g}_$arm.txt
    case $g in
      bench) SNAP_REPS=1 $B device_stage_bench $X > $f 2>&1;;
      gpu) SNAP_GPU=1 SNAP_REPS=1 $B device_stage_bench $X > $f 2>&1;;
      planet) SNAP_WORLD=1 SNAP_REPS=1 $B device_stage_bench $X > $f 2>&1;;
      world) $B world_digest::world_digest --exact $X > $f 2>&1; grep -o 'WDIG|.*' $f | tr -d '\r' > $R/wl_$arm.txt;;
      lod) TILE_REPS=1 TILE_DIGESTS=$R/lodd_$arm.txt $B lod_tile_bench $X > $f 2>&1;;
      export) $B export_digest $X > $f 2>&1;;
      info) $B info_tile_digest $X > $f 2>&1;;
      fh) $B fh_r2_baseline::fh_r2_m1 $X > $f 2>&1;;
      g1) $B g1_baseline::g1_0_baseline $X > $f 2>&1;;
      ea0) $B ea0_ecological_ordering $X > $f 2>&1;;
      coast) COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" /c/cw/sw1v/coast.exe $X > $f 2>&1;;
    esac
    echo "$(date +%H:%M:%S) $arm $g $(grep -oE 'DIGEST.*|digest-of-digests.*|test result: [a-zA-Z]*' $f | sort -u | tr '\n' ' ')" >> $R/log.txt
  done
done
echo ALLDONE >> $R/log.txt
