#!/bin/bash
# usage: shot.sh NAME : screencap -> half-size jpg in evidence dir, full png kept in tools dir
S=192.168.1.37:42589; T=C:/cw/d6t14tools; E=C:/cw/d6t14/cartalith-native/docs/evidence/device-6t-2026-12-14
MSYS_NO_PATHCONV=1 adb -s $S exec-out screencap -p > $T/$1.png
python -I $T/half.py $T/$1.png $E/$1.jpg
echo $E/$1.jpg
