#!/bin/bash
# Ruling KI sweep 2: the p-norm knee l / (1 + (l/c)^p)^(1/p) (KI_P) on the temporary hook.
EXE=C:/cw/tgt_ki_fast2/release/deps/cartalith_godot-76640bf226c24052.exe
cd C:/cw/wt_ki/cartalith-native/crates/cartalith-godot
run() {
  local tag=$1; shift
  env "$@" KI_ARMS="off;ii;il" $EXE --ignored measure_frozen_ki --nocapture --test-threads=1 > C:/cw/ki_scratch/runs/raw_$tag.txt 2>&1
  sed -E "s/ arm il([: ])/ arm $tag\1/" C:/cw/ki_scratch/runs/raw_$tag.txt > C:/cw/ki_scratch/runs/sw2_$tag.txt
  echo "done $tag $(grep -c 'KI seed' C:/cw/ki_scratch/runs/sw2_$tag.txt)"
}
run p4c500 KI_CAP_M=500 KI_P=4
run p4c650 KI_CAP_M=650 KI_P=4
run p4c400 KI_CAP_M=400 KI_P=4
run p2c600 KI_CAP_M=600 KI_P=2
