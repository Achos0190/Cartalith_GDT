//! **The lithology model and the rock column** -- GF-1 of
//! `GEOLOGY_FIRST_SCOPE.md` (owner Rulings BH and BJ).
//!
//! # What this is
//!
//! Eleven rock types (§2.2), one property table (§2.3), a derivation from
//! pre-erosion causes only (§2.4), and a two-layer column per cell (§2.5).
//! `cartalith-engine`'s `generate_terrain` builds it in a new geology stage,
//! after volcanism, craters and sea level and before the first flow.
//!
//! It is stored on `WorldState` and shown in the Sample panel. **Since GF-2**
//! stream power reads κ of the exposed rock, rebound lifts `contact` and
//! deposition writes `regolith` (`cartalith-erosion`'s
//! `stream_power_kernel_rock`, `lift_column`, `account_regolith`). Later
//! milestones make the other kernels read the table.
//!
//! # Why it is not `cartalith_civ::build_lithology`
//!
//! The legacy label is derived from the *finished* terrain and climate:
//! limestone, sandstone and shale are "post-erosion lowland" split by
//! *present* rainfall. A model that erosion reads cannot be defined by
//! erosion's output, and a harness measuring "weak rock became lowland"
//! against it would find exactly what it defined (§5.1). Every input here
//! exists before erosion and before any climate is computed. The legacy
//! function stays, unchanged, for the drawn map (GF-9), for a world without a
//! column, and for a civilisation placed before `CivParams::rock_column`
//! (`cartalith_civ::civ_lithology` chooses; `RockProps::legacy_class` projects).
//!
//! # Numbers
//!
//! Every constant below is labelled either **verified** (opened at its cited
//! source for GF-1, with where) or a **judgement** (with what tunes it).
//! Nothing is labelled verified that was not opened.

use cartalith_jsmath::js_hypot;
use crate::btype;
use cartalith_noise::{fbm, pfbm};

pub mod beds;
pub mod cover;

/// The number of rock types (Ruling BJ: 11).
pub const ROCK_COUNT: usize = 11;

/// `rock_sub`'s "there is no second layer". Never a valid rock index
/// (those are `0..ROCK_COUNT`), and the value `GEOLOGY_FIRST_SCOPE.md` §2.6
/// reserves for the save format.
pub const NO_LAYER: u8 = 255;

/// The regolith thickness above which a cell's exposed rock is
/// [`Rock::Unconsolidated`], in metres (§2.5, amended for Ruling BJ).
/// **Judgement**: above the clock's largest weathered mantle (2.69 m, §4.12
/// arithmetic) and below the alluvium, talus and marine sediment that should
/// hide bedrock.
pub const R_EXPOSE_M: f64 = 5.0;

/// The eleven rock types of §2.2, in its order. The discriminant is the
/// stored `u8`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Rock {
    Granite = 0,
    Gneiss = 1,
    Schist = 2,
    PlateauBasalt = 3,
    OceanicBasalt = 4,
    Andesite = 5,
    Tuff = 6,
    Limestone = 7,
    Sandstone = 8,
    Shale = 9,
    Unconsolidated = 10,
}

impl Rock {
    pub const ALL: [Rock; ROCK_COUNT] = [
        Rock::Granite,
        Rock::Gneiss,
        Rock::Schist,
        Rock::PlateauBasalt,
        Rock::OceanicBasalt,
        Rock::Andesite,
        Rock::Tuff,
        Rock::Limestone,
        Rock::Sandstone,
        Rock::Shale,
        Rock::Unconsolidated,
    ];

    /// `None` for anything that is not a rock index, [`NO_LAYER`] included.
    pub fn from_u8(v: u8) -> Option<Rock> {
        Rock::ALL.get(v as usize).copied()
    }

    /// This rock's row of §2.3's property table.
    pub fn props(self) -> &'static RockProps {
        &ROCK_PROPS[self as usize]
    }
}

/// Selby's (1980) rock-mass-strength classes, used as labels.
///
/// The class boundaries the scope quotes (total rating: very weak < 26, weak
/// 26-50, moderate 51-70, strong 71-90, very strong 91-100) were **cited, not
/// verified**: Selby 1980 (*Z. Geomorph.* 24(1)) could not be opened for GF-1.
/// Nothing computes with them; each rock carries its class as data, and its
/// `s` lies inside that class's quoted band (asserted in the tests).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelbyClass {
    VeryWeak,
    Weak,
    Moderate,
    Strong,
    VeryStrong,
}

impl SelbyClass {
    /// The class's display label, lowercase (e.g. `"very weak"`).
    pub fn name(self) -> &'static str {
        match self {
            SelbyClass::VeryWeak => "very weak",
            SelbyClass::Weak => "weak",
            SelbyClass::Moderate => "moderate",
            SelbyClass::Strong => "strong",
            SelbyClass::VeryStrong => "very strong",
        }
    }

    /// The quoted total-rating band, `[lo, hi]`, out of 100 (see the type's
    /// doc: cited, not verified).
    pub fn band(self) -> (f32, f32) {
        match self {
            SelbyClass::VeryWeak => (0.0, 25.0),
            SelbyClass::Weak => (26.0, 50.0),
            SelbyClass::Moderate => (51.0, 70.0),
            SelbyClass::Strong => (71.0, 90.0),
            SelbyClass::VeryStrong => (91.0, 100.0),
        }
    }
}

/// Permeability class (§2.3 column P). An ordinal class, not a number. The
/// ordering is the scope's reading of Freeze & Cherry (1979) Table 2.2, which
/// was **cited, not verified** for GF-1 (the table could not be opened).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permeability {
    VeryLow,
    Low,
    Moderate,
    High,
    /// Unconsolidated material: high for sand and gravel, low for clay and
    /// till (§2.3). The model does not know which, so it does not say.
    Variable,
}

impl Permeability {
    /// The class's display label, e.g. `"very low"` or the `Variable`
    /// case's explanatory string.
    pub fn name(self) -> &'static str {
        match self {
            Permeability::VeryLow => "very low",
            Permeability::Low => "low",
            Permeability::Moderate => "moderate",
            Permeability::High => "high",
            Permeability::Variable => "variable (sand high, clay low)",
        }
    }
}

/// Jointing and layering (§2.3 column J). GF-6's LOD detail reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jointing {
    Massive,
    Foliated,
    Columnar,
    Blocky,
    Bedded,
    Fissile,
    None,
}

/// Formation age as a relative order (§2.4 step 5): basement < cover <
/// volcanic < regolith. No years.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Formation {
    Basement = 0,
    Cover = 1,
    Volcanic = 2,
    Regolith = 3,
}

/// Hoek-Brown `mi` for intact rock, Marinos & Hoek (2000), Table 2 ("Values
/// of the constant mi for intact rock, by rock group"). **Verified** for GF-1
/// against the paper as published by Rocscience
/// (`2000-GSI-A-Geologically-Friendly-Tool-for-Rock-Mass-Strength-Estimation.pdf`).
/// `estimate` is the table's own parentheses ("values in parenthesis are
/// estimates").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoekBrownMi {
    pub mi: f32,
    pub plus_minus: f32,
    pub estimate: bool,
}

/// One rock's properties -- §2.3, one row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RockProps {
    pub name: &'static str,
    pub selby: SelbyClass,
    /// Normalised strength, 0-1. **Judgement** (§2.3), inside `selby`'s band.
    pub s: f32,
    /// Stream-power `K` multiplier. **Judgement**; ordering after Stock &
    /// Montgomery (1999) and Sklar & Dietrich (2001), not verified at source.
    /// GF-2 reads it.
    pub kappa: f32,
    /// Critical hillslope angle, degrees. **Judgement** after Selby (1980,
    /// 1993). GF-3 reads it.
    pub theta_c_deg: f32,
    /// Glacial erodibility multiplier. **Judgement**. GF-4 reads it.
    pub gamma: f32,
    /// Cliff-retreat multiplier. **Judgement**. GF-4 reads it.
    pub rho: f32,
    /// Solubility class σ: carbonate dissolution (Ford & Williams 2007).
    pub soluble: bool,
    pub permeability: Permeability,
    pub jointing: Jointing,
    /// `None` for unconsolidated material, which is not intact rock.
    pub mi: Option<HoekBrownMi>,
    pub formation: Formation,
    /// The legacy class (`cartalith_civ::LITH_NAMES` index) this projects to
    /// for civ, soil and render until those tables are extended (§2.2).
    pub legacy_class: u8,
}

const fn mi(mi: f32, plus_minus: f32, estimate: bool) -> Option<HoekBrownMi> {
    Some(HoekBrownMi { mi, plus_minus, estimate })
}

/// §2.3's table, indexed by [`Rock`]. Every value is asserted as a literal in
/// this module's tests.
///
/// Two departures from the scope's table, both from opening the source:
/// - **Limestone `mi`**: the scope gives "9-10". Table 2 has micritic 9 ± 2
///   and sparitic 10 ± 2, both in parentheses; the fine-grained (micritic)
///   entry is the one pinned.
/// - **Shale `mi`**: the scope gives "6 (mudstone 4)". Table 2 has no
///   *mudstone* entry: 4 ± 2 is **claystone**, and shale is (6 ± 2), an
///   estimate. Shale's 6 ± 2 is pinned.
pub const ROCK_PROPS: [RockProps; ROCK_COUNT] = [
    RockProps {
        name: "Granite / granitoid",
        selby: SelbyClass::Strong,
        s: 0.85,
        kappa: 0.30,
        theta_c_deg: 60.0,
        gamma: 0.5,
        rho: 0.10,
        soluble: false,
        permeability: Permeability::Low,
        jointing: Jointing::Massive,
        mi: mi(32.0, 3.0, false),
        formation: Formation::Basement,
        legacy_class: 0,
    },
    RockProps {
        name: "Gneiss",
        selby: SelbyClass::Strong,
        s: 0.80,
        kappa: 0.35,
        theta_c_deg: 55.0,
        gamma: 0.6,
        rho: 0.15,
        soluble: false,
        permeability: Permeability::Low,
        jointing: Jointing::Foliated,
        mi: mi(28.0, 5.0, false),
        formation: Formation::Basement,
        legacy_class: 6,
    },
    RockProps {
        name: "Schist / slate",
        selby: SelbyClass::Moderate,
        s: 0.60,
        kappa: 0.80,
        theta_c_deg: 40.0,
        gamma: 1.2,
        rho: 0.50,
        soluble: false,
        permeability: Permeability::Low,
        jointing: Jointing::Foliated,
        mi: mi(12.0, 3.0, false),
        formation: Formation::Basement,
        legacy_class: 6,
    },
    RockProps {
        name: "Plateau (flood) basalt",
        selby: SelbyClass::Strong,
        s: 0.75,
        kappa: 0.40,
        theta_c_deg: 60.0,
        gamma: 1.3,
        rho: 0.20,
        soluble: false,
        permeability: Permeability::High,
        jointing: Jointing::Columnar,
        mi: mi(25.0, 5.0, true),
        formation: Formation::Volcanic,
        legacy_class: 1,
    },
    RockProps {
        name: "Oceanic basalt",
        selby: SelbyClass::Strong,
        s: 0.75,
        kappa: 0.40,
        theta_c_deg: 45.0,
        gamma: 1.0,
        rho: 0.20,
        soluble: false,
        permeability: Permeability::High,
        jointing: Jointing::Blocky,
        mi: mi(25.0, 5.0, true),
        formation: Formation::Basement,
        legacy_class: 1,
    },
    RockProps {
        name: "Andesite",
        selby: SelbyClass::Moderate,
        s: 0.70,
        kappa: 0.50,
        theta_c_deg: 45.0,
        gamma: 1.0,
        rho: 0.30,
        soluble: false,
        permeability: Permeability::Moderate,
        jointing: Jointing::Blocky,
        mi: mi(25.0, 5.0, false),
        formation: Formation::Volcanic,
        legacy_class: 2,
    },
    RockProps {
        name: "Tuff / volcaniclastic",
        selby: SelbyClass::Weak,
        s: 0.35,
        kappa: 2.0,
        theta_c_deg: 35.0,
        gamma: 1.5,
        rho: 3.0,
        soluble: false,
        permeability: Permeability::Moderate,
        jointing: Jointing::Bedded,
        mi: mi(13.0, 5.0, true),
        formation: Formation::Volcanic,
        legacy_class: 2,
    },
    RockProps {
        name: "Limestone",
        selby: SelbyClass::Moderate,
        s: 0.70,
        kappa: 0.60,
        theta_c_deg: 55.0,
        gamma: 1.0,
        rho: 0.30,
        soluble: true,
        permeability: Permeability::High,
        jointing: Jointing::Bedded,
        mi: mi(9.0, 2.0, true),
        formation: Formation::Cover,
        legacy_class: 3,
    },
    RockProps {
        name: "Sandstone",
        selby: SelbyClass::Moderate,
        s: 0.60,
        kappa: 0.80,
        theta_c_deg: 50.0,
        gamma: 1.1,
        rho: 0.60,
        soluble: false,
        permeability: Permeability::Moderate,
        jointing: Jointing::Bedded,
        mi: mi(17.0, 4.0, false),
        formation: Formation::Cover,
        legacy_class: 4,
    },
    RockProps {
        name: "Shale / mudstone",
        selby: SelbyClass::Weak,
        s: 0.30,
        kappa: 2.5,
        theta_c_deg: 30.0,
        gamma: 1.8,
        rho: 1.5,
        soluble: false,
        permeability: Permeability::VeryLow,
        jointing: Jointing::Fissile,
        mi: mi(6.0, 2.0, true),
        formation: Formation::Cover,
        legacy_class: 5,
    },
    RockProps {
        name: "Unconsolidated",
        selby: SelbyClass::VeryWeak,
        s: 0.10,
        kappa: 4.0,
        theta_c_deg: 33.0,
        gamma: 3.0,
        rho: 10.0,
        soluble: false,
        permeability: Permeability::Variable,
        jointing: Jointing::None,
        mi: None,
        formation: Formation::Regolith,
        legacy_class: 5,
    },
];

