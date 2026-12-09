#!/bin/bash
# usage: zc_setup.sh <tag> <map_overlay.gd to use>   (a fresh scratch copy for _zoomcost_probe; the dir must not exist)
TAG=$1; MO=$2
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
S=C:/cw/jx/zc_$TAG
mkdir $S || exit 1
mkdir -p $S/target/debug $S/appdata $S/localappdata $S/out
cp -r C:/cw/wt_jx/cartalith-native/godot-project $S/godot-project
cp $MO $S/godot-project/map_overlay.gd
cp C:/cw/target_jx/release/cartalith_godot.dll $S/target/debug/cartalith_godot.dll
cp -r C:/cw/jx/root_new/godot-project/.godot $S/godot-project/.godot
(cd C:/cw/jx/root_new/godot-project && find . -name '*.import' | grep -v "^./.godot" | tar -cf - -T - | tar -xf - -C $S/godot-project)
sed -i "s/^config\/name=.*/config\/name=\"jx_zc_$TAG\"/" $S/godot-project/project.godot
echo setup $TAG
