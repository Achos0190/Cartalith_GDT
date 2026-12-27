//! Name shaping for things the reference does not name.
//!
//! Two jobs, both prompted by comparing against Nortantis 3.18 on
//! 2026-08-30, and both confined to callers with **no parity contract**.
//!
//! # Why nothing here touches `civ_settle_name`
//!
//! [`crate::civ_settle_name`]'s own doc states the constraint: it *"Consumes
//! `1 + n + 1` RNG calls in that exact order -- callers sharing this RNG
//! stream (population generation, same call site) depend on that count."* A
//! rejection loop draws a different number of values, so putting one inside it
//! desynchronises population variance for every settlement after the first and
//! re-baselines `golden_parity_settlement_naming`. That is a `DECISIONS.md`
//! §7a matter and an owner call, not an engineering one.
//!
//! So the filter lives *outside*, and is applied only where the reference has
//! no behaviour to match: continents, provinces, and the user-initiated
//! re-roll button. Generated settlement names are untouched and still
//! bit-identical.
//!
//! # 1. Length rejection, self-tuned per culture
//!
//! `golden_parity_settlement_naming` pins **`"Hurngarngarnhaskcairn"`** (21
//! characters) and `"Ghalbahrghaltazdune"` (19). Those are real outputs, and
//! on a map they read as noise rather than as places.
//!
//! Nortantis rejects the same shape -- `NameGenerator.generateName` retries up
//! to 10 times against `longestWord.length() > averageWordLength * 2.0`, with
//! the mean measured from the corpus rather than hardcoded, so the rule
//! self-tunes to whatever vocabulary it is given. [`culture_mean_name_len`]
//! does the same thing from the culture's own syllable and suffix pools, so a
//! culture with long syllables is not punished for having them.
//!
//! # 2. Feature-name templates
//!
//! Before this, exactly one template existed in the whole port --
//! `format!("{} Province", s.name)` -- and continents took the bare settlement
//! stem, so a continent came out called "Sevjuniana", which reads as a town.
//! Nortantis's `NameCreator.generateNameOfType` is weighted post-processing of
//! a bare stem per feature kind, entirely independent of how the stem was
//! made, which is why it transfers to syllable pools unchanged.

use crate::{Culture, civ_default_culture, civ_settle_name};
use std::collections::BTreeSet;

/// How far past the mean a name may run before it is rejected.
///
/// **Nortantis's own number is 2.0 and it does not transfer, which was
/// measured rather than assumed.** There, `averageWordLength` is the mean of a
/// *source corpus word* -- a real place name, six to eight characters -- so
/// `×2.0` lands around 14. Here the mean is of the *generated output*, which
/// is already a whole name (`3 · mean(syl) + mean(sfx)`, 12.1 to 16.6 across
/// the seven cultures). Applying 2.0 to that gave limits of 25 to 34, which
/// accept every one of the over-long names this rule exists to reject --
/// `golden_parity_settlement_naming`'s own "Hurngarngarnhaskcairn" is 21.
///
/// 1.4 is derived from the generator's own shape rather than picked: it draws
/// `n ∈ {2, 3, 4}` syllables uniformly and the mean above is computed at
/// `n = 3`, so a four-syllable name runs about `4/3 ≈ 1.33` of the mean. A
/// limit at 1.4 therefore keeps every ordinary four-syllable name and trims
/// only the tail where a long `n` meets long syllables -- which is the tail
/// those two fixture names sit in.
pub const NAME_LEN_FACTOR: f64 = 1.4;

/// Nortantis's own retry ceiling. After this many tries the last candidate is
/// returned rather than looping forever -- a name that is too long beats no
/// name, and a pool of very long syllables can legitimately have no short
/// member.
pub const NAME_MAX_TRIES: usize = 10;

