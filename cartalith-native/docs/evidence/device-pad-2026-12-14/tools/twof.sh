#!/bin/bash
source "$(dirname "$0")/env.sh"
python -I "$(dirname "$0")/twof.py" "$@" > C:/cw/pad1214/tf.json
MSYS_NO_PATHCONV=1 adb -s $S push C:/cw/pad1214/tf.json /data/local/tmp/tf.json >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell uinput /data/local/tmp/tf.json
