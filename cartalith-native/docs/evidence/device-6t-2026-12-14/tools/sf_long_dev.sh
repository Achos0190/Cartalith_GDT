L="20cdbfd SurfaceView[org.cartalith.walkingskeleton/com.godot.game.GodotAppLauncher](BLAST)#1191"
dumpsys SurfaceFlinger --latency-clear "$L"
input tap $1 $2
i=0; while [ $i -lt $3 ]; do sleep 1; dumpsys SurfaceFlinger --latency "$L"; i=$((i+1)); done
