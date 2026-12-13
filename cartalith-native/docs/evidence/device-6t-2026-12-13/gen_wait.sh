#!/bin/bash
# usage: gen_wait.sh X Y TAG  : tap X,Y, wait for "markers poll ended" or 150 s, print timeline
S=192.168.1.37:39469; L=C:/cw/d6t13tools/logcat_all.txt; N0=$(($(wc -l < $L)+1)); T0=$(date +%T.%3N)
adb -s $S shell input tap $1 $2
for i in $(seq 1 60); do sleep 3; if tail -n +$N0 $L | grep -q "markers poll ended\|markers job: done"; then sleep 12; break; fi; done
echo "TAP $T0 (line $N0)"
tail -n +$N0 $L | grep -E "cartalith_godot" | grep -E "generate started|generate finished|warm finished|handlers done|town tid|labels still waiting for the markers' table after|markers poll ended|markers job: done|STILL IN '(warm|markers)|watchdog|engine idle" | cut -c1-230 > C:/cw/d6t13tools/run_$3.txt
cat C:/cw/d6t13tools/run_$3.txt
tail -n +$N0 $L | grep "(1[0-9]*)" | grep -E "cartalith|godot" > C:/cw/d6t13/cartalith-native/docs/evidence/device-6t-2026-12-13/logcat_$3.txt
