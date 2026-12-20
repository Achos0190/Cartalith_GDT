#!/bin/bash
# usage: hold.sh NAME vx vy hold_ms  -> screenrecord 6 s on the Pad while a finger rests hold_ms at view (vx,vy) (x2.12),
# pulls the mp4 to C:/cw/pad1220/NAME.mp4 and prints the hold's start in recording seconds (the swipe starts 1.0 s in).
source "$(dirname "$0")/env.sh"
X=$(python -c "print(round($2*2.12))"); Y=$(python -c "print(round($3*2.12))")
A shell "screenrecord --time-limit 6 --bit-rate 8000000 /data/local/tmp/$1.mp4 & sleep 1; input swipe $X $Y $X $Y $4; wait"
MSYS_NO_PATHCONV=1 adb -s $S pull /data/local/tmp/$1.mp4 C:/cw/pad1220/$1.mp4 >/dev/null && MSYS_NO_PATHCONV=1 adb -s $S shell rm /data/local/tmp/$1.mp4
echo "$1 pulled"
