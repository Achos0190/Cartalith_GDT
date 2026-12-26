# setup.sh NAME SRC_REPO DLL : a scratch project copy with its own name, the dll beside it, imported once
set -e
R=/c/cw/t8_pl/$1; mkdir -p $R/target/debug $R/appdata $R/localappdata
python -I - "$2/cartalith-native/godot-project" "C:/cw/t8_pl/$1/godot-project" <<'P'
import sys,shutil,pathlib
s,d=sys.argv[1:]
shutil.copytree(s,d,ignore=shutil.ignore_patterns("_*",".godot","*.uid","*.apk"),dirs_exist_ok=True)
g=pathlib.Path(d)/"project.godot"; t=g.read_text(encoding="utf-8")
g.write_text(t.replace('config/name="Cartalith Terrain Generator"','config/name="cartalith_pl_scratch"'),encoding="utf-8")
P
cp "$3" $R/target/debug/cartalith_godot.dll
cp /c/cw/t8_pl/_pl_probe.gd $R/godot-project/
printf '[gd_scene load_steps=2 format=3]\n[ext_resource type="Script" path="res://_pl_probe.gd" id="1"]\n[node name="P" type="Node"]\nscript = ExtResource("1")\n' > $R/godot-project/_pl_probe.tscn
APPDATA=C:/cw/t8_pl/$1/appdata LOCALAPPDATA=C:/cw/t8_pl/$1/localappdata CARTALITH_CONFIG_PATH=C:/cw/t8_pl/$1/appdata/s.cfg C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/t8_pl/$1/godot-project --import > $R/import.log 2>&1
tail -2 $R/import.log
