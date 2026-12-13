#!/bin/bash
# usage: pinch_run.sh TAG x0a x0b x1a x1b steps delay  (y = 1000). SF latency cleared 1.9 s into the 2.0 s
# registration delay, so the capture holds the gesture, its release and ~0.3 s after.
S=192.168.1.37:39469; T=C:/cw/d6t13tools; E=C:/cw/d6t13/cartalith-native/docs/evidence/device-6t-2026-12-13
python -I $T/pinch2.py 1000 $2 $3 $4 $5 $6 $7 > $T/p_$1.json
MSYS_NO_PATHCONV=1 adb -s $S push $T/p_$1.json /data/local/tmp/p.json >/dev/null
cat > $T/run.sh <<'EOS'
L="20cdbfd SurfaceView[org.cartalith.walkingskeleton/com.godot.game.GodotAppLauncher](BLAST)#745"
uinput /data/local/tmp/p.json &
sleep 1.9
dumpsys SurfaceFlinger --latency-clear "$L"
wait
dumpsys SurfaceFlinger --latency "$L"
EOS
MSYS_NO_PATHCONV=1 adb -s $S push $T/run.sh /data/local/tmp/run.sh >/dev/null
MSYS_NO_PATHCONV=1 adb -s $S shell sh /data/local/tmp/run.sh > $E/sf_latency_$1.txt
sleep 1.5
$T/shot.sh pinch_$1 >/dev/null
cp $T/p_$1.json $E/pinch_$1.json
python -I $T/sfa.py $E/sf_latency_$1.txt | head -2 | tr '\n' ' '; echo
