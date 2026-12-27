#!/bin/sh
# What was left of batch.sh, regions first; then the two Godot-only mutants.
R1="r:101:384:288:3000 r:2024:512:384:2000 r:31337:384:288:800 r:4242:512:384:6000 r:555:384:288:1500"
R2="r:8675309:448:320:4000 r:12:384:288:300 r:99991:512:384:10000 r:271828:384:288:2500 r:161803:400:300:5000"
P3="p:271828:512:256:40075 p:161803:512:256:40075"
P1="p:101:512:256:40075 p:2024:512:256:40075 p:31337:512:256:40075 p:4242:512:256:40075"
d() { side=$1; shift; sh C:/cw/dlv/run3.sh $side dump.gd C:/cw/dlv/out/$side "$@" 2>&1 | grep -E "^dumped|lock busy"; }
d new $R1; d base $R1; echo R1 DONE
d new $R2; d base $R2; echo R2 DONE
for m in mE mD; do
  sh C:/cw/dlv/run3.sh $m edits.gd --check C:/cw/dlv/out/edits2 > C:/cw/dlv/check_$m.log 2>&1
  echo "== $m"; grep -E "FAIL|^edits " C:/cw/dlv/check_$m.log | cut -c1-300
done
echo MUT DONE
d new $P3; d base $P3; echo P3 DONE
d new $P1; echo P1 REDRAW DONE
echo ALL DONE
