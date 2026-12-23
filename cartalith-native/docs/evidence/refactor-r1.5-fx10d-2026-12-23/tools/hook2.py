"""hook2.py on|off: one test program that can use the platform's pow (FX_STDPOW=1), save the bench world's grids (FX_SAVE=dir) and read chosen ones back (FX_SWAP=flow,temp FX_FROM=dir)."""
import sys,os
R='C:/cw/t8/cartalith-native/crates/'; F='C:/cw/t8-target/fx10d/'
E={'cartalith-jsmath/src/libm/pow.rs':[('    ieee754_pow(x, y)\n}','    static STD: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("FX_STDPOW").is_some());\n    if *STD { return x.powf(y); }\n    ieee754_pow(x, y)\n}')],
'cartalith-godot/src/device_stage_bench.rs':[('            let mut hc = 0xcbf2_9ce4_8422_2325u64;\n','''            let mut hc = 0xcbf2_9ce4_8422_2325u64;
            if let Ok(d) = std::env::var("FX_CIV") {
                let mut t = String::new();
                for s in civ.iter().flat_map(|c| c.settlements.iter()) { t.push_str(&format!("S {s:?}\\n")); }
                for s in civ.iter().flat_map(|c| c.ways.iter()) { t.push_str(&format!("W {s:?}\\n")); }
                std::fs::write(format!("{d}/civ.txt"), t).unwrap();
                for (n, v) in [("field", &*ws.field), ("flow", &*ws.flow_discharge)] { std::fs::write(format!("{d}/{n}.f32"), v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
            }
''')],
'cartalith-godot/src/lod_tile_bench.rs':[('        let ws = cartalith_engine::generate_terrain(&p);\n','''        if std::env::var("FX_TAG").is_ok_and(|t| t != tag) { continue; }
        let mut ws = cartalith_engine::generate_terrain(&p);
        let save = std::env::var("FX_SAVE").ok(); let swap = std::env::var("FX_SWAP").unwrap_or_default(); let from = std::env::var("FX_FROM").unwrap_or_default();
        println!("PEAK {:?}", p.peak_m);
        for n in ["field", "temp", "rain", "flow"] {
            let v: &mut Vec<f32> = match n { "field" => std::sync::Arc::make_mut(&mut ws.field), "temp" => std::sync::Arc::make_mut(&mut ws.temperature), "rain" => std::sync::Arc::make_mut(&mut ws.rainfall), _ => std::sync::Arc::make_mut(&mut ws.flow_discharge) };
            if let Some(d) = &save { std::fs::write(format!("{d}/{n}.f32"), v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap(); }
            if swap.split(',').any(|s| s == n) { *v = std::fs::read(format!("{from}/{n}.f32")).unwrap().chunks(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect(); }
        }
''')]}
for p,prs in E.items():
    b=F+os.path.basename(p)+'.orig'
    if sys.argv[1]=='on':
        s=open(R+p,encoding='utf8',newline='').read(); open(b,'w',encoding='utf8',newline='').write(s); nl='\r\n' if '\r\n' in s else '\n'
        for x,y in prs: x=x.replace('\n',nl); assert s.count(x)==1,(p,s.count(x)); s=s.replace(x,y.replace('\n',nl))
        open(R+p,'w',encoding='utf8',newline='').write(s)
    else: open(R+p,'w',encoding='utf8',newline='').write(open(b,encoding='utf8',newline='').read())
