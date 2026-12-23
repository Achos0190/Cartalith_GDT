"""pinall = the editor condition taken out (pins in the editor too): the control that the reload test can see a pin. Then the release build of the tree as it is, and its old twin."""
import sys
src0=open("C:/cw/exitc_run/v/build.py").read().split("try: L.write")[0].replace('def b_(n):','def b_(n,rel=False):').replace('["cargo","build",','["cargo","build",*(["--release"] if rel else []),').replace('T/"debug/','T/("release" if rel else "debug")/"').replace('/"/','/"')
src0=src0.replace('T/("release" if rel else "debug")/"cartalith_godot.dll"','T/("release" if rel else "debug")/"cartalith_godot.dll"')
exec(src0)
c=a.replace(b" && !godot::classes::Engine::singleton().is_editor_hint()",b""); assert c!=a
w=sys.argv[1]
try:
    if w=="pinall": L.write_bytes(src.replace(a,c)); b_("pinall")
    if w=="rel_old": L.write_bytes(src.replace(a,b)); b_("rel_old",True)
    if w=="rel_new": b_("rel_new",True)
    if w=="new": b_("new")
finally:
    if L.read_bytes()!=src: L.write_bytes(src)
