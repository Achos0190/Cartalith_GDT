#!/bin/sh
# T3-0: the live exports of two builds, compared byte for byte. `sh live.sh <copy of the parent> <copy of the step> <out>`: each copy made by
# refactor-rr-2026-12-28/gui/make_copy.sh. Headless; scratch APPDATA and settings; the parent's own _exportoptions_probe.gd in both.
set -e
HERE=$(cd "$(dirname "$0")" && pwd); P="$1"; S="$2"; OUT="$3"
GODOT=C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
mkdir -p "$OUT"
cmp "$P/godot-project/_exportoptions_probe.gd" "$S/godot-project/_exportoptions_probe.gd"
for side in parent step; do
  [ $side = parent ] && C="$P" || C="$S"
  cp "$HERE/t30_live_probe.gd" "$C/godot-project/"
  printf '[gd_scene load_steps=2 format=3]\n\n[ext_resource type="Script" path="res://t30_live_probe.gd" id="1"]\n\n[node name="P" type="Node"]\nscript = ExtResource("1")\n' > "$C/godot-project/t30_live_probe.tscn"
  D="$OUT/$side"; rm -rf "$D"; mkdir -p "$D/appdata"
  for probe in _exportoptions_probe t30_live_probe; do
    APPDATA="$D/appdata" LOCALAPPDATA="$D/appdata" CARTALITH_CONFIG_PATH="$D/config.cfg" \
      "$GODOT" --headless --path "$C/godot-project" "$probe.tscn" > "$D/$probe.log" 2>&1 && echo "$side $probe: exit 0" || echo "$side $probe: exit $?"
  done
done
