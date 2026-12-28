cd /c/cw/emb_run; S=/c/cw/emb/cartalith-native/godot-project; W=w/godot-project; mkdir -p shots_pb
python -I - <<'P'
s=open('C:/cw/emb/cartalith-native/godot-project/_view3d_light_probe.gd',encoding='utf-8',newline='').read().replace('\r\n','\n')
a='		if _run("c"):\n'; assert s.count(a)==1
s=s.replace(a,'''		if OS.get_environment("EMB_ARM") == "earlier":
			var wgx: Object = app.bridge.get("world_gen")
			wgx.set_appearance({"zoom_detail_hold": 0.0, "tile_meso_match": 0.0, "exag": 3.4})
			app.viewport.refresh()
			v.world_changed()
			await _settle()
'''+a)
open('C:/cw/emb_run/scr/probe_arm.gd','w',encoding='utf-8',newline='').write(s)
P
sed 's/^go .*//; s/^cp .*//' forms.sh > lib.sh; . ./lib.sh
cp scr/probe_arm.gd $W/_view3d_light_probe.gd; cp orig.gdshader $W/shell/view3d_quadtree.gdshader
for arm in earlier off; do export EMB_ARM=$arm; go pb_$arm.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --full --legs rsl --out C:/cw/emb_run/shots_pb >/dev/null; done; export EMB_ARM=
cp $S/shell/view3d_quadtree.gdshader $W/shell/; cp $S/_view3d_light_probe.gd $W/
for a in earlier off; do echo "== $a"; grep -aE "RESULT|FAIL|as close|^L: .* over|S: the one" pb_$a.log | cut -c1-230; done; echo "== new"; grep -aE "as close|^L: .* over|S: the one" full_p.log | cut -c1-230
