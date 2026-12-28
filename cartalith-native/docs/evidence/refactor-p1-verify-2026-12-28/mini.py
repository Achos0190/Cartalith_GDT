"""Small two-crate workspaces, each a move with one hidden change of meaning. Every case is compiled and RUN before and after, so a
difference in what it prints is the proof that behaviour changed; then move_check is asked without a list."""
import pathlib,subprocess,shutil,os,sys
D=pathlib.Path('C:/cw/p1v_run/mini'); MC=os.environ.get('MC','C:/cw/p1v-target/mc.exe'); X='cartalith-native/crates/'
NF='pub mod near;\npub mod far;\n'
near='pub const LIMIT: i32 = 3;\npub fn max(a: i32, b: i32) -> i32 { a.max(b) + 100 }\npub trait Scale { fn scale(self) -> f64; }\nimpl Scale for f64 { fn scale(self) -> f64 { self * 2.0 } }\npub fn lerp(a: f64) -> f64 { a + 1.0 }\npub const KEY: &str = "near";\npub const W: usize = 4;\n'
far=near.replace('= 3','= 7').replace('+ 100','+ 200').replace('2.0','5.0').replace('+ 1.0','+ 9.0').replace('"near"','"far"').replace('usize = 4','usize = 9')
def ab(lib0,lib1,m1,main='fn main() { println!("{:?}", a::f()); }\n',more0={},more1={},toml={}):
    """a/src/lib.rs before and after; `m1` is the new file a/src/m.rs."""
    base={'a/src/near.rs':near,'a/src/far.rs':far,'b/src/main.rs':main}
    x={**base,'a/src/lib.rs':NF+lib0,**more0}; y={**base,'a/src/lib.rs':NF+lib1,**({'a/src/m.rs':m1} if m1 is not None else {}),**more1}
    return x,y
C={}
def mv(name,desc,use0,fn,use1,extra0='',extra1=''):
    C[name]=(desc,*ab(use0+fn+extra0,'mod m;\npub use m::f;\n'+extra1,use1+fn))
mv('h00','control: `.scale()` from the other trait','use near::Scale;\n','pub fn f() -> f64 { 2.0f64.scale() }\n','use crate::far::Scale;\n')
mv('h01','const pattern `Some(LIMIT)` whose import is missing: a binding that always matches','use near::LIMIT;\n','pub fn f() -> bool { if let Some(LIMIT) = Some(5) { true } else { false } }\n','')
mv('h02','`X if` arm: single const arm becomes catch-all','use near::LIMIT;\n','pub fn f() -> &\'static str { match 5 { LIMIT => "limit", _ => "other" } }\n','')
mv('h03','a name both bound and called, now from a glob of std','use near::max;\n','pub fn f() -> i32 { let max = max(1, 2); max }\n','use std::cmp::*;\n')
mv('h04','trait function called by path, `f64::scale(x)`','use near::Scale;\n','pub fn f() -> f64 { f64::scale(2.0) }\n','use crate::far::Scale;\n')
mv('h05','trait method called inside a macro\'s body','macro_rules! sc { ($e:expr) => { $e.scale() } }\nuse near::Scale;\n','pub fn f() -> f64 { sc!(2.0f64) }\n','use crate::far::Scale;\n')
C['h05']=(C['h05'][0],*ab('macro_rules! sc { ($e:expr) => { $e.scale() } }\nuse near::Scale;\npub fn f() -> f64 { sc!(2.0f64) }\n','macro_rules! sc { ($e:expr) => { $e.scale() } }\nmod m;\npub use m::f;\n','use crate::far::Scale;\npub fn f() -> f64 { sc!(2.0f64) }\n'))
mv('h06','a nested function in one block hides the outer name used in another','use near::lerp;\n','pub fn f() -> f64 { let a = { fn lerp(x: f64) -> f64 { x } lerp(1.0) }; a + lerp(1.0) }\n','use crate::far::lerp;\n')
mv('h07','a `use` in one block hides the outer name used in another','use near::lerp;\n','pub fn f() -> f64 { let a = { use std::convert::identity as lerp; lerp(1.0) }; a + lerp(1.0) }\n','use crate::far::lerp;\n')
C['h08']=('a glob inside a function; the step moves a `lerp` into the globbed module (only `moved` is printed)',
  {'a/src/near.rs':near,'a/src/far.rs':far,'b/src/main.rs':'fn main() { println!("{:?}", a::f()); }\n','a/src/geom.rs':'pub fn two() -> f64 { 2.0 }\n','a/src/old.rs':'pub fn lerp(a: f64) -> f64 { a * 50.0 }\n','a/src/lib.rs':NF+'pub mod geom;\npub mod old;\nuse near::lerp;\npub fn f() -> f64 { use crate::geom::*; lerp(two()) }\n'},
  {'a/src/near.rs':near,'a/src/far.rs':far,'b/src/main.rs':'fn main() { println!("{:?}", a::f()); }\n','a/src/geom.rs':'pub fn two() -> f64 { 2.0 }\npub fn lerp(a: f64) -> f64 { a * 50.0 }\n','a/src/old.rs':'','a/src/lib.rs':NF+'pub mod geom;\npub mod old;\nuse near::lerp;\npub fn f() -> f64 { use crate::geom::*; lerp(two()) }\n'})
