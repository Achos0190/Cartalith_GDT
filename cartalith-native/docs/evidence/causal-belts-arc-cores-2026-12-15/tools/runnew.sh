#!/bin/bash
B=/c/cw/arc_bin/new/mrb_belts-c0712c58c07325e6.exe
mkdir -p nw_f nw_fr nw_fr3
run() { MRB_ARMS="$1" MRB_WORLDS=$2 MRB_SEEDS=$3 MRB_FRAME_SEEDS=$4 MRB_FIELDS=C:/cw/arc_out/nw_f MRB_OUT=$5 $B measure_multi_ridge_belts --ignored --nocapture > nw_$2.log 2>&1; }
run "c0" region800 123456,1,2,3,4 123456,1,2,3,4 C:/cw/arc_out/nw_fr
run "c0" region1600 31337,4242,71077345 31337,4242,71077345 C:/cw/arc_out/nw_fr
run "c0" region3200 12345,31337,4242,810621,71077345 1 C:/cw/arc_out/nw_fr3
run "c0" world40k 12345,31337,4242,810621,71077345 1 C:/cw/arc_out/nw_fr3
echo done > nw_done.txt
