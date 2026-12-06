#!/bin/bash
# setup.sh [TARGET_DIR]: refresh C:/cw/jb_root from the worktree, keep the owner's .import and .godot, copy the DLL.
set -e
R=C:/cw/jb_root; T=${1:-C:/cw/target_jb}
mkdir -p $R/godot-project $R/target/debug
cp -r /c/cw/wt_jb/cartalith-native/godot-project/. $R/godot-project/
SRC=/c/Users/<user>/Cartalith_GDT/cartalith-native/godot-project
if [ ! -d $R/godot-project/.godot ]; then cp -r $SRC/.godot $R/godot-project/.godot; fi
(cd $SRC && find . -name "*.import" -not -path "./.godot/*" | while read f; do mkdir -p "$R/godot-project/$(dirname "$f")"; cp -n "$f" "$R/godot-project/$f" 2>/dev/null || true; done)
sed -i 's/^config\/name=.*/config\/name="CartalithJbScratch"/' $R/godot-project/project.godot
cp $T/debug/cartalith_godot.dll $R/target/debug/cartalith_godot.dll
echo setup ok
