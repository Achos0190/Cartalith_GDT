"""wire.py <out dir> [sov]: the measuring binaries of the tree as it is, with SEAM_OFF (letters s, l) read at the end of `params::defaults`; quick profile; sources put back in a finally."""
import os,re,shutil,subprocess,sys
W='C:/cw/c6b/cartalith-native/'; OUT=sys.argv[1]+'/'; os.makedirs(OUT,exist_ok=True)
P,L=[W+'crates/cartalith-godot/src/'+n for n in ('params.rs','lib.rs')]; raw={f:open(f,'rb').read() for f in (P,L)}
C=['cargo','test','-j','3']+[x for k in ('inherits="release"','lto=false','codegen-units=16') for x in ('--config','profile.lc32.'+k)]+['--profile','lc32','-p','cartalith-godot','--lib','--no-run']+(['--test','coast_detail'] if 'coast' in sys.argv else [])
def put(f,t): open(f,'wb').write((t.replace('\n','\r\n') if b'\r\n' in raw[f][:4000] else t).encode())
try:
    t=raw[P].decode().replace('\r\n','\n'); j=t.index('\n    p\n}\n',t.index('pub fn defaults() -> WorldParams {'))
    put(P,t[:j]+'\n    let off = std::env::var("SEAM_OFF").unwrap_or_default();\n    p.seam_fit &= !off.contains(\'s\');\n    p.largest_sea_open &= !off.contains(\'l\');'+t[j:])
    if 'sov' in sys.argv: put(L,raw[L].decode().replace('\r\n','\n')+'\n#[cfg(test)]\n#[path = "C:/cw/sov/sov.rs"]\nmod sov;\n')
    r=subprocess.run(C,cwd=W,capture_output=True,text=True,encoding='utf-8',errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)',r.stderr))[:6000] or r.stderr[-1500:]); sys.exit(1)
    for m in re.findall(r'Executable.*\((.*?\.exe)\)',r.stderr): n=re.sub(r'-[0-9a-f]+\.exe$','',os.path.basename(m.replace('\\','/'))); shutil.copy2(m if os.path.isabs(m) else W+m,OUT+n+'.exe'); print('built',n)
finally:
    for f,b in raw.items(): open(f,'wb').write(b)
