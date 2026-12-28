"""Second check: small cases against the mended rules. Uses mini.py's runner; same proof: compiled and run before and after."""
import sys; sys.argv=[sys.argv[0]]+sys.argv[1:]
src=open('C:/cw/p1v_run/mini.py',encoding='utf-8').read(); head,tail=src.split("if __name__=='__main__':")
exec(head); old=set(C); LIST.clear(); C.clear()
# --- when a name counts as local
MM='macro_rules! matches { ($e:expr, $p:pat) => { { let _ = $e; false } } }\n'
C['n01']=('own macro `matches!` in scope now, and the item has a local `matches`',*ab('pub fn f() -> bool { let matches = matches!(5, 1..=9); matches }\n'+MM,MM+'mod m;\npub use m::f;\n','pub fn f() -> bool { let matches = matches!(5, 1..=9); matches }\n'))
C['n02']=('control n01 without the local',*ab('pub fn f() -> bool { let x = matches!(5, 1..=9); x }\n'+MM,MM+'mod m;\npub use m::f;\n','pub fn f() -> bool { let x = matches!(5, 1..=9); x }\n'))
MV='macro_rules! vec { ($($e:expr),*) => { [$($e),*, 0].to_vec() } }\n'
C['n03']=('own macro `vec!` was in scope and is not any more, local `vec`',*ab(MV+'pub fn f() -> usize { let vec = vec![1, 2]; vec.len() }\n','mod m;\npub use m::f;\n'+MV+'pub fn g() -> usize { vec![1].len() }\n','pub fn f() -> usize { let vec = vec![1, 2]; vec.len() }\n'))
# --- methods and types: nothing resolves an inherent method
AB='pub struct A;\npub struct B;\nimpl A { pub fn cost(&self) -> i32 { %d } }\nimpl B { pub fn cost(&self) -> i32 { %d } }\npub fn f() -> i32 { A.cost() * 10 + B.cost() }\n'
C['n04']=('two types with a method of one name: the bodies change places (pasted into the other impl)',*ab(AB%(1,2),AB%(2,1),None))
AT='pub struct A;\npub struct B;\npub trait N { fn n(&self) -> i32; }\nimpl N for A { fn n(&self) -> i32 { %d } }\nimpl N for B { fn n(&self) -> i32 { %d } }\npub fn f() -> i32 { A.n() * 10 + B.n() }\n'
C['n05']=('the same with one trait implemented for two types',*ab(AT%(1,2),AT%(2,1),None))
AC='pub struct A;\npub struct B;\nimpl A { pub const CAP: i32 = %d; }\nimpl B { pub const CAP: i32 = %d; }\npub fn f() -> i32 { A::CAP * 10 + B::CAP }\n'
C['n06']=('the same with an associated constant',*ab(AC%(1,2),AC%(2,1),None))
# --- T5: methods from W to its session S
W0='pub struct S { pub n: i32 }\nimpl S { pub fn cap(&self) -> i32 { 9 } pub const K: i32 = 9; }\npub struct W { pub s: S, pub n: i32 }\n'
C['n07']=('T5: a method moves from W to S and calls `self.cap()`, which both have',*ab(W0+'impl W { pub fn cap(&self) -> i32 { 1 } pub fn run(&self) -> i32 { self.cap() } }\npub fn f() -> i32 { W { s: S { n: 1 }, n: 1 }.run() }\n',W0+'impl W { pub fn cap(&self) -> i32 { 1 } }\nimpl S { pub fn run(&self) -> i32 { self.cap() } }\npub fn f() -> i32 { W { s: S { n: 1 }, n: 1 }.s.run() }\n',None)); LIST['n07']='edited a/src/lib.rs::f 1 difference'
C['n08']=('T5: the same with `Self::K`',*ab(W0+'impl W { pub const K: i32 = 1; pub fn run(&self) -> i32 { Self::K } }\npub fn f() -> i32 { W { s: S { n: 1 }, n: 1 }.run() }\n',W0+'impl W { pub const K: i32 = 1; }\nimpl S { pub fn run(&self) -> i32 { Self::K } }\npub fn f() -> i32 { W { s: S { n: 1 }, n: 1 }.s.run() }\n',None)); LIST['n08']='edited a/src/lib.rs::f 1 difference'
C['n09']=('T5: the same with a field both have (`self.n`)',*ab(W0+'impl W { pub fn run(&self) -> i32 { self.n } }\npub fn f() -> i32 { W { s: S { n: 1 }, n: 5 }.run() }\n',W0+'impl S { pub fn run(&self) -> i32 { self.n } }\npub fn f() -> i32 { W { s: S { n: 1 }, n: 5 }.s.run() }\n',None)); LIST['n09']='edited a/src/lib.rs::f 1 difference'
UP='pub struct S { pub n: i32 }\npub struct W { pub s: S, pub n: i32 }\nmod other;\nimpl W { pub fn set(&mut self) { %s = 7; } }\npub fn f() -> i32 { let mut w = W { s: S { n: 1 }, n: 1 }; w.set(); w.get() }\n'
G='use super::W;\nimpl W { pub fn get(&self) -> i32 { self.n } }\n'
C['n10']=('T5: `unprefixed` in another file of the same type: set writes `self.s.n`, get in other.rs reads `self.n`',*ab(UP%'self.n',UP%'self.s.n',None,more0={'a/src/other.rs':G},more1={'a/src/other.rs':G})); LIST['n10']='self-prefix s'
C['n11']=('control n10 in one file',*ab((UP%'self.n').replace('mod other;\n','')+G.replace('use super::W;\n',''),(UP%'self.s.n').replace('mod other;\n','')+G.replace('use super::W;\n',''),None)); LIST['n11']='self-prefix s'
C['n12']=('T5: `unprefixed` through another name than self (`let w = self; w.n`)',*ab(UP.replace('mod other;\n','')%'self.n'+'impl W { pub fn get(&self) -> i32 { let w = self; w.n } }\n',UP.replace('mod other;\n','')%'self.s.n'+'impl W { pub fn get(&self) -> i32 { let w = self; w.n } }\n',None)); LIST['n12']='self-prefix s'
TR='pub struct W;\npub struct S;\npub trait R { fn read(&self) -> i32; }\nimpl R for W { fn read(&self) -> i32 { 70 } }\n'
C['n13']=('T5: an inherent method leaves W; a forgotten caller falls through to the trait method of that name',*ab(TR+'impl W { pub fn read(&self) -> i32 { 1 } }\npub fn f() -> i32 { W.read() }\n',TR+'impl S { pub fn read(&self) -> i32 { 1 } }\npub fn f() -> i32 { W.read() }\n',None))
DO='pub struct D(&\'static str);\nimpl Drop for D { fn drop(&mut self) { print!("{} ", self.0); } }\n'
C['n14']=('T5: a field goes into the session struct and drops in another order',*ab(DO+'pub struct S;\npub struct W { a: D, b: D }\npub fn f() -> i32 { let _w = W { a: D("a"), b: D("b") }; 1 }\n',DO+'pub struct S { b: D }\npub struct W { s: S, a: D }\npub fn f() -> i32 { let _w = W { s: S { b: D("b") }, a: D("a") }; 1 }\n',None))
# --- a file that is included
T='pub fn f() -> f64 { super::helper() }\n'
inc=lambda m,o:'mod x { pub fn helper() -> f64 { 1.0 } %s }\nmod y { pub fn helper() -> f64 { 5.0 } %s }\nuse %s::m::f;\n#[test] fn t() { println!("size {}", f()); }\n'%(('#[path = "../../src/m.rs"] pub mod m;',"") if m=='x' else ('','#[path = "../../src/m.rs"] pub mod m;'))[:2]%() if False else None
def incl(m):
    p='#[path = "../../src/m.rs"] pub mod m;'
    return f'mod x {{ pub fn helper() -> f64 {{ 1.0 }} {p if m=="x" else ""} }}\nmod y {{ pub fn helper() -> f64 {{ 5.0 }} {p if m=="y" else ""} }}\nuse {m}::m::f;\n#[test] fn t() {{ println!("size {{}}", f()); }}\n'
