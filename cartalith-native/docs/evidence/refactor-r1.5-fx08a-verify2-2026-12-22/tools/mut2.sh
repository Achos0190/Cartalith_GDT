#!/bin/bash
# round-two mutants: KILLED if a unit test, the cases probe, the keep probe or its gate goes red. Control first.
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=5; V=C:/cw/fx08v
cp $V/mut.dll C:/cw/fx08_run/cartalith-native/target/debug/cartalith_godot.dll || exit 9
# control: every arm was green in the first run (see logs/mutants.txt). Unit tests first; the named cases, then the keep gate, only while it survives.
while read n cs; do
  export V08_MUT=$n; O=$V/m2; c=; p=0; g=
  cargo test -p cartalith-godot --lib -- regen_ project_bridge name_style civ_merge > $V/m2u.log 2>&1
  u=$(grep -E "^test .* \.\.\. FAILED" $V/m2u.log | sed 's/^test //;s/ \.\.\..*//' | tr '\n' ' '); how=unit
  if [ -z "$u" ]; then how=cases; bash $V/run.sh _regenkeep_cases_probe.gd --out $V/m2c --cases $cs > $V/m2c.log 2>&1; c=$(grep "FAIL:" $V/m2c.log | head -3 | cut -c1-110 | tr '\n' ';'); grep -q "regenkeep cases" $V/m2c.log || c="NORUN"; fi
  if [ -z "$u$c" ]; then how=keepgate; bash $V/keep.sh $O; REGEN_KEEP_OUT=$O cargo test -p cartalith-godot --test regen_keep_gate -- --ignored > $V/m2g.log 2>&1; p=$(grep -c "FAIL:" $O/probe.log); g=$(grep -E "^test .* \.\.\. FAILED" $V/m2g.log | sed 's/^test //;s/ \.\.\..*//' | tr '\n' ' '); fi
  s=KILLED; [ -z "$u$c$g" ] && [ "$p" = 0 ] && s=SURVIVED
  echo "$n $s by $how | $u$c$g"
done <<'M'
turns_new_marks_too centre
resupply_stays centre,journey
turn_forgets_counter centre
put_in_water put
put_forgets_origin put
removes_the_other_lane removals
removal_does_not_wait removals
clear_not_saved cleared
fields_not_saved coincide
failure_drops_data die
population_not_a_field coincide
M
echo MUTDONE
