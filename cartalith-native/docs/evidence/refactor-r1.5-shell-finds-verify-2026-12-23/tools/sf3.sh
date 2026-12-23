cd C:/cw/s3v_scr; export PYTHONIOENCODING=utf-8
until grep -q SF2DONE sf2.txt; do sleep 3; done
cp _s3v_sf.gd C:/cw/shf_run/fix/godot-project/; python sf.py fix ways3 ways; echo SF3DONE
until grep -q JDONE jchain.txt; do sleep 3; done
python mut5.py mut5.txt
