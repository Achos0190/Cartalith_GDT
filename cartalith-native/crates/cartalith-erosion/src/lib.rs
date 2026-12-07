//! droplet, stream-power, thermal erosion
//!
//! Ported in pipeline order starting Phase 1 (MVP_SCOPE.md).
//!
//! [`passes`] holds the reference's **manual** passes — velocity, glacial,
//! coastal, hillslope, sediment routing, tidal flats — which `generate()`
//! never runs in the reference either. See that module's own header.

use cartalith_rng::Mulberry32;
use rayon::prelude::*;

/// The reference's own "manual" erosion passes (velocity, glacial, coastal,
/// hillslope, sediment routing, tidal flats) — see this module's own header
/// comment for why they live apart from `generate()`'s automatic pipeline.
pub mod passes;
/// GF-11's rock-aware height construction (`GEOLOGY_FIRST_SCOPE.md` §4.14,
/// owner Rulings BM and BY): a generation stage the engine runs only with
/// `relief_model` on. See the module's own header.
pub mod construction;
/// Tile-bounded re-runs of the whole-world kernels (stream power, thermal)
/// for interactive local re-erosion, seamed against the world's own edges.
pub mod tile;
/// GF-5's karst dissolution, permeability-reduced runoff and spring line
/// (`GEOLOGY_FIRST_SCOPE.md` §4.6): run by the engine only with
/// `geology_karst` on. See the module's own header.
pub mod karst;
/// GF-6's rock-dependent river carve (`GEOLOGY_FIRST_SCOPE.md` §4.7): the
/// valley-width factor `ω` the engine applies only with `geology_carve` on,
/// and the knickpoints *waterfall* reads. See the module's own header.
pub mod carve_width;

pub use construction::{construct_relief, ConstructionInputs, ConstructionReport};
pub use passes::{
    apply_tidal_sedimentation, centrifugal_shear, coastal_process, coastal_process_rock, coastal_process_to,
    gamma_multiplier, glacial_kernel, glacial_kernel_rock, glacial_kernel_rows, glacial_kernel_to, ela_m_at_latitude, ELA_BY_LATITUDE, hillslope_diffuse, hillslope_diffuse_to,
    hillslope_extent_scale, rho_multiplier, route_sediment, velocity_erode_kernel,
    CoastalParams, GlacialParams, PassRock, VelocityField, VelocityParams, HILLSLOPE_REF_CELL_KM,
    HILLSLOPE_STABLE_D,
};

/// Re-exported for this crate's kernels: see its own doc (Ruling DB).
pub use cartalith_terrain::orogen::field_top;

/// [`hgrad`]'s return: the bilinearly-interpolated height at a fractional
/// grid position plus its local gradient, both `f64` throughout — the
/// droplet kernel's inner loop reads every field as `f64` even though `fld`
/// itself is `f32` storage, matching JS's own untyped-number arithmetic.
struct HGrad {
    height: f64,
    grad_x: f64,
    grad_y: f64,
}

/// `hgrad()` (reference HTML, inside `dropletKernel`): bilinear height and
/// gradient at a fractional grid position.
fn hgrad(fld: &[f32], w: usize, px: f64, py: f64) -> HGrad {
    let nx = px as usize;
    let ny = py as usize;
    let fx = px - nx as f64;
    let fy = py - ny as f64;
    let i = ny * w + nx;
    let h00 = fld[i] as f64;
    let h10 = fld[i + 1] as f64;
    let h01 = fld[i + w] as f64;
    let h11 = fld[i + w + 1] as f64;
    let grad_x = (h10 - h00) * (1.0 - fy) + (h11 - h01) * fy;
    let grad_y = (h01 - h00) * (1.0 - fx) + (h11 - h10) * fx;
    let height = h00 * (1.0 - fx) * (1.0 - fy) + h10 * fx * (1.0 - fy) + h01 * (1.0 - fx) * fy + h11 * fx * fy;
    HGrad { height, grad_x, grad_y }
}

/// `deposit()`: bilinear-splat sediment into the (up to) four cells
/// surrounding a fractional position. No clamping — unlike `scrape`, JS's
/// `deposit` never bounds the result (erosion's own `field[i]<0/>1` clamp
/// happens once, later, in `erodeFinish`).
#[allow(clippy::too_many_arguments)]
fn deposit(fld: &mut [f32], w: usize, h: usize, nx: usize, ny: usize, fx: f64, fy: f64, amount: f64) {
    let i = ny * w + nx;
    fld[i] = (fld[i] as f64 + amount * (1.0 - fx) * (1.0 - fy)) as f32;
    if nx + 1 < w {
        fld[i + 1] = (fld[i + 1] as f64 + amount * fx * (1.0 - fy)) as f32;
    }
    if ny + 1 < h {
        fld[i + w] = (fld[i + w] as f64 + amount * (1.0 - fx) * fy) as f32;
    }
    if nx + 1 < w && ny + 1 < h {
        fld[i + w + 1] = (fld[i + w + 1] as f64 + amount * fx * fy) as f32;
    }
}

/// `scrape()`: subtracts a weighted amount across the circular brush
/// kernel, clamped at `0`. Same round-then-clamp order as every other
/// `Float32Array` clamp site in this port (`cartalith-terrain`'s
/// `stamp_one_volcano`/`stamp_one_crater`): round to `f32` first, then
/// clamp against *that* rounded value, not the pre-rounding `f64` delta.
#[allow(clippy::too_many_arguments)]
fn scrape(fld: &mut [f32], w: usize, h: usize, b_dx: &[i32], b_dy: &[i32], b_w: &[f64], cx: i64, cy: i64, amount: f64) {
    for k in 0..b_dx.len() {
        let x = cx + b_dx[k] as i64;
        let y = cy + b_dy[k] as i64;
        if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
            continue;
        }
        let i = y as usize * w + x as usize;
        let stored = (fld[i] as f64 - amount * b_w[k]) as f32;
        fld[i] = if (stored as f64) < 0.0 { 0.0 } else { stored };
    }
}

/// The erosion tuning knobs `dropletParams()` bundles (reference HTML
/// line 3889) — `state.erosion`'s own fields, plus the derived `ck`
/// (climate-coupling strength) and `seed`.
pub struct DropletParams {
    pub droplets: i32,
    pub inertia: f64,
    pub capacity: f64,
    pub min_slope: f64,
    pub deposit: f64,
    pub erode: f64,
    pub evaporate: f64,
    pub gravity: f64,
    pub g: f64,
    pub max_lifetime: i32,
    pub init_speed: f64,
    pub init_water: f64,
    pub radius: i32,
    pub ck: f64,
    pub seed: u32,
}

/// `dropletKernel()` (reference HTML lines 3584-3616) — particle-based
/// hydraulic erosion. Self-contained by design in the original (no module
/// globals; ships to a Web Worker via `toString()`), which made it a
/// natural first erosion stage to port: the whole simulation is captured
/// by this one function's arguments.
///
/// Each droplet: spawns (rain-weighted rejection sampling when `ck>0`),
/// then for up to `max_lifetime` steps follows the inertia-blended
/// downhill gradient, erodes or deposits based on carrying capacity
/// versus current sediment load, and gains/loses speed via a simplified
/// energy-conservation term (`speed² += -dH·gravity·g`) scaled by planet
/// gravity. Mutates `fld` in place.
///
/// `rain` must be `Some` whenever `ck>0` — mirrors the JS caller's own
/// invariant (`erode()`: `ck>0?rainField:null`), not independently
/// re-validated here.
///
/// NOT parallelized (`CPU_MULTITHREADING_SCOPE.md`): confirmed, not just
/// flagged, genuine per-droplet sequential state — each droplet's own
/// `deposit`/`scrape` calls mutate `fld` in place, and the *next* droplet's
/// path (`hgrad` samples) depends on exactly what every previous droplet
/// already carved. This is the outer `for _ in 0..p.droplets` loop; there
/// is no independent per-cell shape to parallelize here at all.
pub fn droplet_kernel(fld: &mut [f32], rain: Option<&[f32]>, w: usize, h: usize, p: &DropletParams) {
    let mut rng = Mulberry32::new(p.seed ^ 0x9e3779b9);

    let r = p.radius;
    let mut b_dx: Vec<i32> = Vec::new();
    let mut b_dy: Vec<i32> = Vec::new();
    let mut b_w: Vec<f64> = Vec::new();
    {
        let mut sum = 0.0f64;
        let mut w_raw: Vec<f64> = Vec::new();
        for dy in -r..=r {
            for dx in -r..=r {
                let d2 = (dx * dx + dy * dy) as f64;
                if d2 <= (r * r) as f64 {
                    let wt = 1.0 - d2.sqrt() / r as f64;
                    b_dx.push(dx);
                    b_dy.push(dy);
                    w_raw.push(wt);
                    sum += wt;
                }
            }
        }
        for v in w_raw {
            b_w.push(v / sum);
        }
    }

    let ck = p.ck;

    for _ in 0..p.droplets {
        let (mut px, mut py);
        let mut tries = 0i32;
        loop {
            px = rng.next_f64() * (w as f64 - 1.0);
            py = rng.next_f64() * (h as f64 - 1.0);
            if ck > 0.0 {
                let rf = rain.expect("rain field required when ck > 0")[py as usize * w + px as usize] as f64;
                if rng.next_f64() > 0.15 + 0.85 * rf {
                    tries += 1;
                    if tries < 16 {
                        continue;
                    }
                }
            }
            break;
        }

        let mut dx = 0.0f64;
        let mut dy = 0.0f64;
        let mut speed = p.init_speed;
        let mut water = p.init_water;
        let mut sed = 0.0f64;

        for _ in 0..p.max_lifetime {
            let nx = px as usize;
            let ny = py as usize;
            let fx = px - nx as f64;
            let fy = py - ny as f64;
            let hg = hgrad(fld, w, px, py);

            dx = dx * p.inertia - hg.grad_x * (1.0 - p.inertia);
            dy = dy * p.inertia - hg.grad_y * (1.0 - p.inertia);
            let len = dx.hypot(dy);
            if len < 1e-6 {
                break;
            }
            dx /= len;
            dy /= len;
            px += dx;
            py += dy;
            if px < 0.0 || py < 0.0 || px >= w as f64 - 1.0 || py >= h as f64 - 1.0 {
                break;
            }

            let d_h = hgrad(fld, w, px, py).height - hg.height;
            let cap = (-d_h).max(p.min_slope) * speed * water * p.capacity;

            if sed > cap || d_h > 0.0 {
                let dep = if d_h > 0.0 { d_h.min(sed) } else { (sed - cap) * p.deposit };
                sed -= dep;
                deposit(fld, w, h, nx, ny, fx, fy, dep);
            } else {
                let rf = if ck > 0.0 {
                    rain.expect("rain field required when ck > 0")[ny * w + nx] as f64
                } else {
                    1.0
                };
                let ero = ((cap - sed) * p.erode * (1.0 + ck * rf)).min(-d_h);
                sed += ero;
                scrape(fld, w, h, &b_dx, &b_dy, &b_w, nx as i64, ny as i64, ero);
            }

            speed = (speed * speed + (-d_h) * p.gravity * p.g).max(0.0).sqrt();
            water *= 1.0 - p.evaporate;
            if water < 1e-3 {
                break;
            }
        }
    }
}

/// `erodeThermalCPU()` (reference HTML lines 3856-3865), the CPU/golden-
/// parity path — JS's own reference falls back to exactly this code when
/// its GPU path is unavailable headless. This port also has a GPU kernel
/// (`cartalith_gpu::thermal_grid_gpu_with`, dispatched from
/// `cartalith-engine`'s `erode_op.rs` for the Erode tool); this function is
/// that path's own CPU fallback and golden-verified reference. Talus-angle-
/// driven diffusion: any cell steeper than `talus`
/// relative to a 4-connected neighbor sheds the excess, split
/// proportionally among however many neighbors are over-steep.
///
/// `delta` stays `f32` throughout, matching JS's fresh `Float32Array`
/// each pass — a downhill neighbor cell can receive `+=` contributions
/// from *several* different uphill cells within one pass, and JS rounds
/// each one individually, not once at the end. An `f64` accumulator for
/// `delta` would occasionally disagree with a genuinely multi-contributor
/// cell — the same trap `stamp_one_crater`'s three-site `field[i]+=` and
/// `compute_stress`'s `raw[i]+=` both needed `add_rounded`-style handling
/// for, just with the accumulation spread across *different cells* within
/// one pass here instead of multiple terms at *one* cell.
pub fn erode_thermal(fld: &mut [f32], w: usize, h: usize, passes: i32, talus: f64) {
    thermal_core(fld, w, h, passes, talus, None, false, 1.0);
}

/// [`erode_thermal`] with the per-pass clamp's top given: `1.0` is
/// [`erode_thermal`] exactly. For a caller on a world generated under owner
/// Ruling DB item 3's higher ceiling (`TectonicParams::high_ceiling`), whose
/// summits sit above 1: `erode_op` passes the field's top as it stood
/// before the operation (`field_top`), so the droplet pass's overshoot is
/// still clamped as the reference clamps it, and a summit is not cut to 1.
/// Must never be passed a top below 1.
pub fn erode_thermal_to(fld: &mut [f32], w: usize, h: usize, passes: i32, talus: f64, top: f32) {
    thermal_core(fld, w, h, passes, talus, None, false, top as f64);
}

