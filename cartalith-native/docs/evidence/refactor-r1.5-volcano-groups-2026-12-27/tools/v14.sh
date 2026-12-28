#!/bin/bash
# v14.sh <out name> <exe> <test> <seeds|all> [VAR=value ...]: the independent check's second harness, one file a world
cd C:/cw/pile/cartalith-native/crates/cartalith-godot; export RAYON_NUM_THREADS=3
O=C:/cw/pile_run/$1; mkdir -p $O; S=$4
[ $S = all ] && S=5501,5502,5503,5504,5505,5506,5507,5508,5509,5510,5511,5512,5513,5514,5515,5516,5517,5518,5519,5520,5521,5522,5523,5524,5525,9601,9604,9606,9607,9610,9611,9103,7106,9414,9419,9104,9108,9201,9203,7205,24601,123456
for s in ${S//,/ }; do env V_SEEDS=$s "${@:5}" $2 v14::$3 --exact --ignored --nocapture --test-threads 1 > $O/$s.txt 2>&1 || echo "FAILED $s"; done; echo done $1
