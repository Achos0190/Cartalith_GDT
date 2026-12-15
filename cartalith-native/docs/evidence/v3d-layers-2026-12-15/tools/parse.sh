G="C:/Users/Vincent/Desktop/Godot_v4.7.1-stable_win64_console.exe"
export APPDATA=C:/cw/v3l_s/appdata LOCALAPPDATA=C:/cw/v3l_s/localappdata CARTALITH_CONFIG_PATH=C:/cw/v3l_s/appdata/c.cfg
cd /c/cw/v3l/cartalith-native/godot-project
for f in shell/view3d.gd shell/view3d_quadtree.gd shell/view3d_gate.gd _view3d_*.gd; do cp $f /c/cw/v3l_s/godot-project/$f; done
for f in shell/view3d.gd shell/view3d_quadtree.gd shell/view3d_gate.gd shell/app.gd _view3d_probe_util.gd _view3d_quadtree_probe.gd _view3d_terrain_probe.gd _view3d_probe.gd; do
 echo "$f: $("$G" --headless --path C:/cw/v3l_s/godot-project --check-only --script res://$f 2>&1 | grep -A2 "Parse Error\|Failed to load script" | head -6)"; done
