#!/bin/sh
# A project copy to run the screen gate from (RR-2): `sh make_copy.sh <tree> <copy> <cargo target dir>`, after
# `cargo build -p cartalith-godot` in <tree>/cartalith-native. Tracked files, the main checkout's untracked *.import
# files, the project name the reference was recorded under, two imports, the library. <copy> is deleted first.
set -e
TREE="$1"; COPY="$2"; TGT="$3"
GODOT=C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
MAIN=C:/Users/Vincent/Cartalith_GDT/cartalith-native/godot-project
rm -rf "$COPY"; mkdir -p "$COPY/target/debug" "$COPY/impdata"
cp -r "$TREE/cartalith-native/godot-project" "$COPY/"
(cd "$MAIN" && find . -name '*.import' -not -path './.godot/*') | while read -r f; do
  if [ -e "$COPY/godot-project/${f%.import}" ] && [ ! -e "$COPY/godot-project/$f" ]; then cp "$MAIN/$f" "$COPY/godot-project/$f"; fi
done
sed -i 's/^config\/name=.*/config\/name="Cartalith gate"/' "$COPY/godot-project/project.godot"
cp "$TGT/debug/cartalith_godot.dll" "$COPY/target/debug/"
for n in 1 2; do APPDATA="$COPY/impdata" LOCALAPPDATA="$COPY/impdata" $GODOT --headless --path "$COPY/godot-project" --import > "$COPY/import$n.log" 2>&1; done
grep -c '^ERROR\|SCRIPT ERROR' "$COPY/import2.log" || true
