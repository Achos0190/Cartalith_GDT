//! Reads `tanh.js`'s pairs: how many answers of `js_tanh` and of std differ from node's.
#[path = "C:/cw/t8/cartalith-native/crates/cartalith-jsmath/src/libm/tanh.rs"] mod tanh; use std::io::Read;
fn main(){let mut b=vec![];std::io::stdin().read_to_end(&mut b).unwrap();let(mut n,mut h,mut s)=(0,0,0);for c in b.chunks(16){let g=|j:usize|f64::from_le_bytes(c[j*8..j*8+8].try_into().unwrap());let(x,v)=(g(0),g(1));
let ne=|a:f64|a.to_bits()!=v.to_bits()&&!(a.is_nan()&&v.is_nan());n+=1;h+=ne(tanh::js_tanh(x)) as u32;s+=ne(std::hint::black_box(x).tanh()) as u32;}println!("{n} arguments, js_tanh differs on {h}, std on {s}")}
