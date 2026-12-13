import io, subprocess, os, sys
G=r"C:\Users\Vincent\AppData\Local\Microsoft\WinGet\Packages\GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe\Godot_v4.7.2-stable_win64_console.exe"
PROJ=r"C:\cw\wt_vsaf\cartalith-native\godot-project"
H=PROJ+r"\shell\vault_saf_handler.gd"
M=[
 ("L: no cache", 'if not _fresh and not refetch and _kids.has(id):', 'if false and not _fresh and not refetch and _kids.has(id):'),
 ("I5: mutate keeps", '\tfor id in _touched:\n\t\t_kids.erase(id)', '\tfor id in _touched:\n\t\tpass'),
 ("I1: no relist", '_children(cur, true)   ##', '_children(cur, false)   ##'),
 ("I2: no retry", '\tforget()\n\treturn op.call()', '\treturn r'),
 ("I6: forget no-op", 'func forget() -> void:\n\t_kids.clear()', 'func forget() -> void:\n\tpass'),
 ("L3: retry missing", 'or bool(r.get("missing", false)) or _kids', 'or _kids'),
]
env=dict(os.environ, APPDATA=r"C:\cw\vsaf_app", LOCALAPPDATA=r"C:\cw\vsaf_app", CARTALITH_CONFIG_PATH=r"C:\cw\vsaf_app\cfg.cfg")
orig=io.open(H,encoding='utf-8',newline='').read()
for name,a,b in M:
    s=orig.replace('\r\n','\n'); assert s.count(a)==1,name
    try:
        io.open(H,'w',encoding='utf-8',newline='').write(s.replace(a,b).replace('\n','\r\n'))
        p=subprocess.run([G,"--headless","--path",PROJ,"--script","res://_vsafcache_probe.gd","--","--vault",r"C:/cw/vsaf_vault"],capture_output=True,text=True,env=env,errors='replace')
        fails=[l.strip() for l in p.stdout.splitlines() if 'FAIL' in l]
        print(name, "exit", p.returncode, "RED" if p.returncode==1 else "NOT RED", fails[:4])
    finally:
        io.open(H,'w',encoding='utf-8',newline='').write(orig)
assert io.open(H,encoding='utf-8',newline='').read()==orig
