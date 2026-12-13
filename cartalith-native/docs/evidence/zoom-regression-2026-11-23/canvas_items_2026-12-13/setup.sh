#!/bin/bash
# usage: setup.sh <arm> [viewport_host.gd] [map_overlay.gd] ; scratch copy of the worktree's godot project, the trace probe, release DLL
A=$1; S=/c/cw/cvi/s_$A; W=/c/cw/wt_cvitems/cartalith-native/godot-project
rm -rf $S; mkdir -p $S/target/debug $S/appdata/local $S/appdata/cfg $S/out
cp -r $W $S/godot-project
[ -n "$2" ] && cp $2 $S/godot-project/shell/viewport_host.gd
[ -n "$3" ] && cp $3 $S/godot-project/map_overlay.gd
[ -n "$4" ] && cp $4 $S/godot-project/shell/lod_tile.gdshader
cp /c/cw/cvi/probe_trace.gd $S/godot-project/_zoomcost_probe.gd
cp /c/cw/cvi_target/release/cartalith_godot.dll $S/target/debug/cartalith_godot.dll
(cd /c/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project && find . \( -name '*.import' -o -name '*.uid' \) | grep -v "^./.godot" | tar -cf - -T - | tar -xf - -C $S/godot-project)
cp -rn /c/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project/addons/godotsteam $S/godot-project/addons/ 2>/dev/null
cp -rn /c/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project/.godot $S/godot-project/ 2>/dev/null
sed -i "s/^config\/name=.*/config\/name=\"cviscratch_$A\"/" $S/godot-project/project.godot