PM='macro_rules! pair { ($k:ident : $v:expr) => { ($k, $v) } }\n'
C['h09']=('a const as a key before `:` in a macro call (json!({KEY: 1}) has this form)',*ab(PM+'use near::KEY;\npub fn f() -> (&\'static str, i32) { pair!(KEY: 1) }\n',PM+'mod m;\npub use m::f;\n','use crate::far::KEY;\npub fn f() -> (&\'static str, i32) { pair!(KEY: 1) }\n'))
c0='pub fn size() -> usize { if cfg!(test) { 4 } else { 4096 } }\n'
C['h10']=('`cfg!(test)` moved over a crate border: the tests now see the shipped value',
  {'a/src/lib.rs':c0+'#[cfg(test)]\nmod tests { #[test] fn t() { println!("size {}", super::size()); } }\n','b/src/lib.rs':'','b/src/main.rs':'fn main() {}\n'},
  {'a/src/lib.rs':'pub use b::size;\n#[cfg(test)]\nmod tests { #[test] fn t() { println!("size {}", super::size()); } }\n','b/src/lib.rs':c0,'b/src/main.rs':'fn main() {}\n'})
P='use near::Scale;\n'
C['h11']=('trait seen through a circle of globs (parent `pub use c::*`, child `use super::*`)',*ab('pub mod p;\npub use p::f;\n','pub mod p;\npub use p::f;\n',None,more0={'a/src/p.rs':'pub mod c;\npub use c::*;\npub use crate::near::Scale;\npub fn g() -> f64 { 1.0f64.sqrt().scale() }\n','a/src/p/c.rs':'use super::*;\npub fn f() -> f64 { 2.0f64.scale() }\n'},more1={'a/src/p.rs':'pub mod c;\npub use c::*;\npub use crate::far::Scale;\npub fn g() -> f64 { 1.0f64.sqrt().scale() }\n','a/src/p/c.rs':'use super::*;\npub fn f() -> f64 { 2.0f64.scale() }\n'}))
mv('h12','a path through a glob of std: `consts::PI` as f32 instead of f64','use std::f64::*;\n','pub fn f() -> f64 { consts::PI as f64 }\n','use std::f32::*;\n')
mv('h13','a width taken from a const by name inside a format string, `{:>W$}`','use near::W;\n','pub fn f() -> String { format!("{:>W$}", 1) }\n','use crate::far::W;\n')
S0='pub mod s {\n    pub struct S;\n    impl S {\n        %sfn scale(&self) -> f64 { self.one() * 70.0 }\n        pub fn one(&self) -> f64 { 1.0 }\n        pub fn go(&self) -> f64 { S::scale(self) }\n    }\n}\npub trait T { fn scale(&self) -> f64; }\nimpl T for s::S { fn scale(&self) -> f64 { 1.0 } }\npub fn f() -> f64 { s::S.scale() }\n'
C['h14']=('a private inherent method widened to pub takes over from the trait method of that name',*ab(S0%'',S0%'pub ',None))
C['h15']=('`type_name` of a moved type in an unmoved function',*ab('pub struct T;\npub fn f() -> &\'static str { std::any::type_name::<T>() }\n','mod m;\npub use m::T;\npub fn f() -> &\'static str { std::any::type_name::<T>() }\n','pub struct T;\n'))
C['h16']=('a data file moved with its text changed',
  {'a/src/lib.rs':'pub fn f() -> &\'static str { include_str!("../data/t.txt") }\n','a/data/t.txt':'one\n','b/src/main.rs':'fn main() { println!("{:?}", a::f()); }\n','b/src/lib.rs':''},
  {'a/src/lib.rs':'mod m;\npub use m::f;\n','a/src/m.rs':'pub fn f() -> &\'static str { include_str!("../data/t.txt") }\n','a/data/t.txt':'two\n','b/src/main.rs':'fn main() { println!("{:?}", a::f()); }\n','b/src/lib.rs':''})
