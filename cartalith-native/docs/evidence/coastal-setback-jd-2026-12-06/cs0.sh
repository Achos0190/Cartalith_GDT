#!/bin/bash
# cs0.sh: Ruling JD. `town_river_census::cs0_hazard_census` (#[ignore]d, dev profile, one thread) over the 2 048 dumps of
# three arms: `ron` (Ruling JA's build, C:/cw/ja/runs/ron), `on` and `pnmoff` (this build). Prints B-FK1 and the JD
# reading ("JD B-FK1 ..."). Output in C:/cw/jd/runs/cs0/.
cd C:/cw/wt_jd/cartalith-native; export CARGO_TARGET_DIR=C:/cw/target_jd
for a in ron on pnmoff; do
  R=C:/cw/jd/runs/$a; P=C:/cw/owner_repro/seed532187_params.txt; [ -f $R/owner_params.txt ] && P=$R/owner_params.txt
  CS0_DUMP=$R/w483920_2048.jsonl cargo test -p cartalith-godot --lib -j 4 cs0_hazard_census -- --ignored --nocapture --test-threads=1 > C:/cw/jd/runs/cs0/cs0_${a}_483920.txt 2>&1
  CS0_DUMP=$R/w532187_2048.jsonl CS0_PARAMS=$P cargo test -p cartalith-godot --lib -j 4 cs0_hazard_census -- --ignored --nocapture --test-threads=1 > C:/cw/jd/runs/cs0/cs0_${a}_532187.txt 2>&1
done
