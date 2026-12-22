#!/bin/bash
# third-round mutants: unit tests of the touched crate first, then the named cases or the damaged-save probe
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=5; V=C:/cw/fx08v
cp $V/mut.dll C:/cw/fx08_run/cartalith-native/target/debug/cartalith_godot.dll || exit 9
while read n crate cs; do
  export V08_MUT=$n; c=; f="regen_ project_bridge infra"; [ $crate = cartalith-engine ] && f=center; [ $crate = cartalith-io ] && f=
  cargo test -p $crate --lib -- $f > $V/m3u.log 2>&1
  u=$(grep -E "^test .* \.\.\. FAILED" $V/m3u.log | sed 's/^test //;s/ \.\.\..*//' | tr '\n' ' '); how=unit; grep -q "test result" $V/m3u.log || u=NORUN
  if [ -z "$u" ]; then how=probe
    if [ $cs = damaged ]; then bash $V/run.sh _damagedsave_probe.gd --out $V/dam > $V/m3c.log 2>&1; rm -f $V/dam/maps_saved.ctl; e="damaged saves"
    else bash $V/run.sh _regenkeep_cases_probe.gd --out $V/m3c --pack C:/cw/fx08/cartalith-native/crates/cartalith-assets/tests/fixtures/reference_pack.zip --cases $cs > $V/m3c.log 2>&1; e="regenkeep cases"; fi
    c=$(grep "FAIL:" $V/m3c.log | head -2 | cut -c1-140 | tr '\n' ';'); grep -q "$e" $V/m3c.log || c="$c did not finish"; fi
  s=KILLED; [ -z "$u$c" ] && s=SURVIVED; [ $n = control ] && [ $s = SURVIVED ] && s=green
  echo "$n $s by $how | $u$c"
done <<'M'
control cartalith-godot together
year_changes_not_turned cartalith-godot turnfaction,together,centre
conflict_anchor_stays cartalith-godot together,flags,centre
border_draft_stays cartalith-godot together,turnfaction,centre
lake_change_not_told cartalith-godot together,centre
measurement_stays cartalith-godot together
held_borders_not_saved cartalith-godot together,turnfaction,turnremoved,centre
rain_not_repaired cartalith-io damaged
empty_grid_not_skipped cartalith-engine bare
landmasses_not_followed cartalith-godot regions
M
echo MUTDONE
