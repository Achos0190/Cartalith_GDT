#!/bin/bash
# census_runs.sh: base (switch off via env absent) vs near (RBW_NEAR=1) on 483920 and owner 532187 at 384 and 2048
cd C:/cw/rbw
for arm in base near; do
  if [ $arm = near ]; then export RBW_NEAR=1; else unset RBW_NEAR; fi
  bash dump.sh $arm 532187 384 288 C:/cw/rbw/params/own.txt &
  bash dump.sh $arm 483920 384 288 &
  wait
  bash dump.sh $arm 532187 2048 1311 C:/cw/rbw/params/own.txt &
  bash dump.sh $arm 483920 2048 1311 &
  wait
done
echo ALLDONE
