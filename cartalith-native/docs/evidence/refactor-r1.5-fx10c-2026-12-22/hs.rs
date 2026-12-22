// Input: node writes Math.pow(p/3000,0.4) for p 1..60000, Math.ceil(Math.log2(n)) for n 1..65536, Math.pow(1.05,n) for n 0..12, as f64.
use std::io::Read;use std::hint::black_box as bb;fn main(){let mut b=vec![];std::io::stdin().read_to_end(&mut b).unwrap();let g=|k:usize|f64::from_le_bytes(b[k*8..k*8+8].try_into().unwrap());
let cl=|s:f64|s.min(3.0).max(0.6);let v:Vec<usize>=(1..=60000).filter(|&p|cl(bb(p as f64/3000.0).powf(0.4))!=cl(g(p-1))).collect();println!("harbour_scale differs for populations {v:?}");
let l:Vec<usize>=(1..=65536).filter(|&p|bb(p as f64).log2().ceil()!=g(60000+p-1)).collect();println!("ceil(log2 n), n 1..65536, differs at {l:?}");
let t:Vec<usize>=(0..=12).filter(|&n|bb(1.05f64).powi(n as i32)!=g(125536+n)).collect();println!("1.05^n powi against Math.pow differs at n {t:?}");}
