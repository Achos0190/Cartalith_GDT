#!/bin/bash
# Refresh the scratch project from the worktree, keep owner .import and .godot, copy the DLL.
set -e
R=C:/cw/census_root
mkdir -p $R/godot-project $R/target/debug
cp -r /c/cw/wt_census/cartalith-native/godot-project/. $R/godot-project/
SRC=/c/Users/<user>/Cartalith_GDT/cartalith-native/godot-project
if [ ! -d $R/godot-project/.godot ]; then cp -r $SRC/.godot $R/godot-project/.godot; fi
(cd $SRC && find . -name "*.import" -not -path "./.godot/*" | while read f; do mkdir -p "$R/godot-project/$(dirname "$f")"; cp -n "$f" "$R/godot-project/$f" 2>/dev/null || true; done)
sed -i 's/^config\/name=.*/config\/name="CartalithCensusScratch"/' $R/godot-project/project.godot
cp C:/cw/target_census/debug/cartalith_godot.dll $R/target/debug/cartalith_godot.dll
echo setup ok
