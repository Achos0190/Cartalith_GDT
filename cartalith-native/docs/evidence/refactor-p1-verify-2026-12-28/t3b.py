"""T3-b shaped move, on top of p1v-t3: river_delta, river_field, river_meander, valley_shade and river_stroke's pure half to cartalith-render.
river_stroke.rs stays in cartalith-godot as glue: the three `impl WorldGen` blocks."""
import pathlib,re
C=pathlib.Path('C:/cw/p1v2/cartalith-native/crates'); G=C/'cartalith-godot/src'; N=C/'cartalith-render/src'
rd=lambda p:p.read_bytes().decode('utf-8').replace('\r\n','\n')
def wr(p,s): p.write_text(s,newline='\n',encoding='utf-8')
vis=lambda s: re.sub(r'pub\(crate\) ','pub ',s)
for f in ['river_delta','river_field','river_meander','valley_shade']:
    wr(N/f'{f}.rs',vis(rd(G/f'{f}.rs'))); (G/f'{f}.rs').unlink()
t=rd(G/'river_stroke.rs').split('\n')
def up(i):
    while i and re.match(r'\s*(///|#\[|//)',t[i-1]): i-=1
    return i
blocks=[]; i=0
while i<len(t):
    if t[i]=='impl WorldGen {':
        a=up(i); b=next(k for k in range(i,len(t)) if t[k]=='}')+1; blocks.append((a,b)); i=b
    else: i+=1
assert len(blocks)==3,blocks
glue=[]; pure=[]; k=0
for a,b in blocks: pure+=t[k:a]; glue+=t[a:b]+['']; k=b
pure+=t[k:]
pure=[l for l in pure if l not in ('use godot::prelude::*;','use crate::WorldGen;')]
wr(N/'river_stroke.rs',vis('\n'.join(pure)))
wr(G/'river_stroke.rs','//! The Godot side of the drawn rivers; the strokes themselves are `cartalith_render::river_stroke`.\n\nuse godot::prelude::*;\n\nuse crate::render;\nuse crate::WorldGen;\npub use cartalith_render::river_stroke::*;\n\n'+'\n'.join(glue).rstrip('\n')+'\n')
p=N/'lib.rs'; wr(p,rd(p)+''.join(f'pub mod {m};\n' for m in ['river_delta','river_field','river_meander','river_stroke','valley_shade']))
p=G/'lib.rs'; l=rd(p)
for m in ['river_delta','river_meander','river_field','valley_shade']:
    assert l.count(f'\nmod {m};\n')==1,m; l=l.replace(f'\nmod {m};\n','\n',1)
o='use cartalith_render::{pack, print_gamut, render, river_realism, river_straight};'; assert l.count(o)==1
l=l.replace(o,'use cartalith_render::{pack, print_gamut, render, river_delta, river_field, river_meander, river_realism, river_straight, valley_shade};'); wr(p,l)
