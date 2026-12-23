cd C:/cw/s3v_scr; export PYTHONIOENCODING=utf-8
for p in C:/cw/s3v_run/cartalith-native/godot-project C:/cw/shf_run/fix/godot-project; do python mkfh.py $p > /dev/null; done
export S3V_AGAIN=1; python fh.py base ag; python fh.py fix ag; unset S3V_AGAIN
python inert.py fix i_overlay2 map_overlay.gd both; python inert.py fix i_overlay_c map_overlay.gd comment; python inert.py fix i_overlay_v map_overlay.gd var
python inert.py base i_shell_f shell/dcc_shell.gd func
echo AGDONE
