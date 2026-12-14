L="20cdbfd SurfaceView[org.cartalith.walkingskeleton/com.godot.game.GodotAppLauncher](BLAST)#1191"
dumpsys SurfaceFlinger --latency-clear "$L"
if [ "$1" = "idle" ]; then sleep $2; else input swipe $1 $2 $3 $4 $5; fi
dumpsys SurfaceFlinger --latency "$L"