/// The body shared by [`erode_thermal`] (the golden-verified reference port:
/// scalar `talus`, `per_cell = None`, `wrap = false`) and
/// [`threshold_hillslope`] (GF-3: one pass at a time with a per-cell
/// threshold, wrapping in x on world maps).
///
/// Why one body: `GEOLOGY_FIRST_SCOPE.md` §4.3 defines the threshold
/// hillslope as "`erode_thermal`'s rule with a per-cell threshold", and says
/// the thermal golden stays untouched "because the per-cell form is an
/// `Option`". With `per_cell = None` and `wrap = false` every statement below
/// is the legacy port's, so `golden_parity_thermal.rs` holds by control flow,
/// not by an arithmetic coincidence.
///
/// Must never change the move rule (`0.5·0.25` of the summed excess, split by
/// each neighbour's share, clamped to 0..1) for either caller: that rule is the
/// reference's, and §4.3 changes only the threshold.
///
/// `top` is the per-pass clamp's upper bound: 1.0 for [`erode_thermal`] (the
/// reference's), the caller's for [`erode_thermal_to`], and for
/// [`threshold_hillslope`] (port-only, GF-3) the field's own top on entry
/// ([`field_top`]: 1.0 unless the field is above 1 under Ruling DB).
#[allow(clippy::too_many_arguments)]
fn thermal_core(fld: &mut [f32], w: usize, h: usize, passes: i32, talus: f64, per_cell: Option<&[f64]>, wrap: bool, top: f64) {
    for _ in 0..passes {
        let mut delta = vec![0f32; w * h];
        // NOT parallelized: this loop writes `delta[i]` (its own cell) AND
        // scatters into `delta[j]` for up to 4 neighbours in the same
        // pass -- the same cross-cell scatter-write hazard already
        // identified for `compute_stress` (GPU_LAYER_INTEGRATION_SCOPE.md)
        // and `cartalith-civ`'s scatter-based functions: two cells' writes
        // could land on the same neighbour's `delta` simultaneously. A
        // gather reformulation (each cell reads its neighbours' excess
        // instead of writing to them) would fix this, but that's a real
        // algorithmic redesign, not a `par_iter` swap -- left sequential.
        // That gather exists on the GPU side: `cartalith-gpu`'s
        // `gpu_thermal.wgsl`, which `erode_op` runs instead under `use_gpu`.
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                let hh = fld[i] as f64;
                // The threshold belongs to the cell that sheds (§4.3's
                // `talus_i`): it is the upper cell's rock that fails.
                let talus = match per_cell {
                    Some(t) => t[i],
                    None => talus,
                };
                let mut excess = 0.0f64;
                let mut nb: Vec<(usize, f64)> = Vec::new();
                let ne: [(i64, i64); 4] = [
                    (x as i64 - 1, y as i64),
                    (x as i64 + 1, y as i64),
                    (x as i64, y as i64 - 1),
                    (x as i64, y as i64 + 1),
                ];
                for &(nx, ny) in &ne {
                    // A world map wraps in longitude (x) only; the legacy
                    // reference kernel (`wrap = false`) never wraps.
                    let nx = if wrap && nx < 0 {
                        nx + w as i64
                    } else if wrap && nx >= w as i64 {
                        nx - w as i64
                    } else {
                        nx
                    };
                    if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                        continue;
                    }
                    let (nx, ny) = (nx as usize, ny as usize);
                    let dh = hh - fld[ny * w + nx] as f64;
                    if dh > talus {
                        nb.push((ny * w + nx, dh - talus));
                        excess += dh - talus;
                    }
                }
                if excess > 0.0 {
                    let move_amt = hh.min(excess * 0.5 * 0.25);
                    delta[i] = (delta[i] as f64 - move_amt) as f32;
                    for &(j, e) in &nb {
                        delta[j] = (delta[j] as f64 + move_amt * (e / excess)) as f32;
                    }
                }
            }
        }
        // Independent per cell (reads only `fld[i]`/`delta[i]`), safe.
        fld.par_iter_mut().zip(delta.par_iter()).for_each(|(f, d)| {
            let stored = (*f as f64 + *d as f64) as f32;
            *f = if (stored as f64) < 0.0 {
                0.0
            } else if (stored as f64) > top {
                top as f32
            } else {
                stored
            };
        });
    }
}

/// GF-3's pass count `N_h` for the threshold hillslope stage
/// (`GEOLOGY_FIRST_SCOPE.md` §4.3: "the number of passes, `N_h`, is a
/// **judgement**. GF-3 measures it against the cap-edge bar (B4) and the cost
/// bar (B9)").
///
/// Provenance of **8**, from that measurement (§5.7, 800 km, five seeds, the
/// GF-0 harness's `gf2_arms` and `gf2_b9_cost`): at 0, 8, 16 and 32 passes B4
/// fails on every seed and does not discriminate between them, and B1 and B2
/// read the same to four decimals; B8's 1-3-cell lakes pass at 8, 16 and 32
/// (and fail at 0, which is GF-2 alone). So B9 decides: the stage is one
/// sequential full-grid scan per pass, and at 16 passes B9 read 1.202 and
/// 1.132 against its 1.20 bar. 8 is the smallest count measured that keeps B8
/// passing. What 8 means physically: the move rule sheds `0.5·0.25` of a
/// cell's summed excess per pass, so on an isolated over-steep pair the
/// excess falls by a quarter each pass, and 8 passes leave `0.75^8 ≈ 0.100`
/// of it (arithmetic): the stage relaxes toward `θc`, it does not reach it.
/// The clock (§4.12, GF-7) scales it linearly.
pub const THRESHOLD_HILLSLOPE_PASSES: i32 = 8;

/// The rock-aware threshold hillslope's per-world inputs (GF-3,
/// `GEOLOGY_FIRST_SCOPE.md` §4.3).
pub struct ThresholdHillslope<'a> {
    /// The GF-1 column. **Read only**: the exposed rock at each pass
    /// (§2.5's rule, so a cap eroded through its contact mid-stage sheds at
    /// the substrate's angle from the next pass on). The caller accounts the
    /// stage's net change to regolith afterwards (§4.3: "the moved mass
    /// becomes regolith where it lands"; §4.9's caller-side rule), exactly as
    /// GF-2 does for stream power.
    pub column: &'a cartalith_terrain::geology::GeologyColumn,
    /// §2.5's `R_EXPOSE`, in normalised height units.
    pub r_expose: f32,
    /// The real cell width in metres, `map_width_km·1000/gw` (§4.3).
    pub cell_m: f64,
    /// Sea level, normalised: `1 − sea` of height spans `peak_m`.
    pub sea: f64,
    /// Peak altitude in metres (`metersPerUnit`'s anchor).
    pub peak_m: f64,
}

/// §4.3's critical height step for one cell: the largest 4-neighbour height
/// difference, in **normalised** units, that a slope at `theta_c_deg` spans
/// over one cell of `cell_m` metres:
///
/// ```text
/// talus = tan(θc) · cell_m · (1 − sea) / peak_m
/// ```
///
/// Why: `erode_thermal`'s scalar `talus = 0.012` is a raw normalised height
/// difference, so the angle it stands for changes with extent (7° at 800 km,
/// 87° at 5 km: `EROSION_GEOLOGICAL_TIME_SCOPE.md` §2). Scaling by the real
/// cell size and `peak_m` makes the threshold an angle at every extent.
///
/// Must never be called with `peak_m <= 0` or a non-positive `cell_m`
/// (asserted): either would turn the threshold into 0 (every slope fails) or
/// a negative number, both plausible-looking and wrong.
pub fn critical_talus(theta_c_deg: f64, cell_m: f64, sea: f64, peak_m: f64) -> f64 {
    assert!(peak_m > 0.0 && cell_m > 0.0, "critical_talus needs a positive peak_m and cell_m (got {peak_m}, {cell_m})");
    theta_c_deg.to_radians().tan() * cell_m * (1.0 - sea) / peak_m
}

/// GF-3, `GEOLOGY_FIRST_SCOPE.md` §4.3 (owner Rulings BH, BJ): **the
/// threshold hillslope stage.** `passes` passes of `erode_thermal`'s move rule
/// with a per-cell threshold, [`critical_talus`] of the critical angle `θc`
/// (`ROCK_PROPS`) of the rock each cell exposes *at the start of that pass*.
///
/// So strong rock (granite 60°) keeps steep faces that weak rock (shale 30°,
/// unconsolidated 33°) cannot hold: the excess over each rock's own angle
/// moves downslope, and a cap edge keeps a steeper face than the substrate
/// below it (§2.5, "the cap edge keeps a steep face (θc)").
///
/// Choices, each from the scope:
/// - the threshold is the **shedding** cell's (§4.3 indexes `talus_i` by the
///   cell whose excess moves);
/// - the exposed rock is re-read every pass (the contact switch of §4.1,
///   applied per pass), but the regolith thickness is the one the stage
///   started with, and the caller accounts the net change once, afterwards
///   (§4.9). GF-2 measured that writing regolith inside the iterations feeds
///   back (§5.6), so this stage does not;
/// - world maps wrap in x, as every generation stage does (`wrap`); the
///   manual Erode op's `erode_thermal` keeps the reference's no-wrap.
///
/// Must never write the column (it only reads it), and must never be used in
/// place of `erode_thermal` for the manual Erode op, whose golden is the
/// reference's scalar rule (§4.3). Panics if the column does not match the
/// grid or holds a rock byte that is not a [`cartalith_terrain::geology::Rock`]:
/// a threshold for "no rock" would have to be invented, and a mismatched
/// column describes a different world.
pub fn threshold_hillslope(fld: &mut [f32], w: usize, h: usize, passes: i32, wrap: bool, rock: &ThresholdHillslope) {
    use cartalith_terrain::geology::{Rock, ROCK_COUNT};
    assert!(rock.column.len() == w * h, "rock column is {} cells, needs exactly {} ({w}x{h})", rock.column.len(), w * h);
    // One threshold per rock type: `tan` once per rock, not once per cell.
    let mut by_rock = [0f64; ROCK_COUNT];
    for r in Rock::ALL {
        by_rock[r as usize] = critical_talus(r.props().theta_c_deg as f64, rock.cell_m, rock.sea, rock.peak_m);
    }
    let mut talus = vec![0f64; w * h];
    // Port-only (GF-3): the field's own top on entry, 1.0 unless it is above
    // 1 under Ruling DB's higher ceiling ([`field_top`]).
    let top = field_top(fld) as f64;
    for _ in 0..passes {
        talus.par_iter_mut().enumerate().for_each(|(i, t)| {
            let r = rock
                .column
                .exposed(i, fld[i], rock.r_expose)
                .unwrap_or_else(|| panic!("cell {i}: the column holds no valid rock (rock_top {})", rock.column.rock_top[i]));
            *t = by_rock[r as usize];
        });
        thermal_core(fld, w, h, 1, 0.0, Some(&talus), wrap, top);
    }
}

/// The 3x3 D8 neighbour-distance table, flattened row-major by `(dy+1)*3 +
/// (dx+1)`: `1.0` for the four orthogonal neighbours, `sqrt(2)` for the four
/// diagonals, `0.0` for the centre cell (never read as a distance — only used
/// to index the eight real neighbours). Shared by [`stream_power_routing`]'s
/// fill and receiver passes so both read the identical distances the
/// reference computes inline at each site.
pub(crate) fn d8_table() -> [f64; 9] {
    let mut d8 = [0f64; 9];
    for dy in -1i32..=1 {
        for dx in -1i32..=1 {
            d8[((dy + 1) * 3 + (dx + 1)) as usize] = (dx as f64).hypot(dy as f64);
        }
    }
    d8
}

/// Array-based binary min-heap, ported field-for-field from the JS
/// `MinHeap` inside `streamPowerKernel` (reference HTML lines
/// 4098-4107) — **not** substituted for `std::collections::BinaryHeap`.
/// `PROVENANCE.md` names priority-flood fill specifically: "equal-
/// priority pop order decides the fill tie-break and therefore lake
/// shape" — this exact sift-up/sift-down comparison and swap order is
/// the thing being ported, not just "a min-heap."
pub(crate) struct MinHeap {
    /// `(priority, value)` pairs in heap layout. One array of pairs rather
    /// than the reference's two parallel arrays (2026-11-15): a sift reads
    /// and moves both halves of an entry together, so keeping them in one
    /// cache line is the whole saving. The layout of entries is unchanged.
    e: Vec<(f32, i32)>,
    len: usize,
}

impl MinHeap {
    /// Preallocates the entry array to `cap` (the grid's cell count -- the
    /// heap never holds more than one entry per cell), so `push` never
    /// reallocates mid-fill.
    pub(crate) fn new(cap: usize) -> Self {
        Self { e: vec![(0.0, 0); cap], len: 0 }
    }

    /// Current entry count (not capacity) -- callers loop `while size() > 0`
    /// to drain the heap.
    pub(crate) fn size(&self) -> usize {
        self.len
    }