// ===========================================================================
// Derivation constants (§2.4). Every one is a **judgement**, tuned by B10's
// rock-type-share report (§5.2). Widths are multiples of `tect.blur_r` in
// cells, so belts scale with the stress blur and so with plate size.
// ===========================================================================

/// Gneiss core of a collision orogen.
pub const W_CORE: f64 = 1.0;
/// Schist flanks of a collision orogen; also the "active margin" distance
/// sedimentary cover must clear.
pub const W_OROGEN: f64 = 3.0;
/// LB-4: the gneiss core's half-width, km, inside a collision's core zone (BR-2's `CORE`, 40-110 km across,
/// `belt::CORE_KM`); the rest of the core is schist. The narrowest core's half-width, so every core has a gneiss axis
/// and the wider ones a schist rim: the Greater Himalaya's high-grade slab is some 20-30 km thick in section beside the
/// lower-grade rocks around it (common figures). Labelled judgement.
pub const GNEISS_HALF_KM: f64 = 20.0;
/// Batholith belt behind a continental arc (granite).
pub const W_ARC: f64 = 4.0;
/// Sheared belt along a continental transform (schist).
pub const W_SHEAR: f64 = 1.0;
/// Rift-basin fill (sandstone over shale).
pub const W_RIFT: f64 = 2.5;
/// Radius of the wide blur a structural low is measured against.
pub const W_LOW_BLUR: f64 = 4.0;
/// A structural low is deeper than this below its wide blur, metres.
pub const LOW_DEPTH_M: f64 = 30.0;
/// Cover thickness per metre of depression, before the facies factor.
pub const COVER_PER_DEPTH: f64 = 3.0;
/// Cover thinner than this leaves the basement exposed, metres.
pub const COVER_MIN_M: f64 = 20.0;
/// The cap's share of the cover; the rest is the shale beneath.
pub const CAP_FRACTION: f64 = 0.5;
/// Rift-fill sandstone cap thickness, metres.
pub const RIFT_CAP_M: f64 = 150.0;
/// `volcanic_field` above which the volcanic overlay applies. The legacy
/// `build_lithology` uses `> 0.35`; this is lower so flanks are covered too.
pub const V_TH: f64 = 0.2;
/// Normalised edifice radius inside which an arc edifice is andesite; tuff
/// beyond it.
pub const ARC_CORE_T: f64 = 0.4;
/// |latitude| below which a cover cap is limestone rather than sandstone,
/// degrees. Present latitude stands in for palaeolatitude (disclosed, §2.4).
pub const CARBONATE_LAT_DEG: f64 = 30.0;
/// C-10 (`WorldParams::geology_cover`): the same bands in kilometres, read instead of the four `W_*` where the continents wear
/// their cover, so that one margin has one width on every map. All four are judgements. A collision no belt was drawn on: schist
/// to the outer edge of a wide core (`belt::CORE_KM`), gneiss within [`GNEISS_HALF_KM`].
pub const OROGEN_KM: f64 = 50.0;
/// See [`OROGEN_KM`]. The granite of a continental arc: the great batholiths (the Sierra Nevada, the Coastal Batholith of Peru)
/// are some 60 to 100 km across.
pub const ARC_KM: f64 = 50.0;
/// See [`OROGEN_KM`]. The sheared belt along a transform.
pub const SHEAR_KM: f64 = 10.0;
/// See [`OROGEN_KM`]. Half a rift valley: the East African ones are 40 to 70 km wide.
pub const RIFT_KM: f64 = 35.0;
/// Facies noise frequency, cycles across the map width.
pub const FACIES_CYCLES: f64 = 3.0;
/// Seed salt for the facies noise.
const FACIES_SALT: i32 = 0x6e01;

// ===========================================================================
// The column
// ===========================================================================

/// `volcanic_setting`'s stored codes. §2.6 lists 0-3; `UNCLASSIFIED` (4) is
/// `stamp_volcanoes_simple`'s placements (`volc.provinces = false`, off at
/// both boundaries), which the scope's table has no code for. Flagged for
/// §2.6 rather than folded into "none", which would claim no volcano.
pub mod setting_code {
    pub const NONE: u8 = 0; // §2.6 code 0: no volcanic overlay at this cell
    pub const ARC: u8 = 1; // §2.6 code 1: subduction-arc volcanism
    pub const RIFT: u8 = 2; // §2.6 code 2: rift volcanism
    pub const HOTSPOT: u8 = 3; // §2.6 code 3: hotspot volcanism
    pub const UNCLASSIFIED: u8 = 4; // module doc: stamp_volcanoes_simple placements the scope's table has no code for
}

/// [`setting_code`] for a [`crate::VolcanicSetting`] — the mapping this
/// module's stored `u8` column uses.
fn setting_code_of(s: crate::VolcanicSetting) -> u8 {
    match s {
        crate::VolcanicSetting::Arc => setting_code::ARC,
        crate::VolcanicSetting::Rift => setting_code::RIFT,
        crate::VolcanicSetting::Hotspot => setting_code::HOTSPOT,
        crate::VolcanicSetting::Unclassified => setting_code::UNCLASSIFIED,
    }
}

/// The per-cell column of §2.5, plus the volcanic setting (§2.4).
#[derive(Clone, Debug)]
pub struct GeologyColumn {
    /// Uppermost bedrock unit, a [`Rock`] index.
    pub rock_top: Vec<u8>,
    /// The unit beneath the contact, or [`NO_LAYER`].
    pub rock_sub: Vec<u8>,
    /// **Absolute** normalised elevation of the cap/substrate contact.
    /// **NaN** wherever `rock_sub` is [`NO_LAYER`], so a reader that forgets
    /// the gate reads NaN, never a plausible elevation (§2.6's writer rule,
    /// adopted in memory too). Read it through [`GeologyColumn::substrate`].
    pub contact: Vec<f32>,
    /// Unconsolidated thickness on bedrock, normalised height units. `0.0` is
    /// a real value: bare rock. GF-1 writes 0 everywhere (§3.1); deposition
    /// becomes regolith since GF-2 (`account_regolith`), and lowering strips
    /// it before bedrock.
    pub regolith: Vec<f32>,
    /// [`setting_code`] of the edifice that won the cell's `volcanic_field`.
    pub volcanic_setting: Vec<u8>,
    /// GF-11: whether rock-aware construction (`GEOLOGY_FIRST_SCOPE.md`
    /// §4.14) ran on this world, and, when it did, the structural surface the
    /// column was derived from. [`build_geology`] writes
    /// [`Construction::Off`]; only `cartalith_erosion::construct_relief`
    /// writes anything else.
    pub construction: Construction,
    /// GF-8's provenance mask (`GEOLOGY_FIRST_SCOPE.md` §2.6's
    /// `rock_painted.u8` row, §4.13; owner Ruling BJ): `1` where the user
    /// painted any of rock, substrate or cap thickness, `0` where the column
    /// is as generated. **`None` means nobody has painted this world**, and it
    /// is recorded absent rather than as an all-zero mask (§2.6: "a reader
    /// MUST NOT substitute an all-zero one on re-save"). Only
    /// `cartalith_engine::rock_paint::bake` writes `Some` (an undo step
    /// restores whatever it snapshotted); [`build_geology`] always writes
    /// `None`. It is provenance only: no process reads it, so
    /// it can never move generated output.
    pub painted: Option<Vec<u8>>,
}

/// GF-11's record on the column (`GEOLOGY_FIRST_SCOPE.md` §4.14, §7 GF-11;
/// owner Rulings BM and BY).
///
/// **The storage decision §4.13's BM note leaves to GF-11.** GF-8's painted
/// window re-runs the chain, and construction's delta needs two things: the
/// lowering budget, which is recomputable from fields `WorldState` already
/// stores (`stress_field`, `boundary_mask`, `boundary_type`, `crust_field`),
/// and the structural surface, which nothing stored. So the structural
/// surface is kept, as 4 B per cell (`f32`, the field's own type), and only
/// on a world where construction ran: every other world carries `Off` and
/// pays nothing. The surface rather than the construction depth, because the
/// depth is not recoverable once later passes move the field, while the
/// surface is exactly what §4.14 reads.
///
/// Must never hold a surface on a world construction did not lower: `Built`
/// is written by the one function that lowers.
#[derive(Clone, Debug, PartialEq)]
pub enum Construction {
    /// Not requested (`relief_model`, `geology_processes` or the model off):
    /// every world before GF-11, and the app today.
    Off,
    /// Requested, and not run, for the stated reason. The field is untouched.
    Skipped(ConstructionSkip),
    /// Ran. `structural_surface` is the field as the geology stage read it,
    /// before construction lowered it (normalised heights, one per cell).
    Built { structural_surface: Vec<f32> },
}

