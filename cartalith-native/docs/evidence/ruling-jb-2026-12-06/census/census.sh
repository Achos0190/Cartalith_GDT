#!/bin/bash
# census.sh OUTDIR ARM: the town census on the usual worlds with urban_water_edges off (ARM=off) or app defaults (on).
O=$1; ARM=$2; mkdir -p $O; R=/c/cw/jb_runs/run.sh
if [ "$ARM" = off ]; then P="--params C:/cw/jb_runs/off_edges.txt"; PO="--params C:/cw/jb_runs/owner_off.txt"; else P=""; PO="--params C:/cw/jb_runs/owner_on.txt"; fi
$R $O/c384a.txt --seeds 483920,83744 --max-quartered 6 --rows $P &
$R $O/c384b.txt --seeds 912345,246371 --max-quartered 6 --rows $P &
$R $O/c2048.txt --seeds 483920 --gw 2048 --gh 1536 --max-quartered 2 --rows $P &
$R $O/cowner.txt --seeds 532187 --gw 2048 --gh 1311 $PO --cell 1478,1159 --cell-min-housed 90 --max-quartered 0 --rows &
$R $O/c1311.txt --seeds 912345,483920 --gw 2048 --gh 1311 --rows $P &
wait
echo ALLDONE > $O/done.txt
