cd C:/cw/s3v_scr; R=C:/cw/s3v_run/cartalith-native; W=C:/cw/fx08/cartalith-native; O=A.txt; : > $O; export RAYON_NUM_THREADS=3
q() { grep -aE "$2" w_$1/run.log | cut -c1-300 >> $O; }
for f in desktop phone_small tablet; do bash winlegs.sh $f longlist,existwait,colours,selection >> $O 2>&1; mv w__s3v_probe_$f w_mine2_$f; done
bash winlegs.sh desktop routes,failmany,heldsave,assist,older >> $O 2>&1
for f in desktop tablet phone_small; do bash winlegs.sh $f same,ask,waiting,fail,center,other,old _regenflow_probe >> $O 2>&1; done
for f in desktop tablet phone; do for p in _existonly_probe _factioncolour_probe; do python win.py ${p}_$f $p $f 900 >> $O; q ${p}_$f "FAIL|RESULT|ABORT|SCRIPT ERROR"; done; done
python win.py lakes _forcedlakes_probe none 600 --out @S/out >> $O; q lakes "FAIL|----|SCRIPT ERROR"
python win.py legacy _legacyimport_probe none 600 >> $O; q legacy "FAIL|----|SCRIPT ERROR|route_ends"
python win.py stale _v08_probe.gd none 600 @S/out all,stale,baked,styles >> $O; grep -aE "===|notes found|pixels|same key|saved between|rename all|baked|BAD|SCRIPT ERROR|after reopen" w_stale/run.log | cut -c1-420 >> $O
echo CHAINA >> $O
