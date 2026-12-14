#!/bin/bash
# Ruling KI sweep 1: the temporary hook's lift cap (KI_CAP_M soft tanh, KI_HARD hard) and a lower keep (KI_KEEP).
EXE=C:/cw/tgt_ki_fast/release/deps/cartalith_godot-76640bf226c24052.exe
cd C:/cw/wt_ki/cartalith-native/crates/cartalith-godot
run() { # tag, env...
  local tag=$1; shift
  env "$@" KI_ARMS="off;ii;il" $EXE --ignored measure_frozen_ki --nocapture --test-threads=1 2>&1 | sed -E "s/ arm il([: ])/ arm $tag\1/" > C:/cw/ki_scratch/runs/sw1_$tag.txt
  echo "done $tag $(grep -c 'KI seed' C:/cw/ki_scratch/runs/sw1_$tag.txt)"
}
run cap300 KI_CAP_M=300
run cap450 KI_CAP_M=450
run cap600 KI_CAP_M=600
run hard450 KI_CAP_M=450 KI_HARD=1
run k020 KI_KEEP=0.20
run k015 KI_KEEP=0.15
