#!/bin/bash
# drv.sh <log> <godot args> -- <user args>: one windowed run under the shared lock, scratch APPDATA
L=C:/cw/.win_lock; until mkdir $L 2>/dev/null; do sleep 5; done; echo look2-$$ > $L/owner
A=C:/cw/look_run/adw_$RANDOM; mkdir -p $A; export APPDATA=$(cygpath -w $A) LOCALAPPDATA=$(cygpath -w $A) CARTALITH_CONFIG_PATH=$A/c.cfg RAYON_NUM_THREADS=3
O=$1; shift; /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --path C:/cw/look_run/win/godot-project "$@" > $O 2>&1; echo "exit $?"
grep -q "look2-$$" $L/owner && rm $L/owner && rmdir $L
grep -E "^DRV|SCRIPT ERROR|Parse Error" $O