    /// Appends `(prio, val)` and sifts it up toward the root by parent
    /// comparison, matching the JS `MinHeap.push` exactly (the tie-break this
    /// port must reproduce, per the struct's own doc comment). Written with a
    /// moving hole instead of the reference's pairwise swaps (2026-11-15):
    /// every comparison is the reference's, made against the same value (the
    /// entry being sifted, which a swap would have carried along), so every
    /// entry ends in the slot the swap form leaves it in, with fewer writes.
    /// `minheap_matches_the_swap_form_pop_for_pop` holds it to the swap form.
    ///
    /// **A priority must never be NaN** (Ruling JP): [`MinHeap::pop`]'s
    /// branch-light sift is the old sift's choice only for NaN-free
    /// priorities, so a debug build refuses one here, at the place it enters,
    /// rather than letting a release build pick another slot silently. The
    /// fill pushes terrain heights, which the engine never lets go NaN.
    pub(crate) fn push(&mut self, prio: f32, val: i32) {
        debug_assert!(!prio.is_nan(), "MinHeap::push of a NaN priority (value {val})");
        let mut i = self.len;
        self.len += 1;
        while i > 0 {
            let par = (i - 1) / 2;
            if self.e[par].0 <= prio {
                break;
            }
            self.e[i] = self.e[par];
            i = par;
        }
        self.e[i] = (prio, val);
    }

    /// Removes and returns the minimum-priority value: takes the last entry
    /// as the one to sift, shrinks `len`, then sifts it down from the root,
    /// moving the smaller child up while it is strictly below the sifted
    /// entry. Ties keep the left child (strict `<` on the right), which is
    /// the tie order of the JS `MinHeap.pop`, and what makes the fill order
    /// (and therefore lake shape) reproducible. A moving hole, as in
    /// [`MinHeap::push`].
    ///
    /// **Branch-light (Ruling JP, `PERFORMANCE_TECHNIQUES_RESEARCH.md`
    /// sections 6.4 and 7.2).** The previous form made two data-dependent
    /// branches a level (is the left child below the sifted entry, then is the
    /// right below the smaller so far), and a sift of random priorities
    /// mispredicts about half of them. This form picks the smaller child with
    /// a compare that compiles to a select, then makes one branch a level. For
    /// priorities that are not NaN the two choose the same slot in every
    /// case: when `e[l] < x` both take the right child exactly when
    /// `e[r] < e[l]`; when `e[l] >= x` both move to the right exactly when
    /// `e[r] < x`, which forces `e[r] < e[l]`, and both stop otherwise.
    /// **With a NaN they can differ**, which is why [`MinHeap::push`] refuses
    /// one in a debug build. `minheap_matches_the_previous_pop_for_pop` holds
    /// it to the previous form and `minheap_matches_the_swap_form_pop_for_pop`
    /// to the reference's.
    /// Must never be called on an empty heap (indexes `e[0]`
    /// unconditionally); callers guard with [`MinHeap::size`].
    pub(crate) fn pop(&mut self) -> i32 {
        let rv = self.e[0].1;
        self.len -= 1;
        let last = self.len;
        if last > 0 {
            let x = self.e[last];
            let e = &mut self.e[..last];
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                if l >= last {
                    break;
                }
                let r = l + 1;
                let c = if r < last { l + usize::from(e[r].0 < e[l].0) } else { l };
                if e[c].0 >= x.0 {
                    break;
                }
                e[i] = e[c];
                i = c;
            }
            e[i] = x;
        }
        rv
    }
}

/// The stream-power tuning knobs `streamParams()` bundles (reference
/// HTML line 4261) — `state.stream`'s own fields plus the derived
/// `resist`/`g`/`world`/`sea` context values.
///
/// `Copy` because [`crate::tile::tile_erode`] derives a tile-scaled variant of
/// the caller's own params with `..*p` — a bag of eight scalars, so a copy is
/// what a reference would have cost anyway.
#[derive(Clone, Copy)]
pub struct StreamPowerParams {
    pub k: f64,
    pub uplift: f64,
    /// JS: `sp.deposit||0` — pass `0.0` for that fallback explicitly;
    /// not defaulted here.
    pub deposit: f64,
    /// JS: `sp.climateK||0`.
    pub climate_k: f64,
    pub iters: i32,
    pub resist: f64,
    pub g: f64,
    pub world: bool,
    pub sea: f64,
}

/// `streamPowerKernel()` (reference HTML lines 4082-4194): implicit
/// stream-power incision (Braun & Willett 2013) on a priority-flood-
/// filled surface, with multiple-flow-direction drainage area (Freeman
/// 1991) and an optional sediment-deposition pass.
///
/// Three real precision/ordering subtleties preserved deliberately:
/// - `Cc` (the per-cell implicit-incision coefficient) is a
///   `Float64Array` in JS, computed once and reused across all
///   `P.iters` passes — genuinely full `f64` precision throughout, not
///   rounded through `f32` at any point. Kept as `Vec<f64>` here.
/// - `area[j]+=...` (drainage-area spreading) and `sed[r]+=sed[i]`
///   (deposition's downstream sediment carry) are both the same
///   multi-writer-per-pass trap `erode_thermal`'s `delta[j]+=` and
///   `compute_flow`'s `acc[best]+=` already established: a single
///   target cell can receive contributions from several different
///   source cells within one pass, each JS write rounding to `f32`
///   individually.
/// - The deposition block's two conditional adjustments to `fld[i]`/
///   `sed[i]` are sequential, not simultaneous — the second condition
///   reads back the *already-updated* (rounded) values the first one
///   just wrote, exactly mirroring JS's statement order.
pub fn stream_power_kernel(
    fld: &mut [f32],
    stress: &[f32],
    resist: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
) {
    stream_power_kernel_bounded(fld, stress, resist, rain, w, h, p, None, None);
}

/// [`stream_power_kernel`] with the two boundary conditions a **tile-bounded**
/// re-run needs, and nothing else changed.
///
/// Both extras are `None` on the whole-world path, where this is
/// [`stream_power_kernel`] verbatim — the world entry point above is a
/// delegation, so the two cannot drift, and the golden-parity fixtures in
/// `tests/golden_parity_streampower.rs` exercise this body through it. The same
/// shape `cartalith_hydrology::build_channels_with_threshold` already uses for
/// the same reason: a tile needs one world-anchored number supplied rather than
/// derived, and the ported expression stays untouched.
///
/// - **`pinned`** — cells whose height is held fixed for the whole run
///   (Dirichlet base level). A pinned cell still routes: it is filled, it gets a
///   receiver, it carries drainage area and it passes sediment downstream. Only
///   its own `fld[i]` never moves — in the incision loop, in the deposition
///   loop, and in the final `clamp`, so it comes out bit-identical to what went
///   in. That last part is [`crate::tile::tile_erode`]'s whole seam guarantee
///   and is why the clamp is skipped too rather than assumed a no-op.
/// - **`area_seed`** — the per-cell starting drainage area, in place of the
///   world path's uniform `1.0` (one cell drains itself). This is the tile's
///   inflow boundary condition: EF-1's own units (`1/refine²` per fine cell,
///   plus the coarse network's inward crossings) make a tile's `A` mean the
///   same physical drained area the world pass's `A` means, so `Cc` — which is
///   `K·dt·A^m/L` — comes out on the world's own scale rather than the tile's.
///
/// # Panics
///
/// If either slice is supplied and is not exactly `w * h` long. A shorter one
/// would index out of bounds mid-loop after the expensive fill has already run;
/// a longer one means the caller is describing a different grid.
#[allow(clippy::too_many_arguments)]
pub fn stream_power_kernel_bounded(
    fld: &mut [f32],
    stress: &[f32],
    resist: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    pinned: Option<&[bool]>,
    area_seed: Option<&[f32]>,
) {
    stream_power_core(fld, stress, resist, rain, w, h, p, pinned, area_seed, None, None);
}

/// GF-2's rock input to stream power (`GEOLOGY_FIRST_SCOPE.md` §4.1, owner
/// Rulings BH and BJ): the column the kernel reads.
///
/// **What it does.** It replaces the legacy strength factor
/// `max(0.05, 1 − 0.7·resist·R_i)` with `κ(exposed_i)^c`, where the exposed
/// rock follows §2.5's rule at the cell's *current* height, so it is
/// re-read after every iteration. That is the scope's in-loop contact switch:
/// once a cap is incised below its contact, the next iteration erodes the
/// substrate at the substrate's rate.
///
/// **What it must never do.** It never changes the kernel's routing (fill,
/// receivers, drainage area are built from the surface exactly as on the
/// legacy path: once per call through [`stream_power_kernel_rock`], or every
/// `k` iterations through [`stream_power_kernel_rock_refreshed`], §5.11),
/// and it never reads `resistance_field`: with a rock input
/// the legacy factor is gone, not multiplied in (§4.1's formula has no
/// `resist` term). **It never writes `regolith`**: §4.9 says "the kernels do
/// not change; the caller adds `max(0, field_after − field_before)` to
/// regolith", so the caller accounts the call's net change
/// ([`account_regolith`]). A first build wrote regolith inside the
/// iterations; measured, it fed back (a pit filled in one iteration read as
/// unconsolidated, κ = 4, in the next) and roughly doubled the 1-3-cell lake
/// count against the control on all five GF-0 seeds at 800 km
/// (`GEOLOGY_FIRST_SCOPE.md` §5.6), so it was replaced by the scope's own
/// design.
pub struct StreamPowerRock<'a> {
    /// The GF-1 column. Read: `rock_top`, `rock_sub`, `contact`, `regolith`
    /// (§2.5's exposure rule). Written: only `contact`, and only by tectonic
    /// uplift (`dt·u`, the whole column rising), which is zero at the default
    /// `stream.uplift = 0`.
    pub column: &'a mut cartalith_terrain::geology::GeologyColumn,
    /// The rock contrast `c` of §4.1 (0 = uniform rock). The engine passes
    /// `tect.resist`, which §4.1 repurposes as `c` (§9 Q5).
    pub contrast: f64,
    /// §2.5's `R_EXPOSE`, already in normalised height units
    /// (`geology::m_to_norm(R_EXPOSE_M, sea, peak_m)`).
    pub r_expose: f32,
}

/// The stream-power `K` multiplier of one rock at contrast `c`: `κ^c`
/// (`GEOLOGY_FIRST_SCOPE.md` §4.1). `κ` is `ROCK_PROPS`' judgement column
/// (§2.3). At `c = 0` it is exactly `1.0` for every rock (`powf(0) = 1`), so
/// uniform rock is uniform by arithmetic identity.
///
/// Must never be clamped or floored: §4.1 dropped the legacy `0.05` floor
/// with the legacy factor, and `κ` is positive for every rock (asserted in
/// `cartalith_terrain::geology`'s table tests).
pub fn kappa_multiplier(rock: cartalith_terrain::geology::Rock, contrast: f64) -> f64 {
    (rock.props().kappa as f64).powf(contrast)
}

/// [`stream_power_kernel`] reading the GF-2 rock column instead of the legacy
/// resistance factor (`GEOLOGY_FIRST_SCOPE.md` §4.1, §4.9).
///
/// Why a separate entry point rather than a flag on the old one: the legacy
/// body is a golden-verified port (`tests/golden_parity_streampower.rs`), and
/// with no rock input the shared core takes the legacy arithmetic **by
/// control flow**, never by an identity of arithmetic (`MISTAKES.md`,
/// "Change generated output"). The whole-world path only; the tile-bounded
/// rock entry is [`crate::tile::tile_erode_rock`] (GF-8, §4.13), which §4.1
/// deferred until `tile_erode` had a production caller.
///
/// Inside the iterations, per cell:
/// - the coefficient is `K·g·κ(exposed)^c·(1 + 2·ck·rain)·dt·A^m/L`, the
///   exposed rock read at the cell's height *before* this update -- i.e.
///   after the previous iteration, which is §4.1's "after it updates
///   `fld[i]`, if `fld[i] < contact[i]`, set `Cc[i] ← Cc_sub[i]`";
/// - the regolith thickness is the one the call started with (§4.9: the
///   caller accounts deposits and stripping once, on the call's net change).
///
/// Must never be called with a column shorter than the grid (it panics on
/// the index, which is the right failure: a mismatched column describes a
/// different world).
pub fn stream_power_kernel_rock(
    fld: &mut [f32],
    stress: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    rock: &mut StreamPowerRock,
) {
    assert!(rock.column.len() == w * h, "rock column is {} cells, needs exactly {} ({w}x{h})", rock.column.len(), w * h);
    stream_power_core(fld, stress, &[], rain, w, h, p, None, None, Some(rock), None);
}

