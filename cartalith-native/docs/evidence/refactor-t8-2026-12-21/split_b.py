"""T8-b splitter: cuts `tectonic_substrate`'s stage bodies out of the base `lib.rs` (4ef9b46b) by line range, as
`split_a.py` does for T8-a, and replaces the function in the working `lib.rs` by its driver as of commit step N
(argv[1], 1..4). argv[2] is the T8-a result (`lib.rs`, LF) the driver goes into."""
import os
import re
import sys

STEP, TARGET = int(sys.argv[1]), sys.argv[2]
ROOT = os.environ.get('SPLIT_ROOT', 'C:/cw/t8/cartalith-native/crates/cartalith-engine/src/')
BASE = open('C:/cw/t8_base_lib.rs', encoding='utf-8', newline='').read().split('\n')


def cut(a, b, dedent=0, subs=()):
    """Base lines a..b (1-based, inclusive), dedented, with `subs` = (old, new, count) applied."""
    out = []
    for n in range(a, b + 1):
        l = BASE[n - 1]
        if l.strip():
            assert l.startswith(' ' * dedent), (n, l)
            l = l[dedent:]
        out.append(l)
    t = '\n'.join(out).strip('\n')
    for old, new, c in subs:
        assert t.count(old) == c, (a, b, old, t.count(old), c)
        t = t.replace(old, new)
    return t


GRID = '    let (gw, gh, world) = (p.gw, p.gh, p.world);\n'
GRID2 = '    let (gw, gh) = (p.gw, p.gh);\n'
FN = []


def fn(step, *parts):
    FN.append((step, ''.join(parts)))


fn(1, '''/// **S4a, the domain warp** (`buildWarp`): per-cell offsets that bend the plate edges and the noise, `None` where the warp
/// is under half a cell. ADDS: a root input, positional noise from the seed.
pub(crate) fn warp(p: &WorldParams) -> Option<(Vec<f32>, Vec<f32>)> {
''', GRID, cut(4018, 4024), '\n', cut(4033, 4033, subs=[('=> warp_x', '=> warp.as_ref().map(|w| &w.0)', 1), ('=> warp_y', '=> warp.as_ref().map(|w| &w.1)', 1)]), '''
    warp
}''')

fn(1, '''/// **S4b, the plates**: their centres, motions and bases, and in a planet window (BR-1) the per-cell plate map and the map's
/// frame on the planet. ADDS: a root input; draws the plate stream (or the window's), which no other stage may draw.
///
/// Reads the seed, `tect.lloyd`, `tect.warp`, the derived plate count and, off a window, the continentality field (each
/// plate's base). `windowed` is whether BR-1's window applies.
#[allow(clippy::type_complexity)] // the plates, then the window's plate map and frame, which exist together or not at all
pub(crate) fn plates(
    p: &WorldParams,
    tect_plates: usize,
    window_km: f64,
    windowed: bool,
    world_structure_arg: Option<WorldStructure<'_>>,
) -> (Vec<Plate>, Option<Vec<u16>>, Option<PlanetFrame>) {
''', GRID, cut(4034, 4039), '\n', cut(4044, 4050, subs=[('if window_cf.is_some() {', 'if windowed {', 1)]), '''
    (plates, window_id, window_frame)
}''')

fn(1, '''/// **S4c, the plate map**: the plate each cell lies on (`assignPlates`), or `window_id` where S4b's window made it already.
/// DERIVES from the plates and the warp.
///
/// The first of the two stages with a GPU path; one that ran is appended to `gpu_stages_used`, and any invalid answer from
/// the device falls back to the CPU.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn plate_id(
    p: &WorldParams,
    gpu_device: Option<&cartalith_gpu::GpuDevice>,
    plates: &[Plate],
    window_id: Option<Vec<u16>>,
    warp_x: Option<&[f32]>,
    warp_y: Option<&[f32]>,
    gpu_stages_used: &mut Vec<String>,
) -> Vec<u16> {
''', GRID, cut(4052, 4079, subs=[('world, &plates, warp_x, warp_y)', 'world, plates, warp_x, warp_y)', 2)]), '''
    plate_id
}''')

