# on device: g6t19_sft.sh X Y WAIT : clear SF latency on the app layer, tap (60 ms swipe), log a monotonic marker, wait, dump presents
L=$(dumpsys SurfaceFlinger --list | grep 'SurfaceView\[org.cartalith.walkingskeleton' | grep BLAST | head -1 | sed -e 's/^RequestedLayerState{//' -e 's/ parentId=.*//')
dumpsys SurfaceFlinger --latency-clear "$L"
sleep 0.5
input swipe $1 $2 $1 $2 60
log -t g6t19 tapdone
sleep $3
dumpsys SurfaceFlinger --latency "$L"
echo MARK $(logcat -d -v monotonic -s g6t19 | tail -1)
