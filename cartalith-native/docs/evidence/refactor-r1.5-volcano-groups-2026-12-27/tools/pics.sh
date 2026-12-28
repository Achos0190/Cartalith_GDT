#!/bin/bash
# This lane's pictures, headless, no window. ARMS: the arms to draw. The column before this round comes from C-13's own library (`refactor-r1.5-sea-depth-2026-12-27/tools/pic_build.py`), in a run folder of its own. C11_ON names the switches of an arm: off '-', h the height limit, hf the height limit with the sea floor.
# pics.sh <run dir with pics.dll> <tools dir> <spec of on_tiles.gd> ...;  or: pics.sh <run dir> <tools dir> styles <spec> [style ...]
R=$1; T=$2; shift 2; P=$R/gp
mkdir -p $P/.godot $R/pics $R/appdata
cp $R/pics.dll $P/cartalith_godot.dll; cp $T/on_tiles.gd $P/
printf 'config_version=5\n[application]\nconfig/name="piles"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\nwindows.release.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension
export APPDATA="$(cygpath -w $R/appdata)" LOCALAPPDATA="$(cygpath -w $R/appdata)" CARTALITH_CONFIG_PATH="$(cygpath -m $R/appdata/cartalith.cfg)" RAYON_NUM_THREADS=3
G=/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
if [ "$1" = styles ]; then cp $R/style_presets.gd $P/; shift; export C11_ON=-
  $G --headless --path "$(cygpath -m $P)" --script res://on_tiles.gd -- "$(cygpath -m $R/pics)" styles "$@" >> $R/pics_styles.txt 2>&1; echo "exit $? styles"; exit
fi
for spec in "$@"; do for arm in ${ARMS:-off hf}; do export C11_ON=${arm/off/-}
  $G --headless --path "$(cygpath -m $P)" --script res://on_tiles.gd -- "$(cygpath -m $R/pics)" $arm "$spec" >> $R/pics_$arm.txt 2>&1; echo "exit $? $arm"
done; done
