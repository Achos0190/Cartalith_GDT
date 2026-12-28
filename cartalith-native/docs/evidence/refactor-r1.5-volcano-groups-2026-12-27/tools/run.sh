#!/bin/bash
# run.sh <name> <exe> <seeds> [VAR=value ...]: the harness on these worlds, one process and one file a world
cd C:/cw/pile/cartalith-native/crates/cartalith-godot; export RAYON_NUM_THREADS=3
O=C:/cw/pile_run/$1; mkdir -p $O
for s in ${3//,/ }; do env C_SEEDS=$s "${@:4}" $2 pile::pile --exact --ignored --nocapture --test-threads 1 > $O/$s.txt 2>&1 || echo "FAILED $s"; done; echo done $1
