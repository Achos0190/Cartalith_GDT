# on device: g6t15_sfd.sh idle SECS | g6t15_sfd.sh x0 y0 x1 y1 ms
L=$(dumpsys SurfaceFlinger --list | grep 'SurfaceView\[org.cartalith.walkingskeleton' | grep BLAST | head -1 | sed -e 's/^RequestedLayerState{//' -e 's/ parentId=.*//')
dumpsys SurfaceFlinger --latency-clear "$L"
if [ "$1" = "idle" ]; then sleep $2; else input swipe $1 $2 $3 $4 $5; fi
dumpsys SurfaceFlinger --latency "$L"
