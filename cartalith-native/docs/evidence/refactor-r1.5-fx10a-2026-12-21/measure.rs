#![allow(dead_code)]
#[path="js/mod.rs"] mod js; use js::*;
use std::io::Write; use std::hint::black_box; use std::time::Instant;
struct R(u64); impl R{fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0.wrapping_mul(0x2545F4914F6CDD1D)} fn f(&mut self)->f64{(self.n()>>11) as f64/(1u64<<53) as f64} fn r(&mut self,a:f64,b:f64)->f64{a+(b-a)*self.f()} fn i(&mut self,a:i64,b:i64)->i64{a+(self.n()%((b-a) as u64)) as i64}}
fn row(name:&str,n:u64,d64:u64,out:u64){println!("{name:<58} n={n:<9} f64 differs {:>7.3}%  stored/decided differs {out} ({:.2e})",100.0*d64 as f64/n as f64,out as f64/n as f64);}
fn main(){
 let mut r=R(88172645463325252);
 // dump for node
 let mut f=std::fs::File::create("d.bin").unwrap(); let mut buf=vec![];
 for k in 0..400000{let s=[1.0,1e-3,1e-6,2000.0][k%4]; let (a,b)=(r.r(-s,s),r.r(-s,s)); let c=if k%2==0{1.0}else{r.r(-s,s)}; let e=[r.r(-40.0,5.0),r.r(-2.0,2.0),r.r(-700.0,700.0),r.r(-1e-3,1e-3)][k/2%4];
  for v in [a,b,c,js_hypot(a,b),js_hypot3(a,b,c),e,js_exp(e),a.hypot(b),e.exp()]{buf.extend(v.to_le_bytes())}} f.write_all(&buf).unwrap();
 let n=20_000_000u64;
 // smooth-ish terrain gradients: neighbours differ by up to 0.05 height units
 macro_rules! t{($name:expr,$n:expr,$b:block)=>{{let (mut d,mut o)=(0u64,0u64);for _ in 0..$n{let (x,y):(bool,bool)=$b;d+=x as u64;o+=y as u64;}row($name,$n,d,o);}}}
 let g=|r:&mut R|{let b=r.r(0.42,0.95);let mut q=||(b+r.r(-0.025,0.025)) as f32 as f64;(q(),q(),q(),q())};
 t!("slope cost 1+50 s^2 -> f32 (travel/enhanced/mixed)",n,{let(a,b,c,d)=g(&mut r);let (x,y)=((a-b)*0.5,(c-d)*0.5);let(s,j)=(x.hypot(y),js_hypot(x,y));(s!=j,(1.0+50.0*s*s) as f32!=(1.0+50.0*j*j) as f32)});
 t!("build_soil_fertility (2 exps) -> f32",n,{let t=r.r(-40.0,40.0) as f32 as f64;let m=r.f() as f32 as f64;let sl=r.r(0.0,8.0) as f32 as f64;let a=0.4+0.6*(r.f() as f32 as f64);let e1=-((t-18.0)*(t-18.0))/600.0;let e2=-sl/1.5;let (s,j)=(e1.exp()*m*0.7*e2.exp()*a,js_exp(e1)*m*0.7*js_exp(e2)*a);(s!=j,s as f32!=j as f32)});
 t!("build_water_access exp(-d/lam) -> f32",n,{let d=r.r(0.0,60.0) as f32 as f64;let(s,j)=((-d/8.0).exp(),js_exp(-d/8.0));(s!=j,s as f32!=j as f32)});
 t!("build_carrying_capacity -> f32",n,{let t=r.r(-40.0,40.0) as f32 as f64;let so=r.f() as f32 as f64;let w=0.25+0.75*(r.f() as f32 as f64);let e=-((t-18.0)*(t-18.0))/800.0;let(s,j)=(so*e.exp()*w,so*js_exp(e)*w);(s!=j,s as f32!=j as f32)});
 t!("build_npp -> f32",n,{let t=r.r(-40.0,40.0) as f32 as f64;let p=(r.f() as f32 as f64)*3000.0;let a=|e:fn(f64)->f64|(3000.0/(1.0+e(1.315-0.119*t))).min(3000.0*(1.0-e(-0.000664*p)));let(s,j)=(a(f64::exp),a(js_exp));(s!=j,s as f32!=j as f32)});
 t!("suitability logistic -> f32",n,{let z=r.r(-1.0,2.0);let a=|e:fn(f64)->f64|1.0/(1.0+e(-6.0*(z-0.5)));let(s,j)=(a(f64::exp),a(js_exp));(s!=j,s as f32!=j as f32)});
 t!("copper exp -> f32",n,{let d=r.r(0.0,200.0) as f32 as f64;let(s,j)=((-d/20.0).exp()*0.8,js_exp(-d/20.0)*0.8);(s!=j,s as f32!=j as f32)});
 t!("village accept prob vs mulberry32 draw (rng>=p)",n,{let d=js_hypot(r.r(0.0,20.0).round()*0.5,r.r(0.0,20.0).round()*0.5);let u=(r.n()>>32) as f64/4294967296.0;let(s,j)=((-d/9.0).exp(),js_exp(-d/9.0));(s!=j,(u>=s)!=(u>=j))});
 t!("sat_cap 0.16 exp(.058T) (f64, then f32 moisture)",n,{let t=r.r(-40.0,40.0) as f32 as f64;let(s,j)=(0.16*(0.058*t).exp(),0.16*js_exp(0.058*t));(s!=j,s as f32!=j as f32)});
 t!("deflect_flow gap stage, m random -> f32",n,{let a=r.r(-3.0,3.0) as f32 as f64;let b=r.r(-3.0,3.0) as f32 as f64;let m:f64=r.r(0.45,2.4);let(s,j)=(a.hypot(b),js_hypot(a,b));(s!=j,(a/s*(s*m)) as f32!=(a/j*(j*m)) as f32)});
 t!("deflect_flow gap stage, m = 0.45 (lower clamp) -> f32",n,{let a=r.r(-3.0,3.0) as f32 as f64;let b=r.r(-3.0,3.0) as f32 as f64;let m:f64=0.45;let(s,j)=(a.hypot(b),js_hypot(a,b));(s!=j,(a/s*(s*m)) as f32!=(a/j*(j*m)) as f32)});
 t!("deflect_flow gap stage, m = 2.4 (upper clamp) -> f32",n,{let a=r.r(-3.0,3.0) as f32 as f64;let b=r.r(-3.0,3.0) as f32 as f64;let m:f64=2.4;let(s,j)=(a.hypot(b),js_hypot(a,b));(s!=j,(a/s*(s*m)) as f32!=(a/j*(j*m)) as f32)});
 t!("build_wind cap u*=cap/m -> f32",n,{let a=r.r(-9.0,9.0);let b=r.r(-9.0,9.0);let(s,j)=(a.hypot(b),js_hypot(a,b));(s!=j,(a*(5.4/s)) as f32!=(a*(5.4/j)) as f32)});
 t!("build_wind zonal: zx=1,my=.35/.15,step 3 -> f32",4,{let my=[0.35,0.15,-0.35,-0.15][(r.n()%4) as usize];let(s,j)=(1f64.hypot(my),js_hypot(1.0,my));(s!=j,(3.0/s) as f32!=(3.0/j) as f32||(my/s*3.0) as f32!=(my/j*3.0) as f32)});
 t!("rug exp in compute_height -> f32",n,{let a=r.f() as f32 as f64;let e=-a*(1.0+0.6*6.0);let h=r.r(0.2,0.8);let nv=r.r(-0.5,0.5);let(s,j)=(h+0.22*nv*(0.25+0.75*e.exp()),h+0.22*nv*(0.25+0.75*js_exp(e)));(e.exp()!=js_exp(e),s as f32!=j as f32)});
 t!("volcano/crater cone d/r -> f32 add",n,{let(cx,cy)=(r.r(0.0,30.0),r.r(0.0,30.0));let dx=r.i(0,60) as f64-cx;let dy=r.i(0,60) as f64-cy;let(s,j)=(dx.hypot(dy),js_hypot(dx,dy));let h=r.r(0.3,0.9);let a=|d:f64|(h+0.4*(1.0-(d/60.0).min(1.0)).powf(1.4)) as f32;(s!=j,a(s)!=a(j))});
 t!("crater: integer centre, d<r and t band flips",n,{let dx=r.i(0,60) as f64;let dy=r.i(0,60) as f64;let R_=r.r(2.0,60.0);let(s,j)=(dx.hypot(dy),js_hypot(dx,dy));(s!=j,(s<R_)!=(j<R_))});
 t!("stress_edge normal: C,S -> f32 accumulator",n,{let(nx,ny)=(r.r(-200.0,200.0),r.r(-200.0,200.0));let(vx,vy)=(r.r(-2.0,2.0),r.r(-2.0,2.0));let(s,j)=(nx.hypot(ny),js_hypot(nx,ny));let c=|l:f64|((vx*(nx/l)+vy*(ny/l)) as f32,(vx*(-ny/l)+vy*(nx/l)) as f32);(s!=j,c(s)!=c(j))});
 t!("stress_edge: |S|>1.5|C| transform flip",n,{let(nx,ny)=(r.r(-200.0,200.0),r.r(-200.0,200.0));let(vx,vy)=(r.r(-2.0,2.0),r.r(-2.0,2.0));let(s,j)=(nx.hypot(ny),js_hypot(nx,ny));let c=|l:f64|((-vx*(ny/l)+vy*(nx/l)).abs()>1.5*(vx*(nx/l)+vy*(ny/l)).abs());(s!=j,c(s)!=c(j))});
 t!("droplet step dx/len (f64 position, carried)",n,{let(a,b)=(r.r(-0.05,0.05),r.r(-0.05,0.05));let(s,j)=(a.hypot(b),js_hypot(a,b));(s!=j,a/s!=a/j||b/s!=b/j)});
 t!("shade: nested hypot(hypot) vs js_hypot3 -> 1/len",n,{let(a,b)=(r.r(-1.5,1.5),r.r(-1.5,1.5));let(s,j)=(a.hypot(b).hypot(1.0),js_hypot3(a,b,1.0));(s!=j,((0.7/s) as f32)!=((0.7/j) as f32))});
 t!("render slope_at -> f32",n,{let(a,b,c,d)=g(&mut r);let(x,y)=((a-b)*0.5,(c-d)*0.5);let(s,j)=(x.hypot(y),js_hypot(x,y));(s!=j,s as f32!=j as f32)});
 t!("materialWeights exp(-1.5 sl)",n,{let e=-1.5*r.f();(e.exp()!=js_exp(e),e.exp() as f32!=js_exp(e) as f32)});
 // discrete: integer offsets
 for m in [8i64,16,32,64,128,256]{let mut by:std::collections::HashMap<i64,Vec<(i64,i64)>>=Default::default();for a in 0..m{for b in 0..m{by.entry(a*a+b*b).or_default().push((a,b));}}
  let(mut ties,mut split_js,mut split_std)=(0u64,0u64,0u64);let mut ex=None;let mut sq=0;
  for v in by.values(){for i in 0..v.len(){let (a,b)=(v[i].0 as f64,v[i].1 as f64);if (a*a+b*b).sqrt()!=js_hypot(a,b){sq+=1}for k in i+1..v.len(){let(c,d)=(v[k].0 as f64,v[k].1 as f64);ties+=1;if js_hypot(a,b)!=js_hypot(c,d){split_js+=1;if ex.is_none_or(|(e,_,_):(i64,_,_)|v[i].0*v[i].0+v[i].1*v[i].1<e){ex=Some((v[i].0*v[i].0+v[i].1*v[i].1,v[i],v[k]))}}if a.hypot(b)!=c.hypot(d){split_std+=1}}}}
  println!("offsets [0,{m})^2: sqrt!=V8 on {sq}/{}; equal-distance pairs {ties}: V8 splits {split_js}, std hypot splits {split_std}; nearest split {ex:?}",m*m);}
 // swap symmetry + D8
 let mut d8=0;for a in -1..=1{for b in -1..=1{if (a as f64).hypot(b as f64)!=js_hypot(a as f64,b as f64){d8+=1}}}println!("D8 disagreements {d8}/9");
 // min radius at which d>R differs (integer offsets and integer R), sqrt vs V8
 let mut first=None;'o:for q in 1i64..400{for a in 0..=q{let b2=q*q-a*a;let b=(b2 as f64).sqrt() as i64;if b*b==b2&&js_hypot(a as f64,b as f64)!=q as f64{first=Some((q,a,b));break 'o}}}println!("first integer radius with a split rim {first:?}");
 // timing
 let xs:Vec<(f64,f64)>=(0..4096).map(|_|(r.r(-0.05,0.05),r.r(-0.05,0.05))).collect();
 let mut tm=|name:&str,f:&dyn Fn(f64,f64)->f64|{let mut v:Vec<f64>=(0..21).map(|_|{let t=Instant::now();let mut s=0.0;for _ in 0..500{for &(a,b) in &xs{s+=f(black_box(a),black_box(b));}}black_box(s);t.elapsed().as_nanos() as f64/(500.0*4096.0)}).collect();v.sort_by(f64::total_cmp);println!("{name:<14} ns/call median {:.2} (min {:.2} max {:.2})",v[10],v[0],v[20]);};
 tm("std hypot",&|a,b|a.hypot(b));tm("js_hypot",&|a,b|js_hypot(a,b));tm("std exp",&|a,b|(a*30.0+b).exp());tm("js_exp",&|a,b|js_exp(a*30.0+b));
}