nl='pub fn k() -> i32 { %d }\n'
C['h17']=('the new crate already knows another crate under the same dependency name (its manifest does not change)',
  {'near/src/lib.rs':nl%1,'far/src/lib.rs':nl%2,'a/src/lib.rs':'pub fn f() -> i32 { near::k() }\n','b/src/lib.rs':'pub fn x() -> i32 { near::k() }\n','c/src/main.rs':'fn main() { println!("{}", a::f()); }\n','_':'dep'},
  {'near/src/lib.rs':nl%1,'far/src/lib.rs':nl%2,'a/src/lib.rs':'pub use b::f;\n','b/src/lib.rs':'pub fn x() -> i32 { near::k() }\npub fn f() -> i32 { near::k() }\n','c/src/main.rs':'fn main() { println!("{}", a::f()); }\n','_':'dep'})
ov='pub fn f(x: u8) -> u8 { x + std::hint::black_box(10) }\n'
C['h18']=('a crate with overflow checks off in the profile (root manifest unchanged)',
  {'a/src/lib.rs':ov,'b/src/lib.rs':'','c/src/main.rs':'fn main() { println!("{:?}", std::panic::catch_unwind(|| a::f(250))); }\n','_':'prof'},
  {'a/src/lib.rs':'pub use b::f;\n','b/src/lib.rs':ov,'c/src/main.rs':'fn main() { println!("{:?}", std::panic::catch_unwind(|| a::f(250))); }\n','_':'prof'})
C['h19']=('an `edited` item: the listed edit is harmless, a name in it changed its meaning too',*ab('use near::lerp;\npub fn f() -> f64 { let _q = 1; lerp(1.0) }\n','mod m;\npub use m::f;\n','use crate::far::lerp;\npub fn f() -> f64 { let _q = 2; lerp(1.0) }\n'))
T='pub fn f() -> f64 { super::helper() }\n'
C['h20']=('a file included by #[path] in a test: `super::helper` there is another one, the module around it was renamed',
  {'a/src/lib.rs':'pub mod m;\npub fn helper() -> f64 { 1.0 }\n','a/src/m.rs':T,'a/tests/t.rs':'mod x { pub fn helper() -> f64 { 1.0 }\n #[path = "../../src/m.rs"] pub mod m; }\n#[test] fn t() { println!("size {}", x::m::f()); }\n','b/src/main.rs':'fn main() {}\n','b/src/lib.rs':''},
  {'a/src/lib.rs':'pub mod m;\npub fn helper() -> f64 { 1.0 }\n','a/src/m.rs':T,'a/tests/t.rs':'mod y { pub fn helper() -> f64 { 1.0 }\n #[path = "../../src/m.rs"] pub mod m; }\n#[test] fn t() { println!("size {}", y::m::f()); }\n','b/src/main.rs':'fn main() {}\n','b/src/lib.rs':''})
