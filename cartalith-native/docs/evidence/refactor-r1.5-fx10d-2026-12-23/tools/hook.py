"""hook.py on|off: hangs the harness in the tree's own test modules, or takes it out byte for byte."""
import sys
from pathlib import Path
G=Path('C:/cw/t8/cartalith-native/crates/cartalith-godot/src')
H=[(G/'world_digest.rs',b'\n#[path = "C:/cw/t8-target/fx10d/fx.rs"]\nmod fx;\n'),(G/'town_layout_bridge/tests/census.rs',b'\ninclude!("C:/cw/t8-target/fx10d/towns.rs");\n')]
for p,t in H:
    b=p.read_bytes()
    if sys.argv[1]=='on': assert t not in b; p.write_bytes(b+t)
    elif t in b: assert b.endswith(t); p.write_bytes(b[:-len(t)])
