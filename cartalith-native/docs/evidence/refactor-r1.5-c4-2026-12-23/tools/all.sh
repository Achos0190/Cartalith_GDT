#!/bin/bash
# all.sh <exe> <worlds> <name> [NAME=value ...]: both arms on the same worlds and the bars.
D="$(cd "$(dirname "$0")" && pwd)"; M=$D/../measure; E=$1; W=$2; N=$3; shift 3
bash $D/run.sh $E $M/$N.txt $W C4_ARMS=off,on "$@"; rm -f $M/$N.txt.log; python -I $D/bars.py $M/$N.txt $M/$N.txt > $M/${N}_bars.txt; tail -1 $M/${N}_bars.txt
