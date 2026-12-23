"""mut.py: every named mutant of the look build: change one literal, run the named tests, expect red, put the file back."""
import subprocess,re,sys
b='C:/cw/exitc/cartalith-native/crates/'; R=b+'cartalith-godot/src/render.rs'; A=b+'cartalith-terrain/src/amplify.rs'; I=b+'cartalith-godot/src/info_tile.rs'
rt=['-p','cartalith-godot','--test','render_it']; M=[
('palette off',R,'rich_palette(self.vibrant_base())','self.vibrant_base()',rt+['natural_vibrant_has_the_rich']),
('Satellite on the rich ramps',R,'satellite_relief(self.vibrant_base())','satellite_relief(rich_palette(self.vibrant_base()))',rt+['satellite_relief::']),
('sea by share again',R,'        sea_by_metres: true,','        sea_by_metres: false,',rt+['natural_vibrant_sea::']),
('slope foot at 4 000 m',R,'} else if m <= 3000.0 {','} else if m <= 4000.0 {',rt+['the_ramp_reads_real_metres']),
('cold tint on the deep sea',R,'        (k, k)\n','        (k, 1.0)\n',rt+['warm_and_cold']),
('floor per km again',R,'            relief_floor: ZOOM_DETAIL_KM_RELIEF_FLOOR,','            relief_floor: ZOOM_DETAIL_KM_RELIEF_FLOOR.max(0.002 * cartalith_spatial::cell_km(w, gw)),',rt+['the_relief_floor_is_per_cell']),
('amplitude held at 20 caps',A,'KM_AMP_HOLD_CAPS: f64 = 4.0','KM_AMP_HOLD_CAPS: f64 = 20.0',['-p','cartalith-terrain','--lib','a_planets_bumps']),
('hold on region maps too',A,'.log2() - 1.0) * 0.5)','.log2() + 1.0) * 0.5)',['-p','cartalith-terrain','--lib','a_planets_bumps']),
('old mottle knees',R,'LAND_GRAIN_KM_PX: (f64, f64) = (2.0, 8.0)','LAND_GRAIN_KM_PX: (f64, f64) = (2.5, 5.0)',rt+['a_blob_of_a_few_pixels']),
('edge off',R,'        coast_edge: 0.85,','        coast_edge: 0.0,',rt+['natural_vibrant_sea::']),
('edge wide everywhere',R,'smoothstep(50.0, 200.0, depth_m)','smoothstep(5000.0, 6000.0, depth_m)',rt+['natural_vibrant_sea::']),
('edge not in the export',R,'ctx.shelf_km_at_f(gx, gy), ctx.coast_edge_at(gx, gy, hs, ctx.whole_map_cells_per_px()))','ctx.shelf_km_at_f(gx, gy), 0.0)',rt+['natural_vibrant_sea::']),
]
for n,f,a,c,t in M:
    o=open(f,'rb').read(); s=o.decode(); a=a.replace('\n','\r\n'); c=c.replace('\n','\r\n'); assert s.count(a)==1,(n,s.count(a))
    try:
        open(f,'wb').write(s.replace(a,c).encode()); p=subprocess.run(['C:/Program Files/Git/bin/bash.exe','C:/cw/look_run/ct.sh','test',*t],capture_output=True,text=True,encoding='utf8',errors='replace'); u=p.stdout+p.stderr
    finally: open(f,'wb').write(o)
    red=re.findall(r'^test (\S+) \.\.\. FAILED',u,re.M); print(('RED     ' if red else 'BUILD ERROR' if 'error[' in u or 'could not compile' in u else 'SURVIVED'),n,'->',', '.join(red),flush=True)
