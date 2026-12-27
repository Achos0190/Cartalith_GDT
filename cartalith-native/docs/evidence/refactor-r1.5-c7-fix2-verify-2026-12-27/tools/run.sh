#!/bin/bash
# run.sh <name> <seeds> [VAR=value ...]: the harness on these worlds, one process and one file a world; EXE picks the binary (the refused rule's is c7y_refused.exe)
cd C:/cw/c5/cartalith-native/crates/cartalith-godot; export RAYON_NUM_THREADS=3
O=C:/cw/c7w_run/out3/$1; mkdir -p $O
for s in ${2//,/ }; do env W_SEEDS=$s "${@:3}" ${EXE:-C:/cw/c7w_run/c7y.exe} c7y::c7y --exact --ignored --nocapture --test-threads 1 > $O/$s.txt 2>&1 || echo "FAILED $s"; done; echo done $1
