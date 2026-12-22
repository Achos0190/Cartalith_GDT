#!/bin/bash
# The three arms of LC-31's pictures, headless, one after the other.
export APPDATA='C:\cw\lc31\appdata' LOCALAPPDATA='C:\cw\lc31\appdata' CARTALITH_CONFIG_PATH='C:/cw/lc31/appdata/cartalith.cfg' RAYON_NUM_THREADS=3
unset V_SNAP V_CAP V_NOBREACH
G=/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
for arm in ${1:-today c2 new}; do
  V_RULE=$arm $G --headless --path C:/cw/lc31/gp --script res://app_tiles.gd -- C:/cw/lc31/out $arm "near150_4242:4242:150:0:1776,912" "v400c:1999:400:0:1840,880" "v3200b:555:3200:1:1572,1061" "c800_12345:12345:800:0:80,112" > C:/cw/lc31/tiles_$arm.txt 2>&1
  echo "exit $? $arm" >> C:/cw/lc31/tiles_done.txt
done
