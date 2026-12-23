# head.sh <copy> <scene> : a headless probe on three forms
cd C:/cw/ssm_run; G="C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe"; export RAYON_NUM_THREADS=3
for v in "1600x900" "1280x800 --force-touch" "1080x2340 --force-touch --density 2.8125"; do X=C:/cw/ssm_run/ap/$1_${v%% *}; rm -rf $X; mkdir -p $X; echo "== $1 $v"; APPDATA=$X LOCALAPPDATA=$X CARTALITH_CONFIG_PATH=$X/c.cfg "$G" --headless --path $1/godot-project res://$2.tscn -- --vp $v > $X/log.txt 2>&1; echo "exit $?"; grep -E "^SEARCHSET|^RESULT|SCRIPT ERROR|Parse Error" $X/log.txt; done
