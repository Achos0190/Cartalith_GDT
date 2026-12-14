#!/bin/bash
# usage: twof.sh xa xb y0 y1 steps delay
S=192.168.1.37:42589; T=C:/cw/d6t14tools
python -I $T/twof.py $@ > $T/tf.json
MSYS_NO_PATHCONV=1 adb -s $S push $T/tf.json /data/local/tmp/tf.json >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell uinput /data/local/tmp/tf.json