fn(1, '''/// **S4d, the window's crust** (BR-1): the crust under each cell and the coast relief laid on it after S4g's blur, both
/// `None` off a window. DERIVES from the continentality field and the plates; the coast relief ADDS noise.
///
/// `window_cf` is the archetype's ocean depth and its continentality field, `Some` exactly in a window.
pub(crate) fn window_crust(
    p: &WorldParams,
    window_km: f64,
    window_cf: Option<(f64, &[f32])>,
    plate_id: &[u16],
    plates: &[Plate],
) -> (Option<Vec<f32>>, Option<Vec<f32>>) {
    let gw = p.gw;
''', cut(4085, 4096, subs=[('window_crust(cf, &plate_id, &plates,', 'window_crust(cf, plate_id, plates,', 1)]), '''
    (window_crust, coast_relief)
}''')

fn(2, '''/// **S4e, the plate-boundary stress** (`computeStress`): boundaries, their kinds, the signed stress and the shear.
/// DERIVES from the plates' motions and, in a window, the crust they carry.
pub(crate) fn stress(
    p: &WorldParams,
    tect_vel: f64,
    plate_id: &[u16],
    plates: &[Plate],
    window_crust: Option<&[f32]>,
) -> StressResult {
''', GRID, cut(4081, 4084), '\n', cut(4097, 4098, subs=[
    ('world, &plate_id, &plates, tect_vel, p.tect.blur_r, window_crust.as_deref())', 'world, plate_id, plates, tect_vel, p.tect.blur_r, window_crust)', 1),
]), '''
    stress
}''')

fn(2, '''/// **S4f, the flexure** (`computeFlexure`): the lithosphere's bending beside loaded boundaries. DERIVES from the stress.
pub(crate) fn flexure(p: &WorldParams, stress: &StressResult) -> Vec<f32> {
''', GRID, cut(4100, 4105), '''
    flexure_field
}''')

fn(2, '''/// **S4g, the base field**: `(base_raw, base_field)`, the crust per cell and its blur with the window's coast relief on it.
/// DERIVES.
///
/// Consumes S4d's crust, or takes each cell's plate base. The second of the two stages with a GPU path (S4c's rules).
/// `base_raw` is kept to the end of the world as `WorldState::crust_field`.
pub(crate) fn base_field(
    p: &WorldParams,
    gpu_device: Option<&cartalith_gpu::GpuDevice>,
    plate_id: &[u16],
    plates: &[Plate],
    window_crust: Option<Vec<f32>>,
    coast_relief: Option<Vec<f32>>,
    gpu_stages_used: &mut Vec<String>,
) -> (Vec<f32>, Vec<f32>) {
''', GRID, cut(4108, 4135), '''
    (base_raw, base_field)
}''')

fn(2, '''/// **S4h, the crust's age** (`buildAgeField`): distance from the plate boundaries. DERIVES from the boundary mask.
pub(crate) fn age(p: &WorldParams, stress: &StressResult) -> Vec<f32> {
''', GRID2, cut(4137, 4138), '''
    age_field
}''')

fn(2, '''/// **S4i, the crust's heterogeneity** (`computeHeterogeneity`). DERIVES from the age; ADDS warped noise.
pub(crate) fn heterogeneity(p: &WorldParams, age_field: &[f32], warp_x: Option<&[f32]>, warp_y: Option<&[f32]>) -> Vec<f32> {
''', GRID, cut(4140, 4144, subs=[('world, &age_field, warp_x', 'world, age_field, warp_x', 1)]), '''
    heterogeneity_field
}''')

fn(3, '''/// The height formula (reference HTML lines 3361-3363) over the fields S4a to S4i made, a pure function of the orogeny it is
/// given. A value and not a stage because S4j reads the field without its belt (`S0`, CB-2) before drawing the belt, and
/// S4k reads the field with it. Must never hold a field a later stage changes.
pub(crate) struct HeightFormula<'a> {
    /// The map's width in cells.
    pub(crate) gw: usize,
    /// The map's height in cells.
    pub(crate) gh: usize,
    /// S4g's blurred base.
    pub(crate) base_field: &'a [f32],
    /// S4e's signed stress.
    pub(crate) stress_field: &'a [f32],
    /// S4f's flexure.
    pub(crate) flexure_field: &'a [f32],
    /// S4i's heterogeneity.
    pub(crate) heterogeneity_field: &'a [f32],
    /// S4h's age.
    pub(crate) age_field: &'a [f32],
    /// S4a's warp, eastward; `None` with [`Self::warp_y`].
    pub(crate) warp_x: Option<&'a [f32]>,
    /// S4a's warp, southward.
    pub(crate) warp_y: Option<&'a [f32]>,
    /// The formula's weights ([`height_params`]).
    pub(crate) params: HeightParams,
}

impl HeightFormula<'_> {
    /// `compute_height` with the orogeny `o`, `None` for a map with none (a classic world).
    pub(crate) fn of(&self, o: Option<&[f32]>) -> Vec<f32> {
        compute_height(
            self.gw,
            self.gh,
            self.base_field,
            self.stress_field,
            self.flexure_field,
            self.heterogeneity_field,
            self.age_field,
            self.warp_x,
            self.warp_y,
            o,
            &self.params,
        )
    }
}

/// [`HeightFormula`]'s weights for this world, the reference's `state.tect` values.
pub(crate) fn height_params(p: &WorldParams) -> HeightParams {
''', cut(4167, 4177, subs=[('let height_params = HeightParams {', 'HeightParams {', 1), ('terrain_detail_k(gw,', 'terrain_detail_k(p.gw,', 1), ('        world,\n', '        world: p.world,\n', 1), ('    };', '    }', 1)]), '''
}''')

