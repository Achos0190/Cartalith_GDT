#!/bin/bash
T=C:/cw/pile/cartalith-native/docs/evidence/refactor-r1.5-volcano-golive-verify-2026-12-28/tools; O=C:/cw/glv_run/app/out; F=C:/cw/pile/cartalith-native/crates
A="$(ls C:/cw/glv_run/app/out/*.made.ctl) $F/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip $F/cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip $F/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl"
case $1 in
 base) $T/gd.sh C:/cw/glv_run/bin_base/cartalith_godot.dll old_v.gd open $O base $A > C:/cw/glv_run/open_base.txt; ;;
 head) $T/gd.sh C:/cw/glv_run/bin_head/cartalith_godot.dll old_v.gd open $O head $A > C:/cw/glv_run/open_head.txt ;;
 nostyle) $T/gd.sh C:/cw/glv_run/bin_nostyle/cartalith_godot.dll old_v.gd openoff $O nolava $A > C:/cw/glv_run/open_nolava.txt ;;
 redo) $T/gd.sh C:/cw/glv_run/bin_head/cartalith_godot.dll old_v.gd recompute $O head $A > C:/cw/glv_run/recompute.txt; $T/gd.sh C:/cw/glv_run/bin_head/cartalith_godot.dll old_v.gd again $O head $A > C:/cw/glv_run/again.txt
   $T/gd.sh C:/cw/glv_run/bin_head/cartalith_godot.dll old_v.gd make $O new 62041:400:0:volcanic:1024 62205:1500:0:volcanic:1024 61074:800:0:classic:1024 61259:300:0:classic:1024 63000:500:0:archipelago:1024 63043:800:0:rift:1024 63086:1400:0:earth:1024 64000:40075:1:volcanic:1024 > C:/cw/glv_run/make_new.txt ;;
esac
