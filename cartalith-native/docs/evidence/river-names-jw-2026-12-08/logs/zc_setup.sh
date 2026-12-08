#!/bin/bash
# usage: zc_setup.sh <tag> <map_overlay.gd to use>   (a fresh scratch copy for _zoomcost_probe; the dir must not exist)
TAG=$1; MO=$2
G="C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
S=C:/cw/jw/zc_$TAG
mkdir $S || exit 1
mkdir -p $S/target/debug $S/appdata $S/localappdata $S/out
cp -r C:/cw/wt_jw/cartalith-native/godot-project $S/godot-project
cp $MO $S/godot-project/map_overlay.gd
cp C:/cw/target_jw/release/cartalith_godot.dll $S/target/debug/cartalith_godot.dll
cp -r C:/cw/jw/root_new/godot-project/.godot $S/godot-project/.godot
(cd C:/cw/jw/root_new/godot-project && find . -name '*.import' | grep -v "^./.godot" | tar -cf - -T - | tar -xf - -C $S/godot-project)
sed -i "s/^config\/name=.*/config\/name=\"jw_zc_$TAG\"/" $S/godot-project/project.godot
echo setup $TAG
