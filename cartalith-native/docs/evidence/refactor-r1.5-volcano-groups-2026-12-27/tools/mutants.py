"""This lane's mutants, one per rule, constant and wire. Each is an exact replacement that must be found once; the test named beside it must go red (a build error does not count);
the files are put back in `finally` and compared. Mutants with the same batch number are built together, never two in one batch that the same test guards or that change what the other's test measures (a pile that adds up hides a forgotten shield): a build of the shell takes minutes.
The mutants of the height limit itself stand in the volcano lane's list (`refactor-r1.5-c11-2026-12-27/tools/mutants.py`).
Usage: python -I mutants.py <workspace> <log> [batch ...]   (CARGO_TARGET_DIR set; no other cargo run on this tree)"""
import subprocess, sys
root, log, only = sys.argv[1], sys.argv[2], sys.argv[3:]
T, E = 'crates/cartalith-terrain/', 'crates/cartalith-engine/'
PI, YC, VK, TL, RL, LT = T + 'src/volcano_piles.rs', T + 'src/young_cones.rs', T + 'src/volcano_kinds.rs', T + 'src/lib.rs', E + 'src/stages/relief.rs', E + 'src/stages/late.rs'
TER, ELIB, ENG = ('cartalith-terrain', '--lib'), ('cartalith-engine', '--lib'), ('cartalith-engine', '--test', 'engine_it')
ROOM, ORDER, ALONE, CLIFF, FLANK = 'a_group_stays_in_its_room', 'the_order_of_the_rows_does_not_matter', 'a_volcano_alone_keeps_every_bit', 'joining_makes_no_cliff', 'a_cone_on_a_flank_rises_from_it'
CRATER, SCORIA, ONTOP = 'craters_stay_open_and_a_caldera_cuts_its_neighbour', 'a_scoria_cone_counts_from_the_flank_it_stands_on', 'what_comes_on_top_is_the_whole_less_what_stood'
YOUNG, CALD = 'joined_cones_come_off_and_go_on_whole', 'calderas_cut_a_pile_as_if_stamped_with_it'
SHARE, BACK, S13, ROCK = 'overlapping_volcanoes_share_their_limit', 'the_young_come_off_a_pile_and_go_on_again', 'calderas_are_cut_out_of_the_pile', 'rock_begins_under_a_crater_that_cuts_an_older_cone'
JOIN = '    a + b - a * b / room\n'
M = [
 (1, 'the volcanoes add up', PI, JOIN, '    let _ = room;\n    a + b\n', TER, ROOM),
 (2, 'the higher of the two surfaces', PI, JOIN, '    let _ = room;\n    a.max(b)\n', TER, FLANK),
 (3, 'the higher one alone, else the sum', PI, JOIN, '    let _ = room;\n    if a > b { a } else { a + b }\n', TER, CLIFF),
 (4, 'stratocones in the shields\' room', PI, 'strato: HIGHEST_STRATO_M / m_per_unit', 'strato: HIGHEST_SHIELD_M / m_per_unit', TER, ROOM),
 (5, 'scoria cones in the stratocones\' room', PI, 'cinder: HIGHEST_CINDER_M / m_per_unit', 'cinder: HIGHEST_STRATO_M / m_per_unit', TER, ROOM),
 (6, 'the hollows add up', PI, 'hollow: join(self.hollow, o.hollow, room) }', 'hollow: self.hollow + o.hollow }', TER, ROOM),
 (7, 'stratocones added to shields', PI, 'let big = self.strato.join(self.shield, room.shield);', 'let big = Part { filled: self.strato.filled + self.shield.filled, hollow: self.strato.hollow + self.shield.hollow };', TER, ROOM),
 (8, 'the last hollow is kept', PI, 'hollow: join(self.hollow, o.hollow, room) }', 'hollow: if o.filled > 0.0 { o.hollow } else { self.hollow } }', TER, ORDER),
 (9, 'one volcano goes the long way', PI, 'if self.cones < 2 {', 'if self.cones < 1 {', TER, ALONE),
 (4, 'no crater is cut', PI, ', self.profile.hollow_at(t))', ', 0.0)', TER, CRATER),
 (5, 'the ones that stay are on one side', PI, 'row[x].iter_mut().for_each(|p| p.add(c.kind, one, &room));', 'row[x][1].add(c.kind, one, &room);', TER, ONTOP),
 (6, 'a row is not cleared', PI, 'let [b, a] = std::mem::take(cell);', 'let [b, a] = *cell;', TER, ONTOP),
 (7, 'scoria cones share the others\' room', PI, 'big.filled - big.hollow + self.cinder.filled - self.cinder.hollow', '{ let all = big.join(self.cinder, room.shield); all.filled - all.hollow }', TER, SCORIA),
 (22, 'K7 takes them off one by one', YC, """    if let Some(room) = Room::of(s.model) {
        return s.joined(room, rows, which, |i, add, _| raw""", """    if let Some(room) = Room::of(s.model).filter(|_| false) {
        return s.joined(room, rows, which, |i, add, _| raw""", TER, YOUNG),
 (23, 'K8 lays them on one by one', YC, """    if let Some(room) = Room::of(s.model) {
        return s.joined(room, rows, which, |i, add, crater|""", """    if let Some(room) = Room::of(s.model).filter(|_| false) {
        return s.joined(room, rows, which, |i, add, crater|""", TER, YOUNG),
 (20, 'the older ones are left out', YC, 'change(self.gw, self.gh, self.wrap, room, &cones(false), &[], &cones(true), f);', 'change(self.gw, self.gh, self.wrap, room, &[], &[], &cones(true), f);', TER, YOUNG),
 (21, 'a young crater is held up', YC, 'if crater && add < 0.0 {', 'if crater && false {', TER, YOUNG),
 (20, 'S13 forgets the shields', VK, 'if room.is_some() && e.kind == Some(EdificeKind::Shield) {', 'if false {', TER, CALD),
 (21, 'S13 forgets the cones without a caldera', VK, """                if room.is_some() {
                    stay.extend(Cone::of(e, aged, None));""", """                if false {
                    stay.extend(Cone::of(e, aged, None));""", TER, CALD),
 (22, 'S13 forgets the domes', VK, 'let rise = rise + domes.get(&i).copied().unwrap_or(0.0);', 'let _ = &domes;', TER, CALD),
 (23, 'S13 cuts one by one', VK, """        if room.is_some() {
            let cone = |profile|""", """        if false {
            let cone = |profile|""", TER, CALD),
 (10, 'the provinces\' placer adds up', TL, """        remaining -= sub;
    }
    stamp_planned(gw, gh, field, volcanic_field, peak_m, &plan, trace, soft_top, wrap, volcano_piles::Room::of(edifice));""", """        remaining -= sub;
    }
    stamp_planned(gw, gh, field, volcanic_field, peak_m, &plan, trace, soft_top, wrap, None);""", ENG, SHARE),
 (11, 'the other placer adds up', TL, """VolcanicSetting::Unclassified, edifice));
    }
    stamp_planned(gw, gh, field, volcanic_field, peak_m, &plan, trace, soft_top, wrap, volcano_piles::Room::of(edifice));""", """VolcanicSetting::Unclassified, edifice));
    }
    stamp_planned(gw, gh, field, volcanic_field, peak_m, &plan, trace, soft_top, wrap, None);""", ENG, SHARE),
 (24, 'K7 takes them off one by one, on whole worlds', YC, """    if let Some(room) = Room::of(s.model) {
        return s.joined(room, rows, which, |i, add, _| raw""", """    if let Some(room) = Room::of(s.model).filter(|_| false) {
        return s.joined(room, rows, which, |i, add, _| raw""", ENG, BACK),
 (14, 'K7 and K8 read the metres of the setting\'s sea level', RL, 'model: edifice_model(p, || sea_level),', 'model: edifice_model(p, || { let _ = sea_level; p.sea_level }),', ELIB, 'the_young_are_lifted_in_the_metres_they_were_stamped_in'),
 (12, 'S13 without the rule', RL, 'let room = cartalith_terrain::volcano_piles::Room::of(edifice_model(p, || sea_level));', 'let room = None;', ELIB, S13),
 (13, 'S13 reads the metres of the setting\'s sea level', RL, 'Room::of(edifice_model(p, || sea_level));', 'Room::of(edifice_model(p, || p.sea_level));', ELIB, S13),
 (12, 'rock begins over the land', LT, 'g.min(field[i]), 0.0)', 'g, 0.0)', ELIB, ROCK),
]
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
for _, name, f, a, b, *_ in M:   # every one must be found before anything is built
    raw = open(root + '/' + f, 'rb').read(); A = (a.replace('\n', '\r\n') if b'\r\n' in raw else a).encode(); assert raw.count(A) == 1, (raw.count(A), name)
