"""Applies C-6b's switch-on to the tree it is run in (cartalith-native/). Each edit must match exactly once."""
import re
G='crates/cartalith-godot/'
def edit(p,reps):
    s=open(p,encoding='utf8',newline='').read(); crlf='\r\n' in s; s=s.replace('\r\n','\n')
    for a,b in reps:
        assert s.count(a)==1,(p,a[:80],s.count(a)); s=s.replace(a,b)
    if crlf: s=s.replace('\n','\r\n')
    open(p,'w',encoding='utf8',newline='').write(s)
def last(p,rx,add):
    """appends `add` to the end of the one list that `rx` finds"""
    s=open(p,encoding='utf8',newline='').read(); m=re.findall(rx,s); assert len(m)==1,(p,rx,len(m))
    s=re.sub(rx,lambda k:k.group(1)+add+k.group(2),s); open(p,'w',encoding='utf8',newline='').write(s)
edit(G+'src/params.rs',[
("    p.crater.physical_model = true;\n","""    p.crater.physical_model = true;
    // R1.5 C-6b (owner Ruling LC items 11, 20 and 34): each crater starts at the measured depth for its size and wears by its own age
    // and by the ground it struck (`CraterParams::own_age`). Off in `WorldParams::defaults`; a fix, so on for saved worlds too
    // (`R15_FIXES`). Not a user control (`NOT_OFFERED`).
    p.crater.own_age = true;
"""),
("""    // MORPHOLOGICAL wear, 0-1 and unitless: how worn craters look, uniformly
    // across the population. NOT an elapsed time, and not `surface_age_myr`
    // below, which is a geological age in Myr. It multiplies the physical
    // degradation term rather than replacing it -- see `stamp_one_crater`.
""","""    // How fast craters wear, 0-1 and unitless (`crater_age::slider_speed`, owner Ruling LC items 20 and 29): 0.5 the chosen speeds,
    // 0 a quarter of them, 1 four times; never none. NOT an elapsed time, and not `surface_age_myr` below, which is a geological
    // age in Myr. Without `crater.own_age` it shallows every crater alike instead (`DECISIONS.md` §7l-i).
"""),
("""        get_fn: |p| Value::Num(p.crater.surface_age_myr), set_fn: |p, v| p.crater.surface_age_myr = v },
""","""        get_fn: |p| Value::Num(p.crater.surface_age_myr), set_fn: |p, v| p.crater.surface_age_myr = v },
    // R1.5 C-6b's switch: ON at the app boundary and for every save (`R15_FIXES`), OFF in `WorldParams::defaults`. A row so a save
    // records which rule wore its craters. Not offered (`NOT_OFFERED`).
    ParamSpec { key: "crater.own_age", group: "volcanism", kind: Kind::Bool, min: 0.0, max: 1.0, step: 1.0,
        label: "Craters wear by their own age and ground", unit: "", reference_control: "",
        get_fn: |p| Value::Bool(p.crater.own_age), set_fn: |p, v| p.crater.own_age = v != 0.0 },
"""),
("""    ("crater.surface_age_myr", ""),
""","""    ("crater.surface_age_myr", ""),
    // Port-only (R1.5 C-6b); the reference wears no crater.
    ("crater.own_age", ""),
"""),
])
last(G+'src/params.rs',r'(pub const NOT_OFFERED: &\[&str\] = &\[[^\]]*)(\];)',', "crater.own_age"')
s=open(G+'src/params.rs',encoding='utf8',newline='').read(); m=re.search(r'pub const R15_FIXES: &\[&str\] = &\[([^\]]*)\];',s); assert m
s=s.replace(m.group(0),'pub const R15_FIXES: &[&str] = &['+(m.group(1)+', ' if m.group(1) else '')+'"crater.own_age"];'); open(G+'src/params.rs','w',encoding='utf8',newline='').write(s)
edit(G+'src/param_catalogue.rs',[
('''    "volc.maar_water_sites",
];''','''    "volc.maar_water_sites",
    // R1.5 C-6b: how its craters wear; on for every world of the app (`params::R15_FIXES`).
    "crater.own_age",
];'''),
('("crater.age", "Raise: older, shallower, infilled craters. Lower: crisp young craters with central peaks."),','("crater.age", "How fast craters wear down. 0.5 is normal, 0 a quarter of that speed, 1 four times. Raise: shallower, fewer visible craters. Lower: old craters stay clearer. Never stops the wear."),'),
])
T=G+'tests/params_it/'
last(T+'param_catalogue.rs',r'(assert_eq!\(params::NOT_OFFERED, &\[[^\]]*)(\])',', "crater.own_age"')
edit(T+'param_catalogue.rs',[
('assert_eq!(params::PARAMS.len(), 200, "registry rows counted 2026-12-20 (199 until','assert_eq!(params::PARAMS.len(), 201, "registry rows counted 2026-12-22 (200 until `crater.own_age`, R1.5 C-6b, not offered, 2026-12-22; 199 until'),
('''        assert!(params::LOADS_WHEN_ABSENT.iter().any(|(key, v)| key == k && *v == params::Value::Bool(false)), "{k} loads off from an older save");
''','''        // A fix of R1.5 loads on whatever the save says (`params::R15_FIXES`); every other one loads off from an older save.
        let off_when_absent = params::LOADS_WHEN_ABSENT.iter().any(|(key, v)| key == k && *v == params::Value::Bool(false));
        assert!(off_when_absent != params::R15_FIXES.contains(k), "{k} loads off from an older save, or is a fix that never does");
'''),
])
for f in ('project_round_trip.rs','save_round_trip.rs'):
    edit(T+f,[("    let mut p = WorldParams::defaults(24, 15, 24601);\n    p.map_width_km = 640.0;","    let mut p = WorldParams::defaults(24, 15, 24601);\n    // R1.5 C-6b: the app runs every world with it, and opening a save never turns it off (`params::R15_FIXES`).\n    p.crater.own_age = true;\n    p.map_width_km = 640.0;")])
edit(G+'tests/params_mapping.rs',[('''    assert!(app.volc.exclude_transform && !parity.volc.exclude_transform, "§7l-ii ruling 1");
''','''    assert!(app.crater.own_age && !parity.crater.own_age, "craters by their own age and ground, R1.5 C-6b, Ruling LC items 11 and 34");
    assert!(app.volc.exclude_transform && !parity.volc.exclude_transform, "§7l-ii ruling 1");
''')])
edit('crates/cartalith-engine/src/lib.rs',[('''    /// **`false` here and in the app** until its switch-on commit (approved, Ruling LC item 34). It has no `PARAMS` row on purpose: a row
    /// would write `false` into every project saved meanwhile (`REFACTOR_PLAN.md` D-2). Temporary (Ruling LE).
''','''    /// **`false` here and `true` in `cartalith_godot::params::defaults`** (`DECISIONS.md` §7p), and on for every saved world
    /// (`params::R15_FIXES`). Hidden (`params::NOT_OFFERED`). Temporary (Ruling LE).
''')])
