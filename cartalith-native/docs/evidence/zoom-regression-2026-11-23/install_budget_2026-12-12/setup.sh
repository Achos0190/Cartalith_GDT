#!/bin/bash
# usage: setup.sh <arm> ; scratch copy of the worktree's godot project with that arm's viewport_host.gd and the release DLL
A=$1; S=/c/cw/zl/s_$A; W=/c/cw/wt_lodinst/cartalith-native/godot-project
rm -rf $S; mkdir -p $S/target/debug $S/appdata/local $S/appdata/cfg $S/out
cp -r $W $S/godot-project
cp /c/cw/zl/vh_$A.gd $S/godot-project/shell/viewport_host.gd
cp /c/cw/lodinst_target/release/cartalith_godot.dll $S/target/debug/cartalith_godot.dll
(cd /c/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project && find . \( -name '*.import' -o -name '*.uid' \) | grep -v "^./.godot" | tar -cf - -T - | tar -xf - -C $S/godot-project)
cp -rn /c/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project/.godot $S/godot-project/ 2>/dev/null
sed -i "s/^config\/name=.*/config\/name=\"zlscratch_$A\"/" $S/godot-project/project.godot
