# On-device: sftap.sh LAYER X Y SECS -> clears the layer's latency ring, taps (X,Y) device px at t=0.5 s, dumps the ring every
# 0.4 s for SECS; prints "TAP <uptime s>" just before the tap so present times (monotonic ns) can be put against it.
L="$1"
dumpsys SurfaceFlinger --latency-clear "$L"
( sleep 0.5; echo "TAP $(cut -d' ' -f1 /proc/uptime)"; input tap $2 $3 ) &
i=0; while [ $i -lt $(($4*5/2)) ]; do dumpsys SurfaceFlinger --latency "$L"; sleep 0.4; i=$((i+1)); done
wait
