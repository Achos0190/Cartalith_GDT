"""run.py TAG PROBE FORM [--timeout S] [extra probe args]: one windowed probe run from the scratch copy, under the window lock.
Env OLD=1 leaves the scratch's scripts alone (a mutant or main's files put there by the caller)."""
import os,sys,shutil,subprocess,pathlib,time
sys.path.insert(0,'C:/cw/v3l/cartalith-native/tools')
import fennara_drive as fd
G="C:/Users/Vincent/Desktop/Godot_v4.7.1-stable_win64_console.exe"
ROOT=pathlib.Path('C:/cw/v3l_s'); SRC=pathlib.Path('C:/cw/v3l/cartalith-native/godot-project')
FORMS={'desk':['--resolution','1600x900','{}','--'],'tab':['--resolution','1700x1000','{}','--','--force-touch','--density','1.0'],
 'land':['--resolution','1700x1000','{}','--','--force-touch'],'phone':['--resolution','432x936','{}','--','--force-touch']}
tag,probe,form=sys.argv[1:4]; rest=sys.argv[4:]
to=1500
if '--timeout' in rest: i=rest.index('--timeout'); to=int(rest[i+1]); del rest[i:i+2]
proj=fd.scratch_shell('C:/cw/v3l_t/debug/cartalith_godot.dll',ROOT)
if not os.environ.get('OLD'):
    for f in list(SRC.glob('_view3d*'))+list((SRC/'shell').glob('view3d*')):
        if f.suffix in('.gd','.tscn','.gdshader'): shutil.copy(f,proj/f.relative_to(SRC))
for d in('appdata','localappdata'): shutil.rmtree(ROOT/d,ignore_errors=True); (ROOT/d).mkdir(parents=True)
env=dict(os.environ,APPDATA=str(ROOT/'appdata'),LOCALAPPDATA=str(ROOT/'localappdata'),CARTALITH_CONFIG_PATH=str(ROOT/'appdata'/'cartalith_settings.cfg'))
if not (proj/'.godot').exists(): subprocess.run([G,'--headless','--path',str(proj),'--import'],capture_output=True,timeout=900,env=env)
out=pathlib.Path('C:/cw/v3l_out')/tag; shutil.rmtree(out,ignore_errors=True); out.mkdir(parents=True)
L=pathlib.Path('C:/cw/.win_lock'); t0=time.time()
while True:
    try: L.mkdir(); break
    except FileExistsError:
        if time.time()-t0>1500: sys.exit('lock busy: '+(L/'owner').read_text() if (L/'owner').exists() else 'lock busy')
        time.sleep(4)
(L/'owner').write_text(f'v3l lane pid {os.getpid()} {probe} {time.ctime()}')
try:
    cmd=[G,'--path',str(proj)]+[f'res://{probe}.tscn' if a=='{}' else a for a in FORMS[form]]+['--out',str(out)]+rest
    with open(out/'log.txt','w') as lf:
        p=subprocess.Popen(cmd,stdout=lf,stderr=subprocess.STDOUT,env=env)
        try: rc=p.wait(to)
        except subprocess.TimeoutExpired: fd._kill(p); rc='TIMEOUT'
finally:
    (L/'owner').unlink(); L.rmdir()
print('==',tag,probe,form,'rc',rc)
for l in (out/'log.txt').read_text(encoding='utf-8',errors='replace').splitlines():
    if l.startswith(('FAIL','RESULT','LAYER','DETAIL','2D did')) or 'SCRIPT ERROR' in l or 'Parse Error' in l: print(l[:420])
