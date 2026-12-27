cd /c/cw/embv_run; . ./lib.sh; O=C:/cw/embv_run/out/shots; mkdir -p out/shots/{bqt,bqp,blp,blt,lt,lp}
S=$(date +%s)
go wb bq_t.log --resolution 1700x1000 _view3d_quadtree_probe.tscn -- --force-touch --density 1.0 --out $O/bqt; echo "t $(( $(date +%s)-S ))"
go wb bq_p.log --resolution 1080x2340 _view3d_quadtree_probe.tscn -- --force-touch --out $O/bqp; echo "t $(( $(date +%s)-S ))"
go wb bl_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --legs s --out $O/blp; echo "t $(( $(date +%s)-S ))"
go wh l_t.log --resolution 1700x1000 _view3d_light_probe.tscn -- --force-touch --density=1.0 --full --out $O/lt; echo "t $(( $(date +%s)-S ))"
go wh l_p.log --resolution 432x936 _view3d_light_probe.tscn -- --force-touch --density 1.125 --full --out $O/lp; echo "t $(( $(date +%s)-S ))"
