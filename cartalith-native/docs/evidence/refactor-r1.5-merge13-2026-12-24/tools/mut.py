"""Two mutants of the religion layer (merge13, mine). Exact literal, occurs once, original kept byte for byte, restore compares.
usage: python -I mut.py apply|restore NAME     NAME = shell_stale | key_name"""
import pathlib, sys
R = pathlib.Path("C:/cw/exitc/cartalith-native")
K = pathlib.Path("C:/cw/exitc_out")
M = {
 # the wash never rebuilds on its own: a stale picture after an edit, a regenerate, an undo, an opened project
 "shell_stale": ("godot-project/shell/religion_wash.gd",
   b"\tif not force and key == _key and (key != \"\" or not last.is_empty()):",
   b"\tif not force:"),
 # a custom religion's name is left out of the picture's key: a rename does not change the key, so the panel keeps the old name
 "key_name": ("crates/cartalith-godot/src/religion_layer_bridge.rs",
   b".into_iter().chain(name.bytes()).chain(col.iter()",
   b".into_iter().chain(col.iter()"),
 # every town counts as one person in the key's shares (the people-weighted share becomes a plain average of towns)
 "weight": ("crates/cartalith-civ/src/belief_map.rs",
   b"*o += t.people * v / s;",
   b"*o += v / s;"),
 # the custom religion never takes its nation's towns: its row vanishes from the key and the wash
 "remap": ("crates/cartalith-godot/src/religion_layer_bridge.rs",
   b"custom_remap(&mut share, customs[k].3, k);",
   b"let _ = k;"),
}
mode, n = sys.argv[1:3]
f, a, b = M[n]
p = R / f
keep = K / ("orig_" + n)
if mode == "apply":
    orig = p.read_bytes()
    assert orig.count(a) == 1, (n, orig.count(a))
    assert not keep.exists(), "an original is already kept: restore first"
    keep.write_bytes(orig)
    p.write_bytes(orig.replace(a, b))
    print("applied", n, f)
else:
    orig = keep.read_bytes()
    p.write_bytes(orig)
    assert p.read_bytes() == orig
    keep.unlink()
    print("restored", n, f)
