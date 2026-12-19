#!/bin/bash
# usage: run_v5.sh <bin> <tag> ; arms f1;w1;c0 on 800 (5 seeds) and 1600 (71077345)
B=$1; T=$2
mkdir -p ${T}_f ${T}_fr
run() { MRB_ARMS="$1" MRB_WORLDS=$2 MRB_SEEDS=$3 MRB_FRAME_SEEDS=$4 MRB_FIELDS=C:/cw/arc_out/${T}_f MRB_OUT=C:/cw/arc_out/${T}_fr $B measure_multi_ridge_belts --ignored --nocapture > ${T}_$2.log 2>&1; }
run "f1;w1;c0" region800 123456,1,2,3,4 1
run "f1;w1;c0" region1600 71077345,4242 1
echo done > ${T}_done.txt