/// [`stream_power_kernel`] with its drainage routing rebuilt from the current
/// surface every `refresh_every` iterations (`GEOLOGY_FIRST_SCOPE.md` §5.11).
///
/// **What it does.** Iteration `0` routes as the reference does; iterations
/// `every`, `2·every`, ... re-run the fill, receivers, drainage area and `Cc`
/// on the surface the previous iterations left, then carry on. Everything
/// else -- the uplift field, the update, the deposition, the final clamp -- is
/// the legacy kernel's. A refresh interval of at least `p.iters` never
/// refreshes, so it is [`stream_power_kernel`] bit for bit.
///
/// **Why.** With routing frozen for a whole call, every iteration follows the
/// tree of the surface the call started from, however far the surface has
/// moved since. GF-10 found that the cause of the excess 1-3-cell lakes on
/// long runs (τ = 4, 36 iterations; §5.10). The mechanism inside the frozen
/// call was not isolated. At the app's 9 iterations §5.11 measured refreshing
/// every iteration as moving about 98 % of cells and the small-lake count
/// either way by seed (fewer on 3 of 5, more on 2), so this is a tool for long
/// runs, not a general fix.
///
/// **What it must never do.** It is not the app's or the parity path's
/// kernel: refreshing moves generated output (§5.11 measures by how much), so
/// no caller on `WorldParams::defaults()` or on the app's gated-off defaults
/// may reach it. `NonZeroUsize` because "refresh every 0 iterations" has no
/// meaning, and a `0` read as "never" would be a plausible-looking sentinel.
#[allow(clippy::too_many_arguments)]
pub fn stream_power_kernel_refreshed(
    fld: &mut [f32],
    stress: &[f32],
    resist: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    refresh_every: std::num::NonZeroUsize,
) {
    stream_power_core(fld, stress, resist, rain, w, h, p, None, None, None, Some(refresh_every));
}

/// [`stream_power_kernel`] with a **pinned** set of cells held at their
/// heights (the bounded kernel's Dirichlet base level) **and** the routing
/// rebuilt every `refresh_every` iterations (as [`stream_power_kernel_refreshed`]).
///
/// **What it is for.** The orogen dissection pass (owner Ruling CU item 1,
/// `cartalith_engine`'s `orogen_dissect`): stream power run inside an
/// orogenic belt only, everything outside it pinned, so the belt's valleys
/// grade to its own forelands and coasts while the rest of the world does not
/// move, with the routing refreshed so the drainage can reorganise around the
/// relief it is cutting (a frozen tree only deepens the surface's first
/// drainage; `GEOLOGY_FIRST_SCOPE.md` §5.10-§5.11).
///
/// **What it must never do.** Be reached from the parity path or any caller on
/// `WorldParams::defaults()`: it is the shared core with both extras on, so
/// every statement is the ported kernel's, but refreshing moves generated
/// output by design.
#[allow(clippy::too_many_arguments)]
pub fn stream_power_kernel_pinned_refreshed(
    fld: &mut [f32],
    stress: &[f32],
    resist: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    pinned: &[bool],
    refresh_every: std::num::NonZeroUsize,
) {
    stream_power_core(fld, stress, resist, rain, w, h, p, Some(pinned), None, None, Some(refresh_every));
}

/// [`stream_power_kernel_rock`] with the routing refreshed every
/// `refresh_every` iterations, as [`stream_power_kernel_refreshed`] does for
/// the legacy kernel (`GEOLOGY_FIRST_SCOPE.md` §5.11).
///
/// **What it does.** The GF-2 rock kernel (κ lookup, in-loop contact switch,
/// uplift lifting the contact), with the fill, receivers, area and the
/// rock-free part of `Cc` rebuilt from the current surface at iterations
/// `every`, `2·every`, .... The rock multiplier is still read per iteration.
///
/// **Why.** The `geology_processes` path runs this kernel for `τ`-scaled
/// iteration counts (GF-7's clock), and a frozen tree over 36 iterations at
/// `τ = 4` was GF-10's measured small-lake cause.
///
/// **What it must never do.** Write `regolith` (the caller accounts the net
/// change, §4.9, as for [`stream_power_kernel_rock`]); or be reached with the
/// processes gated off.
#[allow(clippy::too_many_arguments)]
pub fn stream_power_kernel_rock_refreshed(
    fld: &mut [f32],
    stress: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    rock: &mut StreamPowerRock,
    refresh_every: std::num::NonZeroUsize,
) {
    assert!(rock.column.len() == w * h, "rock column is {} cells, needs exactly {} ({w}x{h})", rock.column.len(), w * h);
    stream_power_core(fld, stress, &[], rain, w, h, p, None, None, Some(rock), Some(refresh_every));
}

/// The body shared by [`stream_power_kernel_bounded`] (legacy, `rock =
/// None`), [`stream_power_kernel_rock`] and the two `_refreshed` entry points.
/// With `rock = None` and `refresh_every = None` every statement below is the
/// legacy port's, unchanged: the rock branches are separate arms and the
/// routing is built exactly once ([`stream_power_routing`] is the ported
/// setup, moved), so the kernel goldens stay bit-identical by construction.
///
/// `refresh_every`: `None` routes once (the reference's frozen tree);
/// `Some(k)` rebuilds the routing before iterations `k`, `2k`, .... Must never
/// be passed `Some` by a caller on the parity path or the app's defaults.
#[allow(clippy::too_many_arguments)]
fn stream_power_core(
    fld: &mut [f32],
    stress: &[f32],
    resist: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    pinned: Option<&[bool]>,
    area_seed: Option<&[f32]>,
    rock: Option<&mut StreamPowerRock>,
    refresh_every: Option<std::num::NonZeroUsize>,
) {
    stream_power_core_with(fld, stress, resist, rain, w, h, p, pinned, area_seed, rock, refresh_every, true);
}

/// [`stream_power_core`] with the basin-parallel schedule as a switch:
/// `basins = false` runs incision and deposition as the reference's single
/// serial loops, `true` (every production caller) runs each independent
/// drainage tree on its own rayon task ([`BasinGroups`]). The two are
/// bit-identical; the switch exists so
/// `basin_parallel_stream_power_is_bit_identical_to_the_serial_loops` can
/// prove it. The rock path (`rock` is `Some`) always runs serially: its
/// column is one `&mut` the tasks would share.
#[allow(clippy::too_many_arguments)]
fn stream_power_core_with(
    fld: &mut [f32],
    stress: &[f32],
    resist: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    pinned: Option<&[bool]>,
    area_seed: Option<&[f32]>,
    mut rock: Option<&mut StreamPowerRock>,
    refresh_every: Option<std::num::NonZeroUsize>,
    basins: bool,
) {
    let n = w * h;
    if let Some(m) = pinned {
        assert!(m.len() == n, "pinned mask is {} cells, needs exactly {n} ({w}x{h})", m.len());
    }
    if let Some(a) = area_seed {
        assert!(a.len() == n, "area seed is {} cells, needs exactly {n} ({w}x{h})", a.len());
    }
    // The final clamp's top: 1.0 unless the field came in above 1 (Ruling
    // DB's higher ceiling; [`field_top`]).
    let top = field_top(fld);
    // One closure rather than an `if let` at four sites. It is a runtime check,
    // **not** a compiled-away one: `pinned` is a value, and this function is
    // far too large for LLVM to inline into `stream_power_kernel` and
    // specialise the `None`. Measured rather than assumed, at 1024x1024,
    // median of seven, harness run alone -- `iters: 0` is 195.2/195.4 ms across
    // two runs against a single pre-change sample of 196.6, and `iters: 9` is
    // 289.2/289.1 against 284.9. The setup is unaffected (the check is only in
    // the iteration loops) and the iteration loops are ~1.5% dearer, which is
    // ~0.1% of a generation -- but the pre-change figure is one sample with no
    // spread, so **no difference is established** and none is claimed. The
    // zero-cost version is a private generic inner function monomorphised over
    // a pin type; it is not worth the duplication in a golden-parity kernel for
    // a number this size.
    let is_pinned = |i: usize| pinned.is_some_and(|m| m[i]);
    let sea = p.sea;

    // NOT parallelized: `ss` is a running SUM (not a max), and unlike
    // max/min, floating-point summation is order-dependent -- a parallel
    // reduction could round differently and, in a rare edge case, flip
    // the `ss < 1e-3` branch below. Cheap (O(n), trivial per-cell work),
    // not worth risking bit-exactness for.
    let mut u = vec![0f32; n];
    let mut ss = 0.0f64;
    for i in 0..n {
        let s = stress[i];
        if s > 0.0 {
            u[i] = s;
        }
        ss += (s as f64).abs();
    }
    if ss < 1e-3 {
        // Per-cell, independent -- safe.
        u.par_iter_mut().enumerate().for_each(|(i, uv)| {
            *uv = ((fld[i] as f64 - 0.3).max(0.0)) as f32;
        });
    }
    // Max is associative/commutative for real values -- a parallel
    // reduction gives the exact same result as the sequential running-max
    // (same reasoning `cartalith-climate::build_wind`'s own `mx` uses).
    let u_max = u.par_iter().map(|&uv| uv as f64).reduce(|| 1e-6f64, f64::max);
    u.par_iter_mut().for_each(|uv| {
        *uv = ((*uv as f64 / u_max) * p.uplift) as f32;
    });

    let dt = 1.0f64;
    let dep = p.deposit;

    // `kc[k]` = κ_k^c for each rock, looked up by the exposed rock's index.
    let kc: Option<[f64; cartalith_terrain::geology::ROCK_COUNT]> = rock
        .as_ref()
        .map(|r| cartalith_terrain::geology::Rock::ALL.map(|k| kappa_multiplier(k, r.contrast)));
    // The routing: built once, as the reference does, and rebuilt from the
    // current surface every `refresh_every` iterations when a caller asks
    // (`None` never rebuilds, so the legacy and GF-2 callers are the frozen
    // kernel by control flow).
    let StreamPowerRouting { mut order, mut rcv, mut rdist, mut area, mut cc } =
        stream_power_routing(fld, resist, rain, w, h, p, area_seed, kc.is_some());
    // Deposition's capacity factor `0.005 * area^0.5`, once per routing and in
    // parallel, instead of once per cell per iteration inside the serial
    // reverse-order carry (2026-11-15, `PERFORMANCE_BENCHMARKS.md` §12.6).
    // `area` is fixed between routings, and the carry computes
    // `0.005 * area.powf(0.5) * slope` left to right, so multiplying this
    // stored product by `slope` is the same two roundings on the same values:
    // bit-identical. Empty when the call deposits nothing.
    let cap_k = |area: &[f32]| -> Vec<f64> {
        if dep > 0.0 {
            area.par_iter().map(|&a| 0.005 * (a as f64).powf(0.5)).collect()
        } else {
            Vec::new()
        }
    };
    let mut cap_area = cap_k(&area);
    // The independent drainage trees of the receiver forest, rebuilt with
    // each routing (`BasinGroups`). Incision alone may cut the forest at
    // pinned cells, whose heights never change; deposition carries sediment
    // through pinned cells, so with deposition on the trees stay whole.
    // With one worker the trees would run one after another anyway, so the
    // grouping's extra passes would be pure cost: measured on the 6T at
    // `RAYON_NUM_THREADS=1` (§12.6), the serial loops are then the faster form.
    let use_basins = basins && rock.is_none() && rayon::current_num_threads() > 1;
    let groups_for = |order: &[i32], rcv: &[i32]| -> Option<BasinGroups> {
        if use_basins {
            basin_groups(order, rcv, if dep > 0.0 { None } else { pinned })
        } else {
            None
        }
    };
    let mut groups = groups_for(&order, &rcv);
    // The rock multiplier at cell `i`, read at its current height through
    // §2.5's exposure rule (`GeologyColumn::exposed`). A column always has a
    // top rock (GF-1 writes one per cell). An out-of-range code is refused
    // loudly rather than read as some plausible rock (`MISTAKES.md`: never
    // encode "no value" as a plausible value); `build_geology` cannot write
    // one.
    let rock_mult = |col: &cartalith_terrain::geology::GeologyColumn, kc: &[f64; cartalith_terrain::geology::ROCK_COUNT], r_expose: f32, i: usize, z: f32| -> f64 {
        let k = col.exposed(i, z, r_expose).expect("GF-2: the rock column holds a code that is not a rock");
        kc[k as usize]
    };

    // A genuine donor-receiver wavefront dependency, not just across
    // `p.iters` iterations but WITHIN a single iteration too -- `fld[i]`'s
    // update reads `fld[r]`, which the receivers-before-donors comment below
    // confirms was *already updated earlier in this same pass*; deposition
    // has the same shape in reverse (scatters into `sed[r]`). The dependency
    // runs only along one drainage tree, though, so since 2026-11-15 each
    // tree runs on its own task (`BasinGroups`, bit-identical); the
    // whole-grid serial loops below are kept for the rock path and as the
    // fallback.
    for it in 0..p.iters {
        if let Some(every) = refresh_every {
            if it > 0 && it as usize % every.get() == 0 {
                StreamPowerRouting { order, rcv, rdist, area, cc } =
                    stream_power_routing(fld, resist, rain, w, h, p, area_seed, kc.is_some());
                cap_area = cap_k(&area);
                groups = groups_for(&order, &rcv);
            }
        }
        let old_h: Option<Vec<f32>> = if dep > 0.0 { Some(fld.to_vec()) } else { None };
        // receivers-before-donors: `order` runs low-to-high fill order,
        // so a cell's receiver (always lower) is updated before it is.
        if let Some(g) = groups.as_ref() {
            incise_by_basin(fld, g, &rcv, &u, &cc, dt, pinned);
        } else {
        #[allow(clippy::needless_range_loop)]
        for k in 0..n {
            let i = order[k] as usize;
            let r = rcv[i];
            if r < 0 || is_pinned(i) {
                continue;
            }
            let r = r as usize;
            match (rock.as_deref_mut(), kc.as_ref()) {
                (Some(rk), Some(kc)) => {
                    // GF-2: the contact switch (§4.1) is this read -- the
                    // exposed rock at the height the previous iteration left.
                    let c = cc[i] * rock_mult(&*rk.column, kc, rk.r_expose, i, fld[i]);
                    let lifted = fld[i] as f64 + dt * u[i] as f64;
                    let val = (lifted + c * fld[r] as f64) / (1.0 + c);
                    let new = val as f32;
                    // Tectonic uplift raises the whole column, contact with
                    // it (the rebound rule of §4.2 applied to uplift; zero at
                    // the default `stream.uplift = 0`). NaN stays NaN on a
                    // single-layer cell.
                    if u[i] != 0.0 {
                        rk.column.contact[i] = (rk.column.contact[i] as f64 + dt * u[i] as f64) as f32;
                    }
                    fld[i] = new;
                }
                _ => {
                    let c = cc[i];
                    let val = (fld[i] as f64 + dt * u[i] as f64 + c * fld[r] as f64) / (1.0 + c);
                    fld[i] = val as f32;
                }
            }
        }
        }
        if dep > 0.0 {
            let old_h = old_h.expect("old_h is Some whenever dep > 0.0");
            // Each cell's eroded column, independent per cell: parallel.
            let mut sed = vec![0f32; n];
            sed.par_iter_mut().enumerate().for_each(|(i, s)| {
                *s = ((old_h[i] as f64 + dt * u[i] as f64 - fld[i] as f64).max(0.0)) as f32;
            });
            if let Some(g) = groups.as_ref() {
                deposit_by_basin(fld, &mut sed, g, &DepositInputs { rcv: &rcv, rdist: &rdist, cap_area: &cap_area, old_h: &old_h, u: &u, dt, dep, sea, pinned });
            } else {
            for k in (0..n).rev() {
                let i = order[k] as usize;
                let r = rcv[i];
                if r < 0 {
                    continue;
                }
                let r = r as usize;
                let rd = if rdist[i] != 0.0 { rdist[i] as f64 } else { 1.0 };
                let slope = ((fld[i] as f64 - fld[r] as f64) / rd).max(1e-6);
                let cap = cap_area[i] * slope;
                let ceil = old_h[i] as f64 + dt * u[i] as f64;

                // A pinned cell deposits nothing (its height is fixed) and
                // therefore keeps all of its sediment, which the carry below
                // then passes downstream unchanged -- mass conserving, and the
                // two `sed[i]` decrements are inside the same guard as the
                // `fld[i]` writes they pay for.
                if !is_pinned(i) {
                    if sed[i] as f64 > cap {
                        let mut d = (sed[i] as f64 - cap) * dep;
                        if fld[i] as f64 + d > ceil {
                            d = (ceil - fld[i] as f64).max(0.0);
                        }
                        fld[i] = (fld[i] as f64 + d) as f32;
                        sed[i] = (sed[i] as f64 - d) as f32;
                    }
                    if fld[i] as f64 <= sea && sed[i] as f64 > 0.0 {
                        let mut d = sed[i] as f64 * dep * 0.8;
                        if fld[i] as f64 + d > ceil {
                            d = (ceil - fld[i] as f64).max(0.0);
                        }
                        fld[i] = (fld[i] as f64 + d) as f32;
                        sed[i] = (sed[i] as f64 - d) as f32;
                    }
                }
                sed[r] = (sed[r] as f64 + sed[i] as f64) as f32;
            }
            }
        }
    }

    fld.par_iter_mut().enumerate().for_each(|(i, v)| {
        if !is_pinned(i) {
            *v = v.clamp(0.0, top)
        }
    });
}

