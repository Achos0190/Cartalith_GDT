#!/bin/bash
# measure.sh: Ruling IY item 2, the 600 m cap's interaction. cs0_probe dumps (headless: no window lock) of seed 483920
# and the owner's 532187 at 2048 x 1311 and 384 x 288: the switch off, variant A (any sea, no distance test) and
# variant B (any sea within the cap of the box centre). IZ_VARIANT / IZ_TRACE are measurement-only hooks in
# cartalith_civ::setback::setback_ctx, removed before the commit.
G="C:/Users/<user>/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
O=C:/cw/iz/runs
export APPDATA=C:/cw/iz/appdata LOCALAPPDATA=C:/cw/iz/appdata CARTALITH_CONFIG_PATH=C:/cw/iz/appdata/cfg.ini IZ_TRACE=1
cd C:/cw/iz/root/godot-project
run() { # tag seed gw gh params variant
  mkdir -p $O/$1
  env ${6:+IZ_VARIANT=$6} "$G" --headless --path . --script res://cs0_probe.gd -- --seed $2 --gw $3 --gh $4 ${5:+--params $5} --out $O/$1/w$2_$3.jsonl > $O/$1/probe_$2_$3.log 2>&1; echo "$1 $2 $3 $?" >> $O/status_$7.txt
}
OWN=C:/cw/owner_repro/seed532187_params.txt
if [ "$1" = s1 ]; then
run off 483920 2048 1311 $O/off.txt "" s1
run A 483920 2048 1311 "" A s1
run C 483920 2048 1311 "" C s1
run B 483920 2048 1311 "" "" s1
run off 483920 384 288 $O/off.txt "" s1
run B 483920 384 288 "" "" s1
else
run off 532187 2048 1311 $O/owner_off.txt "" s2
run A 532187 2048 1311 $OWN A s2
run C 532187 2048 1311 $OWN C s2
run B 532187 2048 1311 $OWN "" s2
run off 532187 384 288 $O/owner_off.txt "" s2
run B 532187 384 288 $OWN "" s2
fi
echo DONE >> $O/status_$1.txt
