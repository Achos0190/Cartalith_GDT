fn main() {
    let (mut n, mut bad, mut std_bad, mut shown) = ([0; 2], [0; 2], [0; 2], 0);
    let mut out = String::new();
    for (i, l) in std::fs::read_to_string("C:/cw/fxv/node.txt").unwrap().lines().enumerate() {
        let v: Vec<&str> = l.split(' ').collect();
        let (x, want) = (f64::from_bits(u64::from_str_radix(v[1], 16).unwrap()), u64::from_str_radix(v[2], 16).unwrap());
        let k = usize::from(v[0] == "p");
        let (got, std) = if k == 1 { (cartalith_jsmath::js_pow(2.0, x), 2f64.powf(x)) } else { (cartalith_jsmath::js_tanh(x), x.tanh()) };
        let same = |g: f64| g.to_bits() == want || (g.is_nan() && f64::from_bits(want).is_nan());
        n[k] += 1;
        bad[k] += usize::from(!same(got));
        std_bad[k] += usize::from(!same(std));
        if !same(got) && shown < 12 { shown += 1; println!("{} x {x:e} ({}) ours {got:e} node {:e}", v[0], v[1], f64::from_bits(want)); }
        if i % 131 == 0 && x.is_finite() && got.is_finite() { out.push_str(&format!("{} {} {:016x}\n", v[0], v[1], got.to_bits())); }
    }
    std::fs::write("C:/cw/fxv/some.txt", out).unwrap();
    println!("tanh: {} arguments, ours unlike node {}, std unlike node {}; 2^x: {}, {}, {}", n[0], bad[0], std_bad[0], n[1], bad[1], std_bad[1]);
}
