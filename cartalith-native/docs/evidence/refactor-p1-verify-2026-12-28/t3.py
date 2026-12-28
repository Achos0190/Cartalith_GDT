"""Own T3-a-shaped move over a crate border: render, pack (with adjust, volcano_look, colour_import), print_gamut, river_realism, river_straight to cartalith-render."""
import pathlib,re,subprocess
C=pathlib.Path('C:/cw/p1v/cartalith-native/crates'); G=C/'cartalith-godot'; N=C/'cartalith-render'
rd=lambda p:p.read_bytes().decode('utf-8').replace('\r\n','\n')
def wr(p,s): p.parent.mkdir(parents=True,exist_ok=True); p.write_text(s,newline='\n',encoding='utf-8')
files='render pack adjust colour_import print_gamut print_gamut_tests volcano_look river_realism river_straight'.split()
for f in files:
    s=rd(G/'src'/f'{f}.rs')
    s=re.sub(r'(?m)^(\s*)pub\(crate\) ',r'\1pub ',s)
    s=re.sub(r'pub\(crate\) ','pub ',s)
    wr(N/'src'/f'{f}.rs',s); (G/'src'/f'{f}.rs').unlink()
wr(N/'src/lib.rs','//! The renderer and its colour code, Godot-free.\n\npub mod pack;\n/// ET-E3\'s print (CMYK) gamut check behind `color_print_gamut`.\npub mod print_gamut;\npub mod render;\npub mod river_realism;\npub mod river_straight;\n')
deps='assets civ engine hydrology jsmath noise spatial terrain'.split()
wr(N/'Cargo.toml','[package]\nname = "cartalith-render"\nversion = "0.1.0"\nedition.workspace = true\nlicense.workspace = true\npublish.workspace = true\n\n[dependencies]\n'+''.join(f'cartalith-{d} = {{ path = "../cartalith-{d}" }}\n' for d in deps)+'rayon = "1"\nserde = { version = "1.0.229", features = ["derive"] }\nserde_json = "1.0.151"\npng = "0.18.1"\nmoxcms = "0.8.1"\n')
t=rd(G/'Cargo.toml'); t=t.replace('\n[dependencies]\n','\n[dependencies]\ncartalith-render = { path = "../cartalith-render" }\n',1); wr(G/'Cargo.toml',t)
l=rd(G/'src/lib.rs')
l=l.replace("/// ET-E3's print (CMYK) gamut check behind `color_print_gamut`.\nmod print_gamut;\n",'',1)
for m in ['pack','render','river_realism','river_straight']:
    assert l.count(f'\nmod {m};\n')==1,m; l=l.replace(f'\nmod {m};\n','\n',1)
l=l.replace('\nuse cartalith_jsmath::js_hypot;\n','\nuse cartalith_jsmath::js_hypot;\npub(crate) use cartalith_render::{pack, print_gamut, render, river_realism, river_straight};\n',1)
wr(G/'src/lib.rs',l)
for tf,mods in [('render_it',['render','pack']),('params_it',['river_straight','river_realism'])]:
    p=G/'tests'/tf/'main.rs'; s=rd(p)
    for m in mods:
        s,n=re.subn(r'((?:///[^\n]*\n)*)#\[path = "../../src/'+m+r'\.rs"\]\n(#\[allow\(dead_code\)\]\n)?mod '+m+';\n','use cartalith_render::'+m+';\n',s); assert n==1,(tf,m,n)
    wr(p,s)
