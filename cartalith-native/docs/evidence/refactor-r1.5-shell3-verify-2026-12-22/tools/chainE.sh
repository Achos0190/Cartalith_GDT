cd C:/cw/s3v_scr; O=E.txt; : > $O; R=C:/cw/s3v_run/cartalith-native; W=C:/cw/fx08/cartalith-native
until grep -q ALLDONE gates/done.txt; do sleep 3; done
r() { python win.py $1 _s3v_exo phone 600 >> $O; grep -aE "FAIL|RESULT|S3V" w_$1/run.log | cut -c1-200 >> $O; }
export S3V_WAIT=; for i in 1 2 3; do r exo_z$i; done; export S3V_WAIT=1; for i in 1 2 3 4 5 6 7 8; do r exo_w$i; done; unset S3V_WAIT
for f in desktop phone tablet; do RAYON_NUM_THREADS=3 python -I $W/tools/run_probe.py newworld_sync $f --tag s3v --proj $R/godot-project --out-root C:/cw/s3v_scr/gui --scratch C:/cw/s3v_scr/gui_app --timeout 1200 >> $O 2>&1; done
echo CHAINE >> $O
