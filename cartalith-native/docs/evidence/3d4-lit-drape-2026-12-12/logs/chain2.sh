#!/bin/bash
R=C:/cw/s3d4; N=$R/new/godot-project
L="_view3d_light_probe.tscn"
mut() {
  local tag=$1 f=$2 old=$3 new=$4; shift 4
  python -I $R/mut.py apply "$N/$f" "$old" "$new" > $R/mut_$tag.txt 2>&1 || { echo "mut $tag not applied"; cat $R/mut_$tag.txt; return; }
  $R/run.sh new $tag 1600x900 $L --out $R/out/$tag "$@"
  python -I $R/mut.py restore "$N/$f"
}
for t in desk_f tab_f ph_f m_water m_edge m_nodiv m_mapsun qt_new; do rm -rf $R/out/$t $R/log_$t.txt; done
$R/run.sh new desk_f 1600x900 $L --out $R/out/desk_f
$R/run.sh new tab_f 1700x1000 $L --out $R/out/tab_f --force-touch --density=1.0
$R/run.sh new ph_f 432x936 $L --out $R/out/ph_f --force-touch --density 1.125
$R/run.sh new qt_new 1600x900 _view3d_quadtree_probe.tscn --out $R/out/qt_new --legs bfh
mut m_water shell/view3d_quadtree.gdshader "sea_px = texelFetch(wtr, ivec3(tx, int(layer_of(inst, m))), 0).r > 0.5 / 255.0;" "sea_px = false;" --legs d
mut m_edge shell/view3d_quadtree.gdshader "* 2.0 * r / max(p1.x - p0.x, 1e-6);" "* 1.0;" --legs d
$R/run.sh new m_nodiv 1600x900 $L --out $R/out/m_nodiv --legs b --mutate nodiv
mut m_mapsun shell/view3d.gd '_light_map_btn = _button(line, "Map sun", follow_map_light)' '_light_map_btn = _button(line, "Map sun", func() -> void: pass)' --legs e
echo CHAIN_DONE
