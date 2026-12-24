#!/bin/bash
O=C:/cw/exitc_out
export CARGO_TARGET_DIR=C:/cw/exitc-target
cd C:/cw/exitc/cartalith-native
for trip in "shell_stale main n" "weight main y" "remap custom y"; do
  set -- $trip
  python -I $O/mut.py apply $1
  [ $3 = y ] && cargo build -j 3 -p cartalith-godot > $O/mut2_$1_build.log 2>&1
  rm -rf C:/cw/exitc_drive_m_$1
  ROOT=C:/cw/exitc_drive_m_$1 $O/run.sh $2 desktop
  cp $O/$2-desktop.log $O/mut2_$1_run.log
  python -I $O/mut.py restore $1
done
cargo build -j 3 -p cartalith-godot > $O/mut2_final_build.log 2>&1
echo done > $O/mutrun2.done
