# On-device (push to /data/local/tmp): sfd.sh LAYER idle SECS | sfd.sh LAYER swipe x0 y0 x1 y1 MS
# Clears the SurfaceFlinger latency ring of the app's BLAST layer, runs the action, dumps the present timestamps.
L="$1"
dumpsys SurfaceFlinger --latency-clear "$L"
if [ "$2" = "idle" ]; then sleep $3; else input swipe $3 $4 $5 $6 $7; fi
dumpsys SurfaceFlinger --latency "$L"
