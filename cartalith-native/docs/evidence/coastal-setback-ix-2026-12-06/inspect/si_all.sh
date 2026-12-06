#!/bin/bash
# si_all.sh TAG: tools/setback_inspect_drive.gd on desktop, tablet and phone, then its mutant on desktop
# (`_build_setback_rows(sec, l)` in the scratch copy's right_dock.gd replaced by `pass`: the drive must FAIL).
T=$1; O=C:/cw/cs_runs/si_$T; mkdir -p $O
for form in desktop tablet phone; do
  mkdir -p $O/$form
  CS_FORM=$form CS_SCRIPT=res://tools/setback_inspect_drive.gd python -I C:/cw/cs_tools/run_frames.py C:/cw/cs_root $O/$form 2400 SI_OUT=$O/$form ${SI_EXTRA} > $O/$form.log 2>&1
  echo "$form exit $? ok $(grep -c 'ok  ' $O/$form.log) FAIL $(grep -c '^FAIL\|FAIL  ' $O/$form.log)" >> $O/status.txt
done
python -I - <<'PY'
import hashlib
p='C:/cw/cs_root/godot-project/shell/right_dock.gd'
raw=open(p,'rb').read(); old=b"\t_build_setback_rows(sec, l)"
assert raw.count(old)==1
open(p+'.orig','wb').write(raw); open(p,'wb').write(raw.replace(old,b"\tpass"))
PY
mkdir -p $O/mutant
CS_FORM=desktop CS_SCRIPT=res://tools/setback_inspect_drive.gd python -I C:/cw/cs_tools/run_frames.py C:/cw/cs_root $O/mutant 2400 SI_OUT=$O/mutant ${SI_EXTRA} > $O/mutant.log 2>&1
echo "mutant(desktop, rows not built) exit $? ok $(grep -c 'ok  ' $O/mutant.log) FAIL $(grep -c 'FAIL  ' $O/mutant.log)" >> $O/status.txt
python -I - <<'PY'
import os
p='C:/cw/cs_root/godot-project/shell/right_dock.gd'
open(p,'wb').write(open(p+'.orig','rb').read()); os.remove(p+'.orig')
PY
echo ALLDONE >> $O/status.txt
