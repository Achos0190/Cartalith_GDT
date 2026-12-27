#!/bin/sh
# dateline_probe.gd: the build before makes a project, this build opens it. Headless, scratch settings; no window, so no
# window lock.
# usage: sh run_probe.sh <root holding godot-project/ and target/debug/> <older dll> <this dll> <out dir>
set -e
export APPDATA="$1/appdata" LOCALAPPDATA="$1/appdata" CARTALITH_CONFIG_PATH="$1/appdata/config.toml"
mkdir -p "$APPDATA" "$4" "$1/target/debug"
cp "$(dirname "$0")/dateline_probe.gd" "$1/godot-project/"
G="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"
for leg in "make $2" "check $3"; do
  cp "${leg#* }" "$1/target/debug/cartalith_godot.dll"
  "$G" --headless --path "$1/godot-project" --script dateline_probe.gd -- "--${leg%% *}" "$4" > "$4/${leg%% *}.log" 2>&1 || echo "leg ${leg%% *} failed"
done
grep -E 'OK|FAIL|PASS|SCRIPT ERROR|seed|landmass label' "$4/make.log" "$4/check.log"
