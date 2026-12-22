# head.sh <copy> <n> <tag>: <n> headless terrmissing runs with the catcher; prints exit codes and keeps the logs.
C=$1; T=C:/cw/exitc_run/head_$3; mkdir -p $T $T/ap; export APPDATA=$T/ap LOCALAPPDATA=$T/ap CARTALITH_CONFIG_PATH=$T/ap/c.cfg; cd C:/cw/exitc_run/$C/godot-project
for i in $(seq 1 $2); do export EXITC_LOG=$T/c$i.log; "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --headless --path . --script res://_terrmissing_probe.gd > $T/r$i.log 2>&1; echo "$i rc=$?"; done
