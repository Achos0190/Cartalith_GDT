# headless script/scene: hl.sh <tag> <script-or-tscn> [args]   log in C:/cw/s3v_scr/hl_<tag>/run.log
S=C:/cw/s3v_scr/hl_$1; rm -rf $S; mkdir -p $S/appdata $S/out/vault; P=$2; shift 2
export RAYON_NUM_THREADS=3 APPDATA=$S/appdata LOCALAPPDATA=$S/appdata TEMP=$S/appdata TMP=$S/appdata CARTALITH_CONFIG_PATH=$S/appdata/cfg
case $P in *.gd) P="--script $P";; esac
A=(); for x in "$@"; do A+=("${x//@S/$S}"); done
C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/s3v_run/cartalith-native/godot-project $P -- "${A[@]}" 2>&1 | tr -d '\r' > $S/run.log
