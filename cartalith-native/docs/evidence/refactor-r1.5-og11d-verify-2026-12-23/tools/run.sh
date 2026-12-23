#!/bin/bash
# run.sh <out dir> <older dll> <this dll>: every leg of og11dv_probe.gd in two bare projects of its own, scratch settings, headless.
set -u; O=$1; H=$(cd $(dirname $0) && pwd)
for t in old:$2 new:$3; do P=$O/p_${t%%:*}; mkdir -p $P/.godot $O/appdata; cp ${t#*:} $P/cartalith_godot.dll; cp $H/og11dv_probe.gd $P/
printf 'config_version=5\n[application]\nconfig/name="og11dv"\n' > $P/project.godot; echo 'res://cartalith.gdextension' > $P/.godot/extension_list.cfg
printf '[configuration]\nentry_symbol = "gdext_rust_init"\ncompatibility_minimum = 4.2\n[libraries]\nwindows.debug.x86_64 = "res://cartalith_godot.dll"\n' > $P/cartalith.gdextension; done
export APPDATA="$(cygpath -w $O/appdata)" LOCALAPPDATA="$(cygpath -w $O/appdata)" CARTALITH_CONFIG_PATH=$O/appdata/c.cfg RAYON_NUM_THREADS=3
leg() { local b=$1; shift; echo "== $b $*"; /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $O/p_$b --script og11dv_probe.gd -- "$@" 2>&1 | grep -vE "^Godot|^$|^Initialize|cartalith-godot: (gen|proj)" | cut -c1-900; }
same() { for i in $3; do cmp -s $O/$1_$i.txt $O/$2_$i.txt && echo "same $1 $2 $i" || echo "DIFFER $1 $2 $i: $(diff $O/$1_$i.txt $O/$2_$i.txt | grep -c '^[<>]')"; done; }
leg old make $O A; leg old read $O old A; leg new read $O new A; same read_old_A read_new_A "1 2 3"
leg new read $O new2 Anew; same read_new_A read_new2_Anew "1 2 3"
leg new make $O B; leg new read $O new B; leg old read $O old B; leg new read $O back Bold; same read_new_B read_back_Bold "1 2 3"
leg new there $O new; leg old there $O old
leg new turn $O new; leg old turn $O old
leg old region $O old; leg new region $O new; same region_old region_new "1 2 3 4 5 6 7 8 9 10"; same regionre_old regionre_new "1 2 3 4 5 6 7 8 9 10"
