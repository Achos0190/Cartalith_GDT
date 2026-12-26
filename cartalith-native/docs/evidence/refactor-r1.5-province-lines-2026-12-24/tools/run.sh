# run.sh PROJ TAG STEPS : headless, fresh settings
R=C:/cw/t8_pl/$1; O=C:/cw/t8_pl/out/$2; A=$R/ad_$2; rm -rf $A; mkdir -p $O $A/a $A/l
cp /c/cw/t8_pl/_pl_probe.gd /c/cw/t8_pl/$1/godot-project/
APPDATA=$A/a LOCALAPPDATA=$A/l CARTALITH_CONFIG_PATH=$A/s.cfg C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe ${PLWIN:---headless} --path $R/godot-project res://_pl_probe.tscn -- --steps "$3" --out $O > $O/log.txt 2>&1
echo "exit $?"; grep "^PL\|SCRIPT ERROR\|Parse Error\|panicked" $O/log.txt
