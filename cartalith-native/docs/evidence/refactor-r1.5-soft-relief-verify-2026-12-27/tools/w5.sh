cd /c/cw/embv_run; . ./lib.sh; O=C:/cw/embv_run/out/shots; mkdir -p out/shots/{bf,bfp,m2p}
go wb bf_d.log --resolution 1600x900 _view3d_light_probe.tscn -- --full --legs r --out $O/bf; grep -h "^VG" bf_d.log
go wb bf_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --full --legs rl --out $O/bfp; grep -h "^VG\|L: satellite_relief .*over" bf_p.log
S=wh/godot-project/shell/view3d_quadtree.gdshader; cp $S orig.gdshader
sed -i 's/^uniform float relight_k = 1.0;/uniform float relight_k = 0.6;/' $S; grep -c "relight_k = 0.6;" $S
go wh m2_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --full --legs l --out $O/m2p; grep -h "L: satellite_relief.*over\|L: satellite_relief the" m2_p.log
cp orig.gdshader $S; cmp $S /c/cw/emb/cartalith-native/godot-project/shell/view3d_quadtree.gdshader && echo RESTORED
