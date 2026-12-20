import sys,subprocess,os
p,old,new,filt=sys.argv[1:5]
src=open(p,'rb').read()
o=old.encode(); n=new.encode()
assert src.count(o)==1, "literal not unique"
try:
    open(p,'wb').write(src.replace(o,n))
    env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/lc_t')
    r=subprocess.run(['cargo','test','-q','-p','cartalith-noise','--lib','--',filt],cwd='C:/cw/lc/cartalith-native',capture_output=True,text=True,env=env)
    out=r.stdout+r.stderr
    print('\n'.join(l for l in out.splitlines() if 'test result' in l or 'panicked' in l or 'hit rate' in l or 'FAILED' in l))
finally:
    open(p,'wb').write(src)
