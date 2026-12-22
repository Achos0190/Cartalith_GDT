import sys
from pathlib import Path
F=Path('C:/cw/c6b/cartalith-native/crates/cartalith-terrain/src/volcano_kinds.rs'); O=Path('C:/cw/c6b_smv/vk.orig'); b=F.read_bytes()
a=b'(aspect * w_km * 1000.0).min(DOME_H_M.1)'
if sys.argv[1]=='on': assert b.count(a)==1; O.write_bytes(b); F.write_bytes(b.replace(a,b'(aspect * w_km * 1000.0)'))
else: F.write_bytes(O.read_bytes())
