#!/bin/bash
# SW-1 check: the verifier's own measurements, one job at a time, three threads. Usage: runs_s.sh <exe> <out dir> <jobs...>
export RAYON_NUM_THREADS=3; B=$1; O=$2; shift 2; X="--ignored --nocapture --test-threads 1"
cd /c/cw/t8/cartalith-native/crates/cartalith-godot; mkdir -p $O
for j in "$@"; do
  case $j in
    lakes)  V_WORLDS=x4242_150 V_ARMS=off,order,on V_WHAT=rbhtmc V_WIN=815,574 $B sv::lv_measure $X > $O/lakes.txt 2>&1;;
    planet) V_WORLDS=x9001_40075w V_ARMS=off,order,on V_WHAT=rc $B sv::lv_measure $X > $O/planet.txt 2>&1;;
    disch)  V_WORLDS=z60,z150,x1999_400,x246371_800w V_ARMS=off,on V_WHAT=r $B sv::lv_measure $X > $O/disch.txt 2>&1;;
    disch2) V_WORLDS=x4242_150,x555_3200w V_ARMS=off,on V_WHAT=r $B sv::lv_measure $X > $O/disch2.txt 2>&1;;
    load)   $B sv::sv_load $X > $O/load.txt 2>&1;;
    seeds)
      for arm in off on; do
        case $arm in off) S=ckv;; on) S=;; esac; export SVV_OFF=$S
        for s in 483920 912345; do BH_SEED=$s $B border_harness::provinces_follow_terrain_through_reprovince_and_polity_move --nocapture --test-threads 1 > $O/bh_${s}_$arm.txt 2>&1; done
        for s in 12345 314159 1; do PORT_SEED=$s $B civ_pipeline_tests::port_candidates_move_onto_the_shore --nocapture --test-threads 1 > $O/port_${s}_$arm.txt 2>&1; done
      done; unset SVV_OFF;;
    know)
      F=/c/cw/t8/cartalith-native/crates/cartalith-knowledge/tests/fixtures
      for s in 24601 71077345 9137; do git -C /c/cw/t8 show cdfd4f7ad:cartalith-native/crates/cartalith-knowledge/tests/fixtures/knowledge_eval_$s.json > $O/old_$s.json; cp $F/knowledge_eval_$s.json $O/new_$s.json; done
      for arm in off on; do
        case $arm in off) S=ckv; for s in 24601 71077345 9137; do cp $O/old_$s.json $F/knowledge_eval_$s.json; done;; on) S=; for s in 24601 71077345 9137; do cp $O/new_$s.json $F/knowledge_eval_$s.json; done;; esac
        SVV_OFF=$S $B committed_fixture_worlds_equal_what_the_engine_produces_today --nocapture --test-threads 1 > $O/know_$arm.txt 2>&1
      done
      for s in 24601 71077345 9137; do cp $O/new_$s.json $F/knowledge_eval_$s.json; done;;
    pins)
      for arm in off on; do case $arm in off) S=ckv;; on) S=;; esac
        SVV_OFF=$S $B fh_r2_baseline:: $X > $O/fh_$arm.txt 2>&1
        SVV_OFF=$S $B g1_baseline:: $X > $O/g1_$arm.txt 2>&1
      done;;
  esac
  echo "$(date +%H:%M:%S) $j done" >> $O/log.txt
done
echo ALLDONE >> $O/log.txt