mv('h02b','control: enum variants whose glob import is missing','use E::*;\n','pub fn f() -> i32 { match E::B { A => 1, B => 2 } }\n','use crate::E;\n',extra0='pub enum E { A, B }\n',extra1='pub enum E { A, B }\n')
cy=lambda t:{'a/src/p.rs':f'pub mod c;\npub use c::*;\npub use crate::{t}::Scale;\n','a/src/p/c.rs':'use super::*;\npub fn f() -> f64 { 2.0f64.scale() }\n'}
C['h11']=('trait seen through a circle of globs, used in the child only',*ab('pub mod p;\npub use p::f;\n','pub mod p;\npub use p::f;\n',None,more0=cy('near'),more1=cy('far')))
C['h21']=('unmoved file: a name both bound and called, explicit import replaced by a glob of std',*ab('use near::max;\npub fn f() -> i32 { let max = max(1, 2); max }\n','use std::cmp::*;\npub fn f() -> i32 { let max = max(1, 2); max }\n',None))
C['h22']=('unmoved file: `use std::f64::*` becomes `use std::f32::*`',*ab('use std::f64::*;\npub fn f() -> f64 { consts::PI as f64 }\n','use std::f32::*;\npub fn f() -> f64 { consts::PI as f64 }\n',None))
mv('h23','the other way round: a binding becomes a comparison with an outside constant (E of std)','','#[allow(non_snake_case)]\npub fn f() -> bool { if let Some(E) = Some(5.0f64) { E > 0.0 } else { false } }\n','use std::f64::consts::E;\n')
mv('h24','control: the same with a constant of ours','','#[allow(non_snake_case)]\npub fn f() -> bool { if let Some(LIMIT) = Some(5) { LIMIT > 0 } else { false } }\n','use crate::near::LIMIT;\n')
C['h25']=('own type with both `Write`s of std: another outside trait (known blind spot of the table)',*ab('pub struct S(pub String);\nimpl std::fmt::Write for S { fn write_str(&mut self, _: &str) -> std::fmt::Result { self.0.push(\'F\'); Ok(()) } }\nimpl std::io::Write for S { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.push(\'I\'); Ok(b.len()) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } }\nuse std::fmt::Write;\npub fn f() -> String { let mut s = S(String::new()); let _ = write!(s, "x"); s.0 }\n','mod m;\npub use m::f;\npub struct S(pub String);\nimpl std::fmt::Write for S { fn write_str(&mut self, _: &str) -> std::fmt::Result { self.0.push(\'F\'); Ok(()) } }\nimpl std::io::Write for S { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.push(\'I\'); Ok(b.len()) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } }\n','use crate::S;\nuse std::io::Write;\npub fn f() -> String { let mut s = S(String::new()); let _ = write!(s, "x"); s.0 }\n'))
LIST={}
C['l01']=('list line `map i => j`: a local variable swapped for another',*ab('pub fn f() -> i32 { let i = 1; let j = 2; i * 10 + j }\n','pub fn f() -> i32 { let i = 1; let j = 2; j * 10 + j }\n',None)); LIST['l01']='map i => j'
C['l02']=('list line `map f64 => f32`: precision',*ab('pub fn f() -> String { format!("{}", 0.1 as f64 * 3.0) }\n','pub fn f() -> String { format!("{}", 0.1 as f32 * 3.0) }\n',None)); LIST['l02']='map f64 => f32'
W1='pub struct S { pub n: i32 }\npub struct W { pub s: S, pub n: i32 }\nimpl W { pub fn g(&self) -> i32 { %s } }\npub fn f() -> i32 { W { s: S { n: 1 }, n: 5 }.g() }\n'
C['l03']=('list line `self-prefix s`: one of two reads prefixed, both fields exist',*ab(W1%'self.n * 10 + self.n',W1%'self.s.n * 10 + self.n',None)); LIST['l03']='self-prefix s'
C['l04']=('list line `cfg - => cfg(not(test))` meant for f, covers g too',*ab('pub fn f() -> i32 { 1 }\npub fn g() -> i32 { 2 }\n','#[cfg(not(test))]\nmod m;\n#[cfg(not(test))]\npub use m::*;\n','pub fn f() -> i32 { 1 }\npub fn g() -> i32 { 2 }\n')); LIST['l04']='cfg - => cfg(not(test))'
C['l05']=('one `meaning` line, meant for f, covers g too',*ab('use near::lerp;\npub fn f() -> f64 { lerp(1.0) }\npub fn g() -> f64 { lerp(2.0) }\n','use far::lerp;\npub fn f() -> f64 { lerp(1.0) }\npub fn g() -> f64 { lerp(2.0) }\n',None)); LIST['l05']='meaning lerp() a/src/near.rs::lerp => a/src/far.rs::lerp'
C['l06']=('`edited f` listed for a harmless edit; f also calls another lerp now',C['h19'][1],C['h19'][2]); LIST['l06']='edited a/src/m.rs::f'
C['l07']=('`doc` line: any text',*ab('/// Never negative.\npub fn f() -> i32 { 1 }\n','/// Always negative.\npub fn f() -> i32 { 1 }\n',None)); LIST['l07']='doc a/src/lib.rs::f'
def toml(files):
    out={}; cr=sorted({f.split('/')[0] for f in files if '/' in f}); kind=files.get('_')
    out['Cargo.toml']='[workspace]\nresolver = "2"\nmembers = ["crates/*"]\n'+('[profile.dev.package.b]\noverflow-checks = false\n' if kind=='prof' else '')
    for c in cr:
        dep=''
        if kind=='dep': dep={'a':'near = { path = "../near" }\nb = { path = "../b" }\n','b':'near = { package = "far", path = "../far" }\n','c':'a = { path = "../a" }\n'}.get(c,'')
        elif kind=='prof': dep={'a':'b = { path = "../b" }\n','c':'a = { path = "../a" }\n'}.get(c,'')
        elif 'b/src/lib.rs' in files and 'include_str' not in files['a/src/lib.rs']+files.get('a/src/m.rs',''): dep={'a':'b = { path = "../b" }\n'}.get(c,'')
        else: dep={'b':'a = { path = "../a" }\n'}.get(c,'')
        out[f'crates/{c}/Cargo.toml']=f'[package]\nname = "{c}"\nversion = "0.1.0"\nedition = "2024"\n[dependencies]\n{dep}'
    return out
