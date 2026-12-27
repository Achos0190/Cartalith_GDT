#!/bin/bash
# run.sh <name> <seeds> [VAR=value ...]: the harness on these worlds, one process and one file a world
cd C:/cw/c5/cartalith-native/crates/cartalith-godot; export RAYON_NUM_THREADS=3
mkdir -p C:/cw/c7w_run/out/$1
for s in ${2//,/ }; do env W_SEEDS=$s "${@:3}" C:/cw/c7w_run/c7w.exe c7w::c7w --exact --ignored --nocapture --test-threads 1 > C:/cw/c7w_run/out/$1/$s.txt 2>&1 || echo "FAILED $s"; done; echo done $1
