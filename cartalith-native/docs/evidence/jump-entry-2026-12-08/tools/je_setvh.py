import sys, pathlib
src = pathlib.Path("C:/cw/jumpentry_wt/cartalith-native/godot-project/shell/viewport_host.gd").read_text(encoding="utf-8")
if len(sys.argv) > 2:
    assert src.count(sys.argv[1]) == 1; src = src.replace(sys.argv[1], sys.argv[2])
pathlib.Path("C:/cw/je_root/godot-project/shell/viewport_host.gd").write_text(src, encoding="utf-8", newline="\n")
print("vh set", len(sys.argv) > 2)
