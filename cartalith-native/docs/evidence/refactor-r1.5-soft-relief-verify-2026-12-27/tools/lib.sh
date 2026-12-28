# lib.sh: env for windowed runs. go <wh|wb> <log> <godot args...>
R=/c/cw/embv_run; G=$HOME/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe
go() { n=$1; log=$2; shift 2; mkdir -p $R/appdata_$n
export APPDATA="C:\\cw\\embv_run\\appdata_$n" LOCALAPPDATA="C:\\cw\\embv_run\\appdata_$n" CARTALITH_CONFIG_PATH=C:/cw/embv_run/appdata_$n/cartalith.cfg RAYON_NUM_THREADS=3
until mkdir /c/cw/.win_lock 2>/dev/null; do sleep 3; done; echo "embv $$ $n" > /c/cw/.win_lock/owner_embv
( cd $R && $G --path C:/cw/embv_run/$n/godot-project "$@" > $R/$log 2>&1; echo "$log exit $?" )
rm -f /c/cw/.win_lock/owner_embv && rmdir /c/cw/.win_lock
grep -E "RESULT|^FAIL|ABORT|REFUSED|SHADER ERROR|SCRIPT ERROR|SETTLE" $R/$log | cut -c1-260; }