def say(t): print(t, flush=True); open(log, 'a', encoding='utf-8').write(t + '\n')
for n in sorted({m[0] for m in M}):
    if only and str(n) not in only: continue
    ms = [m for m in M if m[0] == n]; pkg = ms[0][5]; tests = sorted({m[6] for m in ms}); was = {}
    assert len(tests) == len(ms) and all(m[5] == pkg for m in ms), n
    try:
        for _, name, f, a, b, *_ in ms:
            p = root + '/' + f; raw = open(p, 'rb').read(); was.setdefault(p, raw); A, B = ((x.replace('\n', '\r\n') if b'\r\n' in raw else x).encode() for x in (a, b))
            assert raw.count(A) == 1, (raw.count(A), name)
            open(p, 'wb').write(raw.replace(A, B))
        r = subprocess.run(['cargo', 'test', '--no-fail-fast', '-j', '3', *Q, '-p', *pkg, '--', *tests], cwd=root, capture_output=True, text=True, encoding='utf-8', errors='replace')
        ran = {l.split()[1].split('::')[-1]: l.split()[-1] for l in r.stdout.splitlines() if l.startswith('test ') and ' ... ' in l}
        for m in ms: say(f"{m[1]}: {'BUILD ERROR' if not ran else {'FAILED': 'red', 'ok': 'GREEN'}.get(ran.get(m[6]), 'NOT RUN')} ({m[6]})")
        if not ran: say(r.stderr[-1500:])
    finally:
        for p, raw in was.items():
            open(p, 'wb').write(raw); assert open(p, 'rb').read() == raw
