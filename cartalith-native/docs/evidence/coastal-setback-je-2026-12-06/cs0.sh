#!/bin/bash
# cs0.sh: Ruling JE. `town_river_census::cs0_hazard_census` (#[ignore]d, dev profile, one thread) over the 2 048 dumps of
# three arms: `base` (main before JE), `on` and `pnmoff` (this build). Output in C:/cw/je/runs/cs0/.
cd C:/cw/wt_je/cartalith-native; export CARGO_TARGET_DIR=C:/cw/target_je; mkdir -p C:/cw/je/runs/cs0
for a in base on pnmoff; do
  R=C:/cw/je/runs/$a; P=C:/cw/owner_repro/seed532187_params.txt; [ -f $R/owner_params.txt ] && P=$R/owner_params.txt
  CS0_DUMP=$R/w483920_2048.jsonl cargo test -p cartalith-godot --lib -j 4 cs0_hazard_census -- --ignored --nocapture --test-threads=1 > C:/cw/je/runs/cs0/cs0_${a}_483920.txt 2>&1
  CS0_DUMP=$R/w532187_2048.jsonl CS0_PARAMS=$P cargo test -p cartalith-godot --lib -j 4 cs0_hazard_census -- --ignored --nocapture --test-threads=1 > C:/cw/je/runs/cs0/cs0_${a}_532187.txt 2>&1
done
echo DONE > C:/cw/je/runs/cs0/status.txt
