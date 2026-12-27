#!/bin/bash
# run.sh <name> <seeds> [VAR=value ...]: the harness on these worlds, one process and one file a world
cd C:/cw/c5/cartalith-native/crates/cartalith-godot; export RAYON_NUM_THREADS=3
O=C:/cw/c7f_run/out2/$1; mkdir -p $O
for s in ${2//,/ }; do env W_SEEDS=$s "${@:3}" C:/cw/c7f_run/c7x.exe c7x::c7x --exact --ignored --nocapture --test-threads 1 > $O/$s.txt 2>&1 || echo "FAILED $s"; done; echo done $1
