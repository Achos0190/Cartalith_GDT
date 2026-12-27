import subprocess, sys
P='C:/cw/e2v/w/godot-project/shell/view3d_quadtree.gdshader'
ORIG=open(P,encoding='utf-8',newline='').read()
A='\tfloat ex = shade_ex * max(1.0, px_per_cell0 * exp2(jlev)) / pow(r, meso_match);'
assert ORIG.count(A)==1
def fade(edge):  # slope multiplied by `edge` at a tile border, back to 1 three texels in
    return A+'\n\tex *= mix(%s, 1.0, smoothstep(0.0, 3.0, min(min(p.x, lim.x - p.x), min(p.y, lim.y - p.y))));'%edge
M={'none':None,'flat10':fade('0.90'),'flat05':fade('0.95'),'steep10':fade('1.10')}
forms={'d':'--resolution 1600x900','p':'--resolution 432x936'}
extra={'d':'','p':'--force-touch --density 1.125'}
try:
    for name in sys.argv[1:]:
        s=ORIG if M[name] is None else ORIG.replace(A,M[name])
        open(P,'w',encoding='utf-8',newline='').write(s)
        for f in 'dp':
            cmd='. C:/cw/e2v/env.sh; go s_%s_%s.log %s _view3d_light_probe.tscn -- %s --legs s --out C:/cw/e2v/out; grep -E "^S:|^PASS|^FAIL|RESULT" C:/cw/e2v/s_%s_%s.log'%(name,f,forms[f],extra[f],name,f)
            r=subprocess.run(['C:/Program Files/Git/bin/bash.exe','-c',cmd],capture_output=True,text=True)
            print('=== mutant',name,'form',f); print(r.stdout[-1500:],r.stderr[-500:],flush=True)
finally:
    open(P,'w',encoding='utf-8',newline='').write(ORIG)
    print('restored', open(P,encoding='utf-8',newline='').read()==ORIG)