/// One pass's routing, as [`stream_power_routing`] builds it. Every vector is
/// `w * h` long. `rcv[i]` is `-1` for a cell with no lower neighbour (a pit
/// or the fill's own boundary), and such a cell's `cc[i]` is `0.0` and is
/// never read.
/// Cells per block of [`mfd_area_scatter`]'s parallel weight pass. A
/// labelled judgement, not a measurement: 32 768 cells of [`MfdFan`] (104
/// bytes each) is 3.4 MB of scratch, small beside the grid's own buffers on a
/// phone, and each block is thousands of cells per rayon task. The value
/// cannot move the output -- it only decides how far ahead of the serial
/// scatter the weights are computed -- and the tests run block sizes that do
/// not divide the grid.
const MFD_AREA_BLOCK: usize = 32_768;

/// One cell's downslope fan for [`mfd_area_scatter`]: the receiving
/// neighbours in the reference's `dy`-then-`dx` visiting order (`j`, ended by
/// `-1` when fewer than eight), each neighbour's `sl.powf(1.1)` weight, and
/// their sum `sw` accumulated in that same order.
#[derive(Clone, Copy)]
struct MfdFan {
    j: [i32; 8],
    pw: [f64; 8],
    sw: f64,
}

/// The stream-power routing's multiple-flow-direction drainage area: walks
/// `order` from its end to its start (high to low) and has each cell hand its
/// `area` to every strictly lower neighbour in proportion to `slope^1.1`
/// (`p = 1.1`, the reference's MFD exponent). Must never be fed a `filled`
/// that changes during the pass; `area` is updated in place.
///
/// The weights are computed in parallel a block at a time and the scatter
/// replays them serially in the reference's order -- see the call site for
/// why that is bit-identical to the one-loop form it replaced (kept as the
/// oracle in `mfd_area_blocked_is_bit_identical_to_the_serial_pass`).
fn mfd_area_scatter(area: &mut [f32], order: &[i32], filled: &[f32], w: usize, h: usize, wrap: bool, d8: &[f64; 9]) {
    // With one worker there is nothing to overlap, and staging the weights
    // through the block only adds memory traffic (measured on the 6T at
    // `RAYON_NUM_THREADS=1`, §12.6), so the one-loop form runs instead.
    if rayon::current_num_threads() > 1 {
        mfd_area_scatter_blocked(area, order, filled, w, h, wrap, d8, MFD_AREA_BLOCK);
    } else {
        mfd_area_scatter_serial(area, order, filled, w, h, wrap, d8);
    }
}

/// The MFD area pass as one loop, exactly as `stream_power_routing` carried
/// it before 2026-11-15: each cell's weights are computed where they are
/// scattered. The single-worker path of [`mfd_area_scatter`], and the oracle
/// `mfd_area_blocked_is_bit_identical_to_the_serial_pass` holds the blocked
/// form to.
fn mfd_area_scatter_serial(area: &mut [f32], order: &[i32], filled: &[f32], w: usize, h: usize, wrap: bool, d8: &[f64; 9]) {
    let n = order.len();
    for k in (0..n).rev() {
        let i = order[k] as usize;
        let x = (i % w) as i64;
        let y = (i / w) as i64;
        let hh = filled[i] as f64;
        let a = area[i] as f64;
        let mut sw = 0.0f64;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut nx = x + dx;
                let ny = y + dy;
                if wrap {
                    nx = cartalith_jsmath::wrap_index(nx, w as i64);
                } else if nx < 0 || nx >= w as i64 {
                    continue;
                }
                if ny < 0 || ny >= h as i64 {
                    continue;
                }
                let j = (ny * w as i64 + nx) as usize;
                let sl = (hh - filled[j] as f64) / d8[((dy + 1) * 3 + (dx + 1)) as usize];
                if sl > 0.0 {
                    sw += sl.powf(1.1);
                }
            }
        }
        if sw > 0.0 {
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let mut nx = x + dx;
                    let ny = y + dy;
                    if wrap {
                        nx = cartalith_jsmath::wrap_index(nx, w as i64);
                    } else if nx < 0 || nx >= w as i64 {
                        continue;
                    }
                    if ny < 0 || ny >= h as i64 {
                        continue;
                    }
                    let j = (ny * w as i64 + nx) as usize;
                    let sl = (hh - filled[j] as f64) / d8[((dy + 1) * 3 + (dx + 1)) as usize];
                    if sl > 0.0 {
                        area[j] = (area[j] as f64 + a * sl.powf(1.1) / sw) as f32;
                    }
                }
            }
        }
    }
}

/// [`mfd_area_scatter`] with the block size as an argument, so the tests can
/// prove the block size moves nothing. `block` must be at least 1.
#[allow(clippy::too_many_arguments)]
fn mfd_area_scatter_blocked(
    area: &mut [f32],
    order: &[i32],
    filled: &[f32],
    w: usize,
    h: usize,
    wrap: bool,
    d8: &[f64; 9],
    block: usize,
) {
    assert!(block >= 1, "mfd_area_scatter_blocked: block must be at least 1");
    let n = order.len();
    let mut fans = vec![MfdFan { j: [-1; 8], pw: [0.0; 8], sw: 0.0 }; block.min(n)];
    let mut hi = n;
    while hi > 0 {
        let lo = hi.saturating_sub(block);
        let fans = &mut fans[..hi - lo];
        // Slot `s` holds order position `hi - 1 - s`, so walking the slots
        // upward walks the order downward, as the reference does.
        fans.par_iter_mut().enumerate().for_each(|(s, f)| {
            let i = order[hi - 1 - s] as usize;
            let x = (i % w) as i64;
            let y = (i / w) as i64;
            let hh = filled[i] as f64;
            let mut sw = 0.0f64;
            let mut m = 0usize;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let mut nx = x + dx;
                    let ny = y + dy;
                    if wrap {
                        nx = cartalith_jsmath::wrap_index(nx, w as i64);
                    } else if nx < 0 || nx >= w as i64 {
                        continue;
                    }
                    if ny < 0 || ny >= h as i64 {
                        continue;
                    }
                    let j = (ny * w as i64 + nx) as usize;
                    let sl = (hh - filled[j] as f64) / d8[((dy + 1) * 3 + (dx + 1)) as usize];
                    if sl > 0.0 {
                        let pw = sl.powf(1.1);
                        sw += pw;
                        f.j[m] = j as i32;
                        f.pw[m] = pw;
                        m += 1;
                    }
                }
            }
            if m < 8 {
                f.j[m] = -1;
            }
            f.sw = sw;
        });
        for (s, f) in fans.iter().enumerate() {
            if f.sw > 0.0 {
                let a = area[order[hi - 1 - s] as usize] as f64;
                for m in 0..8 {
                    let j = f.j[m];
                    if j < 0 {
                        break;
                    }
                    let j = j as usize;
                    area[j] = (area[j] as f64 + a * f.pw[m] / f.sw) as f32;
                }
            }
        }
        hi = lo;
    }
}

/// A `*mut T` that rayon tasks may share. Sound only under the discipline
/// [`BasinGroups`] provides: every cell is written by exactly one task, and
/// a task reads another cell only when that cell belongs to the same task
/// (its receiver, or a cell whose value no task writes).
#[derive(Clone, Copy)]
struct SharedMut<T>(*mut T);
// SAFETY: see the type's doc comment; the pointer is only dereferenced at
// indices the owning basin task alone writes.
unsafe impl<T: Send> Send for SharedMut<T> {}
// SAFETY: as for `Send`.
unsafe impl<T: Send> Sync for SharedMut<T> {}

/// The receiver forest of one stream-power routing split into its
/// independent trees ("basins"), each tree's cells kept in `order` sequence
/// (2026-11-15, `PERFORMANCE_BENCHMARKS.md` §12.6; the scope's §2.2 found the
/// fill order is only a topological order).
///
/// **Why this is bit-identical to the serial loops.** Incision (7a) updates a
/// cell from its own old height and its receiver's height *after this pass*;
/// deposition (7b) reads its receiver's height before 7b touches it and adds
/// its sediment into the receiver. A cell's receiver is always in its own
/// tree, so a tree never reads or writes another tree's cells, and walking
/// one tree's cells in their `order` sequence (forward for 7a, backward for
/// 7b) performs, for every cell, the same operations on the same values as
/// the whole-grid loop -- including the order of the f32 additions of
/// several donors into one receiver's `sed`, which is their relative order
/// in `order`. Trees run on separate rayon tasks, largest first.
///
/// `cut` (incision without deposition only) ends a tree at a pinned cell:
/// a pinned cell's height never changes, so its donors may start trees of
/// their own; pinned cells are then left out, since incision skips them.
pub(crate) struct BasinGroups {
    /// Cell indices, tree by tree, each tree in `order` sequence.
    cells: Vec<u32>,
    /// Tree `g` is `cells[starts[g]..starts[g + 1]]`; trees largest first.
    starts: Vec<usize>,
}

impl BasinGroups {
    /// Runs `f` on every tree's cells, the trees in parallel.
    fn for_each(&self, f: impl Fn(&[u32]) + Sync) {
        (0..self.starts.len() - 1).into_par_iter().with_max_len(1).for_each(|g| f(&self.cells[self.starts[g]..self.starts[g + 1]]));
    }
}

