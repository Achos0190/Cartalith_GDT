cd /c/cw/embv_run; . ./lib.sh; mkdir -p out/shots/nr
go wh nr_d.log --resolution 1600x900 _view3d_light_probe.tscn -- --legs r --out C:/cw/embv_run/out/shots/nr
cp orig_light.gd wh/godot-project/_view3d_light_probe.gd; cmp wh/godot-project/_view3d_light_probe.gd /c/cw/emb/cartalith-native/godot-project/_view3d_light_probe.gd && echo RESTORED
grep -E "^FAIL|RESULT|as close|halves" nr_d.log | cut -c1-230
