#!/bin/bash
# usage: sfd.sh TAG idle SECS | sfd.sh TAG x0 y0 x1 y1 ms
S=192.168.1.37:38765; T=C:/cw/g6t19tools; E=C:/cw/g6t19/cartalith-native/docs/evidence/device-6t-2026-12-19
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/g6t19_sfd.sh $2 $3 $4 $5 $6 > $E/sf_$1.txt
python -I $T/sfa.py $E/sf_$1.txt | head -2
