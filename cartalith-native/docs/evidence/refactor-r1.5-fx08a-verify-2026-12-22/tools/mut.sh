#!/bin/bash
# one line per mutant: KILLED if a unit test, the lane's probe or its keep gate goes red. Control first.
cd C:/cw/fx08/cartalith-native; export CARGO_TARGET_DIR=C:/cw/fx08-target CARGO_BUILD_JOBS=5; V=C:/cw/fx08v; F=C:/cw/fx08/cartalith-native/crates
cp C:/cw/fx08-target/debug/cartalith_godot.dll C:/cw/fx08_run/cartalith-native/target/debug/cartalith_godot.dll || exit 9
for n in control swap_two_ids report_drops_ground report_drops_conflicts report_drops_towns report_drops_drowned report_drops_places no_wrap region_id_collides load_forgets_ids stands_in_water populate_drops_conflicts seat_not_moved lane_population lane_icons lane_vault_links lane_parked lane_deleted_places; do
  export V08_MUT=$n; O=$V/mut_$n; rm -rf $O $V/mutvault; mkdir -p $O $V/mutvault
  cargo test -p cartalith-godot --lib -- regen_keep project_bridge legacy conflict > $O/unit.log 2>&1
  bash $V/run.sh _regenkeep_probe.gd --out $O --vault $V/mutvault --pack $F/cartalith-assets/tests/fixtures/reference_pack.zip --old $F/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl --presub $F/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip --legacy $F/cartalith-io/tests/fixtures/legacy_records_seed24601.zip > $O/probe.log 2>&1
  REGEN_KEEP_OUT=$O cargo test -p cartalith-godot --test regen_keep_gate -- --ignored > $O/gate.log 2>&1
  u=$(grep "^test .*FAILED" $O/unit.log | sed 's/^test //;s/ \.\.\..*//' | tr '\n' ' '); p=$(grep -c "FAIL:" $O/probe.log); g=$(grep "^test .*FAILED" $O/gate.log | sed 's/^test //;s/ \.\.\..*//' | tr '\n' ' ')
  ur=$(grep "test result" $O/unit.log | head -1 | cut -c1-60); gr=$(grep "test result" $O/gate.log | cut -c1-60)
  if [ -z "$u$g" ] && [ "$p" = 0 ]; then s=SURVIVED; else s=KILLED; fi
  [ -z "$ur" ] || [ -z "$gr" ] && s=NORUN
  echo "$n $s | unit: $u| probe fails: $p | gate: $g| $ur | $gr"
  rm -f $O/*.ctl
done
echo MUTDONE
