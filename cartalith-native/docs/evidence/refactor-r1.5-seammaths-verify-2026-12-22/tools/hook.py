"""hook.py on|off [seam]: hangs my harness modules in the tree's own test modules, or takes them out byte for byte."""
import sys
from pathlib import Path
G=Path('C:/cw/c6b/cartalith-native/crates/cartalith-godot/src'); V=Path('C:/cw/c6b_smv')
H=[(G/'world_digest.rs',b'\r\n#[path = "C:/cw/c6b_smv/smv.rs"]\r\nmod smv;\r\n'),(G/'town_layout_bridge/tests/census.rs',b'\ninclude!("C:/cw/c6b_smv/towns.rs");\n')]
if 'seam' in sys.argv: H.append((G/'world_digest.rs',b'\r\n#[path = "C:/cw/c6b_smv/smv_seam.rs"]\r\nmod smv_seam;\r\n'))
for p,t in H:
    b=p.read_bytes()
    if sys.argv[1]=='on':
        assert t not in b; p.write_bytes(b+t)
if sys.argv[1]=='off':
    for p in {p for p,_ in H}:
        b=p.read_bytes(); i=[b.find(m) for m in (b'\r\n#[path = "C:/cw/c6b_smv',b'\ninclude!("C:/cw/c6b_smv') if m in b]
        if i: p.write_bytes(b[:min(i)])