/// The mean length `civ_settle_name` produces for one culture, in characters.
///
/// It draws `n ∈ {2, 3, 4}` syllables (uniform, from `2 + (f64 * 3.0) as
/// usize`) and one suffix, so the expectation is `3 · mean(syl) + mean(sfx)`.
/// Computed from the pools rather than stated, so it stays true if a pool is
/// ever edited.
pub fn culture_mean_name_len(cul: &Culture) -> f64 {
    let mean = |v: &[&str]| -> f64 {
        if v.is_empty() {
            return 0.0;
        }
        v.iter().map(|s| s.chars().count() as f64).sum::<f64>() / v.len() as f64
    };
    3.0 * mean(cul.syl) + mean(cul.sfx)
}

/// The length above which a name for this culture is rejected.
pub fn culture_name_len_limit(cul: &Culture) -> usize {
    (culture_mean_name_len(cul) * NAME_LEN_FACTOR).ceil() as usize
}

/// `civ_settle_name` with the two properties a map wants and the generator
/// does not provide: a length bound and per-map uniqueness.
///
/// **Not for generated settlements** -- see this module's header. `seen` is
/// the caller's own set, so uniqueness is a property of the map being built
/// rather than global state in this stateless crate (`ARCHITECTURE.md`).
///
/// Names in `faction`'s **default** culture ([`civ_default_culture`]), not
/// a roster's: its callers here (lake labels, the world name, the re-roll
/// stem) are not handed the roster that settlement naming reads through
/// [`crate::civ_faction_culture`]. A caller that has resolved a culture itself
/// -- continents, through [`crate::civ_continents_with_cultures`] -- uses
/// [`civ_settle_name_bounded_in`] instead.
///
/// Falls back to the last candidate after [`NAME_MAX_TRIES`], and if even that
/// collides it appends a numeric discriminator rather than returning a
/// duplicate -- a caller asking for uniqueness gets it or gets told, never a
/// silent repeat.
pub fn civ_settle_name_bounded(
    rng: &mut cartalith_rng::Mulberry32,
    faction: i32,
    seen: &mut BTreeSet<String>,
) -> String {
    civ_settle_name_bounded_in(rng, civ_default_culture(faction), seen)
}

/// [`civ_settle_name_bounded`] in a culture the caller has already resolved
/// (for a roster-edited faction, [`crate::civ_faction_culture`]'s answer).
/// Same RNG draws, length bound and uniqueness rule.
pub fn civ_settle_name_bounded_in(
    rng: &mut cartalith_rng::Mulberry32,
    cul: &Culture,
    seen: &mut BTreeSet<String>,
) -> String {
    let limit = culture_name_len_limit(cul);
    let mut last = String::new();
    for _ in 0..NAME_MAX_TRIES {
        let cand = civ_settle_name(rng, cul);
        if cand.chars().count() <= limit && !seen.contains(&cand) {
            seen.insert(cand.clone());
            return cand;
        }
        last = cand;
    }
    if seen.contains(&last) {
        for n in 2usize.. {
            let alt = format!("{last} {n}");
            if !seen.contains(&alt) {
                seen.insert(alt.clone());
                return alt;
            }
        }
    }
    seen.insert(last.clone());
    last
}

/// What a stem is being named, for [`decorate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureKind {
    /// A landmass. The case that prompted this: a continent called
    /// "Sevjuniana" reads as a settlement.
    Continent,
    /// An administrative division. The port's one pre-existing template.
    Province,
    /// A named stretch of water.
    Bay,
    /// A range of high ground.
    MountainRange,
    /// An inland body of standing water. Separate from [`FeatureKind::Bay`],
    /// whose forms ("Gulf of", "Sound") are all coastal and read wrong on a
    /// lake. The first producer of either is
    /// [`crate::labels::lake_features`], the Water label class's own source.
    Lake,
}

