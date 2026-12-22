use cartalith_jsmath::*; use std::io::BufRead; use std::hint::black_box as bb; use std::collections::BTreeMap;
fn main(){ let same=|a:f64,b:f64|a.to_bits()==b.to_bits()||(a.is_nan()&&b.is_nan());
 let mut t:BTreeMap<String,(u32,i32,u32,Vec<String>)>=BTreeMap::new();
 for l in std::io::stdin().lock().lines(){let l=l.unwrap();let c:Vec<&str>=l.trim().split('\t').collect();let g=|i:usize|f64::from_bits(u64::from_str_radix(c[i],16).unwrap());let(a,b,v)=(bb(g(1)),bb(g(2)),g(3));
  let (h,s)=match c[0]{"sin"=>(Some(js_sin(a)),a.sin()),"cos"=>(Some(js_cos(a)),a.cos()),"atan2"=>(Some(js_atan2(a,b)),a.atan2(b)),"log"=>(Some(js_log(a)),a.ln()),"log10"=>(Some(js_log10(a)),a.log10()),"acos"=>(Some(js_acos(a)),a.acos()),"pow"=>(None,a.powf(b)),"tan"=>(None,a.tan()),"log2"=>(None,a.log2()),_=>panic!()};
  let e=t.entry(c[0].into()).or_default();e.0+=1; match h{None=>e.1=-1,Some(h)=>if !same(h,v){e.1+=1;println!("HELPER {} ({a:?},{b:?}) helper {h:?} v8 {v:?}",c[0])}} if !same(s,v){e.2+=1;e.3.push(if c[0]=="pow"||c[0]=="atan2"{format!("({a:?},{b:?})")}else{format!("{a:?}")});}
  if c[0]=="pow"&&b.fract()==0.0&&b.abs()<=5.0&&!same(a.powi(b as i32),v){println!("POWI ({a:?},{b}) powi {:?} v8 {v:?}",a.powi(b as i32));}}
 println!("function\targuments\thelper differs from V8\tstd differs from V8\twhere std differs");
 for (k,e) in t{println!("{k}\t{}\t{}\t{}\t{}",e.0,if e.1<0{"no helper".into()}else{e.1.to_string()},e.2,e.3.join(" "));}}
