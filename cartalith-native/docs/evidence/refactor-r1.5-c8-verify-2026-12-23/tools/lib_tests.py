"""Puts `v_switch.rs` into the library's tests (`on`) and takes it out (`off`). lib_tests.py <workspace> on|off"""
import os, sys
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); f = sys.argv[1] + '/crates/cartalith-godot/src/lib.rs'; b = open(f, 'rb').read()
nl = b'\r\n' if b'\r\n' in b else b'\n'; a = nl.join([b'#[cfg(test)]', b'mod rock_column_tests;', b'']); m = nl.join([b'#[cfg(test)]', b'#[path = "%s/v_switch.rs"]' % H.encode(), b'mod v_switch;', b''])
if sys.argv[2] == 'on': assert b.count(a) == 1; b = b.replace(a, a + m)
else: assert b.count(m) == 1; b = b.replace(m, b'')
open(f, 'wb').write(b)