/// Turn a bare stem into a name that reads as its own kind of thing.
///
/// Weighted, so a map does not read as a template: most continents take a
/// possessive or bare form and a minority take the grander ones. The weights
/// are this port's own -- Nortantis's exact percentages are tuned to its own
/// feature mix and are not a parity target, since none of this exists in the
/// reference at all.
///
/// Consumes exactly **one** RNG value, whatever the branch, so a caller can
/// reason about its stream. That is deliberate: the branch is chosen from a
/// single draw rather than one draw per test.
pub fn decorate(stem: &str, kind: FeatureKind, rng: &mut cartalith_rng::Mulberry32) -> String {
    let r = rng.next_f64();
    match kind {
        FeatureKind::Continent => match r {
            x if x < 0.18 => format!("The {stem} Reach"),
            x if x < 0.32 => format!("Greater {stem}"),
            x if x < 0.42 => format!("The {stem} Expanse"),
            _ => stem.to_string(),
        },
        // The port's existing form, kept as the dominant one so provinces do
        // not all change name the day this lands.
        FeatureKind::Province => match r {
            x if x < 0.70 => format!("{stem} Province"),
            x if x < 0.85 => format!("The {stem} March"),
            _ => format!("{stem} County"),
        },
        FeatureKind::Bay => match r {
            x if x < 0.50 => format!("{stem} Bay"),
            x if x < 0.75 => format!("Gulf of {stem}"),
            _ => format!("{stem} Sound"),
        },
        FeatureKind::MountainRange => match r {
            x if x < 0.55 => format!("The {stem} Range"),
            x if x < 0.80 => format!("The {stem} Mountains"),
            _ => format!("{stem} Heights"),
        },
        // "Lake X" dominates for the same reason `Province` keeps its existing
        // form dominant: it is the form a reader expects, and a map where every
        // lake takes a rarer construction reads as a template.
        FeatureKind::Lake => match r {
            x if x < 0.62 => format!("Lake {stem}"),
            x if x < 0.85 => format!("{stem} Mere"),
            _ => format!("{stem} Water"),
        },
    }
}

/// A generated world's own display name -- `OUTSTANDING_WORK.md`'s "File >
/// Recent worlds leaves show a filename where the canvas shows the world"
/// row, name half. Carries **no parity contract**: like [`FeatureKind`]
/// above, this concept does not exist in the reference at all, so it is free
/// to draw a fresh RNG stream rather than reuse [`crate::civ_name_rng`] or
/// [`crate::civ_continent_name_rng`] -- both of which are deliberately
/// FIXED-seed (see their own doc comments: a genuine reference quirk, ported
/// exactly), so every world would otherwise share one continent-1 name and
/// one settlement-1 name. A world name that did not vary with the world
/// would defeat the point of having one.
///
/// Seeded from the world's own generation seed with a distinguishing
/// constant (the same shape [`crate::civ_continent_name_rng`] uses to stay
/// off [`crate::civ_name_rng`]'s stream, applied to a value that actually
/// varies here), so the same seed always names the same world -- consistent
/// with every other seed-derived field in this port -- while two different
/// seeds essentially never collide.
///
/// Reuses [`civ_settle_name_bounded`] for the stem (the same culture/syllable
/// pools and length discipline a continent or a settlement gets, so a world
/// name reads as one more thing this generator names, not a second
/// vocabulary) and [`decorate`] with [`FeatureKind::Continent`] for the
/// epithet -- a world is, at this scale, the grandest kind of landmass this
/// module already knows how to name, and `Continent`'s own weighted forms
/// ("The X Reach", "Greater X", "The X Expanse", bare stem) are exactly the
/// register a world name wants.
pub fn world_name(seed: u32) -> String {
    let raw = seed.wrapping_mul(0x9E37_79B1).wrapping_add(0x517C_C1B7);
    let mut rng = cartalith_rng::Mulberry32::new(if raw == 0 { 1 } else { raw });
    // No faction exists at world-naming time, so the culture is one more
    // draw from this same fresh stream rather than a fixed choice -- a world
    // reads as one culture's grandest place, and which one varies by seed
    // exactly as everything else about the world does.
    let faction = (rng.next_f64() * crate::CIV_CULTURES.len() as f64) as i32;
    let mut seen = BTreeSet::new();
    let stem = civ_settle_name_bounded(&mut rng, faction, &mut seen);
    decorate(&stem, FeatureKind::Continent, &mut rng)
}

