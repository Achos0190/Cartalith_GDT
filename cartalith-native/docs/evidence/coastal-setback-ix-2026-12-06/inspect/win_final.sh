#!/bin/bash
# win_final.sh: the windowed runs on the final build. The Inspect drive on a 2 048 x 1 311 world (seed 483920: records,
# a walked town and a landing) on desktop, tablet and phone with its mutant; then the landing drawing drive on the
# three forms with its mutant.
export SI_EXTRA="SI_GW=2048 SI_GH=1311 SI_MAX=80"
bash C:/cw/cs_tools/si_all.sh m3final
O=C:/cw/cs_runs/ld_final; mkdir -p $O
for form in desktop tablet phone; do
  CS_FORM=$form CS_SCRIPT=res://tools/landing_draw_drive.gd python -I C:/cw/cs_tools/run_frames.py C:/cw/cs_root $O 300 LD_OUT=$O > $O/$form.log 2>&1
  echo "$form ok $(grep -c 'ok  ' $O/$form.log) FAIL $(grep -c 'FAIL  ' $O/$form.log)" >> $O/status.txt
done
mkdir -p $O/mutant
CS_FORM=desktop CS_SCRIPT=res://tools/landing_draw_drive.gd python -I C:/cw/cs_tools/run_frames.py C:/cw/cs_root $O/mutant 300 LD_OUT=$O/mutant LD_MUTATE=1 > $O/mutant.log 2>&1
echo "mutant(desktop, kinds with no branch) ok $(grep -c 'ok  ' $O/mutant.log) FAIL $(grep -c 'FAIL  ' $O/mutant.log)" >> $O/status.txt
echo ALLDONE >> $O/status.txt
