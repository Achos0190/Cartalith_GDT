#!/bin/bash
# usage: gen_wait.sh X Y TAG  : tap X,Y, wait for "markers poll ended" or 150 s, print timeline
S=192.168.1.37:42589; L=C:/cw/d6t14tools/logcat_all.txt; N0=$(($(wc -l < $L)+1)); T0=$(date +%T.%3N)
adb -s $S shell input tap $1 $2
for i in $(seq 1 60); do sleep 3; if tail -n +$N0 $L | grep -q "markers poll ended"; then sleep 3; break; fi; done
echo "TAP $T0 (line $N0)"
tail -n +$N0 $L | grep -E "cartalith_godot" | grep -E "generate started|generate finished|warm finished|handlers done|markers poll ended|markers job: done|watchdog" | cut -c1-200
tail -n +$N0 $L | grep -E "cartalith|godot|Godot" > C:/cw/d6t14/cartalith-native/docs/evidence/device-6t-2026-12-14/logcat_$3.txt