fn(3, '''/// S4j's product: the orogeny S4k raises the land with, and the belt's own record.
pub(crate) struct Orogeny {
    /// The smoothed orogeny field the height formula adds, `None` on a classic world.
    pub(crate) oro: Option<Vec<f32>>,
    /// The smoothed field before the belt joined it, and the belt's zones and fold field (BR-3); `None` where no belt was
    /// drawn.
    pub(crate) stamps: Option<(Vec<f32>, Vec<u8>, Vec<f32>)>,
    /// What stage 3 of the causal belt joins ([`CausalEnvelope`]); `None` off the causal switch.
    pub(crate) envelope: Option<CausalEnvelope>,
    /// [`BeltEnvelope::arc_stamps`].
    pub(crate) arc_stamps: usize,
}

/// CB-2 (`tect.belt_causal`, owner Rulings KK and KM): a causal belt as drawn, before S4k joins it to the ground. Named as
/// the fields of [`BeltEnvelope`] they become.
pub(crate) struct CausalEnvelope {
    /// `S0`, the field without the belt (`compute_height` over the stamps alone).
    pub(crate) raw0: Vec<f32>,
    /// `S0` with the stamps under the drawn zones taken off.
    pub(crate) under: Vec<f32>,
    /// The envelope in metres.
    pub(crate) env_m: Vec<f32>,
    /// The margins as drawn.
    pub(crate) lines: Vec<cartalith_terrain::belt::MarginLine>,
    /// CB-3b: the stamped field's top, the scale the ground is read at.
    pub(crate) top: f32,
    /// CB-4: whether this is the front tier.
    pub(crate) front: bool,
    /// CB-4b: the island arcs' edifices.
    pub(crate) arc: cartalith_terrain::belt::Arcs,
    /// CB-6: the margin's normal per cell (`belt::Belt::normal`), which stage 5's strike reads.
    pub(crate) normal: Vec<[f32; 2]>,
}

/// **S4j, the orogeny** (World Structure only): the mountain stamps on the traced boundaries and, on a map that knows where
/// it lies on the planet, the belts in km drawn over them. DERIVES from the stress and the plates; the belt's along-strike
/// noise ADDS.
///
/// - Reads: `stress`, `base_raw`, `plate_id`, `plates`, `belt_frame` (`None`: stamps only), and the height formula, for
///   the field without the belt that a causal belt is drawn on.
/// - Writes nothing but its result.
///
/// After S4a to S4i because the belt reads the field they make; before S4k, which raises the land with it.
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn orogeny(
    p: &WorldParams,
    tect_plates: usize,
    tect_vel: f64,
    window_km: f64,
    belt_frame: Option<PlanetFrame>,
    plate_id: &[u16],
    plates: &[Plate],
    stress: &StressResult,
    base_raw: &[f32],
    height: &HeightFormula<'_>,
) -> Orogeny {
''', GRID, '''    let mut envelope: Option<CausalEnvelope> = None;
    let mut stamps: Option<(Vec<f32>, Vec<u8>, Vec<f32>)> = None;
''', cut(4190, 4299, subs=[
    ('            plate_id: &plate_id,\n            plates: &plates,\n', '            plate_id,\n            plates,\n', 1),
    ('            crust: &base_raw,\n', '            crust: base_raw,\n', 1),
    ('&stress.stress_field, &base_raw, gw, gh, &oro_params)', '&stress.stress_field, base_raw, gw, gh, &oro_params)', 2),
    ('height(Some(&old))', 'height.of(Some(&old))', 1),
    ('height(Some(&oro))', 'height.of(Some(&oro))', 1),
    ('envelope = Some((raw0, height(Some(&under)), env_m, belt.lines.clone(), top, front, belt.arc.clone(), normal));',
     'envelope = Some(CausalEnvelope {\n                    raw0,\n                    under: height.of(Some(&under)),\n                    env_m,\n                    lines: belt.lines.clone(),\n                    top,\n                    front,\n                    arc: belt.arc.clone(),\n                    normal,\n                });', 1),
]), '''
    Orogeny { oro, stamps, envelope, arc_stamps }
}''')

