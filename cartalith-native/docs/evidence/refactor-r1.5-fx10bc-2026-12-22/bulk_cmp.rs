mod libm; use std::io::Read; use std::hint::black_box as bb;
pub fn js_hypot(_:f64,_:f64)->f64{0.0}
fn main(){let mut b=vec![];std::io::stdin().read_to_end(&mut b).unwrap();let mut t=std::collections::BTreeMap::<u64,(u32,u32,u32,Vec<String>)>::new();
for c in b.chunks(32){let g=|j:usize|f64::from_le_bytes(c[j*8..j*8+8].try_into().unwrap());let(f,x,y,v)=(g(0) as u64,bb(g(1)),bb(g(2)),g(3));
let (h,s)=match f/10{0=>(libm::js_pow(x,y),x.powf(y)),1=>(libm::js_tan(x),x.tan()),_=>(libm::js_log2(x),x.log2())};
let ne=|a:f64|a.to_bits()!=v.to_bits()&&!(a.is_nan()&&v.is_nan());let e=t.entry(f).or_default();e.0+=1;e.1+=ne(h) as u32;e.2+=ne(s) as u32;if ne(h)&&e.3.len()<4{e.3.push(format!("{x:e},{y:e}: V8 {v:e} helper {h:e}"));}}
println!("set\targs\thelper differs\tstd differs");for(f,e) in t{println!("{f}\t{}\t{}\t{}\t{:?}",e.0,e.1,e.2,e.3)}}