/// Why a requested construction did not run. Each is a reason, never a
/// value: the field is left as the structural surface built it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstructionSkip {
    /// No cell of the structural surface is above sea: there is nothing to
    /// lower, and §4.14's budget normalises by a land mean that would not
    /// exist.
    NoLand,
    /// No land cell has a two-layer column, so §4.14's `D₁` (the median land
    /// cap thickness) has no sample. Inventing one would be a plausible
    /// number standing in for none.
    NoTwoLayerLand,
    /// World-structure is on, so §4.15's orogeny term (`a_o·max(oro, 0)`)
    /// belongs in the budget, and the pipeline does not keep the orogeny
    /// field past the substrate. GF-11 was measured with world-structure off
    /// (as the app ships), so the budget without that term is unmeasured.
    WorldStructureOn,
}

impl ConstructionSkip {
    /// One line for a readout or a log.
    pub fn reason(self) -> &'static str {
        match self {
            ConstructionSkip::NoLand => "no land on the structural surface",
            ConstructionSkip::NoTwoLayerLand => "no two-layer land: the cap-thickness budget has no sample",
            ConstructionSkip::WorldStructureOn => "world structure is on: the orogeny term of the budget is not available",
        }
    }
}

impl GeologyColumn {
    /// The number of cells this column covers.
    pub fn len(&self) -> usize {
        self.rock_top.len()
    }

    /// `true` if this column covers no cells.
    pub fn is_empty(&self) -> bool {
        self.rock_top.is_empty()
    }

    /// The uppermost bedrock unit.
    pub fn top(&self, i: usize) -> Option<Rock> {
        self.rock_top.get(i).copied().and_then(Rock::from_u8)
    }

    /// The unit beneath the contact and the contact's absolute normalised
    /// elevation, or `None` for a single-layer column. The only sanctioned
    /// reader of `contact`.
    pub fn substrate(&self, i: usize) -> Option<(Rock, f32)> {
        let sub = Rock::from_u8(*self.rock_sub.get(i)?)?;
        let c = *self.contact.get(i)?;
        (!c.is_nan()).then_some((sub, c))
    }

    /// §2.5's exposure rule at surface height `surface` (normalised).
    /// `r_expose` is [`R_EXPOSE_M`] in normalised units ([`m_to_norm`]).
    pub fn exposed(&self, i: usize, surface: f32, r_expose: f32) -> Option<Rock> {
        if self.regolith.get(i).copied()? > r_expose {
            return Some(Rock::Unconsolidated);
        }
        match self.substrate(i) {
            Some((sub, c)) if surface < c => Some(sub),
            _ => self.top(i),
        }
    }

    /// What lies beneath the exposed rock, and how far down, in normalised
    /// units -- the Sample panel's *Beneath* row.
    pub fn beneath(&self, i: usize, surface: f32, r_expose: f32) -> Beneath {
        let reg = self.regolith.get(i).copied().unwrap_or(0.0);
        if reg > r_expose {
            // Bedrock under the regolith: whichever unit the bedrock
            // surface exposes.
            let bed = surface - reg;
            return match self.exposed_bedrock(i, bed) {
                Some(r) => Beneath::Unit { rock: r, depth: reg },
                None => Beneath::NoData,
            };
        }
        match self.substrate(i) {
            None => Beneath::SingleLayer,
            Some((sub, c)) if surface >= c => Beneath::Unit { rock: sub, depth: surface - c },
            Some(_) => Beneath::CapEroded,
        }
    }

    /// [`exposed`](Self::exposed)'s substrate-vs-cap rule, evaluated at the
    /// bedrock surface `bed` (i.e. with the regolith already stripped) rather
    /// than at the visible ground — [`beneath`](Self::beneath)'s "what is
    /// under the regolith" branch.
    fn exposed_bedrock(&self, i: usize, bed: f32) -> Option<Rock> {
        match self.substrate(i) {
            Some((sub, c)) if bed < c => Some(sub),
            _ => self.top(i),
        }
    }
}

/// The Sample panel's *Beneath* reading. Each non-`Unit` arm is a reason,
/// never a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beneath {
    /// `rock` lies `depth` (normalised units) below the surface.
    Unit { rock: Rock, depth: f32 },
    /// A single-layer column: nothing different lies beneath.
    SingleLayer,
    /// A two-layer column whose cap is eroded through here: the substrate is
    /// what is exposed, and the model records nothing below it.
    CapEroded,
    /// The column is shorter than the grid.
    NoData,
}

/// Metres to normalised height units: `metersPerUnit`'s anchoring, `1 - sea`
/// maps to `peak_m`.
pub fn m_to_norm(m: f64, sea_level: f64, peak_m: f64) -> f64 {
    if peak_m <= 0.0 {
        0.0
    } else {
        m * (1.0 - sea_level) / peak_m
    }
}

// ===========================================================================
// Labelled boundary distance (§2.4 step 1)
// ===========================================================================

/// A two-pass chamfer distance from the nearest boundary cell, like
/// `build_age_field`'s, that also carries **which** boundary cell is nearest,
/// so its type and plate can be read. Returns `(distance in cells, nearest
/// boundary index or u32::MAX where the map has no boundary)`.
///
/// Unlike `build_age_field` (which wraps only when asked, LC-32), this wraps
/// in x when `world`: each pass reads its seam neighbour, and the pair of
/// passes runs twice so a distance can cross the seam in either direction.
/// A separate function, so that golden is untouched (§2.4).
pub fn labelled_boundary_distance(gw: usize, gh: usize, world: bool, boundary_mask: &[u8]) -> (Vec<f32>, Vec<u32>) {
    const D2: f32 = std::f32::consts::SQRT_2; // diagonal chamfer step cost, standard chamfer-distance weight
    let n = gw * gh;
    let mut d = vec![f32::INFINITY; n];
    let mut src = vec![u32::MAX; n];
    for i in 0..n {
        if boundary_mask[i] != 0 {
            d[i] = 0.0;
            src[i] = i as u32;
        }
    }
    if gw == 0 || gh == 0 {
        return (d, src);
    }
    let relax = |d: &mut [f32], src: &mut [u32], idx: usize, nb: usize, cost: f32| {
        let v = d[nb] + cost;
        if v < d[idx] {
            d[idx] = v;
            src[idx] = src[nb];
        }
    };
    let left = |x: usize| if x > 0 { Some(x - 1) } else if world { Some(gw - 1) } else { None };
    let right = |x: usize| if x + 1 < gw { Some(x + 1) } else if world { Some(0) } else { None };
    let sweeps = if world { 2 } else { 1 };
    for _ in 0..sweeps {
        for y in 0..gh {
            for x in 0..gw {
                let idx = y * gw + x;
                if let Some(xl) = left(x) {
                    relax(&mut d, &mut src, idx, y * gw + xl, 1.0);
                    if y > 0 {
                        relax(&mut d, &mut src, idx, (y - 1) * gw + xl, D2);
                    }
                }
                if y > 0 {
                    relax(&mut d, &mut src, idx, (y - 1) * gw + x, 1.0);
                    if let Some(xr) = right(x) {
                        relax(&mut d, &mut src, idx, (y - 1) * gw + xr, D2);
                    }
                }
            }
        }
        for y in (0..gh).rev() {
            for x in (0..gw).rev() {
                let idx = y * gw + x;
                if let Some(xr) = right(x) {
                    relax(&mut d, &mut src, idx, y * gw + xr, 1.0);
                    if y + 1 < gh {
                        relax(&mut d, &mut src, idx, (y + 1) * gw + xr, D2);
                    }
                }
                if y + 1 < gh {
                    relax(&mut d, &mut src, idx, (y + 1) * gw + x, 1.0);
                    if let Some(xl) = left(x) {
                        relax(&mut d, &mut src, idx, (y + 1) * gw + xl, D2);
                    }
                }
            }
        }
    }
    (d, src)
}

// ===========================================================================
// The derivation (§2.4)
// ===========================================================================

/// Everything the geology stage reads. **All of it exists before erosion and
/// before any climate is computed** -- that is the fix for the legacy label's
/// circularity, and `cartalith-engine`'s tests assert it by generating the
/// same world with erosion and climate changed and comparing the columns.
pub struct GeologyInputs<'a> {
    pub gw: usize,
    pub gh: usize,
    pub world: bool,
    pub seed: i32,
    /// The pre-erosion normalised surface (after volcanism, craters and the
    /// clamp).
    pub field: &'a [f32],
    pub sea_level: f64,
    pub peak_m: f64,
    /// `WorldState::crust_field`: `< 0` is oceanic.
    pub crust: &'a [f32],
    pub boundary_mask: &'a [u8],
    pub boundary_type: &'a [u8],
    pub volcanic_field: &'a [f32],
    /// `None` when volcanism stamped nothing.
    pub volcano: Option<&'a crate::VolcanoTrace>,
    /// Latitude in degrees for each row (`cartalith_climate::lat_at`).
    pub row_lat_deg: &'a [f64],
    pub blur_r: f64,
    /// LB-4 (owner Ruling KE LD5): BR-2's belt, on a world whose belts were drawn (`tect.belt_zones` on and Ruling
    /// KF's gate open). `None` elsewhere, and then the collision band is GF-1's (`W_CORE`, `W_OROGEN` in cells)
    /// exactly as before.
    pub belt: Option<BeltRock<'a>>,
    /// C-10: the continents' sedimentary cover. `None` keeps GF-1's rule (granite by default, cover in low ground, widths in
    /// cells) exactly.
    pub cover: Option<CoverRock<'a>>,
}

/// C-10's part of [`GeologyInputs`].
#[derive(Clone, Copy)]
pub struct CoverRock<'a> {
    /// The cover, its depths set ([`cover::Cover::set_depth`]).
    pub cover: &'a cover::Cover,
    /// The map's cell size, km: what turns a margin's distance into kilometres.
    pub cell_km: f64,
    /// What the belt's erosion (CB-8) cut since the depths were set, metres per cell; empty: nothing.
    pub cut_m: &'a [f32],
}

/// **LB-4: what the rock column reads of a drawn belt** (owner Ruling KE LD1 and LD5; `MOUNTAIN_BELT_REALISM_STUDY.md`
/// section 10.5): the belt's zone per cell ([`crate::belt::zone`]) and where the map lies on the planet, so the foreland
/// column ([`crate::foreland::column_at`], LB-1) is read at the same planet km the belt read it. With it,
/// [`build_geology`] draws a collision's rock from the belt's own zones in km instead of `W_CORE` / `W_OROGEN`
/// multiples of the stress blur in cells: folded cover in the fold belt, the internal zone, the retro wedge and the
/// foreland basin; gneiss and schist only in a collision's core.
pub struct BeltRock<'a> {
    /// [`crate::belt::Belt::zone`].
    pub zone: &'a [u8],
    /// Where the map's cells lie on the planet (`cell_km` turns the chamfer distance into km).
    pub frame: crate::planet_window::PlanetFrame,
    /// LB-3 (BR-3's fold field, [`crate::belt::Belt::fold`], metres): where a fold train's crest stands the cover's
    /// competent member caps it; where the field is below its mean (a syncline, or a train plunged out) the weak beds
    /// over the member floor the valley (shale), the Valley-and-Ridge effect by construction (study section 10.5).
    /// Empty when the folds are off, and then every fold belt cell is capped as LB-4 drew it.
    pub fold: &'a [f32],
    /// **CB-7** (`tect.belt_rock`; `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11): stage 6's beds and the cut CB-8 made
    /// (metres per cell; empty: none, which is stage 6 itself). With it: the intersect ground takes the bed at its
    /// depth plus the cut (G-R5, G-R8, G-R12), the patch, cap and carbonate latitude are read at the warped point
    /// (G-R10 (a)), the cap is [`crate::foreland::MEMBER_K`] times as deep (G-R9), a collision core's gneiss edge bows
    /// (G-R11 (a)) and the band's cover is schist (G-R11 (b)). `None`: LB-4 exactly as before.
    pub cb7: Option<Cb7Rock<'a>>,
}

