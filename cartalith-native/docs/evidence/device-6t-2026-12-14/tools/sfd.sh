#!/bin/bash
# usage: sfd.sh TAG x0 y0 x1 y1 ms | sfd.sh TAG idle secs
S=192.168.1.37:42589; T=C:/cw/d6t14tools; E=C:/cw/d6t14/cartalith-native/docs/evidence/device-6t-2026-12-14
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/sfd.sh $2 $3 $4 $5 $6 > $E/sf_$1.txt
python -I $T/sfa.py $E/sf_$1.txt | head -2
