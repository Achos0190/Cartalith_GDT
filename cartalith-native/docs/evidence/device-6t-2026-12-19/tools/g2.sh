#!/bin/bash
# usage: g2.sh xa0 ya0 xa1 ya1 xb0 yb0 xb1 yb1 steps delay
S=192.168.1.37:38765; T=C:/cw/g6t19tools
python -I $T/g2.py $@ > $T/g2.json
MSYS_NO_PATHCONV=1 adb -s $S push $T/g2.json /data/local/tmp/g6t19_g2.json >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell uinput /data/local/tmp/g6t19_g2.json