/// CB-7's part of [`BeltRock`].
#[derive(Clone, Copy)]
pub struct Cb7Rock<'a> {
    /// Stage 6's beds on the intersect ground, the band mark (G-R11 (b)) and the patches' stacks, as
    /// [`beds::BeltBeds::new`] drew them. Read only; `build_geology` must never mutate it.
    pub beds: &'a beds::BeltBeds,
    /// The cut CB-8 made (G-R8), metres per cell of the map, positive deepening a cell's depth below its stack's top
    /// (added to [`beds::BeltBeds::depth_km`] by [`beds::BeltBeds::depth_after`] at 1000 m to the km). Empty: no cut,
    /// which is stage 6's own depths; a cell past its end reads 0.
    pub cut_m: &'a [f32],
}

/// §2.4's derivation: labelled boundary distance, basement, sedimentary
/// cover, volcanic overlay. Deterministic in its inputs.
///
/// With [`GeologyInputs::cover`] (C-10, off until its switch-on) the inside of a continent wears its cover by default ([`cover`]) and bare
/// basement is the exception; without it every continental cell starts as granite and cover lies only in low ground.
pub fn build_geology(inp: &GeologyInputs) -> GeologyColumn {
    let (gw, gh) = (inp.gw, inp.gh);
    let n = gw * gh;
    let (dist, nearest) = labelled_boundary_distance(gw, gh, inp.world, inp.boundary_mask);
    let smooth = crate::gauss_blur(inp.field, W_LOW_BLUR * inp.blur_r, gw, gh, inp.world);
    let m = |metres: f64| m_to_norm(metres, inp.sea_level, inp.peak_m);
    let (low_th, cover_min, rift_cap) = (m(LOW_DEPTH_M), m(COVER_MIN_M), m(RIFT_CAP_M));
    let br = inp.blur_r;
    let ff = FACIES_CYCLES / gw.max(1) as f64;
    let facies_seed = inp.seed ^ FACIES_SALT;

    let mut col = GeologyColumn {
        rock_top: vec![0; n],
        rock_sub: vec![NO_LAYER; n],
        contact: vec![f32::NAN; n],
        regolith: vec![0.0; n],
        volcanic_setting: vec![setting_code::NONE; n],
        construction: Construction::Off,
        painted: None,
    };

    // CB-7: the depths stage 7 left on the intersect ground (G-R8), read with their 3 x 3 (G-R12).
    let cb7 = inp.belt.as_ref().and_then(|b| b.cb7);
    let dep7 = cb7.map(|c| c.beds.depth_after(c.cut_m));
    // CB-7's warp for a cell's rock lookups (G-R10 (a)): the planet km it reads at, and the row whose latitude it takes
    // (the moved row, clamped to the map). Without CB-7, the cell's own.
    let look = |x: usize, y: usize, frame: &crate::planet_window::PlanetFrame| -> ((f64, f64), usize) {
        let (xk, yk) = frame.km(x, y);
        match cb7 {
            Some(_) => {
                let (wx, wy) = crate::foreland::warp_km(xk, yk, inp.seed);
                let row = (y as f64 + wy / frame.cell_km).round().clamp(0.0, (gh - 1) as f64) as usize;
                ((xk + wx, yk + wy), row)
            }
            None => ((xk, yk), y),
        }
    };
    let member_k = if cb7.is_some() { crate::foreland::MEMBER_K } else { 1.0 };
    // Whether a margin's band reaches `d` cells out: `km` where the cover is on, GF-1's multiple of the stress blur otherwise.
    let within = |d: f64, blurs: f64, km: f64| inp.cover.map_or(d < blurs * br, |c| d * c.cell_km < km);

    for i in 0..n {
        let (x, y) = (i % gw, i / gw);
        let surface = inp.field[i] as f64;
        let oceanic = inp.crust[i] < 0.0;
        let d = dist[i] as f64;
        let near_type = match nearest[i] {
            u32::MAX => btype::NONE,
            k => inp.boundary_type[k as usize],
        };

        // Step 2: basement, and the rift two-layer column.
        let mut top;
        let mut sub = None::<(Rock, f64)>;
        // Whether step 2's own rock stands: always without C-10's cover, and where a margin made the rock.
        let mut bare = true;
        // LB-4: on a world whose belts were drawn, the cell's belt zone (`NONE` past every belt, and everywhere
        // without one).
        let bz = inp.belt.as_ref().map_or(crate::belt::zone::NONE, |b| b.zone[i]);
        // CB-7's intersect ground (G-R5): the bed at stage 6's depth plus the cut, never step 3's cover over it.
        let on7 = cb7.is_some_and(|c| c.beds.on(i));
        // C-10: ocean crust that stands over the sea, and no volcano built it, wears a cover as the continents do (raised reefs,
        // the sediments of a margin), over its basalt. A planet whose continental plates are few has whole lands on such crust.
        let raised = inp.cover.is_some() && surface >= inp.sea_level && f64::from(inp.volcanic_field[i]) <= V_TH;
        if oceanic && !raised {
            top = Rock::OceanicBasalt;
        } else if let (Some(c), Some(dep)) = (cb7.filter(|_| on7), dep7.as_ref()) {
            let (t, s) = c.beds.pair_at(i, dep);
            top = t;
            sub = s.map(|(r, km)| (r, surface - m(km * 1000.0)));
        } else if let Some(b) = inp.belt.as_ref().filter(|_| belt_rock_zone(bz, near_type)) {
            // LB-4 (owner Ruling KE LD5): the belt's own zones, in km. A collision's core is gneiss along its axis
            // and schist to its edges; the fold belt, the internal zone and the retro wedge are the foreland
            // column's folded cover (its competent member over shale, carbonate or not by the patch, LB-1's column);
            // the foreland basin is clastic fill (sandstone over shale). Why: real fold-and-thrust belts are folded
            // cover (study section 10.1), and GF-1's cell-width band put gneiss and schist across all of them.
            use crate::belt::zone;
            if bz == zone::CORE {
                // CB-7's G-R11 (a): the gneiss edge bows, 10-30 km from the margin.
                let reach = if cb7.is_some() {
                    let (xk, yk) = b.frame.km(x, y);
                    beds::gneiss_reach_km(xk, yk, inp.seed)
                } else {
                    GNEISS_HALF_KM
                };
                top = if d * b.frame.cell_km < reach { Rock::Gneiss } else { Rock::Schist };
            } else if cb7.is_some_and(|c| c.beds.band[i]) {
                // CB-7's G-R11 (b): the band's cover is schist at every depth.
                top = Rock::Schist;
            } else {
                let ((xk, yk), _) = look(x, y, &b.frame);
                let c = crate::foreland::column_at(xk, yk, inp.seed);
                let t_c = c.competent_km * member_k * 1000.0;
                let cap = if c.carbonate { Rock::Limestone } else { Rock::Sandstone };
                if bz != zone::FORELAND_BASIN && b.fold.get(i).is_some_and(|&f| f < 0.0) {
                    // LB-3: a syncline (or a plunged-out train) holds the weak beds over the member: the valley is
                    // shale, the member a competent member's thickness below it; the crests stay capped.
                    top = Rock::Shale;
                    sub = Some((cap, surface - m(t_c)));
                } else {
                    top = if bz == zone::FORELAND_BASIN { Rock::Sandstone } else { cap };
                    sub = Some((Rock::Shale, surface - m(t_c)));
                }
            }
        } else {
            top = Rock::Granite;
            match near_type {
                // LB-4: where a belt was drawn, a collision's rock is the belt's (above), never GF-1's cell band.
                btype::COLLISION if inp.belt.is_some() => bare = inp.cover.is_none(),
                btype::COLLISION if within(d, W_CORE, GNEISS_HALF_KM) => top = Rock::Gneiss,
                btype::COLLISION if within(d, W_OROGEN, OROGEN_KM) => top = Rock::Schist,
                btype::TRANSFORM if within(d, W_SHEAR, SHEAR_KM) => top = Rock::Schist,
                btype::RIFT if within(d, W_RIFT, RIFT_KM) => {
                    top = Rock::Sandstone;
                    sub = Some((Rock::Shale, surface - rift_cap));
                }
                // SUBDUCTION_OC within W_ARC is the batholith belt, and
                // everything else is the old interior: granite either way.
                // C-10: the arc is where the belt drew it, or its band in km; the interior wears its cover.
                btype::SUBDUCTION_OC if inp.belt.is_none() && within(d, W_ARC, ARC_KM) => {}
                _ => bare = inp.cover.is_none() || bz == crate::belt::zone::CORE,
            }
            if let Some(c) = inp.cover.filter(|_| !bare) {
                // C-10: the bed the ground lies in, as deep as the ages wore it and the belt's erosion cut it since.
                let (rock, below) = c.cover.rock_at(i, c.cover.deep_m(i, c.cut_m.get(i).map_or(0.0, |&v| f64::from(v))));
                // Under the cover of ocean crust lies its basalt.
                let base = |r: Rock| if oceanic && r.props().formation == Formation::Basement { Rock::OceanicBasalt } else { r };
                top = base(rock);
                sub = below.map(|(r, metres)| (base(r), surface - m(metres)));
            }
        }

        // Step 3: sedimentary cover in structural lows away from margins. LB-4: where a belt was drawn, a collision
        // margin's clearance is the belt's own (a cell outside a collision core may hold cover), not `W_OROGEN` cells.
        let clear = if inp.belt.is_some() && near_type == btype::COLLISION { bz != crate::belt::zone::CORE } else { d > W_OROGEN * br };
        if !oceanic && sub.is_none() && clear && !on7 && inp.cover.is_none() {
            let depression = smooth[i] as f64 - surface;
            if depression > low_th {
                let facies = if inp.world {
                    pfbm(x as f64 * ff, y as f64 * ff, facies_seed, FACIES_CYCLES as i32)
                } else {
                    fbm(x as f64 * ff, y as f64 * ff, facies_seed)
                };
                let cover = COVER_PER_DEPTH * depression * facies;
                if cover >= cover_min {
                    // CB-7's G-R10 (a): the latitude of the moved row.
                    let row = inp.belt.as_ref().map_or(y, |b| look(x, y, &b.frame).1);
                    let lat = inp.row_lat_deg.get(row).copied().unwrap_or(90.0);
                    top = if lat.abs() < CARBONATE_LAT_DEG { Rock::Limestone } else { Rock::Sandstone };
                    sub = Some((Rock::Shale, surface - CAP_FRACTION * cover));
                }
            }
        }

        // Step 4: the volcanic overlay, with the setting the stamper kept.
        let vf = inp.volcanic_field[i] as f64;
        if let Some(e) = inp.volcano.and_then(|t| t.winner_at(i)) {
            col.volcanic_setting[i] = setting_code_of(e.setting);
            if vf > V_TH {
                let cap = vf * e.h;
                let basaltic = match e.setting {
                    crate::VolcanicSetting::Hotspot | crate::VolcanicSetting::Rift => true,
                    crate::VolcanicSetting::Arc => false,
                    // No province was rolled: read the setting off the margin.
                    crate::VolcanicSetting::Unclassified => near_type == btype::RIFT,
                };
                let cap_rock = if basaltic {
                    if oceanic {
                        None // basalt on oceanic basalt: no new unit
                    } else {
                        Some(Rock::PlateauBasalt)
                    }
                } else {
                    // On a planet the nearer way round: the far half of a cone over the date line (LC-32) has its own core.
                    let at = if inp.world { crate::volcano_attr::beside(x as f64, e.cx, gw) } else { x as f64 };
                    let t = js_hypot(at - e.cx, y as f64 - e.cy) / e.r;
                    Some(if t < ARC_CORE_T { Rock::Andesite } else { Rock::Tuff })
                };
                if let Some(r) = cap_rock {
                    sub = Some((top, surface - cap));
                    top = r;
                }
            }
        }

        col.rock_top[i] = top as u8;
        if let Some((s, c)) = sub {
            col.rock_sub[i] = s as u8;
            col.contact[i] = c as f32;
        }
    }
    col
}

