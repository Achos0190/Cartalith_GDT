import sys
p=sys.argv[1]
s=open(p,newline='').read()
a="                let mut times = Vec::new();\r\n"
assert s.count(a)==1
s=s.replace(a,a+"                let _ = cartalith_noise::prof_tmp_take();\r\n")
b="{} tiles, {reps} reps)\", times.len());\r\n"
assert s.count(b)==1
s=s.replace(b,b+"""                let mut tot = [0u64; 6];\r
                for (seed, e) in cartalith_noise::prof_tmp_take() {\r
                    for i in 0..6 { tot[i] += e[i]; }\r
                    println!("MEMO {tag} x{k} conform{conform:02x} seed {seed}: calls {} hit64 {:.3} hit256 {:.3} hit1024 {:.3} same_as_last {:.3}", e[0], e[1] as f64 / e[0] as f64, e[2] as f64 / e[0] as f64, e[3] as f64 / e[0] as f64, e[4] as f64 / e[0] as f64);\r
                }\r
                println!("MEMOTOT {tag} x{k} conform{conform:02x}: calls {} hit64 {:.3} hit256 {:.3} hit1024 {:.3} same_as_last {:.3}", tot[0], tot[1] as f64 / tot[0] as f64, tot[2] as f64 / tot[0] as f64, tot[3] as f64 / tot[0] as f64, tot[4] as f64 / tot[0] as f64);\r
""")
open(p,'w',newline='').write(s)
