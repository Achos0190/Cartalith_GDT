cd C:/cw/s3v_scr; export PYTHONIOENCODING=utf-8
until grep -q SF2DONE sf2.txt; do sleep 3; done
S3V_PROJ=C:/cw/s3v_j/cartalith-native/godot-project python fh.py base jshort
S3V_PROJ=C:/cw/s3v_run_with_a_much_longer_folder_name/cartalith-native/godot-project python fh.py base jlong
S3V_PROJ=C:/cw/s3v_j/cartalith-native/godot-project python inert.py base jshort_inert shell/dcc_shell.gd both
echo JDONE
