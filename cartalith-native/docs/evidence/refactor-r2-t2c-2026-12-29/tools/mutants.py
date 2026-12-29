"""T2-c's mutants: one changed line at a time, the tests or gates that should see it, the file restored in `finally`."""
import subprocess,pathlib,sys,os,re
R=pathlib.Path('C:/cw/fx08c/cartalith-native'); os.chdir(R)
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/fx08c-target',CARGO_BUILD_JOBS='3',RAYON_NUM_THREADS='5')
P='crates/cartalith-civ/src/pipeline.rs'; K='crates/cartalith-civ/src/regen_keep.rs'; F='crates/cartalith-civ/src/faction_roster.rs'; S='crates/cartalith-godot/src/project_bridge.rs'
CIV=['cargo','test','-p','cartalith-civ','--lib','--','pipeline','regen_keep','faction_roster']
def G(*f): return ['cargo','test','-p','cartalith-godot','--lib','--',*f]
def gate(g): return [sys.executable,'-I','tools/rr_gates.py','C:/cw/fx08c_s/t2c/mrun',g]
FROM='            territory_year: c.territory_year,\n            names_tracked: c.names_tracked,\n            continents: c.continents,\n'
M=[
('keep-drops-extras',K,'            extras: c.place_extras,\n','            extras: PlaceExtrasTable::default(),\n',[CIV,G('regen')]),
('copy-drops-territory-year',K,'            territory_year: c.territory_year,\n            names_tracked: c.names_tracked,\n            continents: c.continents.clone()','            territory_year: None,\n            names_tracked: c.names_tracked,\n            continents: c.continents.clone()',[CIV]),
('keep-drops-names-tracked',K,FROM,FROM.replace('names_tracked: c.names_tracked','names_tracked: false'),[CIV,G('regen')]),
('save-swaps-territory-and-provinces',S,'        territory,\n        provinces,\n        province_list,\n        continents,\n        trade_balances,\n        // Deliberately','        territory: provinces,\n        provinces: territory,\n        province_list,\n        continents,\n        trade_balances,\n        // Deliberately',[G('project_bridge')]),
('block1-rock-switch',P,'crate::civ_lithology(ws, sea, peak_m, self.rock_column)','crate::civ_lithology(ws, sea, peak_m, true)',[CIV,G('rock_column_tests')]),
('block1-own-colour-ignored',P,'            .and_then(|e| e.color_override)\n','            .and_then(|_| None)\n',[CIV,G('faction','color','colour','sample_bridge')]),
('block1-prune',P,'Some(f) if f > 0 && f > y))','Some(f) if f > 0 && f >= y))',[CIV,G('timeline','founded','unfounded')]),
('block2-edit-not-kept',P,'        self.religions = next;\n        Ok(())','        let _ = next;\n        Ok(())',[CIV,G('religion')]),
('block3-row-off-by-one',P,'and_then(|i| self.faction_roster.0.get(i))?;\n        custom','and_then(|i| self.faction_roster.0.get(i + 1))?;\n        custom',[CIV,G('religion')]),
('block4-rite-of-the-stored-key',P,'religion_rite(self.religions.engine_key(&e.religion))','religion_rite(&e.religion)',[CIV,G('faith','rite','urban_bridge','town_layout','bank_site'),gate('base')]),
('block4-faith-of-the-next-row',P,'and_then(|f| self.faction_roster.0.get(f))?;\n        crate::religion_profile','and_then(|f| self.faction_roster.0.get(f + 1))?;\n        crate::religion_profile',[CIV,G('faith','rite','urban_bridge','town_layout','bank_site'),gate('base')]),
('source-reader-second-rock',P,'crate::civ_lithology(ws, sea, peak_m, self.rock_column)','{ if false { crate::build_lithology(&[], &[], &[], &[], &[], &[], 0.0); } crate::civ_lithology(ws, sea, peak_m, self.rock_column) }',[G('rock_column_tests::nothing')]),
('roster-default-culture',F,'crate::civ_default_culture(i as i32','crate::civ_default_culture(1 + i as i32',[CIV]),
('match-radius',K,None,None,None),
]
only=sys.argv[1:]
T=pathlib.Path('C:/cw/fx08c_s/t2c')
if (T/'timing_run.py').exists() and not (T/'time.txt').exists(): subprocess.run([sys.executable,'-I',str(T/'timing_run.py')],stdout=open(T/'time.txt','w'),stderr=subprocess.STDOUT)
for n,p,a,b,cmds in M:
    if a is None or (only and n not in only): continue
    f=R/p; raw=f.read_bytes(); t=raw.decode().replace('\r\n','\n'); 
    assert t.count(a)==1,(n,t.count(a))
    try:
        f.write_bytes(t.replace(a,b).replace('\n','\r\n').encode()); hit=None
        for c in cmds:
            r=subprocess.run(c,env=env,capture_output=True,text=True,encoding='utf-8',errors='replace'); o=r.stdout+r.stderr
            if r.returncode:
                hit=('does not compile: '+re.search(r'^error.*',o,re.M)[0]) if 'could not compile' in o else ' '.join(c[2:6] if c[0]=='cargo' else c[-1:])+': '+', '.join(sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED',o,re.M)))[:4])+('' if c[0]=='cargo' else ' '+o.strip().splitlines()[-1][:300]); break
        print(f'{n}\t{p}\t{"RED" if hit else "SURVIVED"}\t{hit or [" ".join(map(str,c)) for c in cmds]}',flush=True)
    finally: f.write_bytes(raw)
