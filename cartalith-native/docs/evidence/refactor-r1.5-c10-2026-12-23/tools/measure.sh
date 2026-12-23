#!/bin/bash
# C-10's whole measurement. measure.sh <harness exe of `wire.py test`> <out dir>. About 50 minutes on three threads.
E=$1; O=$2; mkdir -p $O; cd "$(dirname "$0")"; P=P1,P2,P3,P4,P5,P6; V=V1,V2,V3; R=R1,R2,R3,R4,R5,R6,R7,R8,R9,R10
C10_LAND=1 C10_SAME=1 bash fit.sh $E $O/w2048.txt $P,$R > $O/w2048_shares.txt
bash fit.sh $E $O/w1024.txt $P,$R C10_GW=1024 > $O/w1024_shares.txt
bash fit.sh $E $O/w4096.txt P1,P4,R4,R8,R9 C10_GW=4096 > $O/w4096_shares.txt
C10_SEAM=1 bash fit.sh $E $O/seam_fit.txt $P > $O/seam_fit_shares.txt
C10_LAND=1 bash fit.sh $E $O/more1024.txt S1,S2,S3,S4,S5,S6,S7,S8,S9,S10 C10_GW=1024 > $O/more1024_shares.txt
C10_OFF=1 bash fit.sh $E $O/today1024.txt $P,$R C10_GW=1024 > /dev/null
C10_LAND=1 bash fit.sh $E $O/checkers.txt $V > $O/checkers_shares.txt
python -I land.py $O/w2048.txt $O/more1024.txt > $O/land.txt
cd ../../../../crates/cartalith-godot; export RAYON_NUM_THREADS=3
C8_COVER=1 $E c8_compare::c8_compare --ignored --nocapture --test-threads 1 > $O/compare.txt 2>&1
echo finished > $O/done
