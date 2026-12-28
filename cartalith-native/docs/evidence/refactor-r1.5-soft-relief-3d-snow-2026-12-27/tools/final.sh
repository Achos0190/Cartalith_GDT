. /c/cw/emb_run/lib.sh >/dev/null; S=/c/cw/emb/cartalith-native/godot-project; W=w/godot-project
cp $S/shell/view3d_quadtree.* $W/shell/; cp $S/_view3d_light_probe.gd $S/_view3d_quadtree_probe.gd $W/; rm -rf shots_f shots_t shots_p; mkdir -p shots_f shots_t shots_p
P="--resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --full --out C:/cw/emb_run/shots_p"; D="--resolution 1600x900 _view3d_light_probe.tscn -- --full --out C:/cw/emb_run/shots_f"
go full_d.log $D; go full_t.log --resolution 1700x1000 _view3d_light_probe.tscn -- --force-touch --density=1.0 --full --out C:/cw/emb_run/shots_t; go full_p.log $P
go fd_nomirror.log $D --legs rl --mutate nomirror; go fd_noshoulder.log $D --legs n --mutate noshoulder; go fd_nodiv.log $D --legs b --mutate nodiv; go fp_nomirror.log $P --legs rl --mutate nomirror
Q="--resolution 1600x900 _view3d_quadtree_probe.tscn -- --out C:/cw/emb_run/shots_q3"
go quad_new.log $Q; go quad_new2.log $Q --legs f; cp orig.gdshader $W/shell/view3d_quadtree.gdshader; go quad_old2.log $Q --legs f; cp scr/quad_arm.gd $W/_view3d_quadtree_probe.gd; EMB_ARM=earlier go quad_ear.log $Q --legs b
grep -ah "B6 x.*detail" quad_new.log quad_ear.log | cut -c1-120; grep -ah "video memory" quad_*.log | cut -c1-160
cp $S/shell/view3d_quadtree.gdshader $W/shell/; cp $S/_view3d_quadtree_probe.gd $W/; cp scr/probe_scratch.gd $W/_view3d_light_probe.gd; export EMB_FRAMES=1
for i in 1:483920 2:9701 3:24601; do bash r3d.sh n w${i%%:*}.log "" _${i%%:*} "--seed ${i##*:}" >/dev/null; done; cp $S/_view3d_light_probe.gd $W/; echo ALL DONE
