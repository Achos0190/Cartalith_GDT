#!/bin/bash
B=/c/cw/arc_bin/v9/mrb_final.exe
run() { MRB_ARMS="c0" MRB_WORLDS=$1 MRB_SEEDS=$2 MRB_FRAME_SEEDS=$3 MRB_FIELDS=C:/cw/arc_out/fin_f MRB_OUT=$4 $B measure_multi_ridge_belts --ignored --nocapture > fin_$1.log 2>&1; }
run region800 123456,1,2,3,4 123456,1,2,3,4 C:/cw/arc_out/fin_fr
run region1600 31337,4242,71077345 31337,4242,71077345 C:/cw/arc_out/fin_fr
run region3200 12345,31337,4242,810621,71077345 1 C:/cw/arc_out/fin_fr3
run world40k 12345,31337,4242,810621,71077345 1 C:/cw/arc_out/fin_fr3
echo done > fin_done.txt
