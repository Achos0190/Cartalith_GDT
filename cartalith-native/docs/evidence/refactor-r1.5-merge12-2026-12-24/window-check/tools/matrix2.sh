#!/bin/bash
cd /c/cw
for form in d1280x720 d1600x900 tablet phone; do
 case $form in
  d1280x720) PRE="--resolution 1280x720"; UA="";;
  d1600x900) PRE="--resolution 1600x900"; UA="";;
  tablet) PRE="--resolution 1280x800"; UA="--force-touch";;
  phone) PRE="--resolution 393x852"; UA="--force-touch";;
 esac
 for ui in 1.0 1.25 1.5; do
  for pal in dark light; do
   L=""; [ $pal = light ] && L="--light"
   N="m2_${form}_ui${ui}_${pal}"
   python -I c6b_chk/run.py $N 200 $PRE res://_wcheck_probe.tscn -- --wleg mine --ui $ui $L $UA --shots C:/cw/c6b_chk/shots/$N --tag $N
  done
 done
done
echo MATRIX_DONE
