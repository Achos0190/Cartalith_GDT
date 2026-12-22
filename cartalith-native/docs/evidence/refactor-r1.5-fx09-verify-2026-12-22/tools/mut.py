"""FX-09 verifier mutants on the read path: exact literal, occurs once, BUILD_ERROR kept apart from SURVIVED, file restored in finally."""
import subprocess,hashlib,os,re
R='C:/cw/v09mut/cartalith-native/'; os.environ.update(CARGO_TARGET_DIR='C:/cw/v09-target-mut',CARGO_BUILD_JOBS='4')
IO=R+'crates/cartalith-io/src/project.rs'; PI=R+'crates/cartalith-assets/src/pack_import.rs'
def run():
    out=''
    for a in (['-p','cartalith-io','-p','cartalith-assets'],):
        p=subprocess.run(['cargo','test','--locked','--no-fail-fast','-q',*a],cwd=R,capture_output=True,text=True,encoding='utf8',errors='replace'); out+=p.stdout+p.stderr
    b='could not compile' in out; f=sorted(set(re.findall(r'^    (\S+::\S+|\w+)$',out,re.M))); r=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed',out)
    return b,f,sum(int(x) for x,_ in r),sum(int(y) for _,y in r)
M=[('skip_path_check',PI,'        if let Some(why) = unsafe_path_reason(&name) {\n            return Err(ImportRefusal::UnsafeName { name, why });','        if let Some(why) = unsafe_path_reason(&name).filter(|_| false) {\n            return Err(ImportRefusal::UnsafeName { name, why });'),
   ('accept_wrong_crc_save',IO,'    let mut entry = match archive.by_name(name) {','    let mut entry = match archive.by_name_with_options(name, zip::read::ZipReadOptions::new().ignore_crc(true)) {'),
   ('drop_non_ascii_foreign_name',IO,'e.name().ok().map(|n| n.into_owned())','e.name().ok().filter(|n| n.is_ascii()).map(|n| n.into_owned())'),
   ('name_error_becomes_empty_pack_name',PI,'entry.name().map_err(|e| ImportRefusal::NotAZip(e.to_string()))?.into_owned()','entry.name().map(|n| n.into_owned()).unwrap_or_default().replace(".json", "")'),
   ('unlimited_entry',PI,'            .take(limits.max_entry_bytes + 1)\n','            .take(u64::MAX)\n')]
print('CONTROL',run(),flush=True)
for n,p,a,b in M:
    s=open(p,encoding='utf8',newline='').read(); h=hashlib.sha256(s.encode()).hexdigest()
    a2=a if a in s else a.replace('\n','\r\n'); b2=b if a2==a else b.replace('\n','\r\n'); assert s.count(a2)==1,(n,s.count(a2))
    try:
        open(p,'w',encoding='utf8',newline='').write(s.replace(a2,b2)); be,f,ok,bad=run()
        print(n,'BUILD_ERROR' if be else 'KILLED' if bad else 'SURVIVED',f'{ok} passed {bad} failed',f[:6],flush=True)
    finally: open(p,'w',encoding='utf8',newline='').write(s)
    assert hashlib.sha256(open(p,encoding='utf8',newline='').read().encode()).hexdigest()==h
print('restored; git diff:',subprocess.run(['git','-C',R,'diff','--stat'],capture_output=True,text=True).stdout or 'clean')
