    #[test]
    #[ignore]
    fn cb3_he_probe() {
        for &(seed, gw, gh) in &[(123_456u64, 160usize, 102usize), (4242, 320, 204), (810_621, 320, 204), (31337, 320, 204)] {
            for arm in ["ii", "il+ki", "app"] {
                let mut p = WorldParams::defaults(gw, gh, seed);
                p.map_width_km = 3200.0;
                p.world_structure.enabled = true;
                apply_world_structure_derivation(&mut p);
                (p.tect.planet_window, p.tect.belt_zones, p.tect.belt_causal) = (true, true, true);
                (p.hypsometry_earth, p.hypsometry_ii) = (true, true);
                if arm != "ii" {
                    (p.hypsometry_il, p.hypsometry_ki) = (true, true);
                }
                if arm == "app" {
                    (p.tect.orogen_relief, p.tect.high_ceiling) = (true, true);
                }
                let Some(b) = belt_envelope(&p) else {
                    println!("PROBE s{seed} {arm}: no belt");
                    continue;
                };
                let ws = generate_terrain(&p);
                let mpu = p.peak_m / (1.0 - b.sea);
                let (mn, mx) = b.raw0.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, c), &v| (a.min(f64::from(v)), c.max(f64::from(v))));
                let n0 = |i: usize| (f64::from(b.raw0[i]) - mn) / (mx - mn);
                let nu = |i: usize| (f64::from(b.under[i]) - mn) / (mx - mn);
                let belt: Vec<usize> = (0..ws.field.len()).filter(|&i| b.env_m[i] > 1000.0 && f64::from(ws.field[i]) > ws.sea_level).collect();
                let plain: Vec<usize> = (0..ws.field.len()).filter(|&i| b.env_m[i].abs() < 1.0 && f64::from(b.ground[i]) > b.sea).collect();
                let med = |v: Vec<f64>| median_of(v);
                println!(
                    "PROBE s{seed} {arm}: belt n {} | S0 {:.0} under {:.0} L {:.0} E {:.0} h {:.0} h-E {:.0} | plain S0 {:.0} L {:.0} h {:.0} | peak {:.0}",
                    belt.len(),
                    med(belt.iter().map(|&i| (n0(i) - b.sea) * mpu).collect()),
                    med(belt.iter().map(|&i| (nu(i) - b.sea) * mpu).collect()),
                    med(belt.iter().map(|&i| (f64::from(b.ground[i]) - b.sea) * mpu).collect()),
                    med(belt.iter().map(|&i| f64::from(b.env_m[i])).collect()),
                    med(belt.iter().map(|&i| (f64::from(ws.field[i]) - ws.sea_level) * mpu).collect()),
                    med(belt.iter().map(|&i| (f64::from(ws.field[i]) - ws.sea_level) * mpu - f64::from(b.env_m[i])).collect()),
                    med(plain.iter().map(|&i| (n0(i) - b.sea) * mpu).collect()),
                    med(plain.iter().map(|&i| (f64::from(b.ground[i]) - b.sea) * mpu).collect()),
                    med(plain.iter().map(|&i| (f64::from(ws.field[i]) - ws.sea_level) * mpu).collect()),
                    p.peak_m,
                );
            }
        }
    }

