#!/bin/bash
# usage: setup.sh <tag> <godot-project src> <dll>
TAG=$1; SRC=$2; DLL=$3
S=C:/cw/zr/s_$TAG
rm -rf $S; mkdir -p $S/target/debug $S/appdata $S/out
cp -r $SRC $S/godot-project
cp $DLL $S/target/debug/cartalith_godot.dll
(cd C:/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project && find . \( -name '*.import' -o -name '*.uid' \) | grep -v "^./.godot" | tar -cf - -T - | tar -xf - -C $S/godot-project)
cp -rn C:/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project/.godot $S/godot-project/ 2>/dev/null
sed -i "s/^config\/name=.*/config\/name=\"zrscratch_$TAG\"/" $S/godot-project/project.godot
