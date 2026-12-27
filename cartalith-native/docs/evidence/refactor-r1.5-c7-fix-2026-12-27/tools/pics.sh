#!/bin/bash
# C-7's pictures, one library, switch off and on, headless; the window lock is held for each run and only a lock of ours is released.
# pics.sh <run dir with pics.dll> <tools dir> <spec> ...   (the specs of on_tiles.gd)
R=$1; T=$2; shift 2; P=$R/gp; L=/c/cw/.win_lock
mkdir -p $P/.godot $R/pics $R/appdata
cp $R/pics.dll $P/cartalith_godot.dll; cp $T/on_tiles.gd $P/
printf 'config_version=5\n[application]\nconfig/name="c7"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\nwindows.release.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH="$(cygpath -m $R/appdata/cartalith.cfg)" RAYON_NUM_THREADS=3
for spec in "$@"; do for arm in off on; do  # the lock is given back after every world: other lanes wait for it too
  until mkdir $L 2>/dev/null; do sleep 0.5; done; echo "c7f pics $$" > $L/owner
  [ $arm = on ] && export C7_ON=1 || export C7_ON=0
  /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path "$(cygpath -m $P)" --script res://on_tiles.gd -- "$(cygpath -m $R/pics)" $arm "$spec" >> $R/pics_$arm.txt 2>&1; echo "exit $? $arm"
  grep -q "c7f pics $$" $L/owner && rm $L/owner && rmdir $L
done; done
