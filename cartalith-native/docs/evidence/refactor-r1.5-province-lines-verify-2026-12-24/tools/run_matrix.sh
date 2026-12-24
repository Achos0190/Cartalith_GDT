R=C:/cw/t8v/proj; A=C:/cw/t8v/ad_$1; rm -rf $A; mkdir -p $A/a $A/l
cp C:/cw/t8v/v_matrix.gd $R/godot-project/v_matrix.gd
printf '[gd_scene load_steps=2 format=3]\n[ext_resource type="Script" path="res://v_matrix.gd" id="1"]\n[node name="P" type="Node"]\nscript = ExtResource("1")\n' > $R/godot-project/v_matrix.tscn
APPDATA=$A/a LOCALAPPDATA=$A/l CARTALITH_CONFIG_PATH=$A/s.cfg C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path $R/godot-project res://v_matrix.tscn -- --fx "$2" > C:/cw/t8v/matrix_$1.txt 2>&1
echo "exit $?"; grep "^VM\|SCRIPT ERROR\|Parse Error\|panicked" C:/cw/t8v/matrix_$1.txt | cut -c1-1800
