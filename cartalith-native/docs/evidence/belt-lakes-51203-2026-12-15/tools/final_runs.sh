#!/bin/bash
# Ruling KQ (d)'s final rows on the shipped code (no hook). Output: C:/cw/lk_out/final_*.txt
EXE=C:/cw/lk_harness_final.exe
cp "$(ls -t C:/cw/lk_target/release/deps/cartalith_godot-*.exe | head -1)" $EXE
cd C:/cw/lk/cartalith-native/crates/cartalith-godot
R="$EXE --ignored measure_frozen_ki --nocapture --test-threads=1"
S=51203,483920,4,42,909090,707,912345,246371
KI_SEEDS=$S KI_WIDTHS=800,2400,3200 KI_ARMS="off/earth;ii/earth;ki/earth;kq/earth;ki/earth/nobelt;kq/earth/nobelt" $R > C:/cw/lk_out/final_earth.txt 2>&1 &
KI_SEEDS=$S,404,83744 KI_WIDTHS=800,1200,2400,3200 KI_ARMS="off;ii;ki;kq" $R > C:/cw/lk_out/final_classic.txt 2>&1 &
KI_SEEDS=51203,246371,1,2,707,31337,71077345,3,4,5,6,7,8,9,10 KI_WIDTHS=1600,2400,3200 KI_ARMS="off/earth;ii/earth;ki/earth;kq/earth" $R > C:/cw/lk_out/final_census_a.txt 2>&1 &
KI_SEEDS=11,12,42,99,1001,2024,5555,7777,8888,123456,532187,300125,640402,909090,77017 KI_WIDTHS=1600,2400,3200 KI_ARMS="off/earth;ii/earth;ki/earth;kq/earth" $R > C:/cw/lk_out/final_census_b.txt 2>&1 &
wait
$EXE --ignored fh_r2_baseline:: g1_baseline:: --test-threads=1 > C:/cw/lk_out/baselines.txt 2>&1
grep "^test \|test result" C:/cw/lk_out/baselines.txt
grep -c "KI seed" C:/cw/lk_out/final_*.txt
