#!/bin/bash
# prb.sh TAG SCENE RES -- probe args...
T=$1; S=$2; R=$3; shift 4
P=C:/cw/exitc_pl/own; A=$P/ad_$T; O=C:/cw/exitc_out/prb; rm -rf $A; mkdir -p $A/a $A/l $O
APPDATA=$A/a LOCALAPPDATA=$A/l CARTALITH_CONFIG_PATH=$A/s.cfg LR_TIMEOUT=600 python -I C:/cw/exitc_out/lockrun.py "C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe" --path $P/godot-project res://$S.tscn --resolution $R -- "$@" > $O/$T.log 2>&1
echo "$T exit $?" >> $O/$T.log