L='pub mod m;\npub fn helper() -> f64 { 1.0 }\n'; Bx={'b/src/main.rs':'fn main() {}\n','b/src/lib.rs':''}
C['n15']=('an included file goes under another module of the same test program: `super::helper` is another one there',{'a/src/lib.rs':L,'a/src/m.rs':T,'a/tests/t.rs':incl('x'),**Bx},{'a/src/lib.rs':L,'a/src/m.rs':T,'a/tests/t.rs':incl('y'),**Bx})
# --- outside traits
WS='pub struct S(pub String);\nimpl std::fmt::Write for S { fn write_str(&mut self, _: &str) -> std::fmt::Result { self.0.push(\'F\'); Ok(()) } }\nimpl std::io::Write for S { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.push(\'I\'); Ok(b.len()) } fn flush(&mut self) -> std::io::Result<()> { Ok(()) } }\n'
FW='pub fn f() -> String { let mut s = S(String::new()); let _ = write!(s, "x"); s.0 }\n'
C['n16']=('`write!` means io::Write now; the new module names `Write` in another function, so no `trait` line',*ab(WS+'use std::fmt::Write;\n'+FW,WS+'mod m;\npub use m::f;\n','use crate::S;\nuse std::io::Write;\npub fn other(_: &mut dyn Write) {}\n'+FW,more0={'a/src/m.rs':'use std::io::Write;\npub fn other(_: &mut dyn Write) {}\n'})); C['n16'][1]['a/src/lib.rs']=C['n16'][1]['a/src/lib.rs']+'mod m;\n'
DW='pub struct I;\nimpl I { pub fn write_str(&mut self, _: &str) -> Result<(), std::fmt::Error> { print!("inner "); Ok(()) } }\npub struct S(pub I);\nimpl std::ops::Deref for S { type Target = I; fn deref(&self) -> &I { &self.0 } }\nimpl std::ops::DerefMut for S { fn deref_mut(&mut self) -> &mut I { &mut self.0 } }\nimpl std::fmt::Write for S { fn write_str(&mut self, _: &str) -> std::fmt::Result { print!("outer "); Ok(()) } }\n'
C['n17']=('an outside trait is no longer imported; the method behind Deref takes the call',*ab(DW+'use std::fmt::Write;\npub fn f() -> i32 { let mut s = S(I); let _ = s.write_str("x"); 1 }\n',DW+'mod m;\npub use m::f;\n','use crate::*;\npub fn f() -> i32 { let mut s = S(I); let _ = s.write_str("x"); 1 }\n')); LIST['n17']='glob a::m crate'
# --- edited: the count, and what stands beside it
E0='pub fn f() -> i32 { let q = 1; let r = 2; q * 0 + r }\n'
C['n18']=('`edited f 1 difference` was meant for q; a second edit three tokens on is the same difference',*ab(E0,E0.replace('q = 1','q = 5').replace('r = 2','r = 3'),None)); LIST['n18']='edited a/src/lib.rs::f 1 difference'
C['n19']=('`edited f 1 difference` was meant for q; that edit is undone and r edited instead',*ab(E0,E0.replace('r = 2','r = 3'),None)); LIST['n19']='edited a/src/lib.rs::f 1 difference'
# --- together: the dropped `name` lines
TW='pub mod x { pub fn h() -> i32 { 1 } pub fn g() -> i32 { h() } }\npub mod y { pub fn h() -> i32 { 2 } pub fn g() -> i32 { h() } }\n'
C['n20']=('twins: both modules move to one file, and the two `h` change places on the way',*ab(TW+'pub fn f() -> i32 { x::g() * 10 + y::g() }\n','mod m;\npub use m::*;\npub fn f() -> i32 { x::g() * 10 + y::g() }\n',TW.replace('{ 1 }','{ 0 }').replace('{ 2 }','{ 1 }').replace('{ 0 }','{ 2 }')))
C['n21']=('twins: the two whole modules change names on the way',*ab(TW+'pub fn f() -> i32 { x::g() * 10 + y::g() }\n','mod m;\npub use m::*;\npub fn f() -> i32 { x::g() * 10 + y::g() }\n',TW.replace('mod x','mod z').replace('mod y','mod x').replace('mod z','mod y')))
# --- runtime reads of the place
C['n22']=('`std::env::var("CARGO_PKG_NAME")` read at run time, over a crate border',{'a/src/lib.rs':'pub fn n() -> String { std::env::var("CARGO_PKG_NAME").unwrap() }\n#[test] fn t() { println!("size {}", n()); }\n','b/src/lib.rs':'','b/src/main.rs':'fn main() {}\n'},{'a/src/lib.rs':'pub use b::n;\n','b/src/lib.rs':'pub fn n() -> String { std::env::var("CARGO_PKG_NAME").unwrap() }\n#[test] fn t() { println!("size {}", n()); }\n','b/src/main.rs':'fn main() {}\n'})
M2='macro_rules! matches { ($e:expr, $p:pat) => { false } }\n'
C['n23']=('n01 with a macro whose body holds no name, so the count of names is the same',*ab('pub fn f() -> bool { let matches = matches!(5, 1..=9); matches }\n'+M2,M2+'mod m;\npub use m::f;\n','pub fn f() -> bool { let matches = matches!(5, 1..=9); matches }\n'))
C['n24']=('a type alias of the same name in the new module (`Real` f64, f32)',*ab('type Real = f64;\npub fn f() -> Real { 0.1 as Real * 3.0 }\n','type Real = f64;\nmod m;\npub fn f() -> Real { m::f() as Real }\n','type Real = f32;\npub fn f() -> Real { 0.1 as Real * 3.0 }\n')); LIST['n24']='added type a/src/m.rs::Real\nadded fn a/src/lib.rs::f\nname Real -> a/src/m.rs::Real'
IN='pub mod q { pub fn lerp(a: f64) -> f64 { a * 50.0 } }\n'
C['n25']=('a listed `edited`: the edit puts a name in another block, where the nested `lerp` is the one meant',*ab('use near::lerp;\npub fn f() -> f64 { let a = { fn lerp(x: f64) -> f64 { x } lerp(1.0) }; a + lerp(1.0) }\n','use near::lerp;\npub fn f() -> f64 { let a = { fn lerp(x: f64) -> f64 { x } lerp(1.0) + lerp(1.0) }; a }\n',None)); LIST['n25']='edited a/src/lib.rs::f 1 difference'
C['n26']=('T5: a tuple of two calls, `self-prefix s`, and one read keeps `self.` in a closure of the same method',*ab((UP%'self.n').replace('mod other;\n','')+'impl W { pub fn get(&self) -> i32 { (|w: &W| w.n)(self) } }\n',(UP%'self.s.n').replace('mod other;\n','')+'impl W { pub fn get(&self) -> i32 { (|w: &W| w.n)(self) } }\n',None)); LIST['n26']='self-prefix s'
GD='pub struct S { pub n: i32 }\nimpl S { pub fn set(&mut self) { self.n = 7; } }\npub struct W { pub s: S, pub n: i32 }\n'
C['n27']=('T5: the field is copied to S and stays in W; the moved method writes S, all others read W',*ab('pub struct W { pub n: i32 }\nimpl W { pub fn set(&mut self) { self.n = 7; }\npub fn get(&self) -> i32 { self.n } }\npub fn f() -> i32 { let mut w = W { n: 1 }; w.set(); w.get() }\n',GD+'impl W { pub fn get(&self) -> i32 { self.n } }\npub fn f() -> i32 { let mut w = W { s: S { n: 1 }, n: 1 }; w.s.set(); w.get() }\n',None)); LIST['n27']='self-prefix s'
FE=lambda c:f'#[derive(Debug, Default)]\npub struct P {{ pub a: i32, pub b: i32 }}\npub struct Q {{ pub a: i32, pub b: i32 }}\nimpl From<Q> for P {{ fn from(q: Q) -> P {{ P {{ a: q.a, b: q.b }} }} }}\nimpl From<(i32, i32)> for P {{ fn from(q: (i32, i32)) -> P {{ P {{ a: q.0, b: q.{c} }} }} }}\npub fn f() -> P {{ (1, 2).into() }}\n'
C['n28']=('two impls of one trait for one type, an edit in the second only',*ab(FE(1),FE(0),None))
Tm='#[test] fn t() { println!("size {}", 1); }\n'; B0={'b/src/main.rs':'fn main() {}\n','b/src/lib.rs':''}
C['n29']=('T7-a commit 1: `mod tests` to a file that starts with `#![cfg(any())]`: the tests are gone',{'a/src/lib.rs':'#[cfg(test)]\nmod tests {\n'+Tm+'}\n',**B0},{'a/src/lib.rs':'#[cfg(test)]\nmod tests;\n','a/src/tests.rs':'#![cfg(any())]\n'+Tm,**B0})
C['n30']=('`extern crate far as near` in the crate root: another crate under the old name',{'near/src/lib.rs':nl%1,'far/src/lib.rs':nl%2,'a/src/lib.rs':'pub fn f() -> i32 { near::k() }\n','c/src/main.rs':'fn main() { println!("{}", a::f()); }\n','_':'two'},{'near/src/lib.rs':nl%1,'far/src/lib.rs':nl%2,'a/src/lib.rs':'extern crate far as near;\nmod m;\npub use m::f;\n','a/src/m.rs':'use crate::near;\npub fn f() -> i32 { near::k() }\n','c/src/main.rs':'fn main() { println!("{}", a::f()); }\n','_':'two'})
C['n31']=('`use far as near` in the new module',{'near/src/lib.rs':nl%1,'far/src/lib.rs':nl%2,'a/src/lib.rs':'pub fn f() -> i32 { near::k() }\n','c/src/main.rs':'fn main() { println!("{}", a::f()); }\n','_':'two'},{'near/src/lib.rs':nl%1,'far/src/lib.rs':nl%2,'a/src/lib.rs':'mod m;\npub use m::f;\n','a/src/m.rs':'use far as near;\npub fn f() -> i32 { near::k() }\n','c/src/main.rs':'fn main() { println!("{}", a::f()); }\n','_':'two'})
AN='fn t(n: &str) -> bool { print!("{n} "); true }\npub fn f() -> bool { !t("a") %s &t("b") }\n'
C['n32']=('`a & &b` becomes `a &&b`: the second call is no longer made',*ab(AN%'& ',(AN%'&').replace('& &t','&&t') if False else AN.replace('%s &t','&& t')%() if False else AN.replace('%s &t','&&t'),None))
C['n33']=('own trait imported `as _` from the other module',*ab('use near::Scale as _;\npub fn f() -> f64 { 2.0f64.scale() }\n','mod m;\npub use m::f;\n','use crate::far::Scale as _;\npub fn f() -> f64 { 2.0f64.scale() }\n'))
C['n34']=('the same through a glob of a module that re-exports it `as _`',*ab('mod tr { pub use crate::near::Scale as _; }\nuse tr::*;\npub fn f() -> f64 { 2.0f64.scale() }\n','mod tr { pub use crate::far::Scale as _; }\nuse tr::*;\npub fn f() -> f64 { 2.0f64.scale() }\n',None))
NM='macro_rules! inner { () => { lerp(1.0) } }\nmacro_rules! outer { () => { inner!() } }\n'
C['n35']=('a name in the body of a macro that a macro calls',*ab(NM+'use near::lerp;\npub fn f() -> f64 { outer!() }\n',NM+'mod m;\npub use m::f;\n','use crate::far::lerp;\npub fn f() -> f64 { outer!() }\n'))
IW=lambda s,k: 'pub struct S { pub a: i32, pub b: i32 }\npub struct W { %s }\nimpl W { fn new() -> W { W { %s } } }\npub fn f() -> i32 { let w = W::new(); %s * 10 + %s }\n'%s
C['n36']=('T5: a value changes while the field goes into the session: hidden in the listed `edited new`',*ab(IW(('a: i32, b: i32, c: i32','a: 1, b: 2, c: 3','w.a','w.b'),0),IW(('s: S, c: i32','s: S { a: 2, b: 2 }, c: 3','w.s.a','w.s.b'),0),None)); LIST['n36']='added struct a/src/lib.rs::S\nedited a/src/lib.rs::W 1 difference\nedited a/src/lib.rs::W::new 1 difference\nedited a/src/lib.rs::f 2 differences'
big=lambda k,z: 'pub fn f() -> i64 { let mut s = 0i64; '+''.join(f's += {i*k}; ' for i in range(1100))+f'if s > {z} {{ 1 }} else {{ 0 }} }}\n'
C['n37']=('`rewritten` in the list: a table of 1100 numbers is written anew, and a limit beside it changes',*ab(big(1,5),big(2,5*10**9),None)); LIST['n37']='rewritten a/src/lib.rs::f'
C['n38']=('a moved method widened with its type: private helper `go` of the new type\'s own trait stays',*ab('mod q { pub struct A; impl A { fn go(&self) -> i32 { 5 } pub fn x(&self) -> i32 { self.go() } } }\npub trait G { fn go(&self) -> i32; }\nimpl G for q::A { fn go(&self) -> i32 { 1 } }\npub fn f() -> i32 { q::A.go() + q::A.x() * 0 }\n','mod q { pub struct A; impl A { pub(crate) fn go(&self) -> i32 { 5 } pub fn x(&self) -> i32 { self.go() } } }\npub trait G { fn go(&self) -> i32; }\nimpl G for q::A { fn go(&self) -> i32 { 1 } }\npub fn f() -> i32 { q::A.go() + q::A.x() * 0 }\n',None))
C['n39']=('order of two `#[derive]`d fields through a moved struct with a field pair changed',*ab('#[derive(Debug, PartialEq, PartialOrd)]\npub struct P { a: i32, b: i32 }\npub fn f() -> bool { P { a: 1, b: 2 } < P { a: 2, b: 1 } }\n','mod m;\npub use m::*;\npub fn f() -> bool { P { a: 1, b: 2 } < P { a: 2, b: 1 } }\n','#[derive(Debug, PartialEq, PartialOrd)]\npub struct P { pub b: i32, pub a: i32 }\n'))
C['n40']=('the two bodies of a pair under opposite cfgs change places',*ab('#[cfg(debug_assertions)]\npub fn g() -> i32 { 1 }\n#[cfg(not(debug_assertions))]\npub fn g() -> i32 { 2 }\npub fn f() -> i32 { g() }\n','#[cfg(debug_assertions)]\npub fn g() -> i32 { 2 }\n#[cfg(not(debug_assertions))]\npub fn g() -> i32 { 1 }\npub fn f() -> i32 { g() }\n',None))
FS='#[test] fn t() { let Ok(s) = std::fs::read_to_string("data/t.txt") else { println!("size skipped"); return }; println!("size {}", s.len()); }\n'
C['n41']=('a moved test reads `data/t.txt` relative to its crate and returns early when it is not there',{'a/src/lib.rs':FS,'a/data/t.txt':'one\n','b/src/lib.rs':'pub fn x() {}\n','b/src/main.rs':'fn main() {}\n'},{'a/src/lib.rs':'','a/data/t.txt':'one\n','b/src/lib.rs':'pub fn x() {}\n'+FS,'b/src/main.rs':'fn main() {}\n'})
_toml=toml
def toml(files):
    o=_toml(files)
    if files.get('_')=='two':
        for c,d in {'a':['near','far'],'c':['a']}.items(): o[f'crates/{c}/Cargo.toml']+=''.join(f'{x} = {{ path = "../{x}" }}\n' for x in d)
    return o
exec("if __name__=='__main__':"+tail)