fn(4, '''/// **S4k, the height** (reference HTML lines 3361-3363, height then normalise): the land's first field, and the causal
/// belt's record where one was drawn. DERIVES from every field above; the height formula's ridged noise ADDS.
///
/// Reads the height formula, S4j's result (`envelope` by value: this is its last reader), and for the causal branch
/// `stress`, `base_raw` and `belt_frame`. Writes nothing but its result. Three branches: a causal belt
/// ([`causal_height`]), BR-2's belt (`belt::keep_coast`), and no belt (`normalize_field`).
#[allow(clippy::too_many_arguments)] // one parameter per field read or written: the stage's declared data flow
pub(crate) fn height(
    p: &WorldParams,
    belt_frame: Option<PlanetFrame>,
    stress: &StressResult,
    base_raw: &[f32],
    height: &HeightFormula<'_>,
    oro: Option<&[f32]>,
    stamps: Option<&(Vec<f32>, Vec<u8>, Vec<f32>)>,
    envelope: Option<CausalEnvelope>,
    arc_stamps: usize,
) -> (Vec<f32>, Option<BeltEnvelope>) {
''', cut(4303, 4318, subs=[('height(oro.as_deref())', 'height.of(oro)', 1), ('match (&stamps, envelope) {', 'match (stamps, envelope) {', 1)]), '''
        (Some((_, zone, fold)), Some(envelope)) => {
            let (field, belt) = causal_height(p, belt_frame, stress, base_raw, zone, fold, share, envelope, arc_stamps);
            belt_env = Some(belt);
            field
        }
''', cut(4415, 4418, subs=[('&height(Some(stamps))', '&height.of(Some(stamps))', 1)]), '''
    (field, belt_env)
}

/// S4k's causal branch, stages 3 to 6 of the belt (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11): the ground levelled under
/// the envelope, the envelope joined, the folds and sheets, what CB-8's erosion will lift back, and the beds. DERIVES in
/// causal order (Ruling KK item 1).
///
/// Consumes `envelope`; reads the belt's `zone` and `fold`, `stress` and `base_raw` for the stage-6 rock. Returns the field
/// and the record S5 and S6 read ([`BeltEnvelope`]). Must level the ground once, before the join, and nothing after it.
#[allow(clippy::too_many_arguments)] // as `height`
fn causal_height(
    p: &WorldParams,
    belt_frame: Option<PlanetFrame>,
    stress: &StressResult,
    base_raw: &[f32],
    zone: &[u8],
    fold: &[f32],
    share: f64,
    envelope: CausalEnvelope,
    arc_stamps: usize,
) -> (Vec<f32>, BeltEnvelope) {
''', GRID, '''    let CausalEnvelope { raw0, under, env_m, lines, top, front, arc, normal } = envelope;
''', cut(4320, 4413, 8, subs=[
    ('crust: &base_raw,', 'crust: base_raw,', 1),
    ('    belt_env = Some(BeltEnvelope { env_m, lines, raw0, under, ground, sea, front, arc, arc_stamps, structure, rise, beds });\n    field',
     '    (field, BeltEnvelope { env_m, lines, raw0, under, ground, sea, front, arc, arc_stamps, structure, rise, beds })', 1),
]), '''
}''')

WC = '''    let window_cf = world_structure_arg
        .as_ref()
        .map(|ws| (ws.ocean_depth, ws.continental_field))
        .filter(|_| planet_window_on(p, window_km));'''
