cd /c/cw/t8; S=/c/cw/gtv/m7; mkdir -p $S/target/debug; cp C:/cw/t8-target/debug/cartalith_godot.dll $S/target/debug/
git archive HEAD cartalith-native/godot-project cartalith-native/crates | tar -x -C $S --strip-components=1
T=cartalith-native/docs/evidence; cp $T/refactor-r1.5-shell-merge-2026-12-23/tools/_shellmerge* $T/refactor-r1.5-fx08c-verify-2026-12-23/tools/_waitverify_probe.* /c/cw/m7/_m7* $S/godot-project/
mkdir -p /c/cw/gtv/ad_m7
for i in 1 2; do APPDATA=C:/cw/gtv/ad_m7 LOCALAPPDATA=C:/cw/gtv/ad_m7 /c/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe --headless --path C:/cw/gtv/m7/godot-project --import > /c/cw/m7/import$i.txt 2>&1; done
grep -c "Parse Error\|SCRIPT ERROR" /c/cw/m7/import2.txt; echo COPYDONE