/// Splits `order`'s receiver forest into [`BasinGroups`]. `None` when
/// `order` is not receivers-before-donors at some cell (the fill guarantees
/// it is, scope §2.2), so the caller falls back to the serial loops rather
/// than schedule a cell ahead of its receiver.
pub(crate) fn basin_groups(order: &[i32], rcv: &[i32], cut: Option<&[bool]>) -> Option<BasinGroups> {
    let n = order.len();
    let skip = |c: usize| cut.is_some_and(|m| m[c]);
    // Each cell's tree root, and each root's cell count.
    let mut root = vec![u32::MAX; n];
    let mut slot = vec![0u32; n];
    for &c in order {
        let c = c as usize;
        if skip(c) {
            continue;
        }
        let r = rcv[c];
        let g = if r < 0 || skip(r as usize) {
            c as u32
        } else {
            let g = root[r as usize];
            if g == u32::MAX {
                return None;
            }
            g
        };
        root[c] = g;
        slot[g as usize] += 1;
    }
    let mut roots: Vec<u32> = (0..n as u32).into_par_iter().filter(|&c| slot[c as usize] > 0).collect();
    roots.par_sort_unstable_by(|&a, &b| slot[b as usize].cmp(&slot[a as usize]).then(a.cmp(&b)));
    let mut starts = Vec::with_capacity(roots.len() + 1);
    let mut at = 0usize;
    for &g in &roots {
        starts.push(at);
        let len = slot[g as usize] as usize;
        slot[g as usize] = at as u32;
        at += len;
    }
    starts.push(at);
    let mut cells = vec![0u32; at];
    for &c in order {
        let c = c as usize;
        if skip(c) {
            continue;
        }
        let g = root[c] as usize;
        cells[slot[g] as usize] = c as u32;
        slot[g] += 1;
    }
    Some(BasinGroups { cells, starts })
}

/// One incision pass (scope phase 7a, no rock column) tree by tree: the
/// serial loop's `(fld[i] + dt*u[i] + c*fld[r]) / (1 + c)`, unchanged.
fn incise_by_basin(fld: &mut [f32], g: &BasinGroups, rcv: &[i32], u: &[f32], cc: &[f64], dt: f64, pinned: Option<&[bool]>) {
    let fp = SharedMut(fld.as_mut_ptr());
    g.for_each(|cells| {
        let fp = fp;
        for &c in cells {
            let i = c as usize;
            let r = rcv[i];
            if r < 0 || pinned.is_some_and(|m| m[i]) {
                continue;
            }
            let c = cc[i];
            // SAFETY: `i` and its receiver are in this tree only (see
            // `BasinGroups`), or the receiver is pinned and never written.
            unsafe {
                let val = (*fp.0.add(i) as f64 + dt * u[i] as f64 + c * *fp.0.add(r as usize) as f64) / (1.0 + c);
                *fp.0.add(i) = val as f32;
            }
        }
    });
}

/// A single-receiver accumulation `acc[r] += acc[i]` over `g`'s trees, each
/// walked backward in `order` sequence, the trees in parallel. Every
/// receiver takes its donors' f32 additions in the reference's order, so the
/// result is the serial reverse-order loop's, bit for bit (`BasinGroups`).
/// Used by the glacial pass's ice-flux accumulation.
pub(crate) fn accumulate_by_basin(acc: &mut [f32], g: &BasinGroups, rcv: &[i32]) {
    let ap = SharedMut(acc.as_mut_ptr());
    g.for_each(|cells| {
        let ap = ap;
        for &c in cells.iter().rev() {
            let i = c as usize;
            let r = rcv[i];
            if r >= 0 {
                // SAFETY: `i` and `r` are in this tree only (`BasinGroups`).
                unsafe {
                    let ar = ap.0.add(r as usize);
                    *ar = (*ar as f64 + *ap.0.add(i) as f64) as f32;
                }
            }
        }
    });
}

/// What [`deposit_by_basin`] reads besides the two fields it writes.
struct DepositInputs<'a> {
    rcv: &'a [i32],
    rdist: &'a [f32],
    cap_area: &'a [f64],
    old_h: &'a [f32],
    u: &'a [f32],
    dt: f64,
    dep: f64,
    sea: f64,
    pinned: Option<&'a [bool]>,
}

/// One deposition pass (scope phase 7b) tree by tree, each tree walked
/// backward: the serial loop's capacity clamp, below-sea dump and
/// `sed[r] += sed[i]` carry, unchanged.
fn deposit_by_basin(fld: &mut [f32], sed: &mut [f32], g: &BasinGroups, d: &DepositInputs) {
    let fp = SharedMut(fld.as_mut_ptr());
    let sp = SharedMut(sed.as_mut_ptr());
    g.for_each(|cells| {
        let (fp, sp) = (fp, sp);
        for &c in cells.iter().rev() {
            let i = c as usize;
            let r = d.rcv[i];
            if r < 0 {
                continue;
            }
            let r = r as usize;
            // SAFETY: `i` and `r` belong to this tree alone (the groups are
            // built uncut whenever deposition runs).
            unsafe {
                let fld_i = fp.0.add(i);
                let sed_i = sp.0.add(i);
                let rd = if d.rdist[i] != 0.0 { d.rdist[i] as f64 } else { 1.0 };
                let slope = ((*fld_i as f64 - *fp.0.add(r) as f64) / rd).max(1e-6);
                let cap = d.cap_area[i] * slope;
                let ceil = d.old_h[i] as f64 + d.dt * d.u[i] as f64;
                if !d.pinned.is_some_and(|m| m[i]) {
                    if *sed_i as f64 > cap {
                        let mut dd = (*sed_i as f64 - cap) * d.dep;
                        if *fld_i as f64 + dd > ceil {
                            dd = (ceil - *fld_i as f64).max(0.0);
                        }
                        *fld_i = (*fld_i as f64 + dd) as f32;
                        *sed_i = (*sed_i as f64 - dd) as f32;
                    }
                    if *fld_i as f64 <= d.sea && *sed_i as f64 > 0.0 {
                        let mut dd = *sed_i as f64 * d.dep * 0.8;
                        if *fld_i as f64 + dd > ceil {
                            dd = (ceil - *fld_i as f64).max(0.0);
                        }
                        *fld_i = (*fld_i as f64 + dd) as f32;
                        *sed_i = (*sed_i as f64 - dd) as f32;
                    }
                }
                let sed_r = sp.0.add(r);
                *sed_r = (*sed_r as f64 + *sed_i as f64) as f32;
            }
        }
    });
}

/// The routing one stream-power pass reads (built by `stream_power_routing`): cell indices in fill order, D8 receivers and distances, multiple-flow drainage area and the per-cell incision coefficient.
struct StreamPowerRouting {
    /// Cell indices in priority-flood order, lowest filled height first, so a
    /// receiver is always updated before its donors.
    order: Vec<i32>,
    rcv: Vec<i32>,
    /// D8 distance to `rcv[i]` (1 or √2), `1.0` where there is no receiver.
    rdist: Vec<f32>,
    /// Multiple-flow drainage area in cells (or the tile's seed units).
    area: Vec<f32>,
    /// `K·dt·A^m/L` with the legacy strength and climate factors, or, with a
    /// rock input, everything but the per-iteration rock multiplier.
    cc: Vec<f64>,
}


/// The drainage routing one stream-power pass reads, and the per-cell incision
/// coefficient built on it: priority-flood fill order, D8 steepest-descent
/// receivers and their distances, Freeman (1991) multiple-flow drainage area,
/// and `Cc`.
///
/// **What it does.** Exactly the setup `streamPowerKernel()` (reference HTML
/// lines 4082-4194) runs once before its iterations, moved into one function
/// so [`stream_power_core`] can run it again when a caller asks for a routing
/// refresh. The statements are the ported ones, unchanged and in the same
/// order: a caller that builds it once gets the frozen-routing kernel bit for
/// bit (the golden fixtures in `tests/golden_parity_streampower.rs` pin that).
///
/// **Why it exists.** GF-10's diagnosis (`GEOLOGY_FIRST_SCOPE.md` §5.10) found
/// the routing frozen across a long call to be the cause of its excess small
/// lakes; §5.11 measures rebuilding it mid-call, which needs this setup
/// callable more than once.
///
/// **What it must never do.** It never writes `fld` (it reads the surface as
/// it stands), never reads the rock column (the rock multiplier stays per
/// iteration, in the caller's loop), and never skips the `area_seed` a tile
/// supplies: a refreshed tile must still mean the world's drained area.
#[allow(clippy::too_many_arguments)]
fn stream_power_routing(
    fld: &[f32],
    resist: &[f32],
    rain: &[f32],
    w: usize,
    h: usize,
    p: &StreamPowerParams,
    area_seed: Option<&[f32]>,
    rock_on: bool,
) -> StreamPowerRouting {
    let n = w * h;
    let wrap = p.world;
    let d8 = d8_table();


    let mut order = vec![0i32; n];
    let mut rdist = vec![0f32; n];
    let mut done = vec![false; n];
    let mut filled: Vec<f32> = fld.to_vec();
    let mut heap = MinHeap::new(n);

    let seed_cell = |x: usize, y: usize, done: &mut Vec<bool>, filled: &[f32], heap: &mut MinHeap| {
        let i = y * w + x;
        if !done[i] {
            done[i] = true;
            heap.push(filled[i], i as i32);
        }
    };
    for x in 0..w {
        seed_cell(x, 0, &mut done, &filled, &mut heap);
        seed_cell(x, h - 1, &mut done, &filled, &mut heap);
    }
    if !wrap {
        for y in 0..h {
            seed_cell(0, y, &mut done, &filled, &mut heap);
            seed_cell(w - 1, y, &mut done, &filled, &mut heap);
        }
    }

    let mut cnt = 0usize;
    // Priority-flood's minimum fill step (reference HTML's own `1e-5`
    // literal in `streamPowerKernel`, not a re-derived value): every filled
    // neighbour is nudged up by at least this much above the cell that
    // discovered it, so ties break by discovery order rather than leaving
    // two cells at the exact same height (which would make the receiver
    // search below ambiguous). Must stay small relative to real terrain
    // relief, or it would visibly raise the fill.
    const EPS: f64 = 1e-5;
    while heap.size() > 0 {
        let i = heap.pop() as usize;
        order[cnt] = i as i32;
        cnt += 1;
        let x = (i % w) as i64;
        let y = (i / w) as i64;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut nx = x + dx;
                let ny = y + dy;
                if wrap {
                    nx = cartalith_jsmath::wrap_index(nx, w as i64);
                } else if nx < 0 || nx >= w as i64 {
                    continue;
                }
                if ny < 0 || ny >= h as i64 {
                    continue;
                }
                let j = (ny * w as i64 + nx) as usize;
                if done[j] {
                    continue;
                }
                done[j] = true;
                if filled[j] <= filled[i] {
                    filled[j] = (filled[i] as f64 + EPS) as f32;
                }
                rdist[j] = d8[((dy + 1) * 3 + (dx + 1)) as usize] as f32;
                heap.push(filled[j], j as i32);
            }
        }
    }
    let dist = rdist; // renamed for clarity below (matches JS's `dist`, reused as `rdist` after receiver computation overwrites it)

    let m = 0.5f64;
    let k_coef = p.k * p.g;
    let dt = 1.0f64;
    let ck = p.climate_k;

    let mut rcv = vec![-1i32; n];
    let mut rdist = dist; // overwrite with receiver distances, matching JS reusing `rdist`
    // Per-cell, fixed 3x3 read of the frozen `filled` -- independent
    // across cells, safe to parallelize.
    rcv.par_iter_mut().zip(rdist.par_iter_mut()).enumerate().for_each(|(i, (rcv_i, rdist_i))| {
        let x = (i % w) as i64;
        let y = (i / w) as i64;
        let hh = filled[i] as f64;
        let mut best = -1i32;
        let mut best_s = 0.0f64;
        let mut brd = 1.0f32;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut nx = x + dx;
                let ny = y + dy;
                if wrap {
                    nx = cartalith_jsmath::wrap_index(nx, w as i64);
                } else if nx < 0 || nx >= w as i64 {
                    continue;
                }
                if ny < 0 || ny >= h as i64 {
                    continue;
                }
                let j = (ny * w as i64 + nx) as usize;
                let d = d8[((dy + 1) * 3 + (dx + 1)) as usize];
                let sl = (hh - filled[j] as f64) / d;
                if sl > best_s {
                    best_s = sl;
                    best = j as i32;
                    brd = d as f32;
                }
            }
        }
        *rcv_i = best;
        *rdist_i = brd;
    });

    // Descending-order MFD area accumulation, split into a parallel half and
    // a serial half (2026-11-15, owner: *"use the multicore/multithreading"*;
    // `PERFORMANCE_BENCHMARKS.md` §12.6). The scatter `area[j] += ...` is a
    // real cross-cell dependency -- a cell's own `area` is final only once
    // every higher donor has scattered into it, and the order of the f32
    // additions into one `area[j]` decides its rounding -- so the scatter
    // itself stays serial, in exactly the reference's order. What does not
    // depend on `area` at all is each cell's eight slope weights
    // `sl.powf(1.1)` and their sum `sw`: they read only `filled`, which is
    // fixed for the whole pass. Those (two `powf` per downslope neighbour,
    // most of the cost) are computed in parallel for a block of the order at
    // a time, then the serial scatter replays the reference's arithmetic,
    // `area[j] + a * pw / sw`, with the very same `f64` values. Bit-identical
    // by construction, not by tolerance: same operands, same operations, same
    // order of additions into every cell. Protected by
    // `mfd_area_blocked_is_bit_identical_to_the_serial_pass`.
    let mut area = match area_seed {
        Some(a) => a.to_vec(),
        None => vec![1f32; n],
    };
    mfd_area_scatter(&mut area, &order, &filled, w, h, wrap, &d8);

    // `order[k]` only ever supplies an index `i` here -- the computation
    // itself doesn't depend on `k`/visitation order, and `order` visits
    // every `0..n` index exactly once, so iterating `i` directly (instead
    // of through `order[k]`) is the identical computation, just without
    // the indirection -- and lets this run as one independent per-cell
    // pass (reads only `rcv[i]`/`rdist[i]`/`resist[i]`/`rain[i]`/`area[i]`,
    // all already frozen).
    let mut cc = vec![0f64; n];
    // GF-2 (§4.1): with a rock input, `cc` holds everything in the
    // coefficient except the rock multiplier -- `K·g·(1 + 2·ck·rain)·dt·A^m/L`
    // -- and the loop multiplies in `κ(exposed)^c` per iteration, because the
    // exposed rock changes as the cell is lowered through its contact. The
    // legacy arm below is the ported expression, untouched.
    if rock_on {
        cc.par_iter_mut().enumerate().for_each(|(i, cc_i)| {
            let r = rcv[i];
            if r < 0 {
                return;
            }
            let l = rdist[i] as f64;
            *cc_i = k_coef * (1.0 + ck * 2.0 * rain[i] as f64) * dt * (area[i] as f64).powf(m) / l;
        });
    } else {
        cc.par_iter_mut().enumerate().for_each(|(i, cc_i)| {
            let r = rcv[i];
            if r < 0 {
                return;
            }
            let l = rdist[i] as f64;
            let res = p.resist * 0.7 * resist[i] as f64;
            let ki = k_coef * (1.0 - res).max(0.05) * (1.0 + ck * 2.0 * rain[i] as f64);
            *cc_i = ki * dt * (area[i] as f64).powf(m) / l;
        });
    }
    StreamPowerRouting { order, rcv, rdist, area, cc }
}