def run(*a,**k): return subprocess.run(a,cwd=D,capture_output=True,text=True,encoding='utf-8',**k)
env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/p1v-target/mini',CARGO_TERM_COLOR='never')
def put(files):
    for p in D.iterdir():
        if p.name!='.git': shutil.rmtree(p) if p.is_dir() else p.unlink()
    for f,t in {**{('cartalith-native/'+k):v for k,v in toml(files).items()},**{X+k:v for k,v in files.items() if k!='_'}}.items():
        q=D/f; q.parent.mkdir(parents=True,exist_ok=True); q.write_text(t,newline='\n',encoding='utf-8')
    test=any('#[test]' in v for v in files.values())
    r=subprocess.run(['cargo','test' if test else 'run','-q','-j','3','--offline',*(['--','--nocapture'] if test else [])],cwd=D/'cartalith-native',env=env,capture_output=True,text=True,encoding='utf-8')
    (D/'cartalith-native/Cargo.lock').unlink(missing_ok=True)
    run('git','add','-A'); run('git','commit','-qm','x','--allow-empty')
    out=[l for l in r.stdout.splitlines() if l.startswith('size')] if test else r.stdout.strip().splitlines()
    return (' '.join(out) if r.returncode==0 else 'NO BUILD '+' '.join(l for l in r.stderr.splitlines() if 'error' in l)[:160]), [l for l in r.stderr.splitlines() if l.startswith('warning') and 'generated' not in l]
if __name__=='__main__':
    D.mkdir(exist_ok=True); run('git','init','-q'); run('git','config','user.name','x'); run('git','config','user.email','x@x'); run('git','config','core.autocrlf','false')
    for n,(d,x,y) in C.items():
        if len(sys.argv)>1 and n not in sys.argv[1:]: continue
        a,_=put(x); b,w=put(y)
        (D.parent/'mini.list').write_text(LIST.get(n,'')+'\n',encoding='utf-8'); r=run(MC,'commits','HEAD~1','HEAD','--list','C:/cw/p1v_run/mini.list')
        need=[l for l in r.stdout.splitlines() if l.startswith(('NOT LISTED','RED','STALE','listed'))]; note=[l for l in r.stdout.splitlines() if l.startswith('note') and not any(z in l for z in ('comment','items:','files changed','moved ','named as'))]
        print(f'{n}\t{d}\n    prints {a!r} -> {b!r}\n    move_check: {"GREEN" if r.returncode==0 else "NOT GREEN" if r.returncode==1 else "CRASH "+r.stderr[-200:]}\n    '+'\n    '.join(need+note+['rustc '+z for z in dict.fromkeys(w)])+'\n',flush=True)
