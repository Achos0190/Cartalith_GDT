# runx.sh <copy> <dll n> <script> <arg> <log>
cp /c/cw/lkv/dll/d$2.dll /c/cw/gtv/lk$1/target/debug/cartalith_godot.dll || exit 9; cp /c/cw/lkv/$3 /c/cw/gtv/lk$1/godot-project/; mkdir -p /c/cw/lkv/ad$1; export APPDATA=C:/cw/lkv/ad$1 LOCALAPPDATA=C:/cw/lkv/ad$1 CARTALITH_CONFIG_PATH=C:/cw/lkv/ad$1/c.cfg RAYON_NUM_THREADS=${TH:-3}
/c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/gtv/lk$1/godot-project --script res://$3 -- $4 > $5 2>&1; echo "copy $1 d$2 $3 exit $?"
