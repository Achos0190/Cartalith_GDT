import subprocess,re,sys
W='C:/cw/c5/cartalith-native/'; F=W+'crates/cartalith-terrain/src/country.rs'
M=[('low ground sought three cells off','pub const NEAR_CELLS: f64 = 1.0;','pub const NEAR_CELLS: f64 = 3.0;'),
('no fade in cells','FADE_KM.max(FADE_CELLS * c.cell_km)','FADE_KM'),
('the rise over 100 km','pub const REBOUND_KM: f64 = 200.0;','pub const REBOUND_KM: f64 = 100.0;'),
('the belts wear',' && c.zone[i] == crate::belt::zone::NONE).map',').map'),
('the sea wears','f64::from(field[i]) >= c.sea && ','')]
for n,a,b in M:
    raw=open(F,'rb').read(); s=raw.decode(); assert s.count(a)==1,(n,s.count(a))
    try:
        open(F,'wb').write(s.replace(a,b).encode())
        r=subprocess.run(['cargo','test','-q','-j','3','-p','cartalith-terrain','--lib','--','country'],cwd=W,capture_output=True,text=True,encoding='utf-8',errors='replace')
    finally: open(F,'wb').write(raw)
    assert 'test result' in r.stdout, r.stderr[-1500:]
    red=re.findall(r"^country::tests::(\w+) --- FAILED|^    country::tests::(\w+)$",r.stdout,re.M)
    print('RED ' if r.returncode else 'SURVIVED',n,sorted({x or y for x,y in red}),flush=True)
