# On-device: sfpoll.sh LAYER SECS [swipe x0 y0 x1 y1 MS]
# The latency ring holds only 64 frames (1.3 s at 50 fps), so dump it every 0.5 s for SECS and let the analyser union the
# present timestamps. With a swipe, the swipe runs in the background from t = 1 s.
L="$1"; N=$2
dumpsys SurfaceFlinger --latency-clear "$L"
if [ -n "$3" ]; then ( sleep 1; input swipe $4 $5 $6 $7 $8 ) & fi
i=0; while [ $i -lt $((N*2)) ]; do dumpsys SurfaceFlinger --latency "$L"; sleep 0.5; i=$((i+1)); done
