cd C:/cw/s3v_scr; export PYTHONIOENCODING=utf-8
until grep -q MUT5DONE mut5.txt 2>/dev/null; do sleep 3; done
cp _s3v_sf.gd C:/cw/shf_run/fix/godot-project/; python sf.py fix ink inkbare; echo SF4DONE
