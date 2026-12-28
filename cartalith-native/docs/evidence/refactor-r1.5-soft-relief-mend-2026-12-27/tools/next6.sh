cd /c/cw/emb_run; . ./lib.sh; W=w/godot-project; O=C:/cw/emb_run; S=$W/shell/view3d_quadtree.gdshader; SRC=/c/cw/emb/cartalith-native/godot-project
echo "== edge mutant"; python - <<'P'
p='C:/cw/emb_run/w/godot-project/shell/view3d_quadtree.gdshader'; s=open(p,encoding='utf-8',newline='').read()
for a,b in (('vec2(-hgt_pad)','vec2(0.0)'),('lim + hgt_pad)','lim)'),(' * 2.0 * r / max(p1.x - p0.x, 1e-6)',''),(' * 2.0 * r / max(p1.y - p0.y, 1e-6)','')): print(a, s.count(a)); s=s.replace(a,b)
open(p,'w',encoding='utf-8',newline='').write(s)
P
go s6_d.log --resolution 1600x900 _view3d_light_probe.tscn -- --legs s --out $O/shots_s
go s6_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --legs s --out $O/shots_p
cp $SRC/shell/view3d_quadtree.gdshader $S
echo "== terrain with the old camera"; (cd /c/cw/emb && git show HEAD:cartalith-native/godot-project/shell/view3d.gd > $O/$W/shell/view3d.gd && git show HEAD:cartalith-native/godot-project/shell/view3d_camera.gd > $O/$W/shell/view3d_camera.gd)
go q6_b.log --resolution 1600x900 _view3d_terrain_probe.tscn -- --out $O/shots_q3
cp $SRC/shell/view3d.gd $SRC/shell/view3d_camera.gd $W/shell/; echo NEXT6
