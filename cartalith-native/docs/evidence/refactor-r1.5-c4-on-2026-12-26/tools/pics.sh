#!/bin/bash
# C-4's pictures, one library, switch off and on, headless; the window lock is held for each run and only a lock of ours is released.
# pics.sh <run dir with on_quick.dll> <evidence tools dir>
R=$1; T=$2; P=$R/gp; L=/c/cw/.win_lock
cp $R/on_quick.dll $P/cartalith_godot.dll; cp $T/on_tiles.gd $P/
printf 'config_version=5\n[application]\nconfig/name="c4on"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\nwindows.release.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH="$(cygpath -m $R/appdata/cartalith.cfg)" RAYON_NUM_THREADS=3
for arm in off on; do
  until mkdir $L 2>/dev/null; do sleep 5; done; echo "c4-on pics $$" > $L/owner
  /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path "$(cygpath -m $P)" --script res://on_tiles.gd -- "$(cygpath -m $R/pics)" $arm \
    2104:2104:800:0:earth:2048:484,345 2113:2113:3200:0:volcanic:1024:621,16 2122:2122:40075:1:volcanic:1024:561,321 > $R/pics_$arm.txt 2>&1; echo "exit $? $arm"
  grep -q "c4-on pics $$" $L/owner && rm $L/owner && rmdir $L
done
