#!/bin/bash
# usage: sft.sh TAG X Y WAIT : tap with SurfaceFlinger present times around it
S=192.168.1.37:38765; T=C:/cw/g6t19tools; E=C:/cw/g6t19/cartalith-native/docs/evidence/device-6t-2026-12-19
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/g6t19_sft.sh $2 $3 $4 > $E/sf_$1.txt
python -I $T/sfa2.py $E/sf_$1.txt