/// The longest world name [`clean_world_name`] takes, in characters. A judgement: about three times the
/// longest shape the generator makes ("The Vharen Reach"), and short enough for the menu bar's one-line
/// readout and an export's title.
pub const WORLD_NAME_MAX_CHARS: usize = 48;

/// A world name the user typed (owner, 2026-12-27: the world can be renamed), as it is stored: every line
/// break (tab, newline, U+0085, U+2028, U+2029 among them: a name is one line) turned into a space, every
/// other character that no text file may hold removed ([`unprintable`]), then surrounding space trimmed. `Err` is the sentence the shell shows. It must
/// never turn an unusable text into a name: one with nothing visible in it is refused, and a long one is
/// refused rather than cut. Invisible characters inside a visible name stay: emoji and several scripts are
/// built with zero-width joiners.
pub fn clean_world_name(raw: &str) -> Result<String, String> {
    let kept: String = raw
        .chars()
        .map(|c| if matches!(c, '\t'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}') { ' ' } else { c })
        .filter(|&c| !unprintable(c))
        .collect();
    let name = kept.trim();
    if name.chars().all(draws_nothing) {
        return Err("A world name needs at least one letter or symbol.".to_string());
    }
    if name.chars().count() > WORLD_NAME_MAX_CHARS {
        return Err(format!("A world name can be at most {WORLD_NAME_MAX_CHARS} characters."));
    }
    Ok(name.to_string())
}

/// Whether `c` is none of the characters a YAML file may hold (YAML 1.2.2, production 1, `c-printable`): the
/// control characters, U+FFFE and U+FFFF. One of them in a name makes the exported timeline's front matter
/// unreadable. Tab, line feed, carriage return and U+0085, which YAML allows, count as control characters
/// here: a name never holds one.
pub(crate) fn unprintable(c: char) -> bool {
    c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}')
}

/// Whether `c` draws nothing on its own: space, or one of Unicode's invisible format characters, joiners,
/// direction marks, variation selectors, tags and blank fillers (the `Default_Ignorable_Code_Point` ranges a
/// keyboard or a paste can produce, and U+2800, the blank braille cell). For [`clean_world_name`]'s "is there
/// anything to see"; it must never be used to strip characters out of a name.
fn draws_nothing(c: char) -> bool {
    c.is_whitespace()
        || matches!(c,
            '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}' | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fff8}' | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}')
}

/// [`world_name`] in a user name style (Ruling FZ): the same seed derivation and one fresh stream, the stem and
/// template from the style's `[World]` section. The culture draw is skipped (a style *is* the culture), so the
/// stream is not shared with the built-in path and does not need to be: a style is off unless chosen.
pub fn world_name_styled(seed: u32, style: &crate::name_style::NameStyle) -> String {
    let raw = seed.wrapping_mul(0x9E37_79B1).wrapping_add(0x517C_C1B7);
    let mut rng = cartalith_rng::Mulberry32::new(if raw == 0 { 1 } else { raw });
    style.feature_name(&mut rng, "World", &mut BTreeSet::new())
}

