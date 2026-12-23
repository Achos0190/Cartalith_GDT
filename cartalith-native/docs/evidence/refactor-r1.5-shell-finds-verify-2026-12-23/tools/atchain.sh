cd C:/cw/s3v_scr; export PYTHONIOENCODING=utf-8
until grep -q AGDONE agchain.txt && grep -q SFDONE sfchain.txt; do sleep 3; done
for p in C:/cw/s3v_run/cartalith-native/godot-project C:/cw/shf_run/fix/godot-project; do python mkfh.py $p > /dev/null; done
python fh.py base at; python fh.py fix at; python inert.py fix at_inert map_overlay.gd both
echo ATDONE
