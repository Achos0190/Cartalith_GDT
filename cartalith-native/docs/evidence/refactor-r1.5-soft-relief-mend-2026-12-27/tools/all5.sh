cd /c/cw/emb_run; . ./lib.sh; W=w/godot-project; cp snow4.dll w/target/debug/cartalith_godot.dll
O=C:/cw/emb_run
go q5_mut_dummy.log --version >/dev/null 2>&1
sed -i 's/_vcam.clamp_to_ground(_surface_bound, _drawn_ground)/_vcam.clamp_to_ground(_surface_bound)/' $W/shell/view3d.gd
echo "== mutant pivot"; go q5_m.log --resolution 1600x900 _view3d_quadtree_probe.tscn -- --legs d --out $O/shots_q3; cp /c/cw/emb/cartalith-native/godot-project/shell/view3d.gd $W/shell/
echo "== quad"; go q5_d.log --resolution 1600x900 _view3d_quadtree_probe.tscn -- --out $O/shots_q3
go q5_t.log --resolution 1700x1000 _view3d_quadtree_probe.tscn -- --force-touch --density 1.0 --out $O/shots_q3
go q5_p.log --resolution 1080x2340 _view3d_quadtree_probe.tscn -- --force-touch --out $O/shots_q3
echo "== terrain"; go q5_b.log --resolution 1600x900 _view3d_terrain_probe.tscn -- --out $O/shots_q3
echo "== light"; go l5_d.log --resolution 1600x900 _view3d_light_probe.tscn -- --full --out $O/shots_s
go l5_t.log --resolution 1700x1000 _view3d_light_probe.tscn -- --force-touch --density=1.0 --full --out $O/shots_t
go l5_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --full --out $O/shots_p
echo ALL5DONE
