# run.sh <n> <script> <spec> <log>   headless, library dN, scratch APPDATA, 3 threads
P=C:/cw/gtv/lk$1; D=/c/cw/gtv/lk$1/target/debug/cartalith_godot.dll; cmp -s /c/cw/lkv/dll/d$1.dll $D || cp /c/cw/lkv/dll/d$1.dll $D
cp /c/cw/lkv/$2 /c/cw/gtv/lk$1/godot-project/; mkdir -p /c/cw/lkv/ad$1; export APPDATA=C:/cw/lkv/ad$1 LOCALAPPDATA=C:/cw/lkv/ad$1 CARTALITH_CONFIG_PATH=C:/cw/lkv/ad$1/c.cfg RAYON_NUM_THREADS=${TH:-3}
/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $P/godot-project --script res://$2 -- $3 > $4 2>&1; echo "lk$1 $2 exit $?"