P = [
    (4018, 4024, 1, '    let warp = substrate::warp(p);'),
    (4029, 4033, 1, ''),
    (4034, 4050, 1, WC + '''
    let (plates, window_id, window_frame) = substrate::plates(p, tect_plates, window_km, window_cf.is_some(), world_structure_arg);'''),
    (4051, 4079, 1, '    let plate_id = substrate::plate_id(p, gpu_device, &plates, window_id, warp_x, warp_y, gpu_stages_used);'),
    (4080, 4096, 1, '    let (window_crust, coast_relief) = substrate::window_crust(p, window_km, window_cf, &plate_id, &plates);'),
    (4097, 4098, 2, '    let stress = substrate::stress(p, tect_vel, &plate_id, &plates, window_crust.as_deref());'),
    (4099, 4106, 2, '    let flexure_field = substrate::flexure(p, &stress);'),
    (4108, 4135, 2, '    let (base_raw, base_field) = substrate::base_field(p, gpu_device, &plate_id, &plates, window_crust, coast_relief, gpu_stages_used);'),
    (4136, 4138, 2, '    let age_field = substrate::age(p, &stress);'),
    (4139, 4144, 2, '    let heterogeneity_field = substrate::heterogeneity(p, &age_field, warp_x, warp_y);'),
    (4165, 4299, 3, '''    let height = substrate::HeightFormula {
        gw,
        gh: p.gh,
        base_field: &base_field,
        stress_field: &stress.stress_field,
        flexure_field: &flexure_field,
        heterogeneity_field: &heterogeneity_field,
        age_field: &age_field,
        warp_x,
        warp_y,
        params: substrate::height_params(p),
    };
    let substrate::Orogeny { oro, stamps, envelope, arc_stamps } =
        substrate::orogeny(p, tect_plates, tect_vel, window_km, belt_frame, &plate_id, &plates, &stress, &base_raw, &height);'''),
    (4300, 4418, 4, '    let (field, belt_env) = substrate::height(p, belt_frame, &stress, &base_raw, &height, oro.as_deref(), stamps.as_ref(), envelope, arc_stamps);'),
]
GLUE = [
    (4299, '''    let envelope = envelope.map(|e| (e.raw0, e.under, e.env_m, e.lines, e.top, e.front, e.arc, e.normal));
    let height = |o: Option<&[f32]>| height.of(o);''', 3, 3),
]
if STEP == 4:  # nothing but the window's cell size and the frame read these locals any more
    P += [(4013, 4015, 4, '    let gw = p.gw;'), (4162, 4164, 4, cut(4162, 4164, subs=[('world.then(', 'p.world.then(', 1)]))]


def driver():
    a = b = 4004
    while BASE[b - 1] != '}':
        b += 1
    active = {x[0]: x for x in P if x[2] <= STEP}
    glue = {}
    for after, text, lo, hi in GLUE:
        if lo <= STEP <= hi:
            glue.setdefault(after, []).extend(text.split('\n'))
    out, n = [], a
    while n <= b:
        lo, hi, text = n, n, BASE[n - 1]
        if n in active:
            lo, hi, _, text = active[n]
        if not (n in active and not text):
            out += text.split('\n')
        for g in range(lo, hi + 1):
            out += glue.get(g, [])
        n = hi + 1
    return '\n'.join(out), '\n'.join(BASE[a - 1:b])


new, old = driver()
lib = open(TARGET, encoding='utf-8', newline='').read().replace('\r\n', '\n')
assert lib.count(old) == 1, 'tectonic_substrate is not the base text'
lib = lib.replace(old, new)


def put(path, t):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8', newline='').write(t.replace('\n', '\r\n'))


def staged(t):
    """Keeps a line ending in ` //@N` (marker removed) from step N on."""
    keep = []
    for l in t.split('\n'):
        m = re.match(r'(.*?) ?//@(\d)$', l)
        if not m:
            keep.append(l)
        elif int(m.group(2)) <= STEP:
            keep.append(m.group(1))
    return '\n'.join(keep)


put(ROOT + 'lib.rs', lib)
put(ROOT + 'stages/substrate.rs', staged(open('C:/cw/t8s/head_substrate.rs', encoding='utf-8').read()).rstrip('\n') + '\n\n'
    + '\n\n'.join(t for s, t in FN if s <= STEP) + '\n')
mod = open(ROOT + 'stages/mod.rs', encoding='utf-8', newline='').read().replace('\r\n', '\n')
if 'mod substrate;' not in mod:
    assert mod.count('pub(crate) mod relief;\n') == 1
    mod = mod.replace('pub(crate) mod relief;\n', 'pub(crate) mod relief;\npub(crate) mod substrate;\n')
    put(ROOT + 'stages/mod.rs', mod)