/// `isostaticRebound()` (reference HTML lines 4426-4432): erosional
/// unloading returns as broad flexural uplift (England & Molnar 1990) —
/// one-sided, only net *removal* (`pre[i] - field[i] > 0`) rebounds;
/// tectonic uplift inside the same erosion pass never does. `pre` is the
/// field snapshot from *before* the erosion pass that just ran (JS:
/// `field.slice()`, taken by the caller); `field` is mutated in place.
/// No-op (JS: early `return`) when nothing eroded net-downward anywhere.
pub fn isostatic_rebound(field: &mut [f32], pre: &[f32], gw: usize, gh: usize, blur_r: f64, world: bool) {
    let n = gw * gh;
    // Per-cell, independent -- parallel fill. `any` is a boolean OR, safe
    // to reduce in parallel (order-independent, unlike a sum).
    let mut d = vec![0f32; n];
    d.par_iter_mut().enumerate().for_each(|(i, di)| {
        let e = pre[i] - field[i];
        if e > 0.0 {
            *di = e;
        }
    });
    let any = d.par_iter().any(|&v| v > 0.0);
    if !any {
        return;
    }
    // only long-wavelength unloading rebounds
    let b = cartalith_terrain::gauss_blur(&d, blur_r.max(8.0), gw, gh, world);
    // 1.0 unless the field was above 1 before the erosion pass (Ruling DB's
    // higher ceiling; [`field_top`]): read from `pre`, the field as it stood
    // before that pass, so the rebound may restore a summit to its pre-pass
    // height but never above the world's top.
    let top = field_top(pre) as f64;
    field.par_iter_mut().zip(b.par_iter()).for_each(|(f, bi)| {
        let v = *f as f64 + 0.8 * *bi as f64;
        *f = v.clamp(0.0, top) as f32;
    });
}

/// GF-2 (`GEOLOGY_FIRST_SCOPE.md` §4.2, §3.2 item 4): **rebound lifts the
/// column.** Adds to every contact the increment the rebound actually applied
/// to the field (`after − before`, so `isostatic_rebound`'s own 0..1 clamp is
/// honoured rather than re-derived from the blur).
///
/// Why: rebound raises the bedrock and whatever lies in it. Without this a
/// rebounded cap would read as having risen *through* its own contact,
/// re-burying a substrate erosion had exposed, or exposing one erosion never
/// reached. Regolith is untouched: it rides on the bedrock, so its thickness
/// does not change.
///
/// Must never be applied to any change except a rebound's (or another
/// whole-column uplift): an erosional lowering does not lower the contact.
/// A single-layer cell's contact is NaN and stays NaN.
pub fn lift_column(column: &mut cartalith_terrain::geology::GeologyColumn, before: &[f32], after: &[f32]) {
    column.contact.par_iter_mut().enumerate().for_each(|(i, c)| {
        let inc = after[i] as f64 - before[i] as f64;
        if inc != 0.0 {
            *c = (*c as f64 + inc) as f32;
        }
    });
}

/// GF-2 (`GEOLOGY_FIRST_SCOPE.md` §4.9, §2.5): **regolith is consumed before
/// bedrock, and deposition becomes regolith.** For a process that changed the
/// field from `before` to `after`:
/// - a lowering first strips regolith (never below `0.0`, bare rock);
/// - a rise is added to regolith when `gains_are_deposit` -- a stream-power
///   call's net gain (its internal deposition and the pits it fills) and
///   sediment routing (`route_sediment`) are; a rebound is not, and must go
///   through [`lift_column`] instead.
///
/// This is §4.9's caller-side rule, applied once per call on the call's net
/// change: "the kernels do not change; the caller adds `max(0, field_after −
/// field_before)` to regolith for each deposition step".
///
/// Must never be called for a whole-column uplift (it would bury the rock
/// under a regolith that was never deposited).
pub fn account_regolith(column: &mut cartalith_terrain::geology::GeologyColumn, before: &[f32], after: &[f32], gains_are_deposit: bool) {
    column.regolith.par_iter_mut().enumerate().for_each(|(i, r)| {
        let dz = after[i] as f64 - before[i] as f64;
        if dz < 0.0 || (gains_are_deposit && dz > 0.0) {
            *r = ((*r as f64 + dz).max(0.0)) as f32;
        }
    });
}

/// `recomputeResistanceAfterErosion()` (reference HTML line 3144, the
/// comment right before it at lines 3140-3143): "exhumation exposes
/// harder basement — where erosion has carved deeply (pre−post large),
/// resistance climbs toward a basement maximum so the NEXT pass bites
/// less there (differential erosion → benches / inselbergs / hard
/// sills)". Mutates `resist` in place. JS gates the call on
/// `state.tect.dynamicLithology` (default `false`); `cartalith-engine`
/// mirrors that gate on `p.tect.dynamic_lithology`, so this only runs
/// when a caller opts in.
pub fn recompute_resistance_after_erosion(resist: &mut [f32], pre: &[f32], post: &[f32], k: f64) {
    resist.par_iter_mut().enumerate().for_each(|(i, r)| {
        let ex = pre[i] as f64 - post[i] as f64;
        if ex > 0.0 {
            *r = ((*r as f64 + k * ex).min(1.0)) as f32;
        }
    });
}

/// Unit tests local to this module (as opposed to the crate's
/// `tests/golden_parity_*.rs` fixtures, which exercise the exported kernels
/// against reference-derived arrays).
#[cfg(test)]
mod tests {
    use super::recompute_resistance_after_erosion;

    /// Protects: A trivial smoke test with no relationship to erosion arithmetic.
    #[test]
    fn crate_compiles_and_tests_run() {
        // Protects: the crate builds and its test harness actually runs —
        // catches a broken build/link before any real assertion below would
        // even get the chance to run (and, if it silently vanished, would
        // mean every "N passed" here was 0 tests executed, not 0 failures).
        assert_eq!(2 + 2, 4);
    }

    // Hand-derived against the JS formula (reference HTML line 3146):
    // `const ex=pre[i]-post[i]; if(ex>0) resist[i]=Math.min(1, resist[i]+k*ex);`
    /// Protects: exercises all four branches of the exhumation formula in one call:
    /// a genuine exhumation, an exact-zero non-exhumation, a negative
    /// (depositional) case, and a case that would overshoot the `1.0`
    /// basement-resistance ceiling without the `min`.
    #[test]
    fn recompute_resistance_matches_js_formula() {
        // Protects: recompute_resistance_after_erosion against the reference
        // JS formula (v2.11 line 3146) — the ex>0 gate, the `k*ex` update and
        // the 1.0 clamp, each on its own row of the fixture below.
        let mut resist = vec![0.5f32, 0.5, 0.5, 0.9];
        let pre = vec![1.0f32, 1.0, 1.0, 1.0];
        let post = vec![0.8f32, 1.0, 1.1, 0.0];
        recompute_resistance_after_erosion(&mut resist, &pre, &post, 2.0);

        // ex = 0.2 > 0 -> 0.5 + 2.0*0.2 = 0.9
        assert!((resist[0] - 0.9).abs() < 1e-6);
        // ex = 0.0, not > 0 -> untouched
        assert!((resist[1] - 0.5).abs() < 1e-6);
        // ex = -0.1 (deposition, not exhumation) -> untouched
        assert!((resist[2] - 0.5).abs() < 1e-6);
        // ex = 1.0, 0.9 + 2.0*1.0 = 2.9 -> clamped to the basement max of 1.0
        assert!((resist[3] - 1.0).abs() < 1e-6);
    }
}

/// Tests of the stream-power kernel's pinned-cell and routing-refresh options (Ruling CU item 1; the single test below).
#[cfg(test)]
mod pinned_refreshed_tests {
    use super::*;

    /// A 40 x 30 surface: a tilted plane with a bump and some hash-free
    /// ripple, sea along the bottom edge; pinned outside a central box.
    /// The surface and pin mask the tests share: 40 x 30, a tilted plane with a bump and a ripple, sea along the bottom edge, pinned outside a central box.
    fn fixture() -> (Vec<f32>, Vec<bool>, usize, usize) {
        let (w, h) = (40usize, 30usize);
        let f: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                let bump = 0.25 * (-((x - 20.0).powi(2) + (y - 12.0).powi(2)) / 60.0).exp();
                (0.7 - 0.01 * y + bump + 0.01 * ((x * 1.7).sin() * (y * 1.3).cos())) as f32
            })
            .collect();
        let pinned: Vec<bool> = (0..w * h).map(|i| !((8..32).contains(&(i % w)) && (4..24).contains(&(i / w)))).collect();
        (f, pinned, w, h)
    }

    /// Stream-power parameters with `iters` iterations: K 0.03, no uplift, deposit or climate term, sea 0.2, non-wrapping. Test values, not a recommended setting.
    fn params(iters: i32) -> StreamPowerParams {
        StreamPowerParams { k: 0.03, uplift: 0.0, deposit: 0.0, climate_k: 0.0, iters, resist: 0.0, g: 1.0, world: false, sea: 0.2 }
    }

    /// Protects: the orogen dissection's kernel entry (Ruling CU item 1).
    /// Pinned cells come out bit-identical; unpinned ground is incised; a
    /// refresh interval at or above the iteration count never refreshes, so it
    /// is exactly the pinned bounded kernel; and a shorter interval really
    /// does re-route (the output differs).
    #[test]
    fn pinned_refreshed_holds_pins_and_refreshes() {
        let (f0, pinned, w, h) = fixture();
        let zeros = vec![0f32; w * h];
        let run = |every: usize| {
            let mut f = f0.clone();
            stream_power_kernel_pinned_refreshed(&mut f, &zeros, &zeros, &zeros, w, h, &params(8), &pinned, std::num::NonZeroUsize::new(every).unwrap());
            f
        };
        let frozen = run(8);
        let mut bounded = f0.clone();
        stream_power_kernel_bounded(&mut bounded, &zeros, &zeros, &zeros, w, h, &params(8), Some(&pinned), None);
        assert_eq!(frozen, bounded, "refresh >= iters must be the bounded kernel");
        let refreshed = run(2);
        assert_ne!(refreshed, frozen, "a refresh every 2 iterations re-routed nothing");
        let mut lowered = 0;
        for i in 0..w * h {
            if pinned[i] {
                assert_eq!(refreshed[i].to_bits(), f0[i].to_bits(), "pinned cell {i} moved");
            } else if refreshed[i] < f0[i] {
                lowered += 1;
            }
        }
        assert!(lowered > 50, "the unpinned box was barely incised: {lowered}");
    }
}

/// Tests that the blocked multiple-flow drainage area pass is bit-identical to the serial pass (on a field with flats and a shuffled visiting order) and that its scratch is the stated size.
#[cfg(test)]
mod mfd_area_tests {
    use super::*;

