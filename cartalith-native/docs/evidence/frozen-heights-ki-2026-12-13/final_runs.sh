#!/bin/bash
# Ruling KI's final measurement on the shipped code (KI_LIFT_CAP_M, rebased on b1d3a714 with the belts' gate).
# The exe is copied first so a rebuild of the target is never blocked by a running harness.
SRC=$(ls C:/cw/tgt_ki_fast/release/deps/cartalith_godot-*.exe | head -1)
EXE=C:/cw/ki_scratch/harness_final.exe
cp "$SRC" $EXE
cd C:/cw/wt_ki/cartalith-native/crates/cartalith-godot
KI_ARMS="off;ii;il;ki" $EXE --ignored measure_frozen_ki --nocapture --test-threads=1 > C:/cw/ki_scratch/runs/final_classic.txt 2>&1
echo "done classic $(grep -c 'KI seed' C:/cw/ki_scratch/runs/final_classic.txt)"
KI_WIDTHS="800,1200,2400,3200" KI_ARMS="off/earth;ii/earth;il/earth;ki/earth" $EXE --ignored measure_frozen_ki --nocapture --test-threads=1 > C:/cw/ki_scratch/runs/final_earth.txt 2>&1
echo "done earth $(grep -c 'KI seed' C:/cw/ki_scratch/runs/final_earth.txt)"
KI_WIDTHS="800,1200,2400,3200" KI_ARMS="off/earth/nobelt;ii/earth/nobelt;il/earth/nobelt;ki/earth/nobelt" $EXE --ignored measure_frozen_ki --nocapture --test-threads=1 > C:/cw/ki_scratch/runs/final_earth_nobelt.txt 2>&1
echo "done earth_nobelt $(grep -c 'KI seed' C:/cw/ki_scratch/runs/final_earth_nobelt.txt)"
