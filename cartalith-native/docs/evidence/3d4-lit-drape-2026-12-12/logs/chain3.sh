#!/bin/bash
R=C:/cw/s3d4; N=$R/new/godot-project
L="_view3d_light_probe.tscn"
mut() {
  local tag=$1 f=$2 old=$3 new=$4; shift 4
  python -I $R/mut.py apply "$N/$f" "$old" "$new" > $R/mut_$tag.txt 2>&1 || { echo "mut $tag not applied"; cat $R/mut_$tag.txt; return; }
  $R/run.sh new $tag 1600x900 $L --out $R/out/$tag "$@"
  python -I $R/mut.py restore "$N/$f"
}
for t in d_ok m_edge2 m_water2; do rm -rf $R/out/$t $R/log_$t.txt; done
$R/run.sh new d_ok 1600x900 $L --out $R/out/d_ok --legs d
mut m_edge2 shell/view3d_quadtree.gdshader "* 2.0 * r / max(p1.x - p0.x, 1e-6);" "* 1.0;" --legs d
mut m_water2 shell/view3d_quadtree.gdshader "if (!sea_px) {" "if (true) {" --legs d
echo CHAIN_DONE
