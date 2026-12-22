"""Verifier: forms of change that try to slip past tests/stage_graph.rs. The test reads the sources when it runs, so no build is
needed. For each form: the tests red as it stands, then red after STAGE_GRAPH_WRITE=1 (an unread regenerate). Restored in finally."""
import hashlib,os,re,subprocess,sys
C='C:/cw/t8g/cartalith-native/crates/cartalith-engine/'; L='src/lib.rs'; LA='src/stages/late.rs'; CA='src/stages/carve.rs'; G='tests/stage_graph.txt'
EXE=sys.argv[1]
def t(extra={}):
    o=subprocess.run([EXE,'--test-threads','4'],cwd=C,capture_output=True,text=True,encoding='utf-8',errors='replace',env={**os.environ,**extra}).stdout
    assert 'test result' in o,o[-400:]
    return sorted(set(re.findall(r'(?m)^test (\S+) \.\.\. FAILED',o)))
PIT='    late::edifice_pit_fill(p, &volcanic_field, &mut st.field);\n'; SIG='pub(crate) fn edifice_pit_fill(p: &WorldParams, volcanic_field: &[f32], field: &mut [f32]) {'
HOLD='    late::coast_hold(p, sea_level, land_at_remap, &mut st.field);\n'
QUIET='pub(crate) fn quiet(p: &WorldParams, field: &mut [f32]) {\n    field[p.gw] = 0.0;\n}\n\n'
F=[
 ('a new stale READ through a reborrow (&*st.flow_discharge into S21)',[(L,PIT,PIT.replace('&mut st.field)','&*st.flow_discharge, &mut st.field)')),(LA,SIG,SIG.replace('field: &mut','flow: &[f32], field: &mut'))]),
 ('the same read written plainly (control)',[(L,PIT,PIT.replace('&mut st.field)','&st.flow_discharge, &mut st.field)')),(LA,SIG,SIG.replace('field: &mut','flow: &[f32], field: &mut'))]),
 ('a new WRITE through a reborrow (&mut *st.temperature into S21)',[(L,PIT,PIT.replace('&mut st.field)','&mut *st.temperature, &mut st.field)')),(LA,SIG,SIG.replace('field: &mut','t: &mut [f32], field: &mut'))]),
 ('a new stage that prints no trace row, after the coast hold',[(L,HOLD,HOLD+'    late::quiet(p, &mut st.field);\n'),(LA,'pub(crate) fn coast_hold',QUIET+'pub(crate) fn coast_hold')]),
 ('a kernel called inline in the driver, after the coast hold',[(L,HOLD,HOLD+'    cartalith_terrain::edifice_pits::fill_edifice_pits(p.gw, p.gh, &mut st.field, &volcanic_field);\n')]),
 ('a statement that writes the field in the driver',[(L,HOLD,HOLD+'    st.field[p.gw] = 0.0;\n')]),
 ('a stage in a module the scan does not list',[(L,HOLD,HOLD+'    tail::lift(p, &mut st.field);\n')]),
 ('a new sub-driver that prints no row and takes the state whole',[(L,HOLD,HOLD+'    late::tail(p, &settled, &mut st);\n'),(LA,'pub(crate) fn coast_hold','pub(crate) fn tail(p: &WorldParams, s: &Settled, st: &mut GenState) {\n    edifice_pit_fill(p, &st.rainfall, &mut st.field);\n}\n\npub(crate) fn coast_hold')]),
 ('a new sub-driver, in place of the S21 call',[(L,PIT,'    late::tail(p, &settled, &mut st);\n'),(LA,'pub(crate) fn coast_hold','pub(crate) fn tail(p: &WorldParams, s: &Settled, st: &mut GenState) {\n    edifice_pit_fill(p, &st.rainfall, &mut st.field);\n}\n\npub(crate) fn coast_hold')]),
 ('a stage put under a new if (the coast hold)',[(L,HOLD,'    if p.peak_auto {\n    '+HOLD+'    }\n')]),
 ('the refresh S19h put under an if at its CALL',[(CA,'    postcarve_refresh(\n        p,','    if p.climate.currents { postcarve_refresh(\n        p,'),(CA,'        &mut st.flow_discharge,\n    );\n    st.river','        &mut st.flow_discharge,\n    ); }\n    st.river')]),
 ('a refresh stored by assignment, not let (a closing discharge)',[(L,HOLD,HOLD+'    st.flow_discharge = surface::precarve_discharge(p, true, sea_level, &routing, &st.rainfall, &st.field);\n')]),
 ('a planning copy handed to a stage under a new name',[(L,PIT,'    let mut plan = st.field.clone();\n'+PIT.replace('st.field','plan'))]),
 ('the field handed on under another name (&mut)',[(L,HOLD,'    let land = &mut st.field;\n'+HOLD.replace('&mut st.field','land'))]),
 ('a stage called through a closure',[(L,PIT,'    let fill = |f: &mut Vec<f32>| late::edifice_pit_fill(p, &volcanic_field, f);\n    fill(&mut st.field);\n')]),
 ('a read through a bundle built in the driver',[(L,PIT,'    let ctx = Ctx { rain: &st.rainfall };\n'+PIT.replace('&volcanic_field','&ctx.rain'))]),
 ('a parameter renamed (must stay green)',[(LA,SIG,SIG.replace('volcanic_field:','cones:'))]),
 ('a stage given a lifetime parameter',[(LA,'pub(crate) fn edifice_pit_fill(',"pub(crate) fn edifice_pit_fill<'a>(")]),
]
print('control',t(),flush=True)
for name,ed in F:
    files={f for f,_,_ in ed}|{G}; orig={f:open(C+f,'rb').read() for f in files}; txt={f:b.decode('utf8').replace('\r\n','\n') for f,b in orig.items()}
    for f,o,n in ed:
        assert txt[f].count(o)==1,(name,f,txt[f].count(o)); txt[f]=txt[f].replace(o,n)
    try:
        for f in files-{G}: open(C+f,'wb').write(txt[f].replace('\n','\r\n').encode())
        a=t(); 
        try: t({'STAGE_GRAPH_WRITE':'1'}); b=t()
        except AssertionError as e: b=['write failed']
    finally:
        for f,b_ in orig.items(): open(C+f,'wb').write(b_)
    print(('MISSED ' if not a else 'seen   '),name,'| as it stands:',a or '-','| regenerated:',b or '-',flush=True)
print('control after',t(),flush=True)
