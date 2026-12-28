"""Own T1: params.rs to cartalith-engine, nine includes replaced."""
import pathlib,re
C=pathlib.Path('C:/cw/p1v/cartalith-native/crates')
rd=lambda p:p.read_bytes().decode('utf-8').replace('\r\n','\n')
def wr(p,s): p.write_text(s,newline='\n',encoding='utf-8')
g=C/'cartalith-godot/src/params.rs'; s=rd(g).replace('cartalith_engine::','crate::'); wr(C/'cartalith-engine/src/params.rs',s); g.unlink()
for f in ['cartalith-civ/examples/_memlane_peak.rs','cartalith-civ/tests/civ_it/main.rs','cartalith-civ/tests/no_platform_maths.rs','cartalith-godot/examples/ws_tile_timing.rs','cartalith-godot/tests/coast_detail.rs','cartalith-godot/tests/params_it/main.rs','cartalith-godot/tests/params_mapping.rs','cartalith-godot/tests/render_it/main.rs','cartalith-godot/tests/switch_dump.rs']:
    p=C/f; s,n=re.subn(r'((?:///[^\n]*\n)*)#\[path = "[^"]*params\.rs"\]\n(#\[allow\(dead_code\)\]\n)?mod params;\n','use cartalith_engine::params;\n',rd(p)); assert n==1,f; wr(p,s)
p=C/'cartalith-godot/src/lib.rs'; s=rd(p); assert s.count('\nmod params;\n')==1; wr(p,s.replace('\nmod params;\n','\nuse cartalith_engine::params;\n'))
p=C/'cartalith-engine/src/lib.rs'; s=rd(p); assert s.count('\npub mod plates;\n')==1; i=s.index('\npub mod plates;\n')+len('\npub mod plates;\n'); wr(p,s[:i]+'pub mod params;\n'+s[i:])
p=C/'cartalith-godot/tests/gui_text_words.rs'; s=rd(p); assert s.count('include_str!("../src/params.rs")')==1; wr(p,s.replace('include_str!("../src/params.rs")','include_str!("../../cartalith-engine/src/params.rs")'))
