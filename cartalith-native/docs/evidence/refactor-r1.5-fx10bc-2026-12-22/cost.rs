mod libm; pub fn js_hypot(_:f64,_:f64)->f64{0.0}
use std::hint::black_box as bb; use std::time::Instant;
fn main(){let v:Vec<f64>=(0..200000).map(|i|0.001+(i as f64)*7.77e-5).collect();
let t=|n:&str,f:&dyn Fn(f64)->f64|{let mut r:Vec<f64>=(0..21).map(|_|{let s=Instant::now();for &x in &v{bb(f(bb(x)));}s.elapsed().as_nanos() as f64/v.len() as f64}).collect();r.sort_by(f64::total_cmp);println!("{n}: {:.1} ns ({:.1} to {:.1})",r[10],r[0],r[20]);};
t("std pow",&|x|x.powf(0.45));t("fdlibm pow",&|x|libm::js_pow(x,0.45));t("std tan",&|x|x.tan());t("js_tan",&|x|libm::js_tan(x));t("std log2",&|x|x.log2());t("js_log2",&|x|libm::js_log2(x));
let mut d=0;for i in 0..4000000u32{let x=0.0001+i as f64*1.1e-5;let e=[0.25,0.45,0.5,0.7,1.6][i as usize%5];d+=(x.powf(e) as f32!=libm::js_pow(x,e) as f32) as u32;}println!("fdlibm pow vs std as f32: {d} of 4000000");}
