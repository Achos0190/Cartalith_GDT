G=/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe; A='C:\cw\emb_run\appdata2'; export APPDATA="$A" LOCALAPPDATA="$A" CARTALITH_CONFIG_PATH=C:/cw/emb_run/appdata2/cartalith.cfg RAYON_NUM_THREADS=3
export EMB_ARM=$3; until mkdir /c/cw/.win_lock 2>/dev/null; do sleep 1; done; echo "emb $$" > /c/cw/.win_lock/owner_emb
$G --path C:/cw/emb_run/w/godot-project --resolution 1600x900 _view3d_light_probe.tscn -- --out C:/cw/emb_run/shots${4} --legs $1 --full > /c/cw/emb_run/$2 2>&1; echo "exit $?"
rm -f /c/cw/.win_lock/owner_emb && rmdir /c/cw/.win_lock
grep -E "^H:|RESULT|FAIL|SHADER ERROR|SCRIPT ERROR|SETTLE|^R:.*not burnt|^R: .*re-baked mean" /c/cw/emb_run/$2 | grep -v sweep | cut -c1-330
