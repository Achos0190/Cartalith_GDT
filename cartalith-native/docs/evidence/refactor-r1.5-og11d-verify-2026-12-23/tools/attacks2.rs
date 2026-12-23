
    /// ATTACKS on the second form (printed, judged by the reader).
    #[test]
    fn v2_attacks() {
        let two = water(&[(6, 4..8), (6, 10..30)]);
        let near = water(&[(6, 4..8), (6, 11..32)]);
        let one = water(&[(6, 4..30)]);
        let all = |b: &LabelBridge| b.auto_all().map(|(_, l, h)| format!("{}@{},{}{}", l.name, l.x, l.y, if h { " hidden" } else { "" })).collect::<Vec<_>>();
        let fresh = |pond: bool, great: bool| {
            let mut b = LabelBridge::new();
            run(&mut b, &two, false);
            let (p, g) = (at(&b, 6.0, 6.5), at(&b, 20.0, 6.5));
            if pond { b.rename_lake(&p, "Pond"); }
            if great { b.rename_lake(&g, "Great"); }
            b
        };
        for (pond, great) in [(true, false), (true, true)] {
            let mut b = fresh(pond, great);
            run(&mut b, &one, false);
            println!("A1 joined {pond} {great}: {:?} waits {:?}", all(&b), waits(&b));
            let k = at(&b, 17.0, 6.5);
            b.rename_lake(&k, "Big");
            run(&mut b, &two, false);
            println!("A1 renamed Big, parted: {:?} waits {:?}", all(&b), waits(&b));
        }
        let mut b = fresh(true, false);
        run(&mut b, &one, false);
        let k = at(&b, 17.0, 6.5);
        change(&mut b, &k, |o| o.hidden = true);
        run(&mut b, &two, false);
        println!("A2 hidden while joined, parted: {:?}", all(&b));
        let mut b = fresh(true, false);
        run(&mut b, &one, false);
        change(&mut b, &k, |o| (o.label.x, o.label.y) = (25.0, 9.0));
        println!("A3 moved while joined: {:?}", all(&b));
        run(&mut b, &two, false);
        println!("A3 parted: {:?}", all(&b));
        for (what, then) in [("the same", &two), ("nearly the same", &near)] {
            let mut b = fresh(true, true);
            run(&mut b, &one, false);
            println!("A4 joined {:?}", all(&b));
            b.auto_reset(&k);
            run(&mut b, &one, false);
            println!("A4 reset: {:?} waits {:?}", all(&b), waits(&b));
            b = crate::project_bridge::labels_saved_and_opened(&b);
            run(&mut b, then, false);
            println!("A4 parted, {what}: {:?} waits {:?}", all(&b), waits(&b));
        }
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), true);
        let w = at(&b, 4.5, 2.5);
        b.rename_lake(&w, "");
        println!("A5 empty: {:?}", all(&b));
        b = crate::project_bridge::labels_saved_and_opened(&b);
        run(&mut b, &planet(), true);
        println!("A5 reopened: {:?}", all(&b));
        println!("A5 reset {} {:?} stored {}", b.auto_reset(&w), all(&b), b.overrides.len());
        // Lock and hide mixed, both lakes, joined and parted.
        let mut b = fresh(false, false);
        let (p, g) = (at(&b, 6.0, 6.5), at(&b, 20.0, 6.5));
        b.style.locks.insert(p.clone(), (7.0, 7.0));
        change(&mut b, &p, |o| o.hidden = true);
        change(&mut b, &g, |o| (o.label.x, o.label.y) = (22.0, 8.0));
        let locks = |b: &LabelBridge| b.auto_all().map(|(k, ..)| b.lock_of(&k)).collect::<Vec<_>>();
        println!("A7 {:?} {:?}", all(&b), locks(&b));
        run(&mut b, &one, false);
        println!("A7 joined {:?} {:?} waits {:?}", all(&b), locks(&b), waits(&b));
        run(&mut b, &two, false);
        println!("A7 parted {:?} {:?}", all(&b), locks(&b));
        // The mark dropped by a build that does not know it.
        let mut b = fresh(true, true);
        run(&mut b, &one, false);
        b.auto_reset(&k);
        b.overrides.values_mut().for_each(|o| o.quiet = None);
        run(&mut b, &one, false);
        println!("A8 mark dropped: {:?}", all(&b));
    }
