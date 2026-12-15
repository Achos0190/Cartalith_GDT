#!/bin/bash
B=/c/cw/arc_bin/base/mrb_belts-c0712c58c07325e6.exe
W=/c/cw/arc_bin/wf/mrb_belts-c0712c58c07325e6.exe
mkdir -p wf_f wf_fr wf_fr3
runb() { MRB_ARMS="$1" MRB_WORLDS=$2 MRB_SEEDS=$3 MRB_FRAME_SEEDS=1 MRB_FIELDS=C:/cw/arc_out/bs_f MRB_OUT=C:/cw/arc_out/bs_fr3 $B measure_multi_ridge_belts --ignored --nocapture > bsx_$2_$1.log 2>&1; }
runw() { MRB_ARMS="c0" MRB_WORLDS=$1 MRB_SEEDS=$2 MRB_FRAME_SEEDS=$3 MRB_FIELDS=C:/cw/arc_out/wf_f MRB_OUT=$4 $W measure_multi_ridge_belts --ignored --nocapture > wf_$1.log 2>&1; }
runb w1 region800 123456,1,2,3,4
runb w1 region1600 31337,4242,71077345
runb "f1;w1" region3200 12345,31337,4242,810621,71077345
runb "f1;w1" world40k 12345,31337,4242,810621,71077345
runw region800 123456,1,2,3,4 123456,1,2,3,4 C:/cw/arc_out/wf_fr
runw region1600 31337,4242,71077345 31337,4242,71077345 C:/cw/arc_out/wf_fr
runw region3200 12345,31337,4242,810621,71077345 1 C:/cw/arc_out/wf_fr3
runw world40k 12345,31337,4242,810621,71077345 1 C:/cw/arc_out/wf_fr3
echo done > extra_done.txt
