
    /// ATTACK 1: two lakes joined by a change and parted again.
    #[test]
    fn v_joined_and_parted() {
        let two = water(&[(6, 4..8), (6, 10..30)]);
        let one = water(&[(6, 4..30)]);
        let mut b = LabelBridge::new();
        run(&mut b, &two, false);
        b.auto_edit(&at(&b, 6.0, 6.5)).unwrap().label.name = "Pond".into();
        run(&mut b, &one, false);
        println!("V1 joined: {:?}", b.auto_all().map(|(k, l, _)| (k, l.name.clone())).collect::<Vec<_>>());
        run(&mut b, &two, false);
        println!("V1 parted: {:?}", b.auto_all().map(|(k, l, _)| (k, l.name.clone())).collect::<Vec<_>>());
    }

    /// ATTACK 2: both named, joined, parted.
    #[test]
    fn v_both_named() {
        let two = water(&[(6, 4..8), (6, 10..30)]);
        let one = water(&[(6, 4..30)]);
        let mut b = LabelBridge::new();
        run(&mut b, &two, false);
        b.auto_edit(&at(&b, 6.0, 6.5)).unwrap().label.name = "Pond".into();
        b.auto_edit(&at(&b, 20.0, 6.5)).unwrap().label.name = "Great".into();
        run(&mut b, &one, false);
        println!("V2 joined: {:?}", b.auto_all().map(|(k, l, _)| (k, l.name.clone())).collect::<Vec<_>>());
        run(&mut b, &two, false);
        println!("V2 parted: {:?} stored {:?}", b.auto_all().map(|(k, l, _)| (k, l.name.clone())).collect::<Vec<_>>(), b.overrides.keys().collect::<Vec<_>>());
    }

    /// ATTACK 3: a reset while another stored edit waits on the same lake.
    #[test]
    fn v_reset_brings_the_waiting_one() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), false);
        b.auto_edit(&at(&b, 4.5, 2.5)).unwrap().label.name = "West".into();
        b.auto_edit(&at(&b, 37.0, 2.5)).unwrap().label.name = "East".into();
        run(&mut b, &planet(), true);
        println!("V3 halves: {} {}", shown(&b, 4.5, 2.5).0, shown(&b, 37.0, 2.5).0);
        let turned = water(&[(2, 14..29), (6, 30..40), (6, 0..2), (10, 30..38), (14, 30..35)]);
        for (x, dx) in [(4.5, 20.0), (37.0, -20.0)] {
            let k = at(&b, x, 2.5);
            let mut o = b.overrides.remove(&k).unwrap();
            o.label.x += dx;
            let (name, x, y) = lake_key(&k).unwrap();
            b.overrides.insert(format!("water|{name}|{:.2}|{y:.2}", x + dx), o);
        }
        run(&mut b, &turned, true);
        let k = at(&b, 21.5, 2.5);
        println!("V3 whole: {}", shown(&b, 21.5, 2.5).0);
        b.auto_reset(&k);
        run(&mut b, &turned, true);
        println!("V3 after Reset and a run: {}", shown(&b, 21.5, 2.5).0);
    }

    /// ATTACK 4: one side reset while the other side's label is not on the map (culled, or a class cap).
    #[test]
    fn v_reset_with_a_culled_side() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), true);
        for x in [4.5, 37.0] {
            let k = at(&b, x, 2.5);
            b.auto_edit(&k).unwrap().label.name = "Mirror".into();
        }
        b.gen_settings.max_per_class[LabelClass::Water.index()] = 2;
        run(&mut b, &planet(), true);
        println!("V4 capped: {:?}", b.auto_all().map(|(k, ..)| k).collect::<Vec<_>>());
        let k = b.auto_all().find(|(_, l, _)| l.name == "Mirror").unwrap().0;
        b.auto_reset(&k);
        b.gen_settings.max_per_class[LabelClass::Water.index()] = 200;
        run(&mut b, &planet(), true);
        println!("V4 after Reset: {} {}", shown(&b, 4.5, 2.5).0, shown(&b, 37.0, 2.5).0);
    }