/// Unit tests for the length-rejection rule, the bounded/unique naming
/// wrappers, the feature-name templates, and `world_name`.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: what a typed world name is stored as. Space around it, control characters, U+FFFE and U+FFFF go; nothing
    /// left is refused; the limit counts characters, not bytes, and refuses rather than cuts; the status
    /// line's own separator is an ordinary part of a name. MUTATION: no trim; `len()` for the count; cutting
    /// instead of refusing.
    #[test]
    fn a_typed_world_name_is_cleaned_or_refused() {
        assert_eq!(clean_world_name("  Eldra\t\n ").unwrap(), "Eldra");
        for never in ['\u{7}', '\u{7f}', '\u{9f}', '\u{fffe}', '\u{ffff}'] {
            assert_eq!(clean_world_name(&format!("El{never}dra{never}")).unwrap(), "Eldra", "{never:?}");
        }
        // The last characters YAML allows on either side of the two, and the first beyond.
        assert_eq!(clean_world_name("a\u{d7ff}\u{e000}\u{fffd}\u{10000}").unwrap(), "a\u{d7ff}\u{e000}\u{fffd}\u{10000}");
        // A line break of any kind becomes a space: the name is one line.
        for broken in ["El\ndra", "El\u{85}dra", "El\u{2028}dra", "El\u{2029}dra", "\u{2028}El dra\u{2029}"] {
            assert_eq!(clean_world_name(broken).unwrap(), "El dra", "{broken:?}");
        }
        // Nothing visible is no name; joiners inside an emoji or a script stay as typed.
        for blank in ["\u{fffe}\u{ffff}", "\u{200b}\u{200b}", "\u{200d}", "\u{feff} \u{2060}", "\u{2800}\u{3164}", "\u{202e}\u{fe0f}"] {
            assert!(clean_world_name(blank).unwrap_err().contains("at least one"), "{blank:?}");
        }
        for kept in ["\u{1f468}\u{200d}\u{1f469}", "\u{915}\u{94d}\u{200d}\u{937}", "\u{200f}\u{5e2}\u{5d5}"] {
            assert_eq!(clean_world_name(kept).unwrap(), kept);
        }
        assert_eq!(clean_world_name("North \u{b7} South").unwrap(), "North \u{b7} South");
        for empty in ["", "   ", "\n\t", " \u{1} \u{2003}"] {
            assert!(clean_world_name(empty).unwrap_err().contains("at least one"), "{empty:?}");
        }
        // 48 two-byte characters are 96 bytes and still fit; one more does not.
        assert_eq!(clean_world_name(&"\u{e9}".repeat(48)).unwrap().chars().count(), 48);
        assert_eq!(clean_world_name(&"\u{e9}".repeat(49)).unwrap_err(), "A world name can be at most 48 characters.");
    }
    // Only the tests read the culture table; the module body does not.
    use crate::CIV_CULTURES;

    /// Protects: every real culture's `mean(name) > 0` and its derived
    /// limit stays in a sane 8..40 character band -- a guard against a pool
    /// edit producing a degenerate (empty or absurd) limit.
    #[test]
    fn every_culture_has_a_workable_length_limit() {
        for cul in CIV_CULTURES.iter() {
            let mean = culture_mean_name_len(cul);
            let limit = culture_name_len_limit(cul);
            assert!(mean > 0.0, "{} has an empty pool", cul.key);
            assert!(
                limit >= 8 && limit <= 40,
                "{}'s limit {limit} (mean {mean:.1}) is outside anything sane",
                cul.key
            );
        }
    }

    /// The defect this exists for, pinned against the real fixture values.
    ///
    /// `golden_parity_settlement_naming`'s own module doc says *"faction 1 ->
    /// `CIV_CULTURES[1 % 7]` = imperial"*, and its expectations include
    /// "Hurngarngarnhaskcairn" (21 chars) and "Ghalbahrghaltazdune" (19). The
    /// bound must reject the 21 for the culture that can produce it.
    ///
    /// It deliberately does NOT assert that every culture rejects them.
    /// `maritime`'s syllables are genuinely longer (mean 16.6 against
    /// `common`'s 12.1), so a longer name there is in character -- that the
    /// limit rises with the pool is the self-tuning working, not a hole.
    /// Protects: the golden fixture's 21-char and 19-char over-long names
    /// exceed the imperial/common cultures' own derived limits, the actual
    /// defect this rule exists to catch.
    #[test]
    fn the_golden_fixtures_own_overlong_name_is_rejected() {
        let imperial = civ_default_culture(1);
        assert_eq!(imperial.key, "imperial", "the fixture's own faction-1 culture");
        let limit = culture_name_len_limit(imperial);
        assert!(
            "Hurngarngarnhaskcairn".chars().count() > limit,
            "limit {limit} would accept the 21-character name this rule exists to reject"
        );
        let common = civ_default_culture(0);
        assert_eq!(common.key, "common");
        assert!(
            "Ghalbahrghaltazdune".chars().count() > culture_name_len_limit(common),
            "the 19-character fixture name should be over `common`'s limit too"
        );
    }

    /// Protects: 200 draws from `civ_settle_name_bounded` are all
    /// non-empty and all distinct (`seen` grows to exactly 200), and only a
    /// small minority (< 10%) exceed the culture's length limit -- the rare,
    /// deliberate post-retry fallback, not the common case.
    #[test]
    fn bounded_names_respect_the_limit_and_never_repeat() {
        let mut rng = cartalith_rng::Mulberry32::new(24601);
        let mut seen = BTreeSet::new();
        let limit = culture_name_len_limit(civ_default_culture(1));
        let mut over = 0;
        for _ in 0..200 {
            let n = civ_settle_name_bounded(&mut rng, 1, &mut seen);
            assert!(!n.is_empty(), "an empty name is never acceptable");
            if n.chars().count() > limit {
                over += 1;
            }
        }
        assert_eq!(seen.len(), 200, "200 draws must yield 200 distinct names");
        // The fallback can return an over-long name after 10 tries; that is
        // deliberate. It must be rare, not absent.
        assert!(over < 20, "{over}/200 exceeded the limit -- the retry is not working");
    }

    /// Protects: 500 draws of `civ_settle_name_bounded` for culture 3 from one seeded stream all
    /// land in `seen` as distinct names (`seen.len() == 500`), so the uniqueness fallback holds
    /// under repeated draws.
    #[test]
    fn uniqueness_survives_a_pool_too_small_to_satisfy_it() {
        // Force collisions by asking for far more names than a single culture
        // can plausibly produce, and assert the discriminator path holds
        // rather than silently repeating.
        let mut rng = cartalith_rng::Mulberry32::new(7);
        let mut seen = BTreeSet::new();
        for _ in 0..500 {
            civ_settle_name_bounded(&mut rng, 3, &mut seen);
        }
        assert_eq!(seen.len(), 500, "uniqueness must hold even under pressure");
    }

    /// Protects: `decorate` consumes exactly one RNG value for the kinds Continent, Province, Bay
    /// and MountainRange: after one `decorate` call on a seeded stream (seed 99, stem "Sevjunia"),
    /// the stream's next value equals that of a twin stream that drew once and discarded. One seed
    /// is used, so only the branch that seed takes is exercised per kind; `Lake` is not covered.
    #[test]
    fn decorate_consumes_exactly_one_rng_value_whatever_the_branch() {
        for kind in [
            FeatureKind::Continent,
            FeatureKind::Province,
            FeatureKind::Bay,
            FeatureKind::MountainRange,
        ] {
            let mut a = cartalith_rng::Mulberry32::new(99);
            let mut b = cartalith_rng::Mulberry32::new(99);
            let _ = decorate("Sevjunia", kind, &mut a);
            let _ = b.next_f64();
            assert_eq!(
                a.next_f64(),
                b.next_f64(),
                "{kind:?} did not consume exactly one value"
            );
        }
    }

    /// Protects: every `decorate` output for `Continent` contains the
    /// original stem verbatim, and over 200 draws a genuine mix of
    /// decorated and bare-stem results appears (neither branch is
    /// unreachable or dominant to the point of certainty).
    #[test]
    fn decorate_always_contains_its_stem_and_changes_something() {
        let mut rng = cartalith_rng::Mulberry32::new(5);
        let mut decorated = 0;
        for _ in 0..200 {
            let out = decorate("Sevjunia", FeatureKind::Continent, &mut rng);
            assert!(out.contains("Sevjunia"), "the stem must survive: {out}");
            if out != "Sevjunia" {
                decorated += 1;
            }
        }
        assert!(
            decorated > 40 && decorated < 160,
            "{decorated}/200 decorated -- the weighting is degenerate"
        );
    }

    /// Protects: `"<name> Province"` -- the port's pre-existing template --
    /// is still the dominant outcome for `FeatureKind::Province` (over half
    /// of 300 draws), so provinces did not all change name the day this
    /// module landed.
    #[test]
    fn province_keeps_its_existing_form_as_the_common_case() {
        let mut rng = cartalith_rng::Mulberry32::new(11);
        let mut plain = 0;
        for _ in 0..300 {
            if decorate("Kel", FeatureKind::Province, &mut rng) == "Kel Province" {
                plain += 1;
            }
        }
        assert!(
            plain > 150,
            "only {plain}/300 kept the port's existing '<name> Province' form"
        );
    }

    /// Protects: `world_name` is a pure function of its seed -- calling it
    /// twice with the same seed gives the same name, across several seeds
    /// including the extremes 0 and `u32::MAX`.
    #[test]
    fn world_name_is_deterministic_in_the_seed() {
        for seed in [0u32, 1, 24601, 483_920, u32::MAX] {
            assert_eq!(
                world_name(seed),
                world_name(seed),
                "seed {seed} must name the same world twice"
            );
        }
    }

    /// Protects: 50 consecutive seeds produce more than 40 distinct world
    /// names -- the seed genuinely varies the draw rather than collapsing
    /// onto a handful of outputs.
    #[test]
    fn world_name_varies_with_the_seed() {
        let names: BTreeSet<String> =
            (0u32..50).map(world_name).collect();
        assert!(
            names.len() > 40,
            "only {}/50 distinct names -- the seed is not really varying the draw",
            names.len()
        );
    }

    /// Protects: `world_name` returns a non-empty string for seeds 0, 1, 24601 and `u32::MAX`. Seed
    /// 0 does not reach the `raw == 0` guard (its `raw` is 0x517C_C1B7), so that guard is not
    /// exercised here.
    #[test]
    fn world_name_is_never_empty() {
        for seed in [0u32, 1, 24601, u32::MAX] {
            let name = world_name(seed);
            assert!(!name.is_empty(), "seed {seed} produced an empty world name");
        }
    }

    /// Protects: `world_name` for seeds 0, 1, 24601 and 483920 never equals the first draw of the
    /// fixed-seed settlement name stream or of the fixed-seed continent name stream.
    #[test]
    fn world_name_does_not_share_the_settlement_naming_streams_first_draw() {
        // The whole reason for a fresh, seed-derived stream (this fn's own
        // doc comment): `civ_name_rng()`/`civ_continent_name_rng()` are
        // FIXED-seed, so their first draw is the same string in every world.
        // If a world name ever matched one of those, a world's name would
        // stop varying with its seed exactly the bug this exists to avoid.
        // Protects: no tested seed's `world_name` collides with either
        // fixed-seed stream's first draw.
        let mut seen = BTreeSet::new();
        let fixed_settlement = civ_settle_name_bounded(&mut crate::civ_name_rng(), 0, &mut seen);
        let mut seen2 = BTreeSet::new();
        let fixed_continent =
            civ_settle_name_bounded(&mut crate::civ_continent_name_rng(), 0, &mut seen2);
        for seed in [0u32, 1, 24601, 483_920] {
            let w = world_name(seed);
            assert_ne!(w, fixed_settlement, "seed {seed} drew the fixed settlement stream");
            assert_ne!(w, fixed_continent, "seed {seed} drew the fixed continent stream");
        }
    }
}