/// LB-4: whether a continental cell's rock comes from the belt's zone: a collision's core (the nearest margin a
/// collision: an ocean-continent margin's `CORE` is its volcanic arc, left to the arc and volcanic rules), and the
/// fold belt, the internal zone, the retro wedge and the foreland basin whatever the margin (a retro-arc fold belt
/// and its internal zone, the Andes' Eastern Cordillera, are folded cover too). The internal zone once asked for a
/// collision as its nearest margin cell, and a band of it whose nearest margin cell was an island arc's turned granite
/// across a 1 600 km belt (LB-4's first rock sheet). Everything else (plateau, basement arches, an arc's forearc)
/// keeps GF-1's rules.
fn belt_rock_zone(bz: u8, near_type: u8) -> bool {
    use crate::belt::zone;
    match bz {
        zone::FOLD_BELT | zone::INTERNAL | zone::RETRO | zone::FORELAND_BASIN => true,
        zone::CORE => near_type == btype::COLLISION,
        _ => false,
    }
}


/// Unit coverage for the rock property table, the two-layer column API, the
/// chamfer boundary distance, and `build_geology`'s derivation branches
/// (basement, cover, volcanic overlay). No golden hash here — every value
/// is checked against `GEOLOGY_FIRST_SCOPE.md`'s own cited/labelled numbers.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: every table value, as a literal (`MISTAKES.md`: never assert a constant
    /// against itself). Order: s, κ, θc, γ, ρ.
    #[test]
    fn rock_table_values_are_the_scope_values() {
        // Protects: `ROCK_PROPS`'s strength/erodibility/critical-slope/
        // glacial-erodibility/density columns match §2.3's cited or
        // labelled values, row for row.
        let want: [(&str, f32, f32, f32, f32, f32); ROCK_COUNT] = [
            ("Granite / granitoid", 0.85, 0.30, 60.0, 0.5, 0.10),
            ("Gneiss", 0.80, 0.35, 55.0, 0.6, 0.15),
            ("Schist / slate", 0.60, 0.80, 40.0, 1.2, 0.50),
            ("Plateau (flood) basalt", 0.75, 0.40, 60.0, 1.3, 0.20),
            ("Oceanic basalt", 0.75, 0.40, 45.0, 1.0, 0.20),
            ("Andesite", 0.70, 0.50, 45.0, 1.0, 0.30),
            ("Tuff / volcaniclastic", 0.35, 2.0, 35.0, 1.5, 3.0),
            ("Limestone", 0.70, 0.60, 55.0, 1.0, 0.30),
            ("Sandstone", 0.60, 0.80, 50.0, 1.1, 0.60),
            ("Shale / mudstone", 0.30, 2.5, 30.0, 1.8, 1.5),
            ("Unconsolidated", 0.10, 4.0, 33.0, 3.0, 10.0),
        ];
        for (k, w) in want.iter().enumerate() {
            let p = &ROCK_PROPS[k];
            assert_eq!((p.name, p.s, p.kappa, p.theta_c_deg, p.gamma, p.rho), *w, "row {k}");
        }
    }

    /// Protects: `ROCK_PROPS`'s Selby class, solubility flag, permeability,
    /// jointing, formation and legacy-class projection, row for row against a
    /// literal table, and that exactly one rock (limestone, the soluble row) is
    /// flagged soluble.
    #[test]
    fn rock_table_classes_flags_and_projection() {
        use Jointing as J;
        use Permeability as P;
        use SelbyClass as S;
        let want: [(S, bool, P, J, Formation, u8); ROCK_COUNT] = [
            (S::Strong, false, P::Low, J::Massive, Formation::Basement, 0),
            (S::Strong, false, P::Low, J::Foliated, Formation::Basement, 6),
            (S::Moderate, false, P::Low, J::Foliated, Formation::Basement, 6),
            (S::Strong, false, P::High, J::Columnar, Formation::Volcanic, 1),
            (S::Strong, false, P::High, J::Blocky, Formation::Basement, 1),
            (S::Moderate, false, P::Moderate, J::Blocky, Formation::Volcanic, 2),
            (S::Weak, false, P::Moderate, J::Bedded, Formation::Volcanic, 2),
            (S::Moderate, true, P::High, J::Bedded, Formation::Cover, 3),
            (S::Moderate, false, P::Moderate, J::Bedded, Formation::Cover, 4),
            (S::Weak, false, P::VeryLow, J::Fissile, Formation::Cover, 5),
            (S::VeryWeak, false, P::Variable, J::None, Formation::Regolith, 5),
        ];
        for (k, w) in want.iter().enumerate() {
            let p = &ROCK_PROPS[k];
            assert_eq!((p.selby, p.soluble, p.permeability, p.jointing, p.formation, p.legacy_class), *w, "row {k}");
        }
        // Only limestone is soluble.
        assert_eq!(ROCK_PROPS.iter().filter(|p| p.soluble).count(), 1);
    }

    /// Protects: marinos & Hoek (2000) Table 2, as read from the paper for GF-1.
    #[test]
    fn hoek_brown_mi_is_marinos_and_hoek_table_2() {
        // Protects: `ROCK_PROPS`'s Hoek-Brown `mi` values against Marinos &
        // Hoek (2000) Table 2, row for row, `None` where the rock is not
        // intact rock.
        let want: [Option<(f32, f32, bool)>; ROCK_COUNT] = [
            Some((32.0, 3.0, false)), // granite
            Some((28.0, 5.0, false)), // gneiss
            Some((12.0, 3.0, false)), // schists
            Some((25.0, 5.0, true)),  // basalt (estimate)
            Some((25.0, 5.0, true)),  // basalt (estimate)
            Some((25.0, 5.0, false)), // andesite
            Some((13.0, 5.0, true)),  // tuff (estimate)
            Some((9.0, 2.0, true)),   // micritic limestone (estimate)
            Some((17.0, 4.0, false)), // sandstones
            Some((6.0, 2.0, true)),   // shales (estimate)
            None,                     // not intact rock
        ];
        for (k, w) in want.iter().enumerate() {
            assert_eq!(ROCK_PROPS[k].mi.map(|m| (m.mi, m.plus_minus, m.estimate)), *w, "row {k}");
        }
    }

    /// Protects: each rock's `s` lies inside its Selby class's quoted band, and the
    /// bands are the quoted literals.
    #[test]
    fn strength_sits_inside_its_selby_band() {
        // Protects: the quoted Selby band literals, and that every rock's
        // `s` (as a percentage) actually falls inside its own class's band.
        assert_eq!(SelbyClass::VeryWeak.band(), (0.0, 25.0));
        assert_eq!(SelbyClass::Weak.band(), (26.0, 50.0));
        assert_eq!(SelbyClass::Moderate.band(), (51.0, 70.0));
        assert_eq!(SelbyClass::Strong.band(), (71.0, 90.0));
        assert_eq!(SelbyClass::VeryStrong.band(), (91.0, 100.0));
        for p in &ROCK_PROPS {
            let (lo, hi) = p.selby.band();
            let s = p.s * 100.0;
            assert!(s >= lo && s <= hi, "{}: s {} outside {:?}", p.name, p.s, p.selby);
        }
    }

    /// Protects: `Rock::ALL`'s order equals the `as usize` index and
    /// `Rock::from_u8` returns each rock back, that `NO_LAYER` (255) and the
    /// first out-of-range index (11) are not rocks, and that `ROCK_COUNT` (11)
    /// and `R_EXPOSE_M` (5.0) still equal their literals. Only those two
    /// non-rock indices are sampled, not every value from 11 to 254.
    #[test]
    fn rock_indices_round_trip_and_no_layer_is_not_a_rock() {
        for (k, r) in Rock::ALL.iter().enumerate() {
            assert_eq!(*r as usize, k);
            assert_eq!(Rock::from_u8(k as u8), Some(*r));
        }
        assert_eq!(NO_LAYER, 255);
        assert_eq!(Rock::from_u8(NO_LAYER), None);
        assert_eq!(Rock::from_u8(11), None);
        assert_eq!(ROCK_COUNT, 11);
        assert_eq!(R_EXPOSE_M, 5.0);
    }

    /// Protects: the fifteen public derivation-width, cover and facies constants
    /// (`W_*`, `LOW_DEPTH_M`, `COVER_*`, `CAP_FRACTION`, `RIFT_CAP_M`, `V_TH`,
    /// `ARC_CORE_T`, `CARBONATE_LAT_DEG`, `FACIES_CYCLES`) against literals, so
    /// changing any one turns this red. The private `FACIES_SALT` is not pinned
    /// here.
    #[test]
    fn derivation_constants_are_pinned() {
        assert_eq!(
            [W_CORE, W_OROGEN, W_ARC, W_SHEAR, W_RIFT, W_LOW_BLUR],
            [1.0, 3.0, 4.0, 1.0, 2.5, 4.0]
        );
        assert_eq!(
            [LOW_DEPTH_M, COVER_PER_DEPTH, COVER_MIN_M, CAP_FRACTION, RIFT_CAP_M],
            [30.0, 3.0, 20.0, 0.5, 150.0]
        );
        assert_eq!([V_TH, ARC_CORE_T, CARBONATE_LAT_DEG, FACIES_CYCLES], [0.2, 0.4, 30.0, 3.0]);
    }

    /// Builds a [`GeologyColumn`] fixture directly from its raw arrays,
    /// bypassing [`build_geology`] — for tests that exercise
    /// `exposed`/`beneath`/`substrate` at chosen boundary cases rather than
    /// the derivation.
    fn column(top: &[u8], sub: &[u8], contact: &[f32], regolith: &[f32]) -> GeologyColumn {
        GeologyColumn {
            rock_top: top.to_vec(),
            rock_sub: sub.to_vec(),
            contact: contact.to_vec(),
            regolith: regolith.to_vec(),
            volcanic_setting: vec![0; top.len()],
            construction: Construction::Off,
            painted: None,
        }
    }

    /// Protects: §2.5's exposure rule, each branch, with the boundary cases.
    #[test]
    fn exposure_rule_each_branch() {
        // Protects: every branch of §2.5's exposure rule — cap above/at/below
        // the contact, single-layer fallback, and the regolith threshold's
        // at/above boundary.
        let c = column(&[3, 0], &[9, NO_LAYER], &[0.5, f32::NAN], &[0.0, 0.0]);
        // Cap above the contact, at it, and below it.
        assert_eq!(c.exposed(0, 0.6, 0.01), Some(Rock::PlateauBasalt));
        assert_eq!(c.exposed(0, 0.5, 0.01), Some(Rock::PlateauBasalt));
        assert_eq!(c.exposed(0, 0.49, 0.01), Some(Rock::Shale));
        // A single-layer column is its top at any height.
        assert_eq!(c.exposed(1, 0.0, 0.01), Some(Rock::Granite));
        assert_eq!(c.substrate(1), None);
        assert_eq!(c.substrate(0), Some((Rock::Shale, 0.5)));
        // Regolith: at the threshold still bedrock, above it unconsolidated.
        let r = column(&[0], &[NO_LAYER], &[f32::NAN], &[0.01]);
        assert_eq!(r.exposed(0, 0.6, 0.01), Some(Rock::Granite));
        let r = column(&[0], &[NO_LAYER], &[f32::NAN], &[0.011]);
        assert_eq!(r.exposed(0, 0.6, 0.01), Some(Rock::Unconsolidated));
    }

    /// Protects: three of `Beneath`'s four arms as the Sample panel reads them:
    /// a real unit with its depth (including depth 0.0 at the contact),
    /// `CapEroded`, and `SingleLayer`, and that a sub code whose contact is NaN
    /// is not treated as a layer. The fourth arm, `NoData` (a column shorter than
    /// the grid), is not exercised here.
    #[test]
    fn beneath_reports_a_reason_where_there_is_no_unit() {
        let c = column(&[3, 0], &[9, NO_LAYER], &[0.5, f32::NAN], &[0.0, 0.0]);
        assert_eq!(c.beneath(0, 0.625, 0.01), Beneath::Unit { rock: Rock::Shale, depth: 0.125 });
        assert_eq!(c.beneath(0, 0.4, 0.01), Beneath::CapEroded);
        // At the contact exactly, the cap is still exposed (the exposure
        // rule's `>=`), so the substrate lies 0 below.
        assert_eq!(c.beneath(0, 0.5, 0.01), Beneath::Unit { rock: Rock::Shale, depth: 0.0 });
        assert_eq!(c.beneath(1, 0.4, 0.01), Beneath::SingleLayer);
        // A sub code with a NaN contact is not a layer (a reader must not
        // invent an elevation for it).
        let bad = column(&[3], &[9], &[f32::NAN], &[0.0]);
        assert_eq!(bad.substrate(0), None);
        assert_eq!(bad.beneath(0, 0.5, 0.01), Beneath::SingleLayer);
    }

    /// Protects: `m_to_norm`'s `metersPerUnit` anchoring arithmetic, for one
    /// input, against a hand-computed value (5 m at sea 0.42, peak 4000 m). The
    /// `peak_m <= 0` branch is not exercised.
    #[test]
    fn m_to_norm_uses_the_sea_anchored_scale() {
        // 5 m at sea 0.42, peak 4000 m: 5 * 0.58 / 4000.
        assert!((m_to_norm(5.0, 0.42, 4000.0) - 0.000725).abs() < 1e-12);
    }

    /// Protects: `labelled_boundary_distance`'s chamfer distance and
    /// nearest-source index (checked over every cell for one source), the
    /// diagonal-step cost (sqrt 2), x-wrap when `world` is true in both seam
    /// directions (source at x 1 reaching x 9, source at x 8 reaching x 0) and no
    /// wrap when it is false, and the no-boundary case (infinite distance,
    /// `u32::MAX` source).
    #[test]
    fn labelled_distance_carries_the_nearest_boundary_and_wraps() {
        let (gw, gh) = (10usize, 3usize);
        let mut mask = vec![0u8; gw * gh];
        mask[gw + 1] = 1; // (1, 1)
        let (d, s) = labelled_boundary_distance(gw, gh, false, &mask);
        assert_eq!(d[gw + 1], 0.0);
        assert_eq!(d[gw + 4], 3.0);
        assert!(s.iter().all(|&k| k == (gw + 1) as u32));
        // (9, 1) is 8 cells away without wrap, 2 with it.
        assert_eq!(d[gw + 9], 8.0);
        let (dw, _) = labelled_boundary_distance(gw, gh, true, &mask);
        assert_eq!(dw[gw + 9], 2.0);
        // A diagonal step costs sqrt 2.
        assert_eq!(d[2 * gw + 2], std::f32::consts::SQRT_2);
        // The seam in the other direction: a boundary at x 8 reaches x 0 in
        // two steps across it.
        let mut m8 = vec![0u8; gw * gh];
        m8[gw + 8] = 1;
        let (d8, s8) = labelled_boundary_distance(gw, gh, true, &m8);
        assert_eq!(d8[gw], 2.0);
        assert_eq!(s8[gw], (gw + 8) as u32);
        // No boundary: infinite distance and no source, never 0.
        let (d0, s0) = labelled_boundary_distance(gw, gh, false, &vec![0u8; gw * gh]);
        assert!(d0.iter().all(|v| v.is_infinite()));
        assert!(s0.iter().all(|&k| k == u32::MAX));
    }

    /// A fixture that reaches every branch of the derivation.
    #[allow(clippy::type_complexity)]
    fn derive(
        crust: f32,
        btype_at_boundary: u8,
        boundary_x: usize,
        field_at: fn(usize, usize) -> f32,
        volcano: Option<crate::VolcanoTrace>,
        vf: f32,
        lat: f64,
    ) -> GeologyColumn {
        let (gw, gh) = (64usize, 16usize);
        let n = gw * gh;
        let mut mask = vec![0u8; n];
        let mut bt = vec![0u8; n];
        for y in 0..gh {
            mask[y * gw + boundary_x] = 1;
            bt[y * gw + boundary_x] = btype_at_boundary;
        }
        let field: Vec<f32> = (0..n).map(|i| field_at(i % gw, i / gw)).collect();
        let lats = vec![lat; gh];
        build_geology(&GeologyInputs {
            gw,
            gh,
            world: false,
            seed: 7,
            field: &field,
            sea_level: 0.4,
            peak_m: 4000.0,
            crust: &vec![crust; n],
            boundary_mask: &mask,
            boundary_type: &bt,
            volcanic_field: &vec![vf; n],
            volcano: volcano.as_ref(),
            row_lat_deg: &lats,
            blur_r: 2.0,
            belt: None,
            cover: None,
        })
    }

    /// LB-4's fixture: [`derive`]'s 64 x 16 grid with a margin of type `margin` at x 0 and BR-2's zones laid in
    /// columns (`zones[x]` for every row), 10 km cells, at a latitude (the frame placed there on the planet too, so the
    /// foreland column's patch is a patch at that latitude: [`belt_y0_km`]), the land from `field_at` over a 0.4 sea.
    fn derive_belt(zones: &[u8; 64], lat: f64, margin: u8, field_at: fn(usize, usize) -> f32) -> GeologyColumn {
        derive_belt_folded(zones, lat, margin, field_at, &[])
    }

    /// [`derive_belt`] with BR-3's fold field (metres per cell, LB-3), or none (`&[]`).
    fn derive_belt_folded(zones: &[u8; 64], lat: f64, margin: u8, field_at: fn(usize, usize) -> f32, fold: &[f32]) -> GeologyColumn {
        derive_belt_cb7(zones, lat, margin, field_at, fold, None)
    }

    /// [`derive_belt_folded`] with CB-7's rock read (`Some`) or LB-4's (`None`).
    fn derive_belt_cb7(zones: &[u8; 64], lat: f64, margin: u8, field_at: fn(usize, usize) -> f32, fold: &[f32], cb7: Option<Cb7Rock<'_>>) -> GeologyColumn {
        let (gw, gh) = (64usize, 16usize);
        let n = gw * gh;
        let mut mask = vec![0u8; n];
        let mut bt = vec![0u8; n];
        for y in 0..gh {
            mask[y * gw] = 1;
            bt[y * gw] = margin;
        }
        let zone: Vec<u8> = (0..n).map(|i| zones[i % gw]).collect();
        let field: Vec<f32> = (0..n).map(|i| field_at(i % gw, i / gw)).collect();
        build_geology(&GeologyInputs {
            gw,
            gh,
            world: false,
            seed: 7,
            field: &field,
            sea_level: 0.4,
            peak_m: 4000.0,
            crust: &vec![0.8; n],
            boundary_mask: &mask,
            boundary_type: &bt,
            volcanic_field: &vec![0.0; n],
            volcano: None,
            row_lat_deg: &vec![lat; gh],
            blur_r: 2.0,
            belt: Some(BeltRock { zone: &zone, frame: crate::planet_window::PlanetFrame { x0_km: 5_000.0, y0_km: belt_y0_km(lat), cell_km: 10.0 }, fold, cb7 }),
            cover: None,
        })
    }

    /// C-10's fixture: a 64 x 16 map of 10 km cells, a margin of `margin` at x 0, everything 100 m over the sea on `crust`, a cover of 1 000 m
    /// (shale 400 m, limestone 400, sandstone 200) over a schist basement, the ground `deep` metres into it; belt zones and the belt's cut where given.
    fn derive_covered(crust: f32, margin: u8, deep: f32, blur_r: f64, zone: Option<&[u8]>, cut_m: &[f32]) -> GeologyColumn {
        let (gw, gh) = (64usize, 16usize);
        let n = gw * gh;
        let edge = |i: usize| i.is_multiple_of(gw);
        let mask: Vec<u8> = (0..n).map(|i| u8::from(edge(i))).collect();
        let bt: Vec<u8> = (0..n).map(|i| if edge(i) { margin } else { 0 }).collect();
        let cover = cover::Cover { thick_m: vec![1000.0; n], beds: vec![2 | 2 << 2; n], depth_m: vec![deep; n], ..Default::default() };
        build_geology(&GeologyInputs {
            gw,
            gh,
            world: false,
            seed: 7,
            field: &vec![0.4 + (0.6 * 100.0 / 4000.0) as f32; n],
            sea_level: 0.4,
            peak_m: 4000.0,
            crust: &vec![crust; n],
            boundary_mask: &mask,
            boundary_type: &bt,
            volcanic_field: &vec![0.0; n],
            volcano: None,
            row_lat_deg: &vec![20.0; gh],
            blur_r,
            belt: zone.map(|zone| BeltRock { zone, frame: crate::planet_window::PlanetFrame { x0_km: 5_000.0, y0_km: 9_000.0, cell_km: 10.0 }, fold: &[], cb7: None }),
            cover: Some(CoverRock { cover: &cover, cell_km: 10.0, cut_m }),
        })
    }

    /// Protects C-10 in `build_geology`: inside a continent the rock is the cover's bed at the ground's depth, with the next bed under it and
    /// their boundary the right number of metres down; what the belt's erosion cut goes deeper; the basement shows only where the cover is
    /// gone; and ocean crust that stands over the sea wears the cover over its basalt. MUTATIONS: `cut_m` left out of `deep`; the contact taken as
    /// `surface + metres`; `raised` false (basalt land); `base` left out (schist under ocean crust).
    #[test]
    fn a_continent_wears_its_cover_and_a_cut_goes_deeper_into_it() {
        let i = 8 * 64 + 40;
        let metres = |c: &GeologyColumn| (0.4 + 0.6 * 100.0 / 4000.0 - f64::from(c.contact[i])) / 0.6 * 4000.0;
        let c = derive_covered(0.8, btype::NONE, 100.0, 2.0, None, &[]);
        assert_eq!((c.top(i), Rock::from_u8(c.rock_sub[i])), (Some(Rock::Shale), Some(Rock::Limestone)));
        assert!((metres(&c) - 300.0).abs() < 0.5, "{}", metres(&c));
        let cut = derive_covered(0.8, btype::NONE, 100.0, 2.0, None, &vec![500.0; 1024]);
        assert_eq!((cut.top(i), Rock::from_u8(cut.rock_sub[i])), (Some(Rock::Limestone), Some(Rock::Sandstone)));
        assert!((metres(&cut) - 200.0).abs() < 0.5, "{}", metres(&cut));
        // A hill 300 m over the cover's top wears it from its own ground down: 500 m of cut leave it 500 m deep, not 200 (the check's fault 1: the map
        // kept the bed the erosion had cut through). MUTATION: the `.max(0.0)` of `Cover::deep_m` dropped.
        let hill = derive_covered(0.8, btype::NONE, -300.0, 2.0, None, &vec![500.0; 1024]);
        assert_eq!((hill.top(i), Rock::from_u8(hill.rock_sub[i])), (Some(Rock::Limestone), Some(Rock::Sandstone)));
        assert!((metres(&hill) - 300.0).abs() < 0.5, "{}", metres(&hill));
        let gone = derive_covered(0.8, btype::NONE, 1200.0, 2.0, None, &[]);
        assert_eq!((gone.top(i), Rock::from_u8(gone.rock_sub[i])), (Some(Rock::Schist), None));
        let reef = derive_covered(-0.5, btype::NONE, 900.0, 2.0, None, &[]);
        assert_eq!((reef.top(i), Rock::from_u8(reef.rock_sub[i])), (Some(Rock::Sandstone), Some(Rock::OceanicBasalt)));
    }

    /// Protects the second fault C-10 mends: a margin's band has one width in kilometres whatever the stress blur is in cells, and GF-1's
    /// clearance from a margin (`W_OROGEN` blurs) no longer keeps the cover away. On 10 km cells: a collision's gneiss to x 1, schist to x 4; an
    /// arc's granite to x 4; a transform's schist at x 0 only; a rift's sandstone to x 3; the cover from there on. A drawn belt keeps its core, its arc and nothing else: its
    /// plateau wears the cover. MUTATIONS: `within` reading `br` with the cover on; each `*_KM` halved; the `zone::CORE` test dropped (the arc wears shale).
    #[test]
    fn a_margins_rock_has_one_width_in_kilometres_and_the_cover_begins_there() {
        let row = 8 * 64;
        for blur in [1.0, 2.0, 9.0] {
            let tops = |m: u8| -> Vec<Rock> { let c = derive_covered(0.8, m, 100.0, blur, None, &[]); (0..12).map(|x| c.top(row + x).unwrap()).collect() };
            let first = |v: &[Rock], r: Rock| v.iter().take_while(|&&t| t == r).count();
            let col = tops(btype::COLLISION);
            assert_eq!((first(&col, Rock::Gneiss), first(&col[2..], Rock::Schist)), (2, 3), "blur {blur}: {col:?}");
            assert_eq!(first(&tops(btype::SUBDUCTION_OC), Rock::Granite), 5, "blur {blur}");
            assert_eq!(first(&tops(btype::TRANSFORM), Rock::Schist), 1, "blur {blur}");
            assert_eq!(first(&tops(btype::RIFT), Rock::Sandstone), 4, "blur {blur}");
            assert!(col[5..].iter().all(|&r| r == Rock::Shale), "the cover begins where the margin's rock ends");
        }
        use crate::belt::zone;
        let zones: Vec<u8> = (0..1024).map(|i| [zone::CORE, zone::PLATEAU, zone::BASEMENT_ARCHES, zone::NONE][(i % 64 / 2).min(3)]).collect();
        let arc = derive_covered(0.8, btype::SUBDUCTION_OC, 100.0, 2.0, Some(&zones), &[]);
        assert_eq!([0, 2, 4, 8].map(|x| arc.top(row + x).unwrap()), [Rock::Granite, Rock::Shale, Rock::Shale, Rock::Shale]);
        let core = derive_covered(0.8, btype::COLLISION, 100.0, 2.0, Some(&zones), &[]);
        assert_eq!([0, 2, 8].map(|x| core.top(row + x).unwrap()), [Rock::Gneiss, Rock::Shale, Rock::Shale]);
    }

    /// The planet y, km, of [`derive_belt`]'s top row at a latitude (row 0 the north pole, as `foreland::planet_lat_deg`).
    fn belt_y0_km(lat: f64) -> f64 {
        (90.0 - lat) / 180.0 * crate::foreland::PLANET_H_KM
    }

    /// Protects: LB-4 (owner Ruling KE LD5): where a belt was drawn, a collision's rock comes from the belt's zones in
    /// km, not GF-1's cell band. On 10 km cells from a collision margin at x 0: the core is gneiss within
    /// `GNEISS_HALF_KM` (20 km: x 0 and 1) and schist beyond (x 2-3); the internal zone, the fold belt and the retro
    /// wedge are the cover's competent member (limestone at 10 degrees, sandstone at 60) over shale, the contact
    /// LB-1's `competent_km` below the surface; the foreland basin is sandstone over shale; the basement arches and the
    /// plateau keep granite; past every zone the old rules (granite beyond GF-1's band). GF-1's band would have put
    /// gneiss at x 0-1 and schist at x 2-5. On an ocean-continent margin the core zone is the arc, so it keeps GF-1's
    /// rules (granite), while the internal zone and the fold belt are still cover. A structural low inside a wide collision core takes no
    /// cover (the belt's clearance, not `W_OROGEN` cells). MUTATIONS: `GNEISS_HALF_KM` 20 as 40 makes x 2-3 gneiss;
    /// dropping the `btype::COLLISION if inp.belt.is_some() => {}` arm puts GF-1's schist under the plateau at x 4
    /// (the plateau keeps GF-1's rules) and x 5; `zone::FOLD_BELT` dropped from `belt_rock_zone` leaves x 8 as granite;
    /// the core read whatever the margin makes the arc's core gneiss; the internal zone asking for a collision again
    /// makes the arc's x 6 granite; the basin as the cover's cap makes x 14 limestone;
    /// the contact at a fixed depth moves it off `competent_km`; step 3's clearance as `d > W_OROGEN * br` covers the
    /// core's low.
    #[test]
    fn a_drawn_belt_gives_cover_in_the_fold_belt_and_gneiss_only_in_the_core() {
        use crate::belt::zone;
        let mut z = [zone::NONE; 64];
        z[..4].fill(zone::CORE);
        z[4..6].fill(zone::PLATEAU);
        z[6..8].fill(zone::INTERNAL);
        z[8..12].fill(zone::FOLD_BELT);
        z[12..14].fill(zone::BASEMENT_ARCHES);
        z[14..18].fill(zone::FORELAND_BASIN);
        z[18..20].fill(zone::RETRO);
        let warm = derive_belt(&z, 10.0, btype::COLLISION, flat);
        let cold = derive_belt(&z, 60.0, btype::COLLISION, flat);
        let row = 8 * 64;
        assert_eq!([0, 1].map(|x| warm.top(row + x)), [Some(Rock::Gneiss); 2], "the core's axis is gneiss");
        assert_eq!([2, 3].map(|x| warm.top(row + x)), [Some(Rock::Schist); 2], "the core's rim is schist");
        assert_eq!([4, 5].map(|x| warm.top(row + x)), [Some(Rock::Granite); 2], "the plateau keeps the basement");
        for x in [6, 7, 8, 11, 18, 19] {
            assert_eq!(warm.top(row + x), Some(Rock::Limestone), "x {x}: warm folded cover");
            assert_eq!(cold.top(row + x), Some(Rock::Sandstone), "x {x}: cold folded cover");
            assert_eq!(warm.substrate(row + x).map(|s| s.0), Some(Rock::Shale), "x {x}: shale beneath");
        }
        // The contact sits LB-1's competent member below the surface (0.19-0.44 km; 1 km is 0.6 / 4 = 0.15 here).
        let t_c = crate::foreland::column_at(5_000.0 + 85.0, belt_y0_km(10.0) + 85.0, 7).competent_km;
        let (_, c) = warm.substrate(row + 8).expect("two layers");
        assert!((0.6 - c as f64 - t_c * 0.15).abs() < 1e-4, "contact {c}, t_c {t_c}");
        assert_eq!([12, 13].map(|x| warm.top(row + x)), [Some(Rock::Granite); 2], "the arches are basement");
        assert_eq!([14, 17].map(|x| warm.top(row + x)), [Some(Rock::Sandstone); 2], "the basin is clastic fill");
        assert_eq!(warm.substrate(row + 14).map(|s| s.0), Some(Rock::Shale));
        // Past every zone, GF-1's rules for a margin cell outside the band: granite.
        assert_eq!(warm.top(row + 30), Some(Rock::Granite));
        // Without a belt the same margin keeps GF-1's cell band (gneiss to x 1, schist to x 5).
        let old = derive(0.8, btype::COLLISION, 0, flat, None, 0.0, 10.0);
        assert_eq!([1, 2, 5, 6].map(|x| old.top(row + x)), [Some(Rock::Gneiss), Some(Rock::Schist), Some(Rock::Schist), Some(Rock::Granite)]);

        // An ocean-continent margin: its core zone is the arc (GF-1's rules, granite here), its fold belt still cover.
        let arc = derive_belt(&z, 10.0, btype::SUBDUCTION_OC, flat);
        assert_eq!([0, 3].map(|x| arc.top(row + x)), [Some(Rock::Granite); 2], "an arc's core is not a collision's");
        assert_eq!(arc.top(row + 8), Some(Rock::Limestone), "a retro-arc fold belt is cover too");
        assert_eq!(arc.top(row + 6), Some(Rock::Limestone), "so is a retro-arc internal zone");

        // A 0.1-deep low across x 7-17 inside a 200 km collision core: no cover there, however deep (GF-1's rule
        // would cover every cell past `W_OROGEN * blur_r` = 6 cells where the facies allows).
        fn low(x: usize, _: usize) -> f32 {
            if (7..18).contains(&x) { 0.5 } else { 0.6 }
        }
        let mut wide = [zone::NONE; 64];
        wide[..20].fill(zone::CORE);
        let core = derive_belt(&wide, 10.0, btype::COLLISION, low);
        for y in 0..16 {
            for x in 7..18 {
                assert!(matches!(core.top(y * 64 + x), Some(Rock::Gneiss | Rock::Schist)), "x {x} y {y}: {:?}", core.top(y * 64 + x));
            }
        }
    }

    /// Protects: CB-7's G-R11 (b) through `build_geology`: with `cb7: Some`, a fold-belt cell the beds mark as the
    /// band's is schist, while its neighbour outside the band keeps the foreland column's competent cap; the beds here
    /// hold no intersect ground (`stack` empty), so the cell reads LB-4's branch, not `pair_at`. Without `cb7` the same
    /// band mark changes nothing (LB-4 exactly as before). MUTATIONS: `cb7.is_some_and(|c| c.beds.band[i])` given
    /// `&& false` leaves the band's cap as limestone or sandstone.
    #[test]
    fn the_bands_cover_is_schist_under_cb7() {
        use crate::belt::zone;
        let mut z = [zone::NONE; 64];
        z[8..12].fill(zone::FOLD_BELT);
        let mut b = beds::BeltBeds::default();
        (b.gw, b.gh) = (64, 16);
        b.band = (0..64 * 16).map(|i| matches!(i % 64, 9 | 10)).collect();
        let cb7 = Some(Cb7Rock { beds: &b, cut_m: &[] });
        let col = derive_belt_cb7(&z, 10.0, btype::COLLISION, flat, &[], cb7);
        let row = 8 * 64;
        for x in [9, 10] {
            assert_eq!(col.top(row + x), Some(Rock::Schist), "x {x}: the band's cover is schist");
        }
        for x in [8, 11] {
            assert!(matches!(col.top(row + x), Some(Rock::Limestone | Rock::Sandstone)), "x {x}: outside the band the cap stays: {:?}", col.top(row + x));
        }
        let plain = derive_belt_cb7(&z, 10.0, btype::COLLISION, flat, &[], None);
        assert!(matches!(plain.top(row + 9), Some(Rock::Limestone | Rock::Sandstone)), "without CB-7 the band mark is not read");
    }

    /// Protects: LB-3 (study section 10.5): with BR-3's fold field the fold belt's crests are the competent member and
    /// its synclines (the field below its mean) are the weak beds over it, shale with the member beneath, the contact a
    /// competent member's thickness down; the foreland basin stays clastic fill whatever the field; with no field every
    /// fold-belt cell is capped (LB-4's rule, bit for bit). On the LB-4 fixture's warm belt: a fold of +200 m on x 8-9
    /// and -100 m on x 10-11. MUTATIONS: `f < 0.0` as `f > 0.0` swaps crest and valley; dropping
    /// `bz != zone::FORELAND_BASIN` turns a folded basin cell to shale.
    #[test]
    fn folds_put_the_member_on_the_crests_and_shale_in_the_valleys() {
        use crate::belt::zone;
        let mut z = [zone::NONE; 64];
        z[8..12].fill(zone::FOLD_BELT);
        z[14..18].fill(zone::FORELAND_BASIN);
        let fold: Vec<f32> = (0..64 * 16)
            .map(|i| match i % 64 {
                8 | 9 => 200.0,
                10 | 11 | 14 => -100.0,
                _ => 0.0,
            })
            .collect();
        let folded = derive_belt_folded(&z, 10.0, btype::COLLISION, flat, &fold);
        let plain = derive_belt(&z, 10.0, btype::COLLISION, flat);
        let row = 8 * 64;
        assert_eq!([8, 9].map(|x| folded.top(row + x)), [Some(Rock::Limestone); 2], "the crests are the member");
        assert_eq!([10, 11].map(|x| folded.top(row + x)), [Some(Rock::Shale); 2], "the syncline is shale");
        assert_eq!(folded.substrate(row + 10).map(|s| s.0), Some(Rock::Limestone), "the member under the valley");
        assert_eq!(folded.top(row + 14), Some(Rock::Sandstone), "the basin stays clastic fill");
        assert_eq!([10, 11].map(|x| plain.top(row + x)), [Some(Rock::Limestone); 2], "no field: every cell capped");
    }

    /// A featureless field for [`derive`]'s `field_at`, at a height (0.6)
    /// above the fixture's own 0.4 sea level.
    fn flat(_: usize, _: usize) -> f32 {
        0.6
    }

    /// Protects: section 2.4 step 2's basement branch at the width cutoffs:
    /// collision (gneiss, schist, then granite beyond the orogen width),
    /// transform (schist, then granite), oceanic subduction (granite at d 1),
    /// and rift (sandstone over shale with the 150 m cap contact, granite from
    /// d 5); and that crust below zero is oceanic basalt (checked with a
    /// collision margin only) with the single-layer sentinels (NaN contact,
    /// `NO_LAYER` sub, zero regolith) on that column.
    #[test]
    fn basement_follows_the_nearest_boundary_type() {
        // blur_r 2: core < 2 cells, orogen < 6, shear < 2, rift < 5.
        let c = derive(0.8, btype::COLLISION, 0, flat, None, 0.0, 45.0);
        assert_eq!(c.top(1), Some(Rock::Gneiss)); // d 1
        assert_eq!(c.top(2), Some(Rock::Schist)); // d 2 (not < 2)
        assert_eq!(c.top(5), Some(Rock::Schist));
        assert_eq!(c.top(6), Some(Rock::Granite)); // d 6 (not < 6)
        let c = derive(0.8, btype::TRANSFORM, 0, flat, None, 0.0, 45.0);
        assert_eq!(c.top(1), Some(Rock::Schist));
        assert_eq!(c.top(2), Some(Rock::Granite));
        let c = derive(0.8, btype::SUBDUCTION_OC, 0, flat, None, 0.0, 45.0);
        assert_eq!(c.top(1), Some(Rock::Granite));
        let c = derive(0.8, btype::RIFT, 0, flat, None, 0.0, 45.0);
        assert_eq!(c.top(4), Some(Rock::Sandstone));
        let (sub, contact) = c.substrate(4).expect("rift fill is two-layer");
        assert_eq!(sub, Rock::Shale);
        // 150 m at sea 0.4, peak 4000: 150 * 0.6 / 4000 = 0.0225 below 0.6.
        assert!((contact - 0.5775).abs() < 1e-6, "{contact}");
        assert_eq!(c.top(5), Some(Rock::Granite)); // d 5 (not < 5)
        assert_eq!(c.substrate(5), None);
        // Oceanic crust is oceanic basalt whatever the margin.
        let c = derive(-0.8, btype::COLLISION, 0, flat, None, 0.0, 45.0);
        assert!(c.rock_top.iter().all(|&r| r == Rock::OceanicBasalt as u8));
        // A single-layer cell stores NaN, never a plausible contact.
        assert!(c.contact.iter().all(|v| v.is_nan()));
        assert!(c.rock_sub.iter().all(|&v| v == NO_LAYER));
        assert!(c.regolith.iter().all(|&v| v == 0.0));
    }

    /// Protects: A basin far from the margin: limestone at low latitude, sandstone at
    /// high, both over shale; the rim outside the low keeps its basement.
    #[test]
    fn structural_lows_take_a_cover_by_latitude() {
        // Protects: §2.4 step 3 — a structural low far from any margin gets
        // a limestone-over-shale or sandstone-over-shale cover by latitude,
        // the contact sits below the surface, ground outside the low keeps
        // its basement, and the same low too close to a margin takes none.
        /// A 0.1-deep bowl centred at x 40 (600 m at this scale), well beyond
        /// the orogen width from the boundary at x 0.
        fn bowl(x: usize, _: usize) -> f32 {
            let d = (x as f32 - 40.0).abs();
            if d < 6.0 { 0.5 } else { 0.6 }
        }
        let warm = derive(0.8, btype::COLLISION, 0, bowl, None, 0.0, 10.0);
        let cold = derive(0.8, btype::COLLISION, 0, bowl, None, 0.0, 60.0);
        let i = 8 * 64 + 40;
        assert_eq!(warm.top(i), Some(Rock::Limestone));
        assert_eq!(cold.top(i), Some(Rock::Sandstone));
        assert_eq!(warm.substrate(i).map(|s| s.0), Some(Rock::Shale));
        let (_, c) = warm.substrate(i).unwrap();
        assert!(c < 0.5, "the contact lies below the surface: {c}");
        // Outside the bowl: no cover.
        assert_eq!(warm.top(8 * 64 + 60), Some(Rock::Granite));
        assert_eq!(warm.substrate(8 * 64 + 60), None);
        /// The same bowl inside the active-margin width (orogen, 6 cells
        /// here) takes no cover: a structural low at a margin is not a basin.
        fn near_bowl(x: usize, _: usize) -> f32 {
            if x.abs_diff(4) < 6 { 0.5 } else { 0.6 }
        }
        let margin = derive(0.8, btype::SUBDUCTION_OC, 0, near_bowl, None, 0.0, 10.0);
        assert_eq!(margin.top(8 * 64 + 4), Some(Rock::Granite));
        assert_eq!(margin.substrate(8 * 64 + 4), None);
    }

    /// A single placed edifice of `setting` at `(40, 8)`, radius 10, height
    /// 0.2, with every cell's winner set to it — a [`crate::VolcanoTrace`]
    /// fixture for [`derive`]'s `volcano` argument.
    fn one_volcano(setting: crate::VolcanicSetting) -> crate::VolcanoTrace {
        let mut t = crate::VolcanoTrace::new(64 * 16);
        t.edifices.push(crate::PlacedEdifice { rift_bearing: None, setting, cx: 40.0, cy: 8.0, r: 10.0, h: 0.2, kind: None, age: 0.0, years: None, crater: None });
        for w in t.winner.iter_mut() {
            *w = 0;
        }
        t
    }

    /// Protects: section 2.4 step 4: hotspot and rift edifices cap with plateau
    /// basalt over the previous top (checked at the core), an arc caps with
    /// andesite at the core and tuff on the flank, every setting records its
    /// code even when the intensity is just below `V_TH` (no cap then), a hotspot
    /// on oceanic crust adds no unit over oceanic basalt, an unclassified
    /// edifice reads the margin (rift gives basalt, collision gives andesite;
    /// other margin types are not sampled), and no trace records no setting.
    #[test]
    fn volcanic_overlay_keeps_the_setting() {
        use crate::VolcanicSetting as V;
        let i_core = 8 * 64 + 41; // t = 0.1
        let i_flank = 8 * 64 + 47; // t = 0.7
        let hot = derive(0.8, btype::COLLISION, 0, flat, Some(one_volcano(V::Hotspot)), 0.5, 45.0);
        assert_eq!(hot.top(i_core), Some(Rock::PlateauBasalt));
        // The previous top (granite interior) is the substrate; cap = vf*h.
        let (sub, c) = hot.substrate(i_core).unwrap();
        assert_eq!(sub, Rock::Granite);
        assert!((c - 0.5).abs() < 1e-6, "{c}");
        assert_eq!(hot.volcanic_setting[i_core], setting_code::HOTSPOT);
        let rift = derive(0.8, btype::COLLISION, 0, flat, Some(one_volcano(V::Rift)), 0.5, 45.0);
        assert_eq!(rift.top(i_core), Some(Rock::PlateauBasalt));
        assert_eq!(rift.volcanic_setting[i_core], setting_code::RIFT);
        let arc = derive(0.8, btype::COLLISION, 0, flat, Some(one_volcano(V::Arc)), 0.5, 45.0);
        assert_eq!(arc.top(i_core), Some(Rock::Andesite));
        assert_eq!(arc.top(i_flank), Some(Rock::Tuff));
        assert_eq!(arc.volcanic_setting[i_core], setting_code::ARC);
        // Below the intensity threshold: setting recorded, no cap.
        // (0.2f32 widens to 0.2000000030 > V_TH, so the just-below case is
        // 0.195, which widens to 0.19499999.)
        let weak = derive(0.8, btype::COLLISION, 0, flat, Some(one_volcano(V::Arc)), 0.195, 45.0);
        assert_eq!(weak.top(i_core), Some(Rock::Granite));
        assert_eq!(weak.volcanic_setting[i_core], setting_code::ARC);
        // A hotspot on oceanic crust adds no unit over oceanic basalt.
        let sea = derive(-0.8, btype::COLLISION, 0, flat, Some(one_volcano(V::Hotspot)), 0.5, 45.0);
        assert_eq!(sea.top(i_core), Some(Rock::OceanicBasalt));
        assert_eq!(sea.substrate(i_core), None);
        // Unclassified reads the margin: rift -> basalt, anything else -> arc.
        let u_rift = derive(0.8, btype::RIFT, 0, flat, Some(one_volcano(V::Unclassified)), 0.5, 45.0);
        assert_eq!(u_rift.top(i_core), Some(Rock::PlateauBasalt));
        assert_eq!(u_rift.volcanic_setting[i_core], setting_code::UNCLASSIFIED);
        let u_col = derive(0.8, btype::COLLISION, 0, flat, Some(one_volcano(V::Unclassified)), 0.5, 45.0);
        assert_eq!(u_col.top(i_core), Some(Rock::Andesite));
        // No trace: no setting anywhere.
        let none = derive(0.8, btype::COLLISION, 0, flat, None, 0.5, 45.0);
        assert!(none.volcanic_setting.iter().all(|&s| s == setting_code::NONE));
        assert_eq!(
            [setting_code::NONE, setting_code::ARC, setting_code::RIFT, setting_code::HOTSPOT, setting_code::UNCLASSIFIED],
            [0, 1, 2, 3, 4]
        );
    }
}