    /// A field with flats (quantised to 1/64, so ties and zero slopes occur),
    /// a random area seed, and a shuffled visiting order -- the pass's
    /// bit-identity cannot depend on the order being a valid fill order.
    fn case(w: usize, h: usize, seed: u32) -> (Vec<f32>, Vec<f32>, Vec<i32>) {
        let mut r = Mulberry32::new(seed);
        let n = w * h;
        let filled: Vec<f32> = (0..n).map(|_| ((r.next_f64() * 64.0).floor() / 64.0) as f32).collect();
        let area: Vec<f32> = (0..n).map(|_| (0.5 + r.next_f64()) as f32).collect();
        let mut order: Vec<i32> = (0..n as i32).collect();
        for k in (1..n).rev() {
            let j = (r.next_f64() * (k + 1) as f64) as usize;
            order.swap(k, j);
        }
        (filled, area, order)
    }

    /// Protects: the weight pass's scratch stays the 3.4 MB its constant's
    /// doc comment states (32 768 cells of a 104-byte fan), so a change to
    /// either is a change to the stated phone memory cost.
    #[test]
    fn mfd_area_block_scratch_is_three_point_four_megabytes() {
        assert_eq!(std::mem::size_of::<MfdFan>(), 104);
        assert_eq!(MFD_AREA_BLOCK * std::mem::size_of::<MfdFan>(), 3_407_872);
    }

    /// Protects: the blocked, parallel-weight MFD pass gives the same bits as
    /// the serial loop it replaced, wrapping and not, for block sizes that
    /// are 1, do not divide the grid, equal it and exceed it -- so the
    /// generated world (`device_stage_bench`'s digest) cannot move with it.
    #[test]
    fn mfd_area_blocked_is_bit_identical_to_the_serial_pass() {
        let d8 = d8_table();
        for &(w, h, wrap, seed) in &[(37usize, 23usize, false, 1u32), (37, 23, true, 2), (2, 5, true, 3), (64, 40, true, 4)] {
            let (filled, area0, order) = case(w, h, seed);
            let mut want = area0.clone();
            mfd_area_scatter_serial(&mut want, &order, &filled, w, h, wrap, &d8);
            assert!(want.iter().zip(&area0).any(|(a, b)| a != b), "fixture must move some area");
            for block in [1usize, 7, 300, w * h, w * h + 5] {
                let mut got = area0.clone();
                mfd_area_scatter_blocked(&mut got, &order, &filled, w, h, wrap, &d8, block);
                let same = got.iter().zip(&want).all(|(a, b)| a.to_bits() == b.to_bits());
                assert!(same, "{w}x{h} wrap={wrap} block={block}: differs from the serial pass");
            }
            let mut got = area0.clone();
            mfd_area_scatter(&mut got, &order, &filled, w, h, wrap, &d8);
            assert!(got.iter().zip(&want).all(|(a, b)| a.to_bits() == b.to_bits()), "default block differs");
        }
    }
}

/// Tests of `MinHeap` against the reference's two-array pairwise-swap heap (`SwapHeap`, kept as the oracle): every pop must match.
#[cfg(test)]
mod minheap_tests {
    use super::*;

    /// The reference's two-array, pairwise-swap heap exactly as this file
    /// carried it before 2026-11-15, kept as the oracle.
    struct SwapHeap {
        p: Vec<f32>,
        v: Vec<i32>,
        len: usize,
    }
    impl SwapHeap {
        /// Pushes `val` with priority `prio`, sifting up exactly as the reference does.
        fn push(&mut self, prio: f32, val: i32) {
            let mut i = self.len;
            self.len += 1;
            self.p[i] = prio;
            self.v[i] = val;
            while i > 0 {
                let par = (i - 1) / 2;
                if self.p[par] <= self.p[i] {
                    break;
                }
                self.p.swap(par, i);
                self.v.swap(par, i);
                i = par;
            }
        }
        /// Pops the value with the lowest priority, sifting down exactly as the reference does.
        fn pop(&mut self) -> i32 {
            let rv = self.v[0];
            self.len -= 1;
            let last = self.len;
            if last > 0 {
                self.p[0] = self.p[last];
                self.v[0] = self.v[last];
                let mut i = 0usize;
                loop {
                    let l = 2 * i + 1;
                    let r = 2 * i + 2;
                    let mut s = i;
                    if l < last && self.p[l] < self.p[s] {
                        s = l;
                    }
                    if r < last && self.p[r] < self.p[s] {
                        s = r;
                    }
                    if s == i {
                        break;
                    }
                    self.p.swap(s, i);
                    self.v.swap(s, i);
                    i = s;
                }
            }
            rv
        }
    }

    /// The hole-sift `pop` as it stood before Ruling JP (two branches a
    /// level), kept test-only as the old implementation for
    /// `minheap_matches_the_previous_pop_for_pop`.
    fn pop_previous(h: &mut MinHeap) -> i32 {
        let rv = h.e[0].1;
        h.len -= 1;
        let last = h.len;
        if last > 0 {
            let x = h.e[last];
            let mut i = 0usize;
            loop {
                let l = 2 * i + 1;
                let r = 2 * i + 2;
                let mut s = i;
                let mut sp = x.0;
                if l < last && h.e[l].0 < sp {
                    s = l;
                    sp = h.e[l].0;
                }
                if r < last && h.e[r].0 < sp {
                    s = r;
                }
                if s == i {
                    break;
                }
                h.e[i] = h.e[s];
                i = s;
            }
            h.e[i] = x;
        }
        rv
    }

    /// Protects: the branch-light `pop` removes the same value as the
    /// previous two-branch `pop` and leaves the **whole heap array** the
    /// same (entries compared slot for slot, not just the popped values), on
    /// random priorities with heavy ties (eight levels), with `-0.0` and
    /// `+0.0` both present (equal under `<`, distinct in bits), infinities,
    /// and heaps whose last parent has one child. A mutant that takes the
    /// right child on a tie (`<=`) or stops on `>` instead of `>=` fails.
    #[test]
    fn minheap_matches_the_previous_pop_for_pop() {
        let mut r = Mulberry32::new(11);
        for levels in [3.0f64, 8.0, 1000.0] {
            let cap = 600;
            let mut a = MinHeap::new(cap);
            let mut b = MinHeap::new(cap);
            let mut next = 0i32;
            for step in 0..6_000 {
                if a.size() < cap && (a.size() == 0 || r.next_f64() < 0.55) {
                    let q = (r.next_f64() * levels).floor() / levels;
                    let prio = match step % 97 {
                        0 => f32::INFINITY,
                        1 => -0.0,
                        2 => 0.0,
                        _ => q as f32,
                    };
                    a.push(prio, next);
                    b.push(prio, next);
                    next += 1;
                } else {
                    assert_eq!(a.pop(), pop_previous(&mut b), "step {step} levels {levels}");
                }
                assert_eq!(a.size(), b.len);
                assert!(
                    a.e[..a.len].iter().zip(&b.e[..b.len]).all(|(x, y)| x.0.to_bits() == y.0.to_bits() && x.1 == y.1),
                    "heap arrays differ at step {step} levels {levels}"
                );
            }
        }
    }

    /// Protects: a NaN priority is refused at `push` in a debug build, the
    /// guard `pop`'s branch-light sift depends on. A mutant that drops the
    /// `debug_assert!` fails here.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "NaN priority")]
    fn minheap_push_refuses_a_nan_priority() {
        MinHeap::new(2).push(f32::NAN, 0);
    }

    /// Protects: the hole-sift, paired-array heap pops values in exactly the
    /// swap form's order under heavy ties (priorities drawn from eight
    /// levels), interleaved pushes and pops, and full drains -- the
    /// tie order is what decides fill order and lake shape downstream.
    #[test]
    fn minheap_matches_the_swap_form_pop_for_pop() {
        let mut r = Mulberry32::new(7);
        let cap = 4000;
        let mut a = MinHeap::new(cap);
        let mut b = SwapHeap { p: vec![0.0; cap], v: vec![0; cap], len: 0 };
        let mut next = 0i32;
        let mut pops = 0usize;
        for _ in 0..20_000 {
            if a.size() < cap && (a.size() == 0 || r.next_f64() < 0.55) {
                let prio = ((r.next_f64() * 8.0).floor() / 8.0) as f32;
                a.push(prio, next);
                b.push(prio, next);
                next += 1;
            } else {
                assert_eq!(a.pop(), b.pop(), "pop {pops} differs");
                pops += 1;
            }
            assert_eq!(a.size(), b.len);
        }
        while a.size() > 0 {
            assert_eq!(a.pop(), b.pop(), "drain pop {pops} differs");
            pops += 1;
        }
        assert!(pops > 5_000, "the sequence must exercise many pops ({pops})");
    }
}

/// Tests that the per-basin parallel stream-power pass is bit-identical to the serial loops and that the basin groups partition the receiver forest.
#[cfg(test)]
mod basin_parallel_tests {
    use super::*;

    /// A rough 97 x 61 surface (a dome, ripples and quantised noise, so the
    /// receiver forest has many trees, flats and a sea), its stress, rain and
    /// resistance, and a pinned mask outside a central box.
    fn fixture(seed: u32) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<bool>, usize, usize) {
        let (w, h) = (97usize, 61usize);
        let mut r = Mulberry32::new(seed);
        let f: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f64, (i / w) as f64);
                let dome = 0.5 * (-((x - 48.0).powi(2) + (y - 30.0).powi(2)) / 600.0).exp();
                let noise = (r.next_f64() * 32.0).floor() / 32.0 * 0.06;
                (0.25 + dome + 0.03 * (x * 0.7).sin() * (y * 0.4).cos() + noise) as f32
            })
            .collect();
        let stress: Vec<f32> = (0..w * h).map(|_| (r.next_f64() - 0.4) as f32).collect();
        let rain: Vec<f32> = (0..w * h).map(|_| r.next_f64() as f32).collect();
        let resist: Vec<f32> = (0..w * h).map(|_| r.next_f64() as f32).collect();
        let pinned: Vec<bool> = (0..w * h).map(|i| !((20..77).contains(&(i % w)) && (10..50).contains(&(i / w)))).collect();
        (f, stress, rain, resist, pinned, w, h)
    }

    /// Protects: the basin-parallel incision and deposition give the same
    /// bits as the serial loops, in the shapes production runs -- the
    /// orogen dissection (pinned, routing refreshed, no deposition), the
    /// light pass (deposition on), a pinned run with deposition (uncut
    /// trees) and the world wrap -- so `device_stage_bench`'s digest cannot
    /// move with the schedule.
    #[test]
    fn basin_parallel_stream_power_is_bit_identical_to_the_serial_loops() {
        let base = StreamPowerParams { k: 0.03, uplift: 0.002, deposit: 0.0, climate_k: 0.5, iters: 9, resist: 0.4, g: 1.0, world: false, sea: 0.3 };
        let every = std::num::NonZeroUsize::new(4);
        for (name, dep, pin, wrap, refresh) in [
            ("dissect", 0.0, true, false, every),
            ("light", 0.3, false, false, None),
            ("pinned+deposit", 0.3, true, false, every),
            ("world", 0.3, false, true, None),
        ] {
            let (f0, stress, rain, resist, pinned, w, h) = fixture(11);
            let p = StreamPowerParams { deposit: dep, world: wrap, iters: if refresh.is_some() { 12 } else { 9 }, ..base };
            let pin = pin.then_some(pinned.as_slice());
            let mut serial = f0.clone();
            stream_power_core_with(&mut serial, &stress, &resist, &rain, w, h, &p, pin, None, None, refresh, false);
            let mut par = f0.clone();
            stream_power_core_with(&mut par, &stress, &resist, &rain, w, h, &p, pin, None, None, refresh, true);
            let moved = serial.iter().zip(&f0).filter(|(a, b)| a != b).count();
            assert!(moved > 500, "{name}: the fixture must erode ({moved} cells moved)");
            let same = serial.iter().zip(&par).all(|(a, b)| a.to_bits() == b.to_bits());
            assert!(same, "{name}: basin-parallel result differs from the serial loops");
        }
    }

    /// Protects: the trees really are independent and complete -- every
    /// unskipped cell appears once, in `order` sequence within its tree, and
    /// its receiver (when not a root or cut) is in the same tree.
    #[test]
    fn basin_groups_partition_the_forest() {
        // order 0..6 ascending; receivers: 1->0, 2->0, 3->1, 4 root, 5->4.
        let order = [0, 1, 2, 3, 4, 5];
        let rcv = [-1, 0, 0, 1, -1, 4];
        let g = basin_groups(&order, &rcv, None).expect("topological order");
        assert_eq!(g.starts, vec![0, 4, 6], "two trees, the larger first");
        assert_eq!(g.cells, vec![0, 1, 2, 3, 4, 5]);
        // Cutting at cell 1 (pinned): 1 drops out, 3 starts its own tree.
        let cut = [false, true, false, false, false, false];
        let g = basin_groups(&order, &rcv, Some(&cut)).expect("topological order");
        assert_eq!(g.cells.len(), 5);
        assert_eq!(g.starts.len() - 1, 3, "trees {{0,2}}, {{4,5}} and {{3}}");
        // A donor ahead of its receiver is refused, not scheduled.
        assert!(basin_groups(&[1, 0], &[0, -1], None).is_none());
    }
}
