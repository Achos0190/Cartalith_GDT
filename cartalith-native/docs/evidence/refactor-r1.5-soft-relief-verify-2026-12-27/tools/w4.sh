cd /c/cw/embv_run; . ./lib.sh; O=C:/cw/embv_run/out/shots; mkdir -p out/shots/{brd,brp,m1d,m1p,m2d}
go wb br_d.log --resolution 1600x900 _view3d_light_probe.tscn -- --legs r --out $O/brd; grep -h "^VG" br_d.log
go wb br_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --legs rl --out $O/brp; grep -h "^VG\|L: satellite_relief .*over" br_p.log
S=wh/godot-project/shell/view3d_quadtree.gdshader; cp $S orig.gdshader
sed -i 's/^uniform float relight_k = 1.0;/uniform float relight_k = 0.7;/' $S; grep -c "relight_k = 0.7;" $S
go wh m1_d.log --resolution 1600x900 _view3d_light_probe.tscn -- --legs r --out $O/m1d
go wh m1_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --legs rl --out $O/m1p; grep -h "L: satellite_relief" m1_p.log
cp orig.gdshader $S; cmp $S /c/cw/emb/cartalith-native/godot-project/shell/view3d_quadtree.gdshader && echo RESTORED
