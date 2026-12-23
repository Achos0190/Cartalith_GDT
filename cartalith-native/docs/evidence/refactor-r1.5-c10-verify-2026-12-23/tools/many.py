"""Appends `many.rs` (C-10 check) to the digest test module of a workspace (`on`), or cuts it off again (`off`). many.py <workspace> on|off"""
import os, sys
f = sys.argv[1] + '/crates/cartalith-godot/src/world_digest.rs'; b = open(f, 'rb').read()
m = open(os.path.dirname(os.path.abspath(__file__)) + '/many.rs', 'rb').read().replace(b'\r\n', b'\n')
if b'\r\n' in b: m = m.replace(b'\n', b'\r\n')
open(f, 'wb').write(b + m if sys.argv[2] == 'on' else b[:b.index(m)])
