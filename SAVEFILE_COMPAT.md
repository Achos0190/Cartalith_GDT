# The Cartalith project archive — format specification

**Status: normative.** This document defines a file format that two
independent programs implement — the Rust/Godot port in this repository, and
(intended) the `Cartalith Gen1` HTML app. It is written to be implementable
from this text alone, in any language, with no access to either codebase.

It supersedes the earlier version of this file, which was an *observational*
note about what the HTML app's `exportZip()` happened to produce.

- **§1-§3** — what changed, why, and the container.
- **§4** — how a reader tells the two layouts apart. Read this before anything else.
- **§5** — the tree, with the reasoning for every boundary.
- **§6** — conformance: what MUST be written, what MAY be, minimal writer and
  reader. **§6.4a is the damage ladder** — what a missing, mistyped or
  out-of-range value costs, and it is what §7-§13 mean whenever they call
  something damaged.
- **§7-§13** — entry-by-entry specification.
- **§14** — JSON conventions. **Non-optional reading**; §14.2 describes a bug
  that has already cost this project one shipped subsystem.
- **§15** — the legacy flat layout, read-only. §15.5 is what this port
  imports from one (owner Ruling AU).
- **§16** — what is deliberately not stored, and why.
- **§17** — notes specific to this port's own implementation (non-normative).
- **§18** — the compression measurements. Non-normative. §18.1-§18.6 are why
  deflate was the container's codec until 2026-11-22 (Ruling AJ took the shuffle,
  §8.2, and declined quantisation); **§18.7 is the measurement behind format 3**
  (Ruling GX: delta + shuffle + Zstandard for the rasters, §3.3 and §8.5).

The key words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY are used in the
RFC 2119 sense.

---

## 1. Owner decision, 2026-08-25

Two directions, both recorded verbatim because both are load-bearing and
neither is this document's own judgment.

> "The save zip should have all project files and the folder structure should
> be a clean and clear tree without semantic overlap (not atlas and cartography
> and both storing map tiles)"

> "Agreed, importing and reading should work from the old and new format, and
> saving/exporting should strictly be the new format. (document this properly
> as I'd like to upgrade the html version to include some of the new
> functionality."

So:

- **Readers MUST accept both layouts** — the flat legacy layout (§15) that
  every `Cartalith Gen1` export up to v2.10 produces, and the tree (§5).
- **Writers MUST produce only the tree.** No writer emits the flat layout as
  its project format.
- **This document is the specification the HTML app will be upgraded
  against.** That is why it names no Rust type, no function, and no file in
  this repository outside §17.

`DECISIONS.md` §7h records this as an owner decision with the same quotes, so
a later reader can tell a settled decision from a revisitable one.

### 1.1 One interoperability writer survives, and is not this format

A writer MAY additionally offer an **export** in the flat legacy layout, for
the express purpose of handing a file to an unmodified pre-upgrade
`Cartalith Gen1` build. That is an export path, not a save path: it is lossy
by construction (it can carry no part of §9-§13), and it MUST be presented to
the user as an export rather than as saving their project.

### 1.2 What the first independent implementation found, 2026-08-26

The claim at the top of this document — implementable from this text alone —
was tested rather than asserted: a second implementation of the *reader* was
built in the HTML app from this specification, without access to the port's
code. It mostly worked. Every place it could not is a defect in this document,
and each one is fixed in place rather than appended:

| Where | What was wrong |
|---|---|
| §6.4a, §7 | §7's blanket "refuse if any MUST member is missing" and §6.4's much narrower list contradicted each other, with no rule for the gap between them. Now one damage ladder and a per-member table. |
| §8.1, §15.2 | The flat layout's 16-bit height fallback was not documented anywhere. |
| §8.1 | `territory.i32` is wider than the flat layout's own 8-bit store, with no stated obligation either way. |
| §9.1 | `capital` and `suitability` were specified as though every implementation had them. |
| §9.2 | `color` was described as derived from the faction index. It is not, and a reader that regenerated it recoloured the world. |
| §9.4 | Provinces may legitimately be re-derived rather than stored; the spec read as though storing them were required. |
| §10.2 | `<year>` had no grammar, so `+7`, `007` and `7` were all arguably the same entry. |
| §11.3 | A zero-sized region marquee had no defined meaning; two implementations chose differently. |
| §13.3 | **The worst of them.** "The link store, verbatim" was the whole specification of the format's outward-facing half — the half the owner most wants in the HTML app — and the implementer had to read this port's Rust to learn its shape. Now specified field by field. |
| §14.4 | `sea_lane` collides with the flat layout's own `sea-lane` by punctuation alone, in the one application this format was written to be implemented in. |
| §15.1 | This document asserted that a flat archive carries no entities, no history and no annotations. It carries all three, nested inside `params.json`. A reader that believed this sentence silently discarded every settlement, faction, road and label in the file. |

The general lesson, recorded because it will apply again: **the sections that
were thinnest were the ones furthest from this port's own code**. §8 and §14
are exact because they were written while implementing them; §13.3 was a
pointer at a Rust type, and §15's closing sentence was a guess nobody had
checked against the reference. A specification's gaps are where its author
already knew the answer.

---

## 2. Why a tree at all

The flat layout has seven entries at the archive root and no directories. It
was adequate while an archive held nothing but terrain. It cannot hold a
project: settlements, factions, territory, roads, labels, icons, recorded
history, links out to a notes vault and the user's own drawn annotations are
all real content, and dropping them all at the root produces exactly the
collision the owner's own example names — two subsystems each believing they
own "the map tiles", each writing them under a name of its own.

The tree's organising rule, which every boundary in §5 follows, is:

> **Group by what the data *is*, not by which subsystem produced it.**

The test for any new payload is "what kind of thing is this?", never "who made
it?". Producer-based folders are how `atlas/` and `cartography/` both end up
holding tiles.

---

## 3. The container

### 3.0 The file extension — a convention, deliberately not a requirement

**Added 2026-09-07.** This section constrains the container, the entry names,
the compression methods and zip64. **It has never constrained the archive’s own
filename, and it still does not** — the only extensions specified anywhere in
this document are ENTRY extensions (`.f32`, `.u8`, `.i32`, `.bin`, §8).

**The convention this port writes is `.ctl`** (owner decision, 2026-09-07),
and the reason is a real defect rather than branding: a picker filtering on
`.zip` offers every archive on the device, so a user was shown a 2024
`Werk.zip` and then told *"missing zip entry: params.json"* after choosing it.
A distinct extension declines it before the reader has to.

**A conforming reader MUST NOT require it.** The extension carries no meaning
the container does not already carry, every archive written before that date
is `.zip`, and the interoperability writer of §1.1 knows nothing about it.
**Read by content, filter by extension only where a human is choosing a file.**
This port keeps `["ctl", "zip"]` in `OpenProjectDialog.PROJECT_EXTENSIONS` for
exactly that reason.

**No `format_version` bump.** Nothing about the bytes changed, so an archive
written today is byte-identical to one written yesterday under the other name,
and renaming a file moves it between the two conventions with no conversion.


A Cartalith project archive is a **standard PKZIP file**. Nothing about it is
custom.

| Property | Requirement |
|---|---|
| Signatures | Standard: local header `PK\x03\x04`, central directory `PK\x01\x02`, end of central directory `PK\x05\x06` |
| Compression | Method **0 (store)** or method **8 (deflate)** only. Writers SHOULD use deflate. Readers MUST support both. See §3.3. |
| Checksums | Standard CRC-32 per entry |
| Encryption | MUST NOT be used |
| Entry names | UTF-8, forward slashes as separators, no leading `/`, no `.` or `..` segments, no backslashes |
| Directory entries | Writers SHOULD NOT emit explicit directory entries. Readers MUST tolerate them and MUST ignore them. |
| Case | Entry names are **case-sensitive**. Every name in this specification is lowercase except `README.md`. |
| Duplicate names | Writers MUST NOT emit two entries with the same name. If a reader encounters duplicates it MUST use the first and ignore the rest. |
| Zip64 | Writers SHOULD keep an archive below 4 GiB and 65 535 entries so that zip64 is never required. Readers that intend to open large worlds MUST support zip64 — a single 8192×8192 32-bit raster is 256 MiB before compression, and six of them plus recorded history can cross the limit. |

Both `store` and `deflate` are what a browser can produce: the reference's own
`zipStore()` writes raw deflate through `CompressionStream('deflate-raw')`, and
every mainstream JavaScript zip library reads and writes both. Nothing in this
format needs anything else.

### 3.1 Entry order

Entry order is **not significant**. Readers MUST NOT depend on it; they MUST
locate entries by name.

Writers SHOULD write `project.json` first, so that a partially transferred
archive is diagnosable, and SHOULD otherwise write in the order §5 lists.

### 3.2 Writing MUST be atomic from the user's point of view

A writer MUST NOT leave a previously good archive replaced by a partial one.
Build the archive fully (in memory, or in a temporary file beside the target)
and move it into place only once it is complete. A save that fails must leave
the previous save intact. This is the one behaviour a save command cannot get
wrong.

### 3.3 Compression methods, and the one a reader cannot decode

**Format 3 (Ruling GX, 2026-11-22) changes this rule, and only for rasters.** A
writer MUST use method 0 (store), method 8 (deflate) and, **for raster entries
only** (everything under `rasters/` and `history/territory/`), method 93
(Zstandard, APPNOTE 6.3.8). Every other entry (`project.json`, `params.json`,
every JSON document, `README.md`, the art PNGs) stays method 8 or 0, so a plain
zip tool can still list the archive and a person can read `project.json` out of
it. No other method (12 bzip2, 14 LZMA, 95 XZ) may appear. The rule below is
what format 1 and 2 said, and it is still how a format-1 or format-2 archive
reads:

> A writer MUST use only method 0 (store) and method 8 (deflate). No other
> method may appear in a conforming archive — in particular not method 93
> (Zstandard), nor 12 (bzip2), 14 (LZMA) or 95 (XZ). All four are legal PKZIP;
> none of them is decodable in a browser without shipping a decoder alongside
> the page. §18 records what was measured before this rule was written, and why
> the obvious workaround — deflate for the small documents, something denser
> for the big rasters — does not work.

**The price of format 3 is accepted and is not a defect** (owner, Ruling GX): the
HTML app's `unzipAny` and JSZip reject an archive holding any method-93 entry
(§18.3), so **the HTML app cannot open a format-3 save.** It still opens
formats 1 and 2, and this port still reads them. A format-3 archive is a valid zip
container, and a reader that implements method 93 (zstd is in every language's
standard tooling) reads it.

**A reader MUST support method 0 and method 8, and method 93 to read a format-3
archive.** A reader that supports only 0 and 8 reads formats 1 and 2 and, on a
format-3 archive, meets §6.4's "recognised entry it cannot decode" for every
raster: `rasters/heightmap.delta-shuffled.f32` is then unreadable-not-absent and
the archive is refused, naming the entry and method 93.

**An entry whose compression method the reader cannot decode is intact and
unreadable, which is not the same thing as absent. A reader MUST NOT conflate
the two.** Having distinguished them, §6.4 decides the rest: refuse the
archive when the entry is `project.json` or `rasters/heightmap.f32`, and
otherwise skip it and report it, naming both the entry and the method number
so the user can be told what is actually wrong.

A reader whose zip library refuses the whole archive the moment it meets an
unknown method is **also conforming** — both known JavaScript readers do
exactly that (§18), and the archive was invalid anyway. What is not conforming
is reporting the entry as one that was never written: §6.2's obligation turns
on exactly that distinction, because an entry reported as absent is an entry
the next save drops without telling anyone.

---

### 3.4 Damaged containers and odd member names: what this port's reader does

**Added 2026-12-22 (`zip` 8.6.0 to 9.9.0, refactor step FX-09a). The format did not change, and neither did a byte this
port writes**, except for the members in the last row. This records one implementation, not a rule for others. Measured
by reading the same archives with both versions
(`cartalith-native/docs/evidence/refactor-r1.5-fx09-verify-2026-12-22/README.md`): 55 real archives, none of them an owner
save, read the same.

| Shape in the file | Before (8.6.0) | Now (9.9.0) | Who can have such a file |
|---|---|---|---|
| A member longer than the size it declares, or declared 0 | read | heightmap or manifest: the save is refused; any other member: skipped with a warning (§6.4) | only a damaged file, or a writer that never fills in the size. This port and the HTML app both do |
| End record with a non-zero disk number, or with unequal member counts | opened | refused ("Multi-disk ZIP files are not supported") | only a damaged file |
| A ZIP64 field with values the header does not mark | opened | refused | only a damaged ZIP64 archive. A sound one still reads, 6 GiB measured |
| A malformed timestamp, NTFS or Unicode-path extra field | refused | opened, under the plain header's name; the path checks still run | a few foreign tools |
| A member name that is not UTF-8, or is UTF-8 without its flag | the member was **dropped without a word** | read as UTF-8, else as CP437, carried under §6.3, and written back as UTF-8 | a save unpacked and zipped again by Windows with a non-ASCII file added |

- One undecodable name cannot refuse a save: every byte has a CP437 character.
- A carried member whose name is longer than about 65 400 bytes opens, but the next save fails. Windows names stop far
  below that.
- Unchanged: a wrong CRC, a truncated directory, encryption, `..`, absolute paths and backslashes are treated as before;
  duplicate names still give the first.
- An archive written now opens in a build with 8.6.0.

## 4. Telling the two layouts apart

**The test is the presence of the entry `project.json` at the archive root.**

| `project.json` present | Layout |
|---|---|
| yes | The tree (§5). Read `project.json` first; it names the format version. |
| no | The flat legacy layout (§15). |

That is the whole test. It is one name lookup in the central directory, it
requires no heuristics over entry names, and it cannot be confused by an
archive that contains extra files. A reader MUST use this test and MUST NOT
guess from the presence or absence of any other entry.

`project.json` carries the version:

```json
{ "format": "cartalith-project", "format_version": 3 }
```

- A reader MUST check `format`. If it is present and is not the string
  `"cartalith-project"`, the archive is not a Cartalith project and the reader
  MUST refuse it rather than guess.
- A reader MUST check `format_version`. It is an integer.
  - Equal to a version the reader knows: read normally.
  - **Greater** than any version the reader knows: the reader SHOULD still read
    it, applying §14.3's unknown-member rule, and SHOULD warn the user that the
    archive was written by a newer program and that parts of it were not
    understood. It MUST NOT silently discard the file.
  - Less than the reader's own version: read according to that older version's
    rules. Versions 1, 2 and 3 are defined; nothing is older than 1.
- A writer MUST write both members.

**Version 3 is the version this document defines (Ruling GX and Ruling GW,
2026-11-22), and it is version 2 plus two things: Zstandard for the raster entries
with a row delta ahead of the byte-plane shuffle (§3.3, §8.5), and the used asset
library art embedded under `library/art/` (§16.5).** A format-3 writer is what this
port writes, every save from 2026-11-22. A format-3 reader reads formats 1 and 2
exactly as before, because the decode of a raster is decided by its **entry name**
and nothing else (§8.5). The next paragraphs are what separated 2 from 1, and are
still true of it.

**Version 2 was the version this document defined until then, and §8.2 is the whole of
what separated it from version 1.** Version 1 said `1` from 2026-08-25 to
2026-09-23; version 2 (owner Ruling AJ, 2026-09-23) adds the byte-plane
shuffle, which stores a 4-byte raster's bytes reordered under a **different
entry name**. Every other rule in this document is the same for both, and a
version-2 reader reads a version-1 archive exactly as it always did — §8.2 says
why that is guaranteed by the entry names rather than hoped for from this
member.

**A version-1 reader does not reach the "greater" rule above with a shuffled
archive, and that is deliberate.** It looks for `rasters/heightmap.f32`, does
not find it, and refuses the archive under §6.4. That refusal is the fail-loud
marker: the alternative — a reader that warned "newer version" and then put a
typed-array view over shuffled bytes — would draw plausible-looking noise,
which is the one failure this format is built to avoid (§18.4).

---

## 5. The tree

Reserved entries are named here so that a second implementation does not
invent a competing location for them. A reserved entry is **not written by any
current implementation**; §16 says why for each.

```
project.json                  MUST   manifest, version marker, world identity
params.json                   SHOULD  the generation parameters
README.md                     MAY     plain-text description of the archive
preview.png                   MAY     a small thumbnail of the map
appearance.json               MAY     presentation settings
vault.json                    MAY     links out to an external Markdown vault
assistant/conversation.json    MAY     the assistant's saved conversation (preference-gated; below)

rasters/                              one value per grid cell — see §8
                                      (a 4-byte raster may instead be stored
                                      as <name>.shuffled.f32 / .shuffled.i32
                                      — §8.2; the slot is the same slot)
  heightmap.f32               MUST
  temperature.f32             SHOULD
  rainfall.f32                SHOULD
  volcanic_field.f32          MAY
  impact_field.f32            MAY
  strahler_order.u8           MAY
  territory.i32               MAY
  provinces.i32               MAY
  water_bodies.u8             MAY
  agrarian_density.f32        MAY
  biome.u8                    reserved
  lithology.u8                reserved
  koppen.u8                   reserved
  wildlife.u8                 reserved
  flow_discharge.f32          MAY     ┐
  plate_id.i32                MAY     │
  boundary_mask.u8            MAY     │
  boundary_type.u8            MAY     │
  stress_field.f32            MAY     │
  shear_field.f32             MAY     │ the world substrate — §8.3.
  age_field.f32               MAY     │ Written as a set, under
  resistance_field.f32        MAY     │ project.json's `substrate`
  crust_field.f32             MAY     │ member (§7), since 2026-09-24
  channel_receiver.i32        MAY     │
  channel_mask.u8             MAY     │
  river_intensity.f32         MAY     │
  river_mask.u8               MAY     │
  river_floor.f32             MAY     ┘
  forced_lakes.u8             MAY       Ruling BO, since 2026-09-28

entities/                             discrete, id-bearing things — see §9
  settlements.json            MAY
  factions.json               MAY
  ways.json                   MAY
  provinces.json              MAY
  continents.json             MAY
  journeys.json               MAY
  landmarks.json              MAY
  conflicts.json              MAY
  religions.json              MAY       FH-R1, since 2026-10-05 (§9.9)
  belief.json                 MAY       Ruling EA item 1, since 2026-12-07 (§9.11)
  town_layouts.json           MAY       Rulings GZ, HA, since 2026-11-22 (§9.10)

history/                              recorded past states — see §10
  timeline.json               MAY
  territory/<year>.i32        MAY

annotations/                          marks on the sheet — see §11
  labels.json                 MAY
  icons.json                  MAY
  pois.json                   MAY       CL-11, since 2026-11-14 (§11.2a)
  regions.json                MAY
  measurements.json           MAY

library/                              setting-level definitions — see §12
  assets.json                 MAY
  travel.json                 MAY
  settlement_types.json       MAY

drafts/                               uncommitted edits — see §12
  paint.json                  MAY
  sculpt.json                 MAY

cartography/                          derived pixels, cached — see §16.1
  tiles/index.json            MAY     what the tiles were made from
  tiles/<z>/<col>/<row>.u8    MAY     one deep-zoom tile, one byte per pixel
```

**Five of these rows read `reserved` until 2026-09-03 and were wrong.**
`entities/journeys.json`, `library/assets.json`, `library/travel.json`,
`drafts/paint.json` and `drafts/sculpt.json` have all been written since
2026-08-31 and all restore. `entities/landmarks.json` was missing from this
table entirely while being a registered slot with a live writer. A table that
calls a written slot reserved is not a harmless lag: `reserved` invites the
second implementation to claim the name for something else, which is the exact
collision §5 exists to prevent.

**`library/settlement_types.json` was missing from this table until
2026-09-24** while being a registered slot (`cartalith-io`'s `DOCUMENT_SLOTS`)
with a live writer: the shell's `SettlementTypeStore`, written and restored by
`app.gd` since 2026-09-21. It is caller-owned in this port; §12 carries its
shape.

**`cartography/` is `MAY`, and since `8cade54` (2026-09-22) a shipping code
path writes it — but nothing reads it back.** This paragraph said no shipping
path reached it until 2026-09-24. The *Save project as…* dialog's LOD-tiles
checkbox sets `app.gd`'s `_include_lod_tiles_pref`, and all three save paths —
Save as, plain Save, and the save offered before a destructive action — pass
it to `project_save_with_documents`'s `include_lod_tiles`, which fills
`write_project`'s `lod_tiles`. Off by default (ruling 28), so an archive
carries `cartography/` entries only when the user ticked it. `cartalith-io`'s
reader parses the pyramid back into `ProjectData::lod_tiles`, but
`project_open` does not consume it — only tests do — so today the stored
pyramid is written and never used on load. It is listed here rather than as
`reserved` because the name is claimed, the shape is normative, and a second
implementation writing it would be conforming.

### 5.1 Why each boundary falls where it does

Each rule is a *test* a second implementer can apply to a payload this
document does not yet mention.

**`rasters/` — "does it have one value per grid cell?"**
Everything with one value per cell of the `GW × GH` grid lives here, whatever
computed it. Elevation, climate, hydrology, biome, territory and the water-body
classification are all the same *kind* of thing — a grid — and a reader that
wants "every raster" must be able to enumerate one directory.

The folder is deliberately **flat**. Nesting rasters by producing subsystem
(`rasters/climate/`, `rasters/civ/`) reintroduces exactly the overlap the
owner objected to: `water_bodies` is derived by the hydrology pass and consumed
by the civilisation pass, `territory` is civ output that the renderer treats as
cartography, and any producer-based split forces an arbitrary answer. Fifteen
files in one flat directory is clear. Fifteen files across four directories,
half of which could defensibly hold any given one, is not.

The file extension names the **element type**, not a format: `.f32`, `.u8`,
`.i32`. This is the one place the format uses an extension to carry meaning,
and it does so because a reader must know the element width before it can read
a single byte.

**`entities/` — "can something else point at it by id?"**
A settlement, a faction, a province, a continent, a road, a journey. Each has a
stable id; a note in the vault, a journey's route or a province's capital
reference can name one. If a payload is referenceable, it is an entity.

**`history/` — "is this a past state rather than the present one?"**
A recorded year holds its own settlements, roads and territory. Those are the
same *shapes* as `entities/` and `rasters/` hold, and putting them in the same
places would mean two settlements with the same id in one archive meaning
different things at different times. Separating present from past is what makes
`entities/settlements.json` unambiguously "the settlements that exist now".

**`annotations/` — "does anything downstream read it?"**
A label, an icon, a selected region. Deleting every one of them changes nothing
any other subsystem computes; they exist for the reader of the map. If a
payload has no model semantics, it is an annotation, not an entity.

**`library/` — "does it survive regenerating the world?"**
An asset library and a travel library describe the *setting* — what a cart is,
what a mountain icon looks like — not this particular world. They outlive any
one generation. Nothing else in the archive does.

**`drafts/` — "is it uncommitted?"**
In-progress, revertible edit state. Separated from everything else because a
reader that does not implement editing can skip the entire directory and lose
nothing.

**Root-level single files.** `appearance.json` and `vault.json` are single
documents with no family, and a directory holding one file is noise. If either
grows a second sibling it becomes a directory, and that will be a
`format_version` change.

**`cartography/` — "is it a picture the archive can throw away and redraw?"**

**This paragraph read "There is no `atlas/`, no `cartography/`, and no
`tiles/`" until owner ruling 28 (2026-09-06), and that is no longer true.**
The owner's original example of the failure — *"not atlas and cartography and
both storing map tiles"* — was resolved by deleting the concept from the
archive; the ruling put one shape of it back, optionally. What survives
unchanged is the half the owner's instruction was actually about: **there is
still exactly one home.** There is no `atlas/`, and `cartography/` holds
derived pixels and nothing else — no geometry, no settings, nothing a user
typed. A payload belongs here only if deleting the whole directory costs the
project nothing but time.

That test is what keeps this from becoming the second tile folder. `rasters/`
holds one value per grid cell and is the world; `cartography/` holds a
rendering of `rasters/` at a zoom level and is a cache. See §16.1 for the
optionality, the size, and the staleness rule.

---

## 6. Conformance

### 6.1 A minimal conforming writer

Write a zip containing exactly two entries:

1. `project.json` with `format`, `format_version` and a `world` object giving
   `grid_width`, `grid_height`, `wrap_x`, `map_width_km`, `sea_level` and
   `seed` (§7).
2. `rasters/heightmap.f32` — `grid_width × grid_height` little-endian 32-bit
   floats, row-major (§8).

That archive is valid, at `format_version` `1`, `2` or `3` — the shuffle of §8.2
and the delta and Zstandard of §8.5 are what a writer SHOULD do, not what it
must, so a minimal writer can still skip them (a plain dump under the §8.1 name,
deflate, reads in every version). Every other entry is optional enrichment. A writer that
also emits `rasters/temperature.f32` and `rasters/rainfall.f32` produces
something a renderer can colour without inventing a climate, which is why those
two are SHOULD rather than MAY.

### 6.2 A minimal conforming reader, without data loss

"Without data loss" means: **anything the reader does not understand survives a
load-and-save cycle unchanged.** That is the property that lets two
implementations evolve independently, and it is the reason for §14.3.

A reader that intends to write the archive back MUST therefore either

- retain the raw bytes of every entry it did not consume and re-emit them
  unchanged, **or**
- refuse to overwrite an archive it did not fully understand, and require the
  user to save to a new file.

A read-only reader (a viewer, an importer) has no such obligation and MAY
simply ignore what it does not know.

### 6.3 The unknown-entry rule

**A reader MUST ignore entries it does not recognise. It MUST NOT treat an
unrecognised entry as corruption and MUST NOT fail the archive because of
one.**

This rule predates the tree — the flat layout already required it, because a
real HTML-app export always carried more than any one reader wanted — and it is
what makes a two-implementation format survivable. It is the mechanism by which
either implementation can add a payload without breaking the other, and by
which the reserved slots in §5 can be filled later by whichever implementation
gets there first.

The same rule applies **inside** JSON documents, at every level: see §14.3.

### 6.4 A recognised entry that is damaged

Distinct from an unrecognised entry, and handled differently:

- If `project.json` is missing, the archive is the flat layout (§4).
- If `project.json` is present but unparseable, or `format` is wrong, the
  reader MUST refuse the archive.
- If `rasters/heightmap.f32` is missing — **under both of its names**, §8.2 —
  or its length is not `grid_width × grid_height × 4`, the reader MUST refuse
  the archive.
- For **every other** entry: a reader MUST NOT fail the archive. It MUST skip
  the damaged entry, continue, and report what it skipped. A corrupt
  `annotations/labels.json` must not cost the user their world.

Only the four bullets above, and a height map without one finite cell (§6.4b),
can refuse an archive. Nothing in §7-§13 adds another: those sections say what a *value* means, and a value that is missing,
mistyped or out of range is resolved by §6.4a rather than by discarding the
project.

### 6.4a The damage ladder — decided 2026-08-26

**The problem this decides.** The first independent implementation of this
format read §7's closing sentence ("a reader MUST refuse the archive if any
MUST member is missing or is not of the stated type") as the general rule and
§6.4 as a special case of it. Read that way, a writer that forgets one boolean
in `project.json` produces an archive no conforming reader will open, and a
single out-of-range integer somewhere in `entities/settlements.json` has no
stated cost at all. Both readings were available in the text, which means the
text was wrong rather than the reader.

**The decision: damage is contained at the smallest enclosing scope that still
has a defined meaning, and it climbs only when there is none.** Four rungs,
innermost first:

1. **A value.** A member that is absent, of the wrong type, or outside
   §14.1's range is *damaged*. If this section or §7-§13 states a
   substitution for it, the reader MUST apply that substitution and report it.
   §9.1's "clamp an out-of-range faction to `0`" and §9.1's "an unrecognised
   `kind` MUST be read as `town`" are two of these.
2. **An array element.** A damaged value with no stated substitution costs its
   *element*, and nothing more: the reader MUST skip that element, keep the
   rest of the array, and report the skip (§14.3). One settlement with a
   corrupt `id` costs one settlement.
3. **A document.** A damaged value with no stated substitution at the *top
   level* of a document — not inside one of its arrays — costs that document:
   the reader MUST skip the whole entry as §6.4's fourth bullet describes, and
   report it. A `history/timeline.json` whose `years` member is a string
   carries no recoverable snapshots.
4. **The archive.** Only §6.4's own four bullets reach this rung.

**Why containment rather than strictness.** A save file is the user's work.
Refusing to open one is the most expensive thing a reader can do, and it is
only justified where continuing would mean *inventing* the world rather than
reporting a gap — which is exactly what `project.json` and the heightmap are,
and exactly what a label, a road or a faction colour is not. The reciprocal
obligation is that every substitution above is **reported**, never silent: a
reader that repairs quietly trains the user to trust a file that has already
lost something.

`project.json` is governed by §7's own table, which now states the outcome for
each member individually rather than by a blanket rule.

### 6.4b Damaged cells in a whole raster (NQ-5, 2026-12-22)

A raster of the right length can still hold cells that are not finite numbers (NaN or an infinity). A checksum does not catch that: a program wrote
them. On **opening** a project this implementation (`cartalith_io::read_project_repaired`):

- fills such cells of `heightmap`, `temperature` and `rainfall` from the cells around them, ring by ring from the rim inwards, joining the left and
  right edges on a world map only, and tells the user how many. The file is unchanged until the user saves;
- **refuses** the archive when no cell of `heightmap` is finite. A temperature or rainfall map with no finite cell is left as it is and named;
- drops the stored map tiles when it filled anything, because they were drawn from the damaged map;
- names every other `f32` raster that holds such cells and leaves it alone, the geology rasters apart: those follow §8.4, and `rock_contact`
  is NaN by design where there is no second layer.

A finite but absurd height is not detected, because the format states no range. A flat archive (§15) whose `GW` x `GH` disagrees with its height map
is refused.

### 6.5 Documents an implementation does not model

§5's slot list is longer than any one implementation's set of internal types,
and permanently so: `library/` and `drafts/` hold payloads whose owner is the
*application* rather than the map engine (§12), and `entities/journeys.json`
was specified (§9.6) before anything could write it. An implementation
therefore partitions §9-§13's documents in two, and the partition is a property
of that implementation rather than of the format:

- **Modelled** documents are ones it parses into its own types, keeps as those
  types, and writes back out of them. `entities/settlements.json` is modelled
  by anything that draws settlements.
- **Carried** documents are ones it stores and returns without understanding.

Both halves are ordinary documents in the file. Nothing in §5 or §9-§13 marks
which is which, and a second implementation MUST NOT infer one from the other's
choice: a slot one implementation models is a slot another carries.

**A carried document MUST be exposed as JSON text, and MUST NOT be exposed as
the implementation's decoded value.** This is the only rule in this section and
it is not a matter of taste. JSON has one number type (§14.1) and in JavaScript
and GDScript it is a double, so decoding a document and re-encoding it rewrites
every integer in it — and every integer in a document the implementation does
not model is one it cannot repair, because it does not know which members were
integers. Carrying the text carries the whole document, including the parts the
format has not specified yet.

The text a reader returns MUST be the document as stored, byte for byte, except
that a leading byte-order mark MUST be removed (§14). In particular the reader
MUST NOT re-order object members, MUST NOT change whitespace, and MUST NOT
apply §14.2's coercion to it — §14.2 governs values a reader *interprets*, and
a carried document is by definition one it does not.

Symmetrically, a writer accepting a carried document MUST accept it as text and
MUST write those bytes unchanged. A writer that cannot write a document
unchanged — because it is not valid JSON, or carries a byte-order mark — MUST
refuse it rather than repair it: an edit the caller did not ask for breaks the
same promise as a decode.

Two obligations follow, and are the reason this section is under Conformance:

- An implementation SHOULD refuse to *return* a modelled document through the
  carried-document channel. Returning one invites the host application to edit
  and re-supply it, after which the archive has two sources of truth for the
  same concept and no rule about which wins. The engine's own accessors are the
  single source; the channel is for everything else.
- A reader that returns carried documents SHOULD also report **which** carried
  documents the archive contained, so that a host application enumerates them
  rather than guessing slot names. The set of slots returned is itself an
  adequate report; a separate list is not required and is a second copy of the
  same fact.

This section is what makes §6.2's "without data loss" reachable for documents.
It does not reach *entries*: an entry the reader does not recognise at all is
still governed by §6.3, and retaining those bytes is a separate obligation.

---

## 7. `project.json`

Required. UTF-8 JSON. The manifest, the version marker, and the identity of
the grid every raster is measured against.

```json
{
  "format": "cartalith-project",
  "format_version": 3,
  "generator": "cartalith-native 0.1.0",
  "created": "2026-08-25T14:03:11Z",
  "world": {
    "grid_width": 512,
    "grid_height": 512,
    "wrap_x": false,
    "map_width_km": 800.0,
    "sea_level": 0.42,
    "seed": 24601,
    "origin": "gen"
  }
}
```

| Member | Type | Required | Meaning |
|---|---|---|---|
| `format` | string | MUST | Always `"cartalith-project"`. §4. |
| `format_version` | integer | MUST | `3` (`2` from 2026-09-23 to 2026-11-21, `1` before). §4. |
| `generator` | string | SHOULD | Free-form name and version of the writing program. Provenance only; no reader may branch on it. |
| `created` | string | MAY | RFC 3339 UTC timestamp. Provenance only. |
| `world.grid_width` | integer ≥ 1 | MUST | `GW`. Cells across. |
| `world.grid_height` | integer ≥ 1 | MUST | `GH`. Cells down. |
| `world.wrap_x` | boolean | MUST | Whether the grid wraps in longitude — a whole planet rather than a region. Corresponds to the HTML app's `state.world`. Renamed here because a member called `world` inside an object called `world` is not a name. |
| `world.map_width_km` | number > 0 | MUST | Real-world width of the map. **Height is derived, not stored**: cells are square in kilometres, so height is `map_width_km × grid_height / grid_width`. A stored height that disagreed would contradict every distance, gradient and route length in the archive. |
| `world.sea_level` | number in `[0,1]` | MUST | The **effective** threshold against the heightmap's own `[0,1]` range. A cell is land where `heightmap[i] >= sea_level`. If the generator re-anchored sea level from a world-structure archetype, this is the re-anchored value, not the user's input — the user's input belongs in `params.json`. |
| `world.seed` | integer | MUST | The generation seed. Range: §14.1. |
| `world.origin` | string | MAY | **How the height field was produced**, and the one member here that is not a generation input. `"gen"` — produced by the generator from the tuple above; `"import"` — inverted from an imported image, so the tuple does *not* determine it; `"region"` — resampled out of another world's marquee, inheriting that world's `seed`. Other values are permitted and §14.3 governs them: an unrecognised origin is carried, not folded into a known one. **Absent is not `"gen"`** — see the reader table below. |
| `substrate` | object | MAY | Top level, not under `world`. Describes the world-substrate rasters (§8.3) and is what says the set is complete. Written only with them; absent in every archive written before 2026-09-24. |
| `world.name` | string | MAY | The world's display name: the generated one, or one the user typed (§13.1 `cartalith.world_name_typed`). The generated one is (`cartalith_civ::naming::world_name`, seeded from `world.seed` — deterministic, but **carries no parity contract**: this concept does not exist in the reference HTML at all, unlike every other member in this table). A writer with none MUST omit the member rather than invent one — the same discipline `world.origin` already follows. Closes `OUTSTANDING_WORK.md`'s "File ▸ Recent worlds leaves show a filename where the canvas shows the world" row (name half; the seed half closed earlier, 2026-09-13). |

**What a reader does when a MUST member is missing or mistyped.** Each MUST
above binds the *writer* unconditionally; the reader's obligation differs per
member, because "refuse" is only right where continuing would mean inventing
the world (§6.4a). `generator` and `created` are provenance and are never
fatal — a reader ignores a missing or malformed one.

| Member | Missing, mistyped, or out of §14.1's range |
|---|---|
| `format` | Refuse (§4). |
| `format_version` | Refuse. Without it the reader cannot say which rules apply. |
| `world.grid_width`, `world.grid_height` | Refuse. Zero or negative is refused too. No raster in the archive can be validated without them, so a wrong guess reads every grid at the wrong stride. |
| `world.map_width_km` | Refuse. Every distance, gradient and `length_km` in the archive is measured against it; substituting a default silently rescales the world. |
| `world.sea_level` | Refuse. It is the coastline. A default would silently redraw it. |
| `world.seed` | Refuse. It is what makes the world regenerable, and a substituted seed produces a *different* world that claims to be this one. |
| `world.wrap_x` | **Read as `false` and report it.** |
| `world.origin` | **Read as unknown.** Never fatal, and never substituted: a reader MUST NOT report a missing `origin` as `"gen"`, because the two are different facts and an archive that re-saves the substituted value has invented a provenance the file never carried. Mistyped (a non-string) is the same case as missing. |
| `world.name` | **Read as unknown (absent or empty).** Never fatal, never substituted — the same "MAY, additive, no `format_version` bump" discipline as `world.origin`. An archive written before this member existed still opens; the shell falls back to the save's filename, exactly as it did before this member was added. |

`wrap_x` is the single exception, and the reason is worth stating rather than
leaving as an oddity: it is the only member here whose absence has a defined
reading that cannot corrupt anything invisibly. A wrapping world read as
non-wrapping is wrong *at one visible seam*, which a person sees and can
correct; a substituted sea level or map width is wrong everywhere, uniformly,
and looks entirely plausible. Refusing an otherwise complete archive over one
missing boolean costs the user their project to protect them from a visible
defect — which is the wrong trade, and the trade §6.4a exists to stop making.

A writer MUST still write `wrap_x`. The leniency is the reader's, and a reader
that exercises it MUST say so.

**`world.origin` is lenient for the opposite reason**, and it is worth stating
because the temptation is to give it a default. It is MAY rather than MUST
because every archive written before it existed — including every genuine
`Cartalith Gen1` export, which will never have one — is legitimately silent
about it, and there is no way to recover the answer from the file. A writer
that knows the provenance MUST write it; **a writer that does not MUST omit
the member rather than write `"gen"`**, since a substituted value is
indistinguishable from a recorded one and the next re-save then carries the
invention forward as fact.

What a *consumer* does with the unknown case is its own business, and this
port's is recorded rather than implied: `cartalith-godot` treats an absent
origin as `"gen"` **for the atlas cache key alone** (`bake_bridge::
origin_for_key`), because an archive from before this member restores every
other element of that key exactly and a distinct fourth value would change the
key of every such project on reopen and orphan tiles its owner already baked.
It does not write that substitution back: the loaded value stays absent, so a
re-save omits the member as the rule above requires. The key also digests the
generation parameters (`params::world_key_state`), so since RR-5 took 34 of them
out, tiles baked before it are under another key and are not found again, in
every project (baking is hidden).

**No `format_version` bump for this member.** It is additive and MAY: a
version-1 reader meets it and ignores it under §14.3, and a reader that knows
it meets an archive without it and reads the absence as the answer. Bumping
would make every archive this port writes warn in a build that would have
handled it correctly, which is a cost paid for no protection. A member that
changed how an existing one is *read* would be the other case.

---

## 8. `rasters/` — the grid payloads

Every entry under `rasters/` **decodes to** a bare little-endian binary dump.
No header, no length prefix, no padding, no alignment guarantee. The entry's
uncompressed length is exactly `GW × GH × element_size` bytes.

**This paragraph said every entry *is* a bare little-endian binary dump, and
since `format_version` 2 (owner Ruling AJ, 2026-09-23) that is no longer the
whole truth — a deliberate departure, disclosed here rather than left for a
typed-array view to discover.** A 4-byte raster may now be stored with its
bytes *reordered* by the byte-plane shuffle of §8.2, under a different entry
name. The reorder is lossless and exactly reversible: every byte of the dump
below is still in the entry, and a reader that undoes it gets the identical
dump, bit for bit. What the departure costs is the one convenience the old
promise was for — a JavaScript reader can no longer put a `Float32Array`
straight onto a *shuffled* entry's bytes; it undoes the shuffle first, which is
a loop of four lines. Everything below this paragraph — byte order, index
formula, length validation — describes the decoded dump, and applies unchanged
to both encodings.

| Extension | Element | Size | JavaScript view |
|---|---|---|---|
| `.f32` | IEEE-754 binary32 | 4 | `Float32Array` |
| `.i32` | two's-complement signed | 4 | `Int32Array` |
| `.u8` | unsigned | 1 | `Uint8Array` |

**Byte order is little-endian, always**, for every multi-byte element. This is
the native order of every platform either implementation targets, so a
JavaScript reader may use a typed-array view directly; a reader on a big-endian
platform MUST byte-swap.

**Index formula.** The value for the cell at column `x` (`0 ≤ x < GW`) and row
`y` (`0 ≤ y < GH`) is at element index

```
i = y * GW + x
```

Row-major, origin at the top-left, `x` increasing right, `y` increasing down.
There is no other layout and no per-raster variation.

**Length validation is mandatory.** A raster entry carries no length of its
own, so a truncated one is not a parse error — it is a silently truncated
world. A reader MUST compare the entry's uncompressed length against
`GW × GH × element_size` and MUST reject any raster whose length disagrees
(refusing the archive for `heightmap`, skipping with a report for any other —
§6.4). A writer MUST NOT emit a raster of any other length.

### 8.1 The defined rasters

| Path | Element | Required | Meaning | If absent |
|---|---|---|---|---|
| `rasters/heightmap.f32` | f32 | MUST | Normalised elevation. `[0,1]` after the generator's own stretch; compare against `world.sea_level`. | Refuse the archive. |
| `rasters/temperature.f32` | f32 | SHOULD | Degrees Celsius. | Treat as absent, not as zero. A reader MUST report that the project carries no temperature rather than render a frozen world. |
| `rasters/rainfall.f32` | f32 | SHOULD | Precipitation, generator units. | As `temperature`. |
| `rasters/volcanic_field.f32` | f32 | MAY | Byproduct of the volcanism stamping pass. | All zero. Zero is the true value for "no volcanism", so this substitution is honest. |
| `rasters/impact_field.f32` | f32 | MAY | Byproduct of the crater stamping pass. | All zero, as above. |
| `rasters/strahler_order.u8` | u8 | MAY | Strahler stream order. `0` = not a channel. Orders above 255 saturate at 255. | All zero — "no channels". |
| `rasters/territory.i32` | i32 | MAY | Owning faction id per cell. `0` = unowned (water, or unreachable). Ids index `entities/factions.json`. | No territory. |
| `rasters/provinces.i32` | i32 | MAY | Province id per cell. `0` = no province. Ids match `entities/provinces.json`. | Province cells unknown. `entities/provinces.json`'s list still restores; a reader MUST NOT substitute a grid of `0` (that says "no cell is in any province") nor write one back on re-save, and SHOULD report the absence. This implementation warns on open and rebuilds the raster at the next territory edit (2026-09-26). |
| `rasters/water_bodies.u8` | u8 | MAY | `0` = land, `1` = ocean, `2` = lake. | Absent. A reader that needs it MUST recompute it from `heightmap` and `sea_level` rather than assume land. |
| `rasters/agrarian_density.f32` | f32 | MAY | Carrying-capacity density used by population simulation. | Absent. |
| `rasters/forced_lakes.u8` | u8 | MAY | Ruling BO (2026-09-28): `1` on every cell the user counted as lake with *Count painted lakes as water* (the reference's `forceLake`), `0` elsewhere. A reader applies it over the classification it draws from `heightmap` and `rainfall`: every `1` cell is lake whatever that classification says. Written only when at least one cell is forced. | Nothing is forced. An archive written before 2026-09-28 carries no mask: a lake forced then survives only inside `water_bodies.u8`, where it cannot be told apart from a cell that copy went stale on after a sculpt, so it is **not** migrated -- it keeps its civ-layer classification and is not drawn until forced again. A member that is not a `u8` grid of the world's size MUST be dropped with a warning, never applied. |

The fourteen world-substrate rasters (`flow_discharge.f32` through
`river_floor.f32`) are §8.3's; they are MAY individually and mean nothing
without the `substrate` member that describes them. The seven geology-column
rasters (`rock_top.u8` through `structural_surface.f32`) are §8.4's, under the
same rule and their own `geology` member.

`biome.u8`, `lithology.u8`, `koppen.u8` and `wildlife.u8` are **reserved**:
named so that no implementation invents a second location for them, not
written by any implementation today (§16.4).

**`territory.i32` is deliberately wider than any implementation needs, and one
existing implementation is narrower than it.** A faction id per cell fits in a
byte today — the flat layout's own territory store is 8-bit, so an archive
converted from it can never carry an id above 255 — and the tree stores it as
`i32` anyway, because the element width is part of the entry name and cannot be
widened later without a new name and a `format_version` bump. Capping the
world's faction count at 255 forever, to save three bytes per cell in a payload
that compresses to nothing (§18.1: `strahler_order` is 28 KiB at 4096²), is not
a trade worth making.

The obligations that follow are the reader's:

- Values MUST be `0` or a positive faction id. A **negative** value is damaged;
  a reader MUST read it as `0` and report it (§6.4a rung 1).
- A reader whose own territory store is narrower than 32 bits MUST NOT truncate
  a value it cannot hold. It MUST report the raster as unreadable and continue
  without territory — a truncated id is a cell silently reassigned to a
  different faction, which is indistinguishable from the author having drawn it
  that way.

The same reasoning applies to `provinces.i32`.

There is **no `rasters/heightmap_rg16.bin`**, and no other second copy of a
raster in a different precision. The flat layout has one (§15) and it does not
survive the mapping into the tree: it is a 16-bit *quantisation* of the same
heightmap, so an archive holding both would hold two disagreeing elevations
with no rule about which is authoritative, and §18.4 records quantisation as a
lossy lever this format has deliberately not pulled. **The owner declined it
again on 2026-09-23 (Ruling AJ)** in the same ruling that adopted §8.2: the
shuffle is lossless and quantisation is not, and that difference is the whole
reason one was taken and the other was not.

### 8.2 The byte-plane shuffle — `format_version` 2, owner Ruling AJ, 2026-09-23

**What it is.** For a raster of `N = GW × GH` elements of 4 bytes each, take
the §8 dump — element `i` occupying bytes `4i … 4i+3`, little-endian — and
write instead every element's byte 0, then every element's byte 1, then byte
2, then byte 3:

```
shuffled[k × N + i] = dump[4i + k]        for k in 0..4, i in 0..N
dump[4i + k]        = shuffled[k × N + i] (the inverse, which a reader applies)
```

The entry is still exactly `N × 4` bytes, still compressed with method 8 at
format 2 (§3.3; format 3 compresses it with Zstandard, §8.5), and still validated against `GW × GH × 4` (§8) — the length check
happens before the inverse and is identical for both encodings. This is the
HDF5/Blosc "shuffle" filter, and it is the transform §18.1 measured.

**Why it is worth a version.** The low mantissa bytes of an IEEE-754 grid are
close to random, and interleaving them with the smooth high bytes hides the
high bytes' redundancy from deflate. Grouped by plane, the exponent and high
mantissa bytes form long runs deflate can use. §18.1 measured the whole
archive 27-36% smaller with deflate unchanged, and faster to write; §18.6 is
the measurement taken when it shipped.

**Which entries.** Every `rasters/*.f32` and `rasters/*.i32` — every
registered raster whose element is 4 bytes. `.u8` rasters have one plane and
nothing to reorder, so they have no shuffled form. `history/territory/<year>.i32`
is **not** shuffled and keeps §10.2's single spelling; neither is anything
under `cartography/`.

**The marker is the entry name, and that is what makes it fail loudly.** A
shuffled raster is stored under its slot's name with `.shuffled` inserted
before the extension:

| Slot | Shuffled entry |
|---|---|
| `rasters/heightmap.f32` | `rasters/heightmap.shuffled.f32` |
| `rasters/territory.i32` | `rasters/territory.shuffled.i32` |
| … every other 4-byte slot of §8.1 | the same rule |

The extension still names the element type (§5.1): the element is still `f32`
or `i32`, and the reorder is a property of how its bytes are laid out, which is
the thing the new name component carries. §18.4 recorded exactly this
difficulty — *"making it fail loudly instead would mean distinct entry names"*
— as the reason the shuffle was not adopted without a ruling; an infix in the
stem is the distinct name, and it leaves the extension's meaning alone.

A name rather than a member of `project.json` because the two hazards are not
symmetric:

- **An old reader meets a shuffled archive.** It looks up
  `rasters/heightmap.f32`, finds nothing, and refuses the archive (§6.4). It
  cannot read shuffled bytes as a dump, because it never finds them under a
  name it reads as a dump. A marker inside `project.json` would have protected
  only readers that checked it — and §4's own rule tells an older reader to
  *read* a newer version, not refuse it.
- **A new reader meets an old archive.** It un-shuffles an entry **if and only
  if its name says it is shuffled**. `rasters/heightmap.f32` is read as a plain
  dump in every version, so no archive written before this change — and no
  version-2 archive whose writer skipped the shuffle — can be un-shuffled by
  mistake. The decision is carried by the bytes' own name, not by a version
  number that could disagree with them.

**Obligations.**

- A version-2 writer SHOULD write every 4-byte raster shuffled. It MAY write
  one plain under its §8.1 name instead; a reader must accept either.
- A writer MUST NOT write both names for one slot.
- A reader MUST accept both names for every 4-byte slot, MUST apply the inverse
  to the shuffled one and MUST NOT apply it to the plain one.
- A reader that finds **both** names for one slot MUST read the shuffled one
  and MUST report that it ignored the other — two copies of one grid is the
  duplication §8.1 already refuses for the height fallback, and choosing
  silently would hide which one the author's file actually meant.
- An archive written at `format_version` 1 that somehow carries a
  `.shuffled.` name is outside anything any writer has produced; a reader MAY
  treat it by the rules above.

**What it deliberately does not do.** It is not a new compression method
(at format 2 §3.3 was unchanged: store and deflate only, and the container still
opened in any zip tool; format 3 adds Zstandard for rasters, §3.3 and §8.5). It is not quantisation (§8.1's last paragraph). It does not
touch any JSON document, `preview.png`, a history raster or a tile.

### 8.5 Row delta and Zstandard — `format_version` 3, owner Ruling GX, 2026-11-22

**What a format-3 writer does to a 4-byte raster, in order.** Take the §8 dump as
`N = GW × GH` 32-bit words (an `f32`'s IEEE-754 bit pattern, an `i32`'s
two's-complement pattern, both little-endian). **(1) Row delta:** replace each word
by its wrapping difference from the word to its left in the same row; the first word
of every row is kept as it is.

```
d[y*GW + 0] = v[y*GW + 0]
d[y*GW + x] = (v[y*GW + x] - v[y*GW + x - 1]) mod 2^32        for x in 1..GW
v[y*GW + x] = (d[y*GW + x] + v[y*GW + x - 1]) mod 2^32        (the inverse, a running sum per row)
```

**(2) The §8.2 byte-plane shuffle**, applied to `d` as if it were the dump.
**(3) Zstandard** (zip method 93) over the result. The delta is integer arithmetic
on bit patterns, never on the floats, so it is exact for every value: NaN payloads,
infinities, subnormals and negative zero come back bit for bit. It is not a
predictor beyond "the left neighbour" (the owner declined any other).

**The marker is the entry name, as for the shuffle.** A delta-shuffled raster is
stored under its slot's name with `.delta-shuffled` inserted before the extension:

| Slot | Format-1 name | Format-2 name | **Format-3 name** |
|---|---|---|---|
| heightmap | `rasters/heightmap.f32` | `rasters/heightmap.shuffled.f32` | `rasters/heightmap.delta-shuffled.f32` |
| territory | `rasters/territory.i32` | `rasters/territory.shuffled.i32` | `rasters/territory.delta-shuffled.i32` |
| every other 4-byte slot of §8.1 | plain | `.shuffled` | `.delta-shuffled` |

`.u8` rasters keep their §8.1 name and have no delta or shuffle; they are still
Zstandard. `history/territory/<year>.i32` (§10.2) keeps its plain dump under its own
name and is Zstandard. Every `rasters/` and `history/territory/` entry of a format-3
archive is method 93; every other entry is method 8 or 0 (§3.3).

**Why a new name and not "method 93 means delta".** The decode of a raster must be
readable from the entry's own name and nothing else, as §8.2 argued: not from
`format_version` (which an archive can contradict) and not from the zip method
(which a tool can rewrite). So a format-2 reader that meets a format-3 archive
finds neither `rasters/heightmap.f32` nor `rasters/heightmap.shuffled.f32`, and
refuses it under §6.4 rather than reading deltas as heights.

**Obligations.**

- A format-3 writer SHOULD write every 4-byte raster as `.delta-shuffled` and MUST
  NOT write two names for one slot. It MAY write a raster plain or `.shuffled`
  instead (a reader accepts all three).
- A reader MUST accept all three names for a 4-byte slot and undo exactly the
  steps its name says: `.delta-shuffled` the running sum then the un-shuffle,
  `.shuffled` the un-shuffle only, plain neither. It MUST decide by the name that
  was found, never by `format_version`.
- A reader that finds more than one name for a slot MUST read the newest
  (`.delta-shuffled`, then `.shuffled`, then plain) and MUST report that it ignored
  the others (§8.2's rule, extended).
- The length check of §8 happens before any inverse and is identical for all
  three encodings.

**Level.** The writer in this port uses Zstandard level **3**, chosen by the
measurement in §18.7. The level is not stored and a reader needs none: any level
decodes with any Zstandard decoder.

### 8.3 The world substrate — owner Ruling AR, 2026-09-24 (`format_version` stays 2)

**Why.** Until this section existed, a project stored six terrain grids and
nothing of the hydrology or the tectonic substrate they were derived with. A
reopened project restored its civilisation layer over a terrain-only world,
and every readout that reads flow, channels or the tectonic grids refused it —
journey planning, trade flows, military, town layouts, the faction economy, the
Sample panel, Erode, the LOD tiles' lithology — while telling the user the save
"carries no civilisation layer", which was false for every project
(`archive/ALIGNMENT_AUDIT.md` Part 1 A1). The owner chose to **store the missing
rasters** rather than recompute them on open.

**What.** Every grid of the generator's world state the core rasters do not
already carry — decided from the state's definition, not from the readouts
that happened to be reported:

| Path | Element | Meaning | Present when |
|---|---|---|---|
| `rasters/flow_discharge.f32` | f32 | Upstream flow accumulation (the final, post-carve routing). | always, in a set |
| `rasters/plate_id.i32` | i32 | Tectonic plate per cell, `0 …` (at most 40 today). A reader MUST refuse the set if a value is outside `0 … 65535`. | always |
| `rasters/boundary_mask.u8` | u8 | `1` on a plate boundary. | always |
| `rasters/boundary_type.u8` | u8 | Boundary class (convergent / divergent / transform). | always |
| `rasters/stress_field.f32` | f32 | Normalised crustal stress. | always |
| `rasters/shear_field.f32` | f32 | Normalised shear. | always |
| `rasters/age_field.f32` | f32 | Crust age. | always |
| `rasters/resistance_field.f32` | f32 | Rock resistance (after erosion, when dynamic lithology ran). | always |
| `rasters/crust_field.f32` | f32 | Raw plate base; `< 0` is oceanic crust. | always |
| `rasters/channel_receiver.i32` | i32 | Each channel cell's downstream cell index, `-1` for none. | `substrate.channels` |
| `rasters/channel_mask.u8` | u8 | `1` where a channel runs. | `substrate.channels` |
| `rasters/river_intensity.f32` | f32 | The drawn river's disc stamp. | `substrate.channels` and `substrate.river_intensity` |
| `rasters/river_mask.u8` | u8 | The carve lock: `1` where generation carved a river, `2` where a Sculpt commit locked one (written since 2026-09-28; the map's valley shading fills only `1`, `valley_shade::LOCK_CARVE`). A reader MUST treat any non-zero value as locked. | `substrate.river_mask` |
| `rasters/river_floor.f32` | f32 | The carved floor height under the lock. | `substrate.river_floor` |

Stream order is **not** a fourteenth raster: it is `strahler_order.u8` (§8.1),
which every tree archive already carries. Strahler order is `≥ 0` and bounded by
the depth of the drainage tree, so the byte is lossless; a writer MUST NOT
write the set if any order is outside `0 … 255`, and a reader MUST refuse the
set if `strahler_order.u8` was absent or damaged (its all-zero substitute would
rebuild a world with no river orders).

**The manifest member.** `project.json`'s top-level `substrate`:

```json
"substrate": {
  "version": 1,
  "integrated_drainage": true,
  "channels": true,
  "river_intensity": true,
  "stream_order": true,
  "river_mask": true,
  "river_floor": true
}
```

`version` is this set's own version; a reader MUST refuse any it does not know.
`integrated_drainage` is the one scalar in the set — whether flow and channels
were routed over the depression-filled surface — and belongs here because it is
a property of *these* grids, not of the parameters (which may since have
moved).

**Keys a reader must ignore: the 34 switches RR-5 took out** (2026-12-29, Rulings LE and LC item 50). Archives written before it may carry these
in `params.json` → `cartalith`, with any value: `civ.crater_keep_out`, `civ.rock_column`, `crater.own_age`, `gen.causal_tail`, `gen.collapse_below_sea`, `gen.geology_cover`, `gen.largest_sea_open`, `gen.rebound_lifts_beds`, `gen.relief_reads_rock`, `gen.sea_floor_earth`, `gen.seam_fit`, `geology_carve`, `geology_model`, `hypsometry_ii`, `hypsometry_il`, `hypsometry_ki`, `hypsometry_kq`, `peak_earth`, `tect.belt_causal`, `tect.belt_folds`, `tect.belt_rock`, `tect.belt_sheets`, `tect.belt_zones`, `tect.boundary_crossing_number`, `tect.orogen_gully_irregular`, `tect.planet_window`, `volc.age_weathering`, `volc.cinder_floor_cull`, `volc.gully_by_kind`, `volc.height_limit`, `volc.lava_course`, `volc.maar_water_sites`, `volc.super_scalloped_rim`, `volc.young_after_ice`. Each chose between
an older land rule and today's, and there is one rule now. A reader MUST open the archive, MUST NOT let them change what it makes and need not
keep them. This build's next save leaves them out, but for two it may write back as `false`: `geology_model`, the witness that a project's rules
are older than the rock column (`rules_question.rs`, `ROCK_WITNESS`; while the question before Generate still holds such a rule), and
`gen.causal_tail`, while a project holds one of these rules off and has not been generated since (`LAND_MARK`, Ruling LC item 78). Opening such a
project never changes its stored land; generating it again gives today's land, whatever the key said. This build reads them, and the absence of
`substrate.sea_floor_settled`, for one thing: to say before the first Generate of such a project that the land will change (which projects:
`rules_question.rs`). How a stored land was made is not in `params.json`: `geology.volcanoes_aged` (§8.4) says it for the volcanoes,
`substrate.sea_floor_settled` (§8.3) for the sea floor, `rock_column` (§9) for the rock a civilisation was placed on, and the marks of a volcano in
`volcanic_field` whether it stands over a planet's date line. An older build that opens an archive without the keys applies its own rule for an absent key.

**`lake_balance`** (a boolean in `params.json` → `cartalith`, owner Ruling ET,
2026-11-12). Whether the world's lakes are classified by the per-basin water
balance (`cartalith_civ::lake_balance`: a basin holds water only where its
inflow covers evaporation, otherwise it shrinks or is a playa, land under the
climate biome). It adds no grid and no manifest member: the classification is
derived on load from the heightmap, rainfall, temperature and `flow_discharge`.
**An absent key means off**: every archive written before the ruling keeps the
per-cell rain-test lakes it was made with. A reader that does not know the key
MUST preserve it verbatim (§6.2). A flat archive with no `flow_discharge` (a
reference export) cannot be balanced and keeps its rain-test lakes whatever the
key says.

**`lake_inflow_fill`** (a boolean in `params.json` → `cartalith`, owner Ruling JN,
2026-12-07; hidden). Read only with `lake_balance` on: a pool that does not spill
holds every cell its inflow pays for, at its own runoff share
(`RUNOFF_SHARE_FILL`), instead of the second `LAKE_DEPTH` margin. Like
`lake_balance` it adds no grid and is applied on load. **An absent key means
off**: an archive written before the ruling reopens with the lakes it had. A
reader that does not know the key MUST preserve it verbatim (§6.2).

**`glacier_ela_draw`** (a boolean in `params.json` → `cartalith`, owner Ruling JQ item 4,
2026-12-08; hidden). Whether the drawn glacier layer and the Glacial feature landmark
read the latitude's equilibrium-line altitude in metres (on) or `passes.glacial_snowline`'s
share of the peak (off). It adds no grid, no entity member and stores no ice: the layer
is built on load from the temperature, flow and height fields, and the landmark table is
regenerated. **An absent key means off**: an archive written before the ruling reopens with
the ice it drew. A reader that does not know the key MUST preserve it verbatim (§6.2).

**`civ.merge_ways`** (a boolean in `params.json` → `cartalith`, owner Ruling EU
item 1, 2026-11-12). Whether the world's generated road network was built with
shared trunks (`cartalith_civ::way_merge`). It adds no grid and no member to
`entities/ways.json`: the drawn ways and `road_edges` are stored as before and
a loaded world keeps them as stored. The key matters only when the network is
rebuilt (Recompute, Generate roads). **An absent key means off**: every archive
written before the ruling rebuilds the network it was made with. A reader that
does not know the key MUST preserve it verbatim (§6.2).

**Optional `routing_roughness`** (an integer, owner Ruling ER, 2026-11-11). The
seed of the sub-grid roughness the world's flow and channels were routed with
(`WorldParams::rough_routing`, `cartalith_hydrology::rough`), so a reopened world
rebuilds the same receiver tree for the planner, the pick and a run's
continuation past its channel mask. **Absent means plain D8**: every archive
written before the ruling, and every world generated with it off, carries no such
key, and a plain-D8 world's manifest is byte-identical to before. A writer MUST
omit it rather than write `null` or `0` (`0` is a real seed).

**Optional `basin_routing`** (a boolean, owner Ruling EV, 2026-11-13). Whether the
world's filled depressions were tilted floor-first when its flow and channels were
routed (`WorldParams::basin_routing`, `cartalith_hydrology::FillTilt::Floor`), so a
reopened world rebuilds the same receiver tree, like `routing_roughness`. **Absent
means breadth-first**, the fill every archive written before the ruling and every
world generated with it off was routed over; such a world's manifest is
byte-identical to before. A writer MUST omit it rather than write `false`.

**Optional `sea_floor_settled`** (a boolean, R1.5 C-13, 2026-12-27). Whether this world's
sea floor was laid at Earth's depths when it was made (`WorldState::sea_floor_settled`).
What draws and reads the sea needs it: the shades by depth, the height view, the currents
and the tides take a depth for a share of the deepest sea there can be, and that is another
depth over a settled floor. It says how the stored ground is; every world generated since RR-5 has it. **Absent means the floor of the reference**: every
archive written before it, and every world made without it, whose manifest is byte-identical
to before. A writer MUST omit it rather than write `false`, and MUST keep it as read until
the ground is generated again.

The five booleans record which optional grids the world had, because
they are not always together: river carving off leaves all of them absent, a
sculpt commit then creates the carve lock alone, and recentring the landmasses
can drop the channel network alone. **An absent grid is recorded absent and
read back absent — never as zeros**, since an all-zero carve lock or channel
mask is a real, different world.

**Writer obligations.** Write the member and every raster it promises in one
save, or neither. A world that has no substrate to write (it was opened from an
archive without one) writes neither; it does not invent grids.

**Reader obligations.** Treat the set as complete only when the member is
present, its `version` is known, and every raster it promises was read at the
right length. Anything less — including rasters present with no member, which
is what an older build's re-save leaves (§6.2 carries them) — is **no
substrate**: open the terrain as before and report it, never a partial world.

**Store, not recompute.** Flow, the channel network and the carve lock depend
on the field as it was before carving, and a sculpt, an erode or an undo moves
the stored heightmap away from it, so recomputing on open would reproduce the
saved world only for one nobody had edited. The tectonic grids come from the
plate simulation, whose inputs the archive does not hold either. Nothing in the
set is derivable from the rest of the archive except stream order, which is
why stream order alone is rebuilt.

**Why `format_version` stays 2.** The change is additive. An older reader
finds registered-looking names it does not know, carries them as foreign
entries (§6.2) and reads the terrain exactly as before; it never reads a
substrate grid as something else. A version bump would make every older build
warn about an archive it handles correctly. What an older build cannot do is
write the member back — so its re-save carries the rasters without it, and a
newer reader then reads the archive as having no substrate, which is the safe
direction.

**This port** (`cartalith-godot`'s `substrate.rs`, `project_bridge.rs`):
`project_save_with_documents` writes the set for every complete world and
returns `substrate: true`; `project_open` rebuilds the saved world state from it
and reports `substrate: "complete"`, `"absent"` (no member — every earlier
archive) or `"incomplete"` (a member it could not honour, with a warning). An
`"absent"` or `"incomplete"` world opens as before, restores its civilisation
layer, and every readout that needs the substrate says so — that the save does
not carry the hydrology and tectonic rasters — rather than that it has no
civilisation layer. The advice differs by layout (`substrate::needs_substrate`,
2026-09-24). A tree project is told to regenerate and save again, and that its
labels, icons and other work are kept (FX-08, 2026-12-22: a regenerate of the
open world keeps the user's data). A flat legacy archive (§15) is told what is
unavailable and why, and that a regenerate keeps its settlements, labels and
icons but makes the land again by this implementation's rules, which are not the
browser app's.

**What it costs** (measured 2026-09-24, `measure_a_real_save`, the shell's
default parameters at 2048 × 1311, seed 24601, no civilisation layer): the
archive goes from **16.42 MiB to 32.85 MiB** — the set adds **16.43 MiB
(+100 %)**. Almost all of it is four grids: `flow_discharge` 7.36 MiB, `stress`
2.17, `shear` 2.17, `resistance` 1.87 and `age` 1.77 MiB. The masks, plate ids,
crust and receivers compress to under 0.25 MiB each.

**Found on the way, and fixed in the same change.** Reopening a world was not
yet bit-exact once the substrate was: 32 of one test world's 191 way lengths
(`entities/ways.json`'s `length_km`) came back one ulp off, because the JSON
reader used serde_json's fast float parse, which is not correctly rounded, and
that moved the military summary's road density in its fifteenth digit. The
writer was already exact; `cartalith-io` now parses with `float_roundtrip`.

### 8.4 The geology column — `GEOLOGY_FIRST_SCOPE.md` §2.6, GF-8 (owner Rulings BH and BJ; `format_version` stays 2)

**Why.** Since GF-1 a generated world carries a per-cell rock column
(`cartalith_terrain::geology::GeologyColumn`): the surface rock, the rock under
a cap, the absolute elevation of the contact between them, the regolith erosion
left on the bedrock, and the volcanic setting. Ruling BJ made it paintable
(GF-8) and required the painted rock to persist and the change to be backward
compatible. Until 2026-10-18 no save carried the column: a reopened project
rebuilt its world from the substrate (§8.3) with no column, every rock readout
went dark, and a committed Rock paint was lost.

**What.** Written beside the substrate, never without it (a column is restored
onto the `WorldState` the substrate rebuilds):

| Path | Element | Meaning | Present when |
|---|---|---|---|
| `rasters/rock_top.u8` | u8 | Uppermost bedrock unit, `0 … 10` (`GEOLOGY_FIRST_SCOPE.md` §2.2's index). A reader MUST refuse the set if a value is above 10 | the set is written |
| `rasters/rock_sub.u8` | u8 | The unit beneath the contact, `0 … 10`, or **255 = no second layer**. Any other value: refuse the set | the set is written |
| `rasters/rock_contact.f32` | f32 | Absolute normalised elevation of the contact. A writer MUST write **NaN** where `rock_sub` is 255, so a reader that forgets the gate reads NaN, never a plausible elevation. A reader MUST ignore the value there (this port reads any non-NaN value there as NaN), and MUST refuse the set if a two-layer cell's contact is not finite | the set is written |
| `rasters/regolith.f32` | f32 | Unconsolidated thickness, in the heightmap's normalised units. `0.0` is a real value: bare rock. Negative or not finite: refuse the set | the set is written |
| `rasters/volcanic_setting.u8` | u8 | `0` none, `1` arc, `2` rift, `3` hotspot, `4` unclassified (a volcano the simple stamping pass placed with no setting; `setting_code::UNCLASSIFIED`). Anything else: refuse the set | the set is written |
| `rasters/rock_painted.u8` | u8 | `1` where the user painted rock, rock beneath or cap thickness (GF-8); `0` where the column is as generated. Anything else: refuse the set | `geology.painted` is true |
| `rasters/structural_surface.f32` | f32 | The surface rock-aware construction lowered (GF-11, `Construction::Built`). Not finite: refuse the set | `geology.construction` is `"built"` |

`structural_surface.f32` is not in `GEOLOGY_FIRST_SCOPE.md` §2.6's first
table. It is stored because GF-8's re-erosion of a painted window takes a
different branch on a constructed world (`rock_paint::reerode`'s
`constructed`), so a column saved without its construction record would
re-erode differently after a reopen.

Every `f32` is byte-plane shuffled under the `.shuffled.f32` name exactly as
§8.2 describes, and every member is deflated like the rest of the archive.

**The manifest member.** `project.json`'s top-level `geology`:

```json
"geology": {
  "version": 1,
  "grid_width": 2048,
  "grid_height": 1311,
  "age": 1.0,
  "painted": true,
  "construction": "off"
}
```

- `version` is this set's own version. A reader MUST refuse any it does not
  know, and then opens the world as having no column.
- `grid_width`, `grid_height`: the grid the set was written for. A reader MUST
  refuse a set whose grid is not `world.grid_width` × `world.grid_height`.
- `age` is the geological clock τ (`GEOLOGY_FIRST_SCOPE.md` §4.12) of the
  parameters the world was saved with — provenance for these grids, the reason
  `integrated_drainage` sits in the substrate member. `params.json` still
  carries the dial itself. Not finite: refuse the set.
- `painted` says whether `rock_painted.u8` is present. **Absent is recorded
  absent**: a world nobody painted writes no mask, and a reader MUST NOT
  substitute an all-zero one or write one back on re-save.
- `construction` is `"off"`, `"skipped"` (with `construction_skip`, one of
  `"no_land"`, `"no_two_layer_land"`, `"world_structure_on"`) or `"built"`.
  Anything else: refuse the set.
- `volcanoes` (optional; added 2026-10-24 under Ruling CW, VA-1 of
  `VOLCANO_APPEARANCE_RESEARCH.md`; `version` stays 1) is the world's volcano
  table, one object per edifice in placement order (the order decides which
  edifice owns a cell where two discs tie):
  `{"setting": "arc"|"rift"|"hotspot"|"unclassified", "kind": "cinder"|"strato"|"shield"|"dome"|"maar"|"supervolcano"|"flood_basalt"|null, "cx": …, "cy": …, "r": …, "h": …, "age": …, "crater": [floor, rim]?, "years": …?, "rift_bearing": …?}`
  -- the centre and radius in grid cells, the stamp's normalised summit height,
  and the edifice's own `0 … 1` age draw. `kind` is `null` for an
  edifice the reference model drew, which has no morphology. Two optional
  keys, each written only when present: `crater` (VA-5, 2026-10-24), the
  stratocone's own summit crater as fractions of its radius; and `years`
  (owner Ruling CX item 2, 2026-10-24), the age in years under the
  re-spread age map, written for every edifice of a world generated since.
  **A row without `years` is read under Ruling CW's map** (`10^(1 + 5.5·age)`,
  activity cut on the draw at 0.05 / 0.4: `volcano_attr::legacy_age_years`,
  `legacy_activity_of`), so a table saved before Ruling CX reopens with the
  ages, activity and colours it was saved with; a row with it is read by its
  years (`volcano_attr::years`, `activity`). A `years` that is not a positive
  finite number refuses the table like any other unusable row. A third
  optional key, `rift_bearing` (owner Ruling DB item 1, 2026-10-25), is the
  trend of the plate boundary at a rift edifice's vent, radians in `0 … PI`
  (`PlacedEdifice::rift_bearing`), written only for a rift edifice generated
  since; **a row without it draws no fissure field** (and a shield's rift
  zones keep their hashed bearing), so an older table reopens as saved; one
  outside `0 … PI` or non-finite refuses the table. Two kinds were added
  2026-10-25 (VA-6, no version bump): `"dome"`, a lava dome on a
  stratocone's flank (`volc.kind_dome`, on in the app), and `"maar"`
  (`volc.kind_maar`, on in the app since owner Ruling DJ, 2026-10-25). Two
  more the same day (Ruling DJ, no version bump): `"supervolcano"`, an old
  quiet caldera that **replaces its hotspot parent's row in place** (same
  index; its `crater` is the caldera rim and wall, its `years` at least
  631 000), and `"flood_basalt"`, a render-only province appended last
  (`h` 0, no `crater`). The world keys `volc.kind_caldera`,
  `volc.kind_supervolcano` and `volc.kind_flood_basalt` are optional like
  the rest: **a save without one regenerates with that kind off**, so an
  older project reopens as it was saved. Their rows are appended after every stamped edifice, so no older
  row's index moves, and each carries its parent's setting, age and `years`
  (a maar also its `crater`). **A table without them reads exactly as
  before** (and a save without `volc.kind_dome` regenerates without
  domes). **An older build
  refuses a table holding any of these kinds** (an unknown kind), so a project
  saved from this build and opened in an older one loses its volcano
  colours there (the column is still restored; a warning names the kind);
  that is the documented whole-table refusal below, not a silent guess.
  **Absent is no
  table**, never an empty one: a world without a table writes no key, and a
  reader MUST NOT substitute one. A table this build cannot honour (an unknown
  setting or kind, a non-finite number, a radius that is not positive, an age
  outside `0 … 1`, or an empty array) is refused whole -- the column is still
  restored, the volcano colours are off, and the refusal is a warning.
  Backward compatible both ways: an archive from before 2026-10-24 has no key
  and reopens with no table (the Satellite relief volcano colours off by
  control flow; every other look is unaffected either way), and an older build
  reading a newer archive ignores the unknown key (the member is deserialised
  without `deny_unknown_fields`) and re-saves without it.
- `volcanoes_aged` (optional, boolean; added 2026-12-23, R1.5 SW-1; `version` stays 1): `true` when the volcanoes of the table were
  weathered by their own years when they were stamped. Written only when `true`. **Absent means stamped without their age**, which holds for
  every archive written before; a reader MUST then draw their furrows without it. It records the stored ground. A value that is not a boolean makes the member unreadable, as any known field of
  the wrong type does. An older build ignores the key.

**Writer obligations.** Write the member and every raster it promises in one
save, or neither — and only in a save that also writes the substrate. A world
with no column (the model off, an import, or a project reopened from a save
without the set) writes neither. It does not invent a column.

**Reader obligations.** Treat the set as complete only when the substrate is
complete, the member is present, its `version` and grid are known, and every
raster it promises was read at the right length and in range. Anything less is
**no column**: the world opens with `GeologyAbsent::Restored` (*"opened from a
save that carries no geology column …"*), every rock readout is dashed with
that reason, and the Rock paint target is disabled with it. Geology rasters
present with **no** member — what an older build's re-save leaves — are
reported in `warnings` and not read.

**Backward compatibility, both directions.**
- **An old save in a new build** has no `geology` member, so it opens with no
  column and no warning (nothing in it is damaged). Its clock is read as **1.0**
  (`params::apply_saved_state`; τ = 1 reproduces the pre-clock pass counts).
  Re-saved, it writes no `geology` member and no geology raster. Tested on both
  checked-in prior-format archives (`project_bridge.rs`,
  `geology_save_tests::projects_saved_before_the_set_open_without_a_column_and_resave_without_one`).
- **A new save in an older build** — verified by reading the loader as it
  stood before this change (`cartalith-io`'s `read_tree` at `4a3a3cf4`), not by
  running an older binary: every `RASTER_SLOTS` lookup is by its own name, so
  the seven new names are never read as anything; the archive-wide census files
  each unregistered name under `ProjectData::foreign` with its bytes (§6.3:
  never an error, never a warning); `project.json`'s unknown `geology` member is
  ignored (§14.3). The terrain, substrate and civilisation layer open exactly
  as before, with no column (`Restored`). That build's re-save re-emits the
  carried rasters verbatim (`ProjectWrite::foreign`, §6.2) but rebuilds
  `project.json` without the member, so a new reader then sees rasters with no
  member and opens the world with no column, saying why. That is §8.3's safe
  direction: a world may lose its column in an old build, but it is never read
  wrong.

**Not saved, by design.** An uncommitted Rock draft (the Rock layers are
draft-only; `drafts/paint.json` holds committed layers, §16.3) and the undo
history (§16.7): a reopened project cannot undo a rock painted before the
save. Both are stated to the user in `ROCK_PAINT_SAVE_NOTE`.

**This port** (`cartalith-godot`'s `geology_save.rs`, `project_bridge.rs`):
`project_save_with_documents` returns `geology: true` when it wrote the set;
`project_open` reports `geology: "complete"`, `"absent"` or `"incomplete"`
(with a line in `warnings`).

**What it costs** (measured 2026-10-18, `measure_a_real_save` extended for
this set, debug build; the shell's default parameters at 2048 × 1311, seed
24601, geology model on and processes off as the app ships, nobody painting, no
civilisation layer): terrain and substrate **32.45 MiB**, with the geology set
**33.35 MiB** — the set adds **0.90 MiB (+2.8 %)**. Almost all of it is
`rock_contact.shuffled.f32` (0.825 MiB): the NaN under every single-layer cell
and smooth contacts elsewhere compress well. `rock_top.u8` 0.037,
`rock_sub.u8` 0.027, `regolith.shuffled.f32` 0.010 (all zero on a processes-off
world), `volcanic_setting.u8` 0.004 MiB. One world, one seed; a processes-on
world carries non-zero regolith and a painted one adds `rock_painted.u8`, and
neither was measured at this size.

---

## 9. `entities/` — the world's discrete things

All UTF-8 JSON. All optional. Read §14 before implementing any of them.

Every entity carries an integer `id` that other parts of the archive reference.
Ids are stable across a regeneration of the same world and MUST satisfy §14.1's
range rule. `0` is the "unassigned" sentinel and MUST NOT be used as a real id
for a settlement or a way; for a **faction** id `0` is meaningful and means
"Unclaimed" (§9.2).

### 9.1 `entities/settlements.json`

```json
{
  "next_id": 43,
  "settlements": [
    {
      "id": 12,
      "x": 104,
      "y": 57,
      "name": "Sevjuniana",
      "population": 41230,
      "faction": 3,
      "kind": "city",
      "capital": true,
      "coastal": false,
      "suitability": 0.7341,
      "village_seeded": false,
      "trade": { "exports": ["grain", "timber"], "imports": ["iron"] },
      "extras": {
        "specialisation": "port",
        "traits": ["walled", "university"],
        "history": "Founded after the second flood.",
        "age": 320,
        "walls": true,
        "founded": -340
      }
    }
  ]
}
```

| Member | Type | Required | Meaning |
|---|---|---|---|
| `next_id` | integer | SHOULD | The next id an editor should hand out. A reader MUST raise it to `max(id) + 1` if the stored value is lower — otherwise a newly placed settlement collides with an existing one. Absent: derive it the same way. |
| `name_stream` | integer `0..2^32` | MAY | Added 2026-09-24. The position of the stream that names and populates a hand-placed settlement given no name — this port's `CivTools::name_rng`, a mulberry32 whose whole state is this one number. A reader resumes the stream here, so a blank-named placement after reopening cannot draw a name one before the save already drew. Absent (every earlier archive, and a writer with no such stream): start the stream as a fresh session would. |
| `settlements[].id` | integer ≥ 1 | MUST | Stable id. Unique within the array. |
| `settlements[].x`, `.y` | integer | MUST | Grid cell, `0 ≤ x < GW`, `0 ≤ y < GH`. A reader MUST discard a settlement outside the grid. |
| `settlements[].name` | string | MUST | May be empty. |
| `settlements[].population` | integer ≥ 0 | MUST | |
| `settlements[].faction` | integer ≥ 0 | MUST | Index into `entities/factions.json`. `0` = Unclaimed. A reader MUST clamp an out-of-range faction to `0` rather than drop the settlement. |
| `settlements[].kind` | string | MUST | One of `metropolis`, `capital`, `city`, `town`, `village`, `hamlet`. An unrecognised value MUST be read as `town`, and reported. |
| `settlements[].capital` | boolean | MUST | Whether this is its faction's seat. **Independent of `kind`** — see below. Absent: read as `kind == "capital"`. |
| `settlements[].coastal` | boolean | MUST | Whether the settlement is a port. Computed from its final position. Absent: `false`, and a reader MAY recompute it from `x`/`y`, `heightmap` and `sea_level`. |
| `settlements[].suitability` | number `[0,1]` | SHOULD | The placement score. Display and diagnostics only; nothing downstream may branch on it. Absent: `0`. |
| `settlements[].village_seeded` | boolean | MAY | `true` if added by the optional village-seeding pass rather than by primary placement. Matters because villages are not road-network nodes: a network rebuild that fed them back in would restructure the world. Absent: `false`. |

**`capital` and `kind` are two facts, and an implementation may hold only
one.** `kind` is a *size tier*, `capital` is a *political role*, and they are
independent in principle: a faction whose seat is a modest town has
`kind: "town"` with `capital: true`, and a large world can hold several
`kind: "metropolis"` settlements of which one is the seat. An implementation
that has no separate role — that represents "is the seat" by putting `capital`
in the tier vocabulary, as the flat layout's own settlement records do — is a
legitimate reader of this format, and the round trip is defined in both
directions:

- **Reading**, with only `kind`: take `capital` as `kind == "capital"` when the
  member is absent, and prefer the stored `capital` when it is present. A
  stored `capital: false` on a `kind: "capital"` settlement is not a
  contradiction to repair; it is a larger model saying something this reader
  cannot represent, and it MUST NOT be overwritten on write-back (§14.3).
- **Writing**, with only `kind`: write both members — `kind` as stored, and
  `capital` as the boolean the tier implies. Omitting `capital` is permitted
  by the fallback above but loses the distinction for every reader that has it.

`suitability` likewise has no equivalent in every implementation. It is a
diagnostic over generation inputs the archive deliberately does not store
(§16.2), so a reader that never had one writes it absent rather than inventing
a score, and a reader that reads `0` MUST treat that as "not recorded" rather
than as "unsuitable site".
| `settlements[].trade` | object | MAY | `exports` and `imports`, each an array of resource key strings. Unknown keys MUST be ignored. Absent: no trade profile. |
| `settlements[].extras` | object | MAY | Author-editable fields with no generator equivalent. All members optional. `age` is an integer or `null` (`null` = infer from population). `walls` is a boolean or `null` (`null` = automatic). `traits` is an array of strings in insertion order; order is significant and MUST be preserved. `founded` (added 2026-11-16, owner Ruling FO item 1) is an integer year on the civilisation timeline's axis (year 0 is the world as generated; negative is before it; magnitude at most 1 000 000) or **absent**. **Absent means unknown, never a year**: a writer MUST omit the member rather than write `null` or `0` for an unknown founding year (year `0` is a real year and MUST round-trip as `0`), and a reader MUST read an `extras` object without it, which is every save written before this field, as unknown and MUST NOT stamp one on load (`civ.founding_year` also loads off when its key is absent). An `extras` object whose only non-default member is `founded` is still written. `name_given` (added 2026-11-17, owner Ruling FZ item 4) is a boolean, written **only when `true`**: the settlement's name was typed by hand, so "Rename all" never touches it. Absent means "not recorded as hand-given"; whether that means *generated* is `entities/name_styles.json`'s `names_tracked`. |

**What the user made, beside what was generated (FX-08, 2026-12-22).** A regenerate of the open world keeps the user's own
work, and these members of the document are what it needs to tell the two apart. Each is **left out when empty** and absent
in every older archive; a reader MUST NOT take an absent one for "nothing was generated" or "nothing was removed".

| Member | Meaning |
|---|---|
| `generated` | `{places, factions, set?, faction_set?}`: the places as the generator made them (rows as in `settlements`), each faction's seeded `[culture, ag_tech]` by faction id, and the fields the user set: `set` is `id -> ["name", …]`, `faction_set` is `id -> [culture, ag_tech]` as booleans. |
| `parked` | The places a regenerate found no room for: `{id, generated?, place?, reason, set?, placed?}`. `generated` absent is a place the user put down, `place` absent one the user deleted. `reason` is `no_place`, `water`, `taken` or `unrecorded`; an unknown word reads as `no_place`. |
| `placed` | What the generator had made of a parked place that the user put back on the map; rows as in `parked`. |
| `claim_paint` | The borders painted by hand, as runs of `first cell, length, faction`. `rasters/territory.i32` holds them merged with the computed ones. |
| `network` | `{roads, lanes, gone_roads?, gone_lanes?}`: the ways as the router laid them. A row of `roads` is `[[end, end, ordinal], way id]`; a row of `lanes` is `[[end, end, ordinal], [x, y, x, y, points]]`, the cells of its two ends and its number of points; `gone_roads` and `gone_lanes` hold `[end, end, ordinal]` alone, for ways the user removed that this world would not have anyway. An end is a settlement id, or for a river mouth `2^52 + row * 2^20 + column`. A way in `roads` or `lanes` that is not on the map was removed by the user. |
| `road_order`, `seat_order` | Settlement ids, only between a deletion and the next recompute: the list that the ends of the roads and the seats of the provinces still count in. |
| `named_provinces`, `named_landmasses` | The names a rename-all gave: rows `[seat's settlement id, name]` and `[[cells, min x, min y, max x, max y], name]`. |
| `away_provinces`, `away_landmasses` | The regions that a note, a map picture or a timeline entry names and this world does not have (2026-12-27): rows `[id, seat's settlement id]` and `[id, [cells, min x, min y, max x, max y]]`. A writer MUST NOT give such an id to another region; a region that is known by the same seat or shape gets it back. |
| `earlier` | Rows as in `generated`'s places, several an id: where a settlement that carries an edit, or that a note, a conflict, a frozen town, a journey or the like names, has stood before, left out for one that has stood in one place (2026-12-27). A writer MUST NOT give its id to a place that is not the same as every one of them and as the last: the same cell, or the same generated name within the planner's stop radius. |
| `journeys_wait` | The ends of saved journeys whose settlement this world does not have (2026-12-27): rows `[journey id, true for its last point, settlement id]`. Another settlement may stand on that point; the journey does not go to it. |
| `cleared` | Any of `"claims"`, `"ways"`, `"places"`: what the user cleared as a whole. |

**`rock_column`** (boolean, MAY; 2026-12-23): `true` when this civilisation was placed on the world's rock column (§8.4), so its
soil, stone and ore are read from the rock that lies open on the finished land. Left out when `false`. Absent, in every older
archive, means the older label guessed from height, rain and age: a reader MUST keep reading that civilisation by it until the
world is populated again, whatever its own default is.

### 9.2 `entities/factions.json`

```json
{
  "factions": [
    { "id": 0, "name": "Unclaimed", "culture": "", "religion": "none",
      "government": "none", "ag_tech": "traditionalAgrarian",
      "color": [128, 128, 128], "user_color": null },
    { "id": 1, "name": "Verath", "culture": "highland", "religion": "none",
      "government": "monarchy", "ag_tech": "traditionalAgrarian",
      "color": [214, 39, 40], "user_color": [30, 120, 200] }
  ]
}
```

The array is **dense and index-addressed**: `factions[i].id` MUST equal `i`.
Index `0` is always "Unclaimed" and MUST be present; it is the value
`territory` uses for unowned cells and settlements use for no faction. A reader
MUST NOT allow index `0` to be removed.

| Member | Type | Required | Meaning |
|---|---|---|---|
| `id` | integer ≥ 0 | MUST | Equals the array index. |
| `name` | string | MUST | |
| `culture`, `religion`, `government`, `ag_tech` | string | MUST | Vocabulary keys. An unrecognised key MUST be preserved on write-back and MAY be shown to the user as-is; a reader MUST NOT substitute a default silently. Since 2026-10-05 (FH-R1) `religion` MAY also be `custom:<id>`, naming a row of `entities/religions.json` (§9.9); see there for how it resolves. |
| `color` | array of 3 integers `[0,255]` | MUST | The faction's base palette colour, **as stored**. Not derivable — see below. |
| `user_color` | array of 3 integers, or `null` | MUST | The author's chosen identity colour, or `null` for "use the stored `color`". A separate member rather than an overwrite of `color`, so that clearing the override restores the base colour rather than losing it. |
| `tariffs` | object, exporting-faction id (as a decimal string key) → number in `(0, 1]` | MAY | Trade tariffs this faction levies **as importer** on goods from each named faction (IN-13, Ruling AE, added 2026-09-23) — the fraction of each crossing trade flow's volume the levy removes; `1` is an embargo. Directional: `A.tariffs[B]` and `B.tariffs[A]` are independent. A writer MUST omit the member when the faction levies nothing, so a file with no tariffs is byte-identical to one written before the member existed. A reader MUST treat an absent member as "no tariffs" and MUST drop, not clamp, an entry that is on faction `0` (Unclaimed levies nothing), names the faction itself, names an id with no row, or has a rate outside `(0, 1]`. |
| `currency` | object | MAY | The faction's own currency (Rulings R and AR; **Ruling AU**, added 2026-09-27): `name` (string), `symbol` (string, at most 6 characters) and `rate` (number, finite and `> 0`) — the rate is **units of this currency per one unit of the world trade price index**, the scarcity price every trade flow carries (`1` = a good whose world demand and supply balance). Every member is optional and present **only when the author set it**; an absent member means "not set", which a reader MUST show as a default and MUST NOT present as the author's choice (this implementation shows the name as `"<faction name> currency"`, the symbol as `¤`, and the rate as `1`, "at par"). A writer MUST omit the whole member when no field is set, so a file with no currency is byte-identical to one written before the member existed. A reader MUST treat an absent member as every field unset, MUST ignore a `currency` on faction `0` (Unclaimed issues none), MUST treat a blank `name`/`symbol` as unset, and MUST drop — not clamp, not replace with `1` — a `rate` that is not a finite number above zero, and SHOULD warn when it does. The rate is display-only: nothing generated or simulated reads it. |
| `religious_policy` | string | MAY | **Since 2026-10-24 (FH-R2 R2-6).** The faction's religious policy: `plural`, `tolerant_establishment`, `exclusive_establishment` or `persecuting` (`cartalith_civ::religious_policy::CIV_RELIGIOUS_POLICIES`). A writer MUST omit the member for `plural`, the default, so a roster where no policy was changed is byte-identical to one written before the member existed; a reader MUST treat an absent member as `plural`. An unrecognised key MUST be preserved on write-back (the `religion` rule) and this implementation reads it as no modifier; a non-string value reads as `plural`, with a warning. It changes belief diffusion only (minority retention and conversion in that faction's settlements); an older reader ignores the member and runs with no policy. |

**Government keys since G1 (2026-10-25, Ruling CZ, `archive/GOVERNMENTS_SCOPE.md` §7.2).** The
`government` vocabulary grew from the reference's nine keys to seventeen: `merchant_republic`,
`city_league`, `sacral_monarchy`, `holy_order`, `feudal_realm`, `nomad_khanate`, `stratocracy` and
`tributary_hegemony` were appended (`cartalith_civ::roster::CIV_GOVERNMENTS`). This is vocabulary,
not schema: no member, no file and no `format_version` changed, and a project saved before G1
reopens and re-saves `factions.json` byte-identically (asserted on the two committed pre-G1
archives by `a_project_saved_before_g1_reopens_and_re_saves_its_roster_byte_identically`). A fresh
faction is only ever given one of the reference nine, so a pre-G1 project's generated output is
unchanged. **Forward compatibility:** a G1 save opened by a build older than G1 keeps the key on
write-back (the MUST above), but that build's manpower model reads it through its documented
fallbacks (extraction `0.15`, `chiefdom`'s; citizen share `0.90`) and its picker showed an unknown
key as "None / Unclaimed"; that older build cannot be fixed. From G1-3 on, a build shows a key it
does not know as "Unknown form (`<key>`), from a newer build" and never offers it as a choice. The
same applies to `history/timeline.json`'s `years[].institutions[].government` (§10.1), which stores
the key verbatim.

**`color` is stored because it is not a function of the index.** An earlier
revision of this document described it as "the palette colour derived from the
faction index", which invited a reader to drop the member and regenerate it —
and that is wrong. A real faction palette is a short hand-picked list followed
by a generated tail: the first several colours are chosen by eye to be
distinguishable and pleasant, and only indices past the end of that list fall
back to a deterministic rule. Two implementations agree on the generated tail
and will not agree on the hand-picked head unless one of them copies the
other's literal table — so a reader that regenerates gets a *different colour
for the same faction*, which is a change to how every territory boundary in
the world reads.

Therefore:

- A writer MUST write `color` for every faction, including index `0`.
- A reader MUST use the stored `color` and MUST NOT regenerate it from the
  index, even when it has a palette rule of its own.
- A reader that meets a faction with no `color` (an archive from a writer that
  believed the earlier wording) MAY fill it from its own palette, and MUST
  report that it did — the colour it produces is its own, not the author's.

The palette rule an implementation applies **when creating a new faction** is
that implementation's business and is not part of this format. The format's
only claim about `color` is that whatever was chosen is written down.

### 9.3 `entities/ways.json`

**One home for every linear route in the project.** Roads, sea lanes and
hand-drawn ways and routes are all polylines over the same grid, and a reader
that wants "every way" must not have to know which tool drew each one. This is
the boundary the owner's "not atlas and cartography" instruction is most
directly about.

```json
{
  "roads":     [ { "id": 7, "name": "Verath Road", "points": [[10.0,4.0],[11.5,5.25]],
                   "breaks": [], "length_km": 12.5, "class": "highway",
                   "from": 0, "to": 4, "hidden": false } ],
  "sea_lanes": [ { "name": "Northern Passage", "points": [[3.0,9.0]], "breaks": [],
                   "length_km": 402.0 } ],
  "manual":    [ { "name": "", "points": [[1.0,1.0]], "breaks": [], "length_km": 3.0,
                   "kind": "track", "sea": false, "hidden": false } ],
  "routes":    [ { "name": "", "points": [[1.0,1.0]], "breaks": [], "length_km": 3.0,
                   "mode": "land", "unreachable_legs": 0 } ]
}
```

All five arrays are optional; an absent array means none of that kind.

Common members:

| Member | Type | Meaning |
|---|---|---|
| `points` | array of `[x, y]` number pairs | Grid coordinates, **fractional** — a smoothed polyline does not pass through cell centres. Not integers. |
| `breaks` | array of integers | Indices into `points` at which the polyline is **discontinuous**. A renderer starts a new sub-path at each listed index. Empty for a single unbroken line. Every value MUST be a valid index into `points`; a reader MUST drop out-of-range values. |
| `length_km` | number | Total length along the polyline in kilometres. Derived, and stored because recomputing it needs `map_width_km` and the same distance convention. A reader MAY recompute it. |
| `name` | string | May be empty. An empty name is a real resting state, not a placeholder: a display fallback such as "Journey 3" is computed at draw time by the caller and MUST NOT be stored, because a stored one survives a deletion and mislabels its neighbour. |
| `hidden` | boolean | Whether the way is suppressed from rendering. |

`roads[]` additionally carries `id` (stable, §9), `class` (one of `highway`,
`regional`, `road`, `track` — unrecognised reads as `track`), and `from`/`to`,
which are **indices into `entities/settlements.json`'s array**, not settlement
ids. A reader MUST drop a road whose `from` or `to` is out of range.

**`road_edges[]` — the router's raw cell paths (added 2026-09-24, additive;
`format_version` stays 2).** Optional; absent means no router edges are known,
and is what a reader of any earlier archive sees.

```json
"road_edges": [ { "from": 0, "to": 4, "cells": [6412, 6413, 6573] } ]
```

| Member | Type | Meaning |
|---|---|---|
| `from`, `to` | integer | The two settlements the router joined — indices into `entities/settlements.json`'s array at the time it ran. **Informational**: a settlement deleted since leaves them stale, and a reader MUST NOT drop an edge for them. |
| `cells` | array of integers | The un-smoothed path the router laid, in order, as flat indices `y × rw + x` on the router's **routing grid**, `rw = min(gw, road_edges_rw_cap)` cells wide and `max(2, round(gh × rw / gw))` rows high. That is `y × gw + x` of the map only while `gw ≤ rw`. A reader MUST drop an edge any of whose cells is outside `0 … gw × gh − 1`, and report the count. |

**`road_edges_rw_cap` (added 2026-10-12, additive; `format_version` stays 2).**
A sibling of `road_edges`: the integer cap on the routing grid's width the
router ran under, so `cells` index a grid `min(gw, road_edges_rw_cap)` wide.
A writer writes it whenever it writes `road_edges`, and never without them, so
an archive with no edges still re-saves byte-identically. This port writes
`1024`.

An archive with `road_edges` and **no** `road_edges_rw_cap` predates the
member, and its cap was one of two values: **384** if it was written between
2026-09-24 and 2026-09-28 (the reference's own cap, raised by Ruling BT in
`1127dfef`), **1024** after. On a map no wider than 384 the two are the same
grid. On a wider map a reader decides from the edges themselves: an edge runs
from its `to` settlement's routing cell to its `from` settlement's, so on the
grid it was laid on both ends decode onto (or next to) those settlements; a
candidate that puts any cell off its own grid is out, and of the rest the one
whose ends land nearer their settlements, summed over every edge with in-range
`from`/`to`, wins (ties: 1024). This port then re-expresses a list laid on the
old grid on today's (`cartalith_civ::road_edges_infer_grid_w`,
`road_edge_regrid`) and reports the move as a warning. Measured on a real
archive written by the pre-Ruling-BT tree (512 × 328, 55 edges, fixture
`cartalith-godot/tests/fixtures/project_384cap_512x328_2026-09-28.zip`): read
as today's grid, the worst edge ended **760 cells** from its settlements;
re-gridded, every edge ends within **2 cells** of both.

Why it is stored beside `roads[]` rather than derived from it: `roads[]` is
the consolidated, smoothed, classified network the map draws, and the router's
own cell paths cannot be recovered from it — consolidation hands each corridor
cell to one road, and smoothing moves the line off cell centres. The journey
planner treats a cell as road if it is within one cell of either, so a path
cell that no smoothed road passes near is road only through this member.
Measured on this port's 160 × 112 test world (seed 24601,
`project_bridge::substrate_tests::a_reopened_project_plans_over_the_saved_road_edges`):
**71 of 4 449** road cells come only from the router's edges, and a journey
along one such stretch plans differently without them.

A writer omits the member when there are no edges, so absent has one meaning
and re-saving a project written before the member existed leaves this document
byte-identical. A reader without it treats the smoothed `roads[]` as the only
road network, which is how every project reopened before 2026-09-24.

`manual[]` carries `kind` (one of `road`, `track`, `sea_lane`, `ancient`) and
`sea` (whether it crosses water). `routes[]` carries `mode` (one of `land`,
`water`, `mixed`) and `unreachable_legs`, the count of legs the router could
not connect — a real, non-error outcome that the UI reports.

### 9.4 `entities/provinces.json`

```json
{ "provinces": [ { "id": 1, "faction": 3, "name": "Upper Verath",
                   "capital_settlement_index": 4 } ] }
```

`id` matches the values in `rasters/provinces.i32`. `capital_settlement_index`
is an **index into `entities/settlements.json`'s array**, not a settlement id;
a reader MUST drop a province whose index is out of range.

**Provinces are the one entity an implementation may legitimately decline to
read.** In some models a province is not authored at all: it is a partition
re-derived on demand from territory and the settlements that seed it, which
means a stored province is redundant the moment either changes, and an
implementation that persisted one would be choosing between a stale answer and
its own fresh one on every load. Such an implementation MAY ignore
`entities/provinces.json` and `rasters/provinces.i32` entirely and rebuild both
from `rasters/territory.i32` and `entities/settlements.json`.

Two obligations remain if it does:

- It MUST NOT delete what it did not read. §6.2 applies unchanged — a
  re-deriving reader that writes the archive back either re-emits the stored
  province document untouched or refuses to overwrite. A province carries a
  `name`, and a name is authored data no derivation can reproduce.
- It MUST NOT write a province document of its own derivation into an archive
  whose provinces it ignored on the way in, which would replace the author's
  names with generated ones.

The slot exists so that an implementation which *does* author provinces has one
home for them. Nothing in the format requires an implementation to have the
concept.

### 9.5 `entities/continents.json`

```json
{ "continents": [ { "id": 1, "name": "Aurelia", "cells": 104320,
                    "min_x": 3, "min_y": 8, "max_x": 402, "max_y": 300,
                    "cx": 210.4, "cy": 150.9, "faction": 3 } ] }
```

Metadata only — there is deliberately no per-continent raster, because a
labelled landmass raster costs `GW × GH × 4` bytes to store a value derivable
from `heightmap` and `sea_level`. `id` is a 1-based rank by cell count,
largest first. `min_*`/`max_*` are **inclusive** cell bounds. `cx`/`cy` is the
cell-space centroid. `faction` is whichever faction holds the most cells here,
or `0`.

### 9.6 `entities/journeys.json`

**Written since 2026-08-31**; this heading said "reserved" and the paragraph
under it said "not written by any implementation today". **Engine-owned in
this port since SP-1** (`archive/STORY_PLANNING_SCOPE.md`, `750fe79`, 2026-09-21): the
payload is `InfraTools::journeys`, a typed `Journey` entity, which
`project_bridge.rs` writes and restores itself and lists in
`ENGINE_OWNED_SLOTS`, so the shell may not write the slot. Until 2026-09-24
this paragraph still said the writer was the shell and that the engine modelled
no journey. Written only when at least one journey exists. The shape:

```json
{
  "next_id": 3,
  "journeys": [
    { "id": 1, "name": "The salt road", "party_preset": "merchant_caravan",
      "route": { "points": [[10.0,4.0]], "breaks": [], "length_km": 120.0,
                 "mode": "land" },
      "start_year": 412,
      "start_day": 73,
      "resupply_stops": [ { "key": "resupply:Kessra|town|11|5",
                            "kind": "settlement", "name": "Kessra",
                            "at": [11.5, 5.25] } ],
      "plan": {
        "fields": { "rest_cadence": "Heavy \u2014 1 in 3", "hours": 7.5,
                    "group_size": 12, "pace": "Cautious / Scouting" },
        "stage_overrides": { "0": { "hours": 11.5 }, "3": { "camel": 6 } },
        "stage_override_legs": { "0": "land:0-3@2,1", "3": "river:4-9@7,5" },
        "layovers": { "resupply:Kessra|town|11|5": 3 },
        "animal_entries": { "horse": "custom_horse" },
        "trim": [0.25, 0.75],
        "auto_carriage": true,
        "auto_stage": false } }
  ]
}
```

A journey is a *party travelling*, and references a route rather than being
one — which is why it is its own entity and not a fifth array in
`entities/ways.json`. `party_preset` names an entry in `library/travel.json`;
a reader MUST tolerate a name that resolves to nothing and MUST show the
journey rather than drop it.

**`start_day` (added 2026-11-12, SP-2 residual).** The day of `start_year` the
party sets out, an integer `0..=364`, **0-based in the 365-day calendar of
`cartalith_vault::chronos::MONTH_DAYS`** (0 = 1 January, 59 = 1 March, 364 = 31
December; the same number as the year cursor's own day). **Absent means "no
departure day was ever set"** and is not the same as `0`: a journey from before
this member, and one saved by a writer with no date control, has no day, and
`0` is a real departure on 1 January. A reader plans an undated journey from
1 January (what every journey did before the member existed) and SHOULD say the
day is unset rather than present 1 January as chosen. A value above 364 is read
as absent (never clamped to 31 December); a negative or non-integer value is a
type error on the journey, which §6.4a rung 3 already treats as the slot being
skipped, not coerced. A writer omits the member when it has no day, so a file
without it re-saves without it. `start_year` is unchanged and may be any
integer, `0` and negatives included.

**`plan` (added 2026-10-06, Ruling AR).** Until then a saved journey kept only
its party preset: the rest of what the Journey Planner had set -- rest cadence,
pace, season, per-stage overrides, layovers, the trim -- was lost on reopen, and
the journey then dated differently (SP-2/SP-3 plan every saved journey from what
is stored here). `plan` is the whole planner request minus the route, so a
writer stores exactly what it computed the journey's dates from:

| member | meaning |
|---|---|
| `fields` | the planner's party-form keys with their values (strings, numbers and booleans; an unset optional choice -- mount animal, route condition, rest cadence, ... -- is the empty string, the form's own "auto") |
| `stage_overrides` | per-stage overrides keyed by stage index as a decimal string; each holds only the members that stage overrides, in `fields`' vocabulary |
| `stage_override_legs` | **optional, added 2026-11-12 (Ruling EA item 10).** For an override in `stage_overrides`, the fingerprint of the leg it was set on, under the same decimal-string stage key. Form: `"<cat>:<i0>-<i1>@<mx>,<my>"` -- the leg's category (`land`, `river` or `sea`), the first and last route-point index it spans, and its midpoint cell rounded to whole cells (`travel_library::leg_key`); km, terrain, biome and road condition are deliberately not in it. See "Override fingerprints" below |
| `layovers` | stop key -> days |
| `animal_entries` | species slot -> Travel Library entry id |
| `trim` | `[from, to]`, fractions of the route's arc length; `[0.0, 1.0]` is the whole route |
| `auto_carriage`, `auto_stage` | the planner's two auto-pick switches; a reader that replays the plan MUST run the same picks, since they change the plan they act on |
| `river_legs` | **optional, added 2026-11-13 (Ruling EU item 3).** The river stretches the user accepted, in the order accepted, each `{"cells": [int, ...], "entry": [x, y], "exit": [x, y], "vessel": string}`: the channel's grid cells (`y * width + x`) in travel order, the route points the leg leaves and rejoins the route at (grid coordinates, the route's own point form), and the hull it sails by, **omitted** when the planner is to recommend one. A reader that replays the plan MUST re-check every leg against the world (each cell still a navigable channel, consecutive cells still linked by the river's flow, the route still passing both points in order) and MUST drop a leg that fails, naming it, never moving it onto another channel; a leg of fewer than two cells is kept on read and dropped by the planner with that reason (until 2026-11-13 it was dropped on read, unreported) |

`stage_overrides`, `stage_override_legs`, `layovers`, `animal_entries` and
`river_legs` are omitted when empty.
**The accepted resupply stops are not in `plan`**: they have one home, the
journey's own `resupply_stops` (Ruling BS), and a reader MUST NOT expect them
under `plan`.

**Override fingerprints (Ruling EA item 10, 2026-11-12).** `stage_overrides` is
keyed by stage number, but the stages are re-cut from the live world on every
plan -- the River Transport legs from the current heights -- so after a
regenerate, a sculpt or an engine change the number can name a different leg.
`stage_override_legs` records which leg each override was set on. On replan a
reader compares the saved key with the leg now at that stage number: equal =
applied; different, or the route no longer has that stage = **dropped, never
applied to another leg**, and the person is told which override and why;
**no key saved for an override = unverified**: applied exactly as before and
reported as unchecked, never as matching. Dropping is a read-time decision:
the stored override and its key are left in the file (a world edited back
re-matches them), and saving the journey again from the planner is what
removes a dropped override from the file. A key for a stage with no override
is inert; an unparsable stage index is dropped (14.3). The writer is the
planner at the moment it saves, so the key it writes is the leg the override is
being shown on.

Compatibility, both directions:

- **A missing `river_legs` is a legitimate, common file** (every journey before
  2026-11-13, and any with no accepted river stretch): it plans exactly as it
  always did and re-saves without the member. The addition does not change
  `format_version`; an older reader ignores it and walks those stretches.
- **A missing `start_day` or `stage_override_legs` is a legitimate, common
  file** (every journey before 2026-11-12): it opens with no departure day and
  with its overrides unverified, plans as it always did, and re-saves without
  either member. Neither addition changes `format_version`; an older reader
  carries both as unknown members (14.3) or ignores them, and plans every
  override as before.
- **A missing `plan` is a legitimate, common file** -- every journey written
  before this ruling, and any journey whose writer has no planner. A reader
  MUST open it, MUST treat the journey as having *no stored plan* (not as a
  default plan: a default plan is also a real saved plan, and the two are
  told apart by presence), and falls back to the party preset exactly as
  before. A writer MUST NOT add an empty or default `plan` to a journey that
  never had one; a file with no `plan` re-saves byte-identically.
- **Unknown or ill-typed members inside `plan` are dropped, never fatal.**
  A reader MUST ignore unknown keys in `plan`, `fields` and the per-stage
  objects, a `fields` value of the wrong type (that key keeps the planner's
  default), and a stage-override index that is not a non-negative integer.
  A missing `trim` means the whole route, never an empty one, and a missing
  `auto_carriage`/`auto_stage` means off.
- A reader that carries the document without modelling it (section 6.5) keeps
  `plan` verbatim, like every other member it does not understand, and a
  reader that models it SHOULD preserve the unrecognised members it dropped
  (section 14.3). **This port does not**: its `plan` is typed, so an unknown
  key inside `plan` is read past and not written back, and a `plan` that is not
  a JSON object costs the whole journeys slot (skipped, every other document
  still opens, section 6.4a) rather than that one member. Both are deviations from section 14.3, recorded here.
- This port writes the members in key order, so two saves of an unchanged
  journey are byte-identical.

This is still a slot §6.5 serves: an implementation whose journey planner
lives in its user interface rather than in its map engine may **carry** this
document rather than model it, and §6.5's text rule is then the whole of what
it has to get right. (This port did exactly that until SP-1.)


### 9.7 `entities/conflicts.json`

**Written since 2026-09-23** (`archive/STORY_PLANNING_SCOPE.md` SP-4). Engine-owned
in this port: the store is the engine's, and the shell may not write the slot.
Written only when at least one conflict exists.

```json
{
  "next_id": 6,
  "anchor_convention": "centre",
  "conflicts": [
    { "id": 3, "name": "Siege of Kessra", "kind": "siege",
      "start_year": 212, "end_year": 214, "sides": [2, 1],
      "outcome": "Relieved in the third spring",
      "points": [[40.5, 17.25]],
      "anchor": { "kind": "province", "tid": 9, "at": [41.0, 18.0] } },
    { "id": 5, "name": "Northern front", "kind": "front",
      "start_year": 300, "sides": [3, 4], "outcome": "",
      "points": [[1.0, 2.0], [3.5, 2.5], [6.0, 1.0]] }
  ]
}
```

`kind` is one of `front`, `arrow` (lines, two points or more), `siege`,
`battle` (one point). `sides` are faction indices as in §9.2. `points` are
grid cells **as drawn**, not as currently displayed: when `anchor` is present
the display is `points` translated by the anchor's current position minus
`anchor.at`, so the shape moves with the place it is attached to. `anchor.tid`
is a settlement `tid` (§9.1); for `"province"` it is the `tid` of the
province's seed settlement, because a province `id` (§9.4) is re-issued by
every province pass. `end_year` absent = ongoing; `anchor` absent =
unattached. A row with an unknown `kind` is skipped, the rest of the document
opens; an anchor that resolves to nothing is kept and the shape drawn at
`points` as stored.

**`anchor_convention` (added 2026-09-28, Ruling AY).** An additive marker,
written `"centre"` by every build from `36312e2` on. It records which
convention `anchor.at` was written in, because `conflict_bridge::anchor_pos`
changed what "the anchor's position" means partway through this document's
life: before `36312e2`, a settlement/province anchor resolved to the
settlement's raw integer cell (its corner); from `36312e2` on it resolves to
`cell + 0.5` (the centre, where the settlement's own pin actually draws).
`anchor.at` is a snapshot of that resolved position taken at attach time
(`Conflict::anchor_at`), so a document written before the fix has every
anchored conflict's `at` half a cell off from what today's `anchor_pos` would
compute for the same place. **A document with no `anchor_convention` member
(an older reader's `serde` default gives `""`, never mistaken for a real
value) is migrated on load**: each conflict that has an `anchor` gets its
`at` shifted by `+0.5, +0.5` before use, so `resolved_points`'s
`anchor_now - anchor_at` lands the shape exactly where the pre-fix build drew
it — now expressed in the centre convention `anchor_now` is always in. An
unanchored conflict has no `anchor.at` at all and is never touched. The
migration happens once, at load, in `project_bridge.rs`'s restore path (not
in the `ConflictDto` conversion itself, which stays a pure format mapping);
re-saving after that load writes the marker, so the shift is not repeated on
a later reopen.

### 9.8 `entities/landmarks.json`

**Written since 2026-09-06; specified here 2026-09-24.** Owner ruling 10
(`LARGE_ITEM_RULINGS.md`, 2026-09-06) decided landmarks **persist** in this
slot and asked for an entry here; the slot shipped with its writer and this
section did not exist until now. Engine-owned in this port: the payload is
`WorldGen::landmark_store`, which `project_bridge.rs` writes and restores
(`LandmarksDoc`) and lists in `ENGINE_OWNED_SLOTS`. No `format_version` change
came with it — it is a new optional slot, which §6.3's unknown-entry rule
already lets an older reader carry.

```json
{
  "settings": { "caps": { "peak": 12 }, "armed": { "peak": true },
                "crowding": 1.0, "class_radius_km": [200.0, 34.0, 10.0, 6.0],
                "cross_type_competition": true },
  "results": {
    "landmarks": [ { "kind": "peak", "x": 40, "y": 17, "elevation_m": 3120.0,
                      "score": 0.91, "importance": 0.74, "causal": ["..."] } ],
    "funnels": [ { "kind": "peak", "candidates": 310, "rejected_constraint": 0,
                    "rejected_score": 250, "rejected_spacing": 40,
                    "rejected_cap": 8, "cap": 12, "placed": 12, "limit": "at_cap" } ],
    "seconds": 0.42
  }
}
```

(Values illustrative; the member names are `LandmarkSettingsDto`,
`LandmarkRunDto`, `LandmarkDto` and `LandmarkFunnelDto`.)

- **`settings` is written on every save**, because
  `LandmarkSettings::default()` is a full per-kind table, not "nothing" — absent
  and at-defaults are the same state.
- **`user_names` — optional, added 2026-11-11 (Ruling EL item 1).** `Landmark::key()` (kind and cell, e.g.
  `peak@23,81`) to the name the user gave that landmark, replacing the generated one. **Absent when empty**: a
  document with no such member (every file written before 2026-11-11, and every project that named no landmark)
  parses to an empty map and re-serialises byte-identically; no `format_version` change. Written in key order, so a
  round trip is byte-exact. A blank value is dropped on open; a key with no placed landmark is inert. The generated
  name stays the fallback and nothing generated moves.
- **`kind_overrides` — optional, added 2026-11-15 (Ruling FD item 3).** `Landmark::key()` (the GENERATED kind and cell,
  e.g. `peak@23,81`) to the pin kind name the user chose for that landmark through the card's Change kind
  (`temple`, `castle`, any name `cartalith_civ::poi::is_valid_kind_name` accepts). **Absent when empty**, exactly as
  `user_names`: a document with no such member (every file written before 2026-11-15, and every project that changed no
  landmark's kind) parses to an empty map and re-serialises byte-identically; no `format_version` change. Written in key
  order, so a round trip is byte-exact. A value that is not a valid kind name is dropped on open; a key with no placed
  landmark is inert. **Display only**: it changes the icon the landmark draws and the kind its card reads, and nothing in
  `results` (the generation data), the landmark names, the vault ids or the filters. Clearing every override writes the
  document that existed before the feature (Restore generated kind).
- **`results` is the last run, written only when there is one.** Absent means
  no run is retained (never run, or invalidated since) — not "it ran and placed
  nothing". Ruling 10's reason for persisting it: the run's state cannot be
  recomputed.
- `x`/`y` are grid cells. On open, a landmark row with an unknown `kind`, an
  off-grid cell or a non-finite number is skipped and reported by count; the
  rest restore.
- The run's per-kind **reject list is deliberately not stored** — the funnel
  counts keep the true totals; see `LandmarkRunDto`'s doc for the size
  measurement behind that.
- **Stored twice when the POI icon pass has run**: each landmark it placed as a
  glyph is also a `poi` row with `"origin": "generated"` in
  `annotations/icons.json` (§11.2, §17).
- **`viewshed_refined` — optional, added 2026-10-06 (Ruling AT).** The result
  of `Atlas cache ▸ Refine viewshed for the current view`: the landmark pass's
  visibility analysis re-run at higher fidelity over one rectangle of the grid.
  **Absent means never refined**, and a document with no such member (every
  file written before 2026-10-06, and every project that was never refined)
  re-serialises byte-identically; no `format_version` change. Shape:

  ```json
  "viewshed_refined": {
    "x": 96, "y": 72, "w": 192, "h": 144,
    "radius_cells": 31, "observers": 844,
    "terrain_key": "9c1d0e5a7b3f2a41", "observer_key": "02b8f4d6c0a79e13",
    "cells": [[20413, 0.0], [3, 0.4], [1, 0.0]]
  }
  ```

  (Values illustrative.) `x,y,w,h` is the half-open grid rectangle;
  `radius_cells` the horizon the refine ran with; `cells` is the visibility
  field over that rectangle, **row-major, run-length encoded as `[run, value]`
  pairs** (runs of bit-identical `f32`, run sum must equal `w*h`; values are the
  raw accumulated observer weights, lossless). The two **keys are 16-digit
  lowercase hex strings** (FNV-1a-64), not JSON numbers, because a 64-bit value
  past 2^53 is silently rounded by a JavaScript reader.
  **Staleness is a content hash, not a flag**: `terrain_key` hashes the height
  cells the pass read (the rectangle plus its horizon margin) and `observer_key`
  the observer set and the physics it ran with; on open and on every pass the
  engine recomputes both against the live world, and a result whose keys differ
  is *stale*. Scoring reads a refined result only for the rectangle it covers
  and only when it is fresh; a stale one is kept (so Refine can be re-run to
  renew it and the status line can say why) but the coarse result is used.
  On open, a member that is not a well-formed result for this archive's grid
  (wrong types, rectangle outside the grid, malformed key, runs that do not
  sum, a negative or non-finite weight) is dropped with a warning and the
  project opens as "never refined"; it never costs `settings` or `results`.
  **Normalisation seam (disclosed):** the scorer normalises per pool, so a
  refined area's magnitudes and the coarse area's are comparable but not
  identical at the rectangle's edge.

### 9.9 `entities/religions.json`

**Written since 2026-10-05** (`archive/FACTION_HUB_DESIGN.md` §6, phase R1 — custom
religions as named variants). Engine-owned in this port: the payload is
`CivData::religions` (`cartalith_civ::religion_library::ReligionLibrary`),
which `project_bridge.rs` writes and restores (`ReligionsDoc`) and lists in
`ENGINE_OWNED_SLOTS`. **Additive**: written only once a religion has ever been
created in the project, so an untouched project's archive is byte-identical to
one written before the slot existed, and an older reader ignores it (§6.3). No
`format_version` change.

```json
{
  "next_id": 3,
  "religions": [
    { "id": 2, "name": "Church of the Tide", "base_key": "sea_lords",
      "colour": [10, 120, 200], "notes": "Harbour rites." }
  ]
}
```

| Member | Type | Required | Meaning |
|---|---|---|---|
| `next_id` | integer ≥ 1 | MUST | The id the next created religion gets. Ids are **never reused**, so this can be above every id present (a deleted religion's id stays issued). A reader MUST raise it past every id present and never below `1`. |
| `religions[].id` | integer ≥ 1 | MUST | Unique. A faction names the row as `custom:<id>` (§9.2). |
| `religions[].name` | string | MUST | Trimmed, non-empty, at most 48 characters, no control characters, unique case-insensitively against the built-in religion labels and keys, the reserved display strings "No religion" and "Missing religion", and every other row. **On load**, a name is checked against the reference's eight built-ins only: the seven built-ins appended 2026-10-12 (below) did not exist when an older archive's names were chosen, so a row named e.g. "Spirit Ways" opens; creating or renaming to any built-in name is refused. |
| `religions[].base_key` | string | MUST | One of the built-in religion keys (`cartalith_civ::roster::CIV_RELIGIONS`: the reference's eight, plus `one_god`, `revealed_law`, `covenant_folk`, `the_path`, `mysteries`, `spirit_ways`, `god_king` since 2026-10-12). **The engine behaviour of the religion is its base's**: every consumer (belief diffusion, the relations faith term, the religious power axis) reads `base_key` in place of `custom:<id>`. |
| `religions[].colour` | array of 3 integers `[0,255]` | MUST | Display swatch only; nothing simulated reads it. |
| `religions[].notes` | string | MAY | Free text, at most 4000 characters; omitted when empty. |
| `religions[].axes` | object | MAY | **Since 2026-10-24 (FH-R2 R2-3).** The religion's own beliefs, as overrides of its base's profile: members `object`, `exclusivity`, `membership`, `institution` (each a value key string, e.g. `"membership": "birth"`) and `locus` (a list of value keys; this implementation writes one). Only overridden axes are present; an absent member is "as base". **Omitted entirely when nothing is overridden**, so an archive with no edited religion is byte-identical to the R1 format. Value keys are the `AxisValue::key()` strings of `cartalith_civ::religion_profile`. A reader MUST treat an unknown member, an unknown value key or a wrongly typed value as "as base" for that axis alone (this implementation warns, naming the religion and the axes); it MUST NOT drop the row for it. Overrides on a row whose `base_key` is `"none"` are discarded on load (no app path writes them). |

A reader MUST treat an absent document as "no custom religions" and MUST NOT
warn about it. A row with id `0`, a duplicate id, an unknown `base_key` or an
invalid name is dropped and the rest open (§6.4a rung 3); this implementation
warns with the count.

**Built-in vocabulary grown, 2026-10-12 (FH-R2 R2-1, Ruling CG item 3).**
Seven religion keys were appended to the built-in vocabulary (append only:
the reference's eight keep their keys). No `format_version` change: nothing is
written differently unless a user picks a new religion. **Forward
compatibility, disclosed:** an older build opening an archive whose faction
`religion` (§9.2) is one of the seven preserves the key (§9.2's MUST) and reads
it as an unknown religion, which its belief model seeds as no faith; a
`religions[]` row whose `base_key` is one of the seven is an unknown base to
that build and is dropped on open, leaving its factions `Missing religion`.
Fresh worlds never default to the seven (`civ_default_religion`), so neither
happens without a user's pick. An unknown member on a row is ignored. A document that
does not parse costs itself only, with a warning.

**Religion profiles and coexistence, 2026-10-18 (FH-R2 R2-1 remainder and
R2-2, Ruling CJ). Nothing in this document changes.** Each built-in religion
now has a structural profile (`cartalith_civ::religion_profile`: exclusivity,
membership mode, locus, institutional form, the canvas TYPE), and the belief
model reads it (retention by membership mode, competition by exclusivity and
membership, a trade-diaspora influx). The profile is **engine vocabulary, not
saved data**: no member is added to a `religions[]` row or to the roster, and
an archive written before or after is byte-identical. A custom religion still
behaved exactly as its `base_key`, profile included, until R2-3 (below). The belief layer
itself was **not persisted** until 2026-12-07 (§9.11 since), so R2-2's changed
diffusion output reached no saved file then; an older build opening an archive
ignores §9.11's member and runs its own model when the user next presses Run.

**Custom religion beliefs, 2026-10-24 (FH-R2 R2-3, `FH_R2_PLAN.md` Q6's
default under Ruling CW).** The additive `religions[].axes` member above.
Older builds ignore it (an unknown member on a row is ignored, §6.3), so they
open the religion as its base exactly; a re-save from such a build drops the
member. The belief layer reads only `exclusivity` and `membership`, in the
territory of factions holding the religion; the other three are recorded.

**A dangling reference** — a faction whose `religion` is `custom:<id>` with no
such row (or a malformed `custom:` key) — MUST be preserved on write-back, MUST
NOT be re-pointed at a built-in, and behaves as `"none"` (no religion) in the
engine; this implementation shows it as "Missing religion (custom:<id>)" and
warns once per faction on open.

### 9.10 `entities/town_layouts.json` — frozen town layouts

**Written since 2026-11-22** (`TOWN_LAYOUT_SAVE_SCOPE.md`, Rulings GZ and HA). **Normative**: this section is the
specification; `cartalith_civ::town_freeze` (the codec) and `cartalith-godot`'s `town_layout_bridge.rs` (the slot) are
this implementation of it. Engine-owned (`ENGINE_OWNED_SLOTS`). **Additive, no `format_version` change**: written only
when at least one town is frozen, so a world with none (every archive written before this section) re-saves byte for
byte, and an older reader ignores it (§6.3).

**What it is for.** A town layout is generated on demand from the world under the town, the place editor, the
`urban_*` switches, the rules and the generator's own code; any of them can move a town with no change to its
settings. A town a user has marked (a point of interest, a label, an icon or a saved measurement placed in it: Ruling
HA's Q6) is **frozen**: its drawn geometry is stored here as integer vector data and drawn from here in preference to
generating it, so the marks stay on the houses and streets they were placed on. A town not frozen has no row and is
generated exactly as before.

```json
{ "version": 1,
  "towns": [
    { "id": 12,
      "frozen": { "year": 412, "pop": 2207 },
      "recipe": { "rules_version": 1, "switches": { "urban_riverbank": true }, "seed": 2918471, "cell": [104, 57],
                  "pop": 2207, "site_kind": "river", "wall_style": "palisade", "walls": true, "fortified": false,
                  "culture": "", "faith": "", "specialisation": "", "variant": 0,
                  "rules": { "preset": "" }, "site_hash": "9c1e0d2b44a1f3e7" },
      "enc": "q10d1",
      "layout_hash": "a41f33b0c2d9e671",
      "geom": { "box": [17000, 12500], "orient": "0000000000000000", "pin": [8500, 6250], "strs": ["lane", "..."],
                "nodes": [...], "edges": [...], "buildings": { "poly": { "n": [...], "d": [...] }, ... }, ... },
      "anchors": [ { "poi": 4, "kind": "building", "fid": 211, "off": [12, -8], "tag": "house|market", "at": [104620, 57310] } ] } ] }
```

| Member | Type | Required | Meaning |
|---|---|---|---|
| `version` | integer | MUST | `1`. A reader that meets a greater one keeps the whole document verbatim (below). |
| `towns[].id` | integer | MUST | The settlement's stable id (§9.1 `settlements[].id`). Rows are written in ascending `id`, unique. |
| `towns[].frozen` | object | MAY | `year` (the timeline year shown when it was frozen) and `pop` (the settlement's population then), integers. |
| `towns[].recipe` | object | MUST | How the town was made, as plain values: `rules_version` (this implementation's `URBAN_RULES_VERSION`), `switches` (each `urban_*` name to the value **in effect** for the layout; **a switch absent from `switches` MUST be read as off**, so a build that adds a switch does not make every older town differ), the generator seed, `cell`, `pop` (clamped as generated), `site_kind`, `wall_style`, `walls`, `fortified`, the place-editor fields (`culture`, `specialisation`, `variant`, and `age_override` / `walls_override` when set), the ruling faction's rite `faith`, `rules` (`preset`, plus `table`, each rules field to the 16-hex bit pattern of its `f64`, when the town's rules are not the defaults), and `site_hash` (16 hex, FNV-1a 64 over a canonical stream of the world-derived layout context: site box and stretch plan, water mask, river path, terrain, route ends, primary paths). A reader uses it only to say **why** a town differs; it is never used to regenerate silently. |
| `towns[].enc` | string | MUST | `"q10d1"`: coordinates in the layout's local metres at a **0.1 m quantum** (integers, `round(v * 10)`), vertex lists delta-coded. A reader that does not know the value keeps the row verbatim. |
| `towns[].layout_hash` | string | MUST | 16 lowercase hex: FNV-1a 64 over the canonical text of `geom` (compact JSON, keys sorted, as written). A writer MUST compute it from that text; a reader MUST check it before serving the row. |
| `towns[].geom` | object | MUST | The drawn town (below). |
| `towns[].anchors` | array | MAY | Where each point of interest inside the town sits, keyed by its `pois.json` id (`poi`): `kind` (`building`, `plot`, `street`, `gate`, `bridge`, `plaza`, `market` or `ground`), `fid` (the feature's index in its `geom` array; absent for `plaza` and `ground`), `off` (offset from the feature's anchor point in the feature's own axes, 0.1 m integers), `tag` (the feature's class, for same-kind matching after a re-lay), `at` (the pin's grid position when anchored, thousandths of a cell), `u` (street only: position along the segment, per mille) and `det: 1` when the last re-lay found no match for it. Omitted when empty. Labels, icons and measurements are anchored from their positions at re-lay time and store nothing here. |
| `towns[].manual` | integer | MAY | `1` when the user froze the town by hand ("Freeze this town"). |

**`geom`.** Integer arrays and a few strings only. Keys: `box` (`[wm, hm]`), `market`, `pin` (points `[x, y]`), `orient`
(the exact `f64` bit pattern, 16 hex: it rotates the whole town about `pin`), `site_kind`, `wall_spec`, `market_prov`,
`scalars` (seven exact `f64` bit patterns: street length, housed population, target length, reach, target population,
age, river width), `real` (`[uses real water, uses real terrain]` as 0/1), `water`, `river`, `route_ends`, `mask_runs`
(the water mask's rectangles, corner pairs), `bridge_pt`, `bridges` (`[x, y, dx, dy, class]` each, the direction at
1e-4), `ford`, `harbour_pt`, `harbour` (`piers`, `mole`, `pt`), `nodes` and `edges` (the street graph as a node table
and `[a, b, class, width]` quadruples: a segment's id is its index), `blocks`, `block_plaza`, `plaza` (`c`, `poly`,
`kind`), `parcels` (`poly`, `cls`, `tone`, `district`), `buildings` (`poly`, `ridge`, `kind`, `district`, `court`,
`tone`, and `intra` on a walled town), `wall` (`ring`, `style`, `gates` as `[x, y, water]`, `spurs`, `centroid`,
`fort` with `trace` and `ravelins`), `citadel`, `hug` (the wall hug's outcome), `markets` (`poly`, `c`, `name`), `farm`
and `details` (columns: `kind`, geometry type `g` 0 point / 1 segment / 2 polygon, `pts`, sparse `rr` and `orchard`),
`faith` (one object per place of worship) and `strs`, the row's own **string table**: every class, district and kind
attribute is an index into it, so a later build that renames a string cannot relabel a frozen town.

A single vertex list is `[x0, y0, dx1, dy1, ...]`, the first vertex absolute. A list of lists is `{"n": [vertex count
of each], "d": [...]}`, one stream for all of them: each list's first vertex is a delta from the previous list's last
vertex, its second and third are deltas, and from the fourth on each vertex is the residual from the parallelogram
prediction `p[k-1] + p[k-3] - p[k-2]`. Tones are integers at 1e-3. Fields the drawing does not read (building and lot
ids, the harbour quay and defence, the citadel's approach, the fort's bastions and moats beyond its trace and ravelins,
`parallel_*`) are not stored.

**MUST.** A writer MUST write the member only when a town is frozen (or a document was kept verbatim, below); MUST
write it as compact canonical JSON (sorted keys, integers, no whitespace) with rows in ascending `id`, so a load then a
save is byte-identical; MUST NOT write a row whose `layout_hash` it did not compute. A reader MUST serve a readable
row in preference to generating that town and MUST NOT replace it without the user's explicit action (this
implementation's "Re-lay with current rules", which lays the town out with the current rules, moves every mark
inside it to the same kind of feature where one is found and **never deletes one**: a mark with no match stays where
it is and is listed). A reader MUST keep and write back a row it cannot use.

**Reading, by the damage ladder (§6.4a).**

| Damage | Result |
|---|---|
| Member absent (every older archive) | No frozen town; every town is generated; marks keep their absolute positions. No warning. |
| `version` greater than known, or no `version`/`towns` | The whole document is kept verbatim and written back untouched; every town is generated; one warning. While it is held no town can be frozen. |
| Not valid JSON | `cartalith-io` skips the entry with a warning (§6.4) and a writer refuses to write invalid JSON, so the document is lost on the next save; every town is generated. (The rule that keeps a document verbatim cannot keep one that is not JSON.) |
| A row with an unknown `enc`, a `layout_hash` that does not match `geom`, a missing member or an out-of-range index | That row is kept verbatim, its town generated this session, one warning naming the row; the other rows are used. The row is replaced only by the user freezing that town again, never by an automatic placement. |
| A row with no `id`, or a second row with the same `id` | Kept verbatim and written after the others; warned. |
| An anchor whose `poi` no longer exists, or whose `fid` is out of range | Dropped and counted in one warning; the town is unaffected. |
| A row whose settlement no longer exists | Kept verbatim (Ruling HA Q11), reported by "Check frozen towns". |

**Older build, newer save.** A build before this section ignores the member, draws generated towns and keeps every
mark at its absolute position; **a re-save from it drops the member**, so the freezing is lost, never a mark or its
note. **`pois.json` is unchanged** by anchoring: a pin does not know it has an anchor, and §13.3.4's `poi` ids are not
touched.

**Sizes, measured 2026-11-22** (TL-1 census: 64 towns of seeds 483920 and 912345 at 384 columns, deflated rows): see
`TOWN_LAYOUT_SAVE_SCOPE.md` TL-1 and `STATUS.md`.

### 9.11 `entities/belief.json` — the belief layer

**Written since 2026-12-07** (Ruling EA item 1, 2026-11-01: *"Your saved simulation"*). Engine-owned: the payload is
`CivData::belief`, the per-settlement religion shares a diffusion run (CIVIL ▸ Religion's Run, `civ_belief_run`)
left, which `project_bridge.rs` writes and restores (`BeliefDoc`) and lists in `ENGINE_OWNED_SLOTS`. **Additive**:
written only when a run's layer is still current (`CivData::belief_current`: no settlement added, deleted or moved to
another faction, and no faction religion changed since the run), so a world nobody simulated, and every archive
written before, carry no such member and are byte-identical to before. No `format_version` change. Pilgrimage sites
(Ruling IW Q7, `landmark_pilgrim_belief`) count their towns from this layer, so they survive a reload with it.

```json
{
  "religions": ["none", "sun_cult", "...the other CIV_RELIGIONS keys"],
  "settlements": [7, 8],
  "shares": [[0.0, 0.97, 0.03, ...], [0.0, 0.0, 1.0, ...]]
}
```

| Member | Type | Required | Meaning |
|---|---|---|---|
| `religions` | array of strings | MUST | The share columns, each a built-in religion key (`cartalith_civ::roster::CIV_RELIGIONS`), in the order the writer used. A reader maps columns by key, so a column order or a vocabulary grown since (a key absent here reads 0) still opens. |
| `settlements` | array of integers | MUST | Each row's settlement `tid` (§9.1), in `settlements.json`'s order. The layer is positional over the settlement list. |
| `shares` | array of arrays of numbers | MUST | One row per settlement, one fraction per `religions` column: the share of its people holding that faith (f64, written shortest-round-trip and read back exactly). |

A reader MUST treat an absent document as "no belief layer" (the state of a fresh world) and MUST NOT warn about
it. It MUST NOT re-align a layer to other settlements: a document whose `settlements` are not the restored list's
tids in the same order, that names a religion key the reader does not know, that has a row of the wrong width or a
non-finite share, or that does not parse, restores **no** layer, and this implementation warns once (the user runs
the simulation again; the model is deterministic). The layer's staleness key is not stored: a writer writes only a
current layer, so the reader re-derives it from the restored roster and settlements.

**Older build, newer save.** A build before this section ignores the member (§6.3) and opens the world with no belief
layer, as it always did; a re-save from it drops the member.

---

## 10. `history/` — recorded past states

### 10.1 `history/timeline.json`

```json
{
  "year": 412,
  "years": [
    { "year": 0,   "settlements": [ /* §9.1 settlement objects */ ],
                   "ways":        [ /* §9.3 road objects */ ] },
    { "year": 120, "settlements": [], "ways": [],
      "institutions":    [ { "ag_tech": "", "government": "" },
                           { "ag_tech": "iron_plough", "government": "monarchy" } ],
      "place_overrides": [ { "tid": 7, "walls": true, "age": 320,
                             "traits": ["fortified"], "specialisation": "port" } ] }
  ]
}
```

| Member | Type | Required | Meaning |
|---|---|---|---|
| `year` | integer | MUST | The **currently selected** year cursor. `0` if no year has been recorded. |
| `years` | array | MUST | Recorded snapshots. MUST be sorted ascending by `year`; a reader MUST sort them if they are not. `year` values MUST be unique. |
| `years[].year` | integer | MUST | |
| `years[].settlements` | array | MUST | The settlements as they were, using §9.1's object shape exactly. Ids are the same stable ids, which is what makes "the same settlement, renamed" distinguishable from "a different settlement". |
| `years[].ways` | array | MUST | The roads as they were, using §9.3's `roads[]` shape. |
| `territory_year` | integer | MAY | Added 2026-09-24 (owner Ruling AT). The recorded year whose snapshot the live claim grid (`rasters/territory.i32`) last came from; the timeline strip's "territory holds at …" names it. Absent when the grid came from no snapshot — a fresh world, a recompute, a cleared map — and in every earlier archive. A reader MUST ignore a value that names no year in `years`. |
| `years[].institutions` | array of `{ag_tech, government}` | MAY | Added 2026-10-06 (`OUTSTANDING_WORK.md`'s "record each year's institutions" row). Each faction's ag-tech and government keys as they stood when this year was recorded from live state, **indexed by faction id** (index 0 is the "Unclaimed" row, kept so the index is the id). Both keys are the roster's own, stored verbatim. **Absent means "not recorded": a reader MUST treat the year as taking today's roster**, which is how every earlier archive, and every year the collapse/recovery run writes, reads. A writer MUST omit the member rather than write `[]` for "unknown", because `[]` means "recorded, no factions". A reader MUST read a blank key, or a faction id past the end of the array (added after the year), as today's for that key. |
| `years[].place_overrides` | array | MAY | Added 2026-10-06. The place editor's overrides as they stood when this year was recorded, one row per settlement that had any: `tid` (MUST; the settlement's stable id), and MAY `walls` (boolean; absent = "auto"), `age` (integer; absent = auto-inferred), `traits` (array of strings; absent = none), `specialisation` (string; absent = none). Only these four fields -- the ones the military reading consumes -- are recorded; history, culture, rules preset and variant are not. **Absent member = not recorded (today's overrides); present = recorded**, and then a settlement with no row had no override, so `[]` is a real answer ("none") and a reader MUST NOT fall back to today's for it. A writer MUST omit the member when the year was not recorded from live state. The two members are independent: a year may carry either, both or neither. |
| `years[].collapse_flags` | array of `{tid, fortified, ruins}` | MAY | Added 2026-11-12 (landmark Ruin and Destroyed fortress, `LANDMARK_GENERATION_SCOPE.md` M9). The collapse/recovery run's per-settlement status for this year, keyed by the settlement's stable `tid` (`TimelineSnapshot::collapse_flags`): `fortified` (walled) and `ruins` (left in ruins), both booleans defaulting to `false` on read. **Absent member = not recorded** -- every earlier archive and every year not written by a collapse run -- and a reader MUST treat a `tid` with no row as "not recorded", never as `fortified: false, ruins: false`; a row of two `false`s is a recorded "intact". A writer MUST omit the member rather than write `[]` (which would read as "recorded: nothing flagged"). Before this member an in-memory-only table, so a reload dropped it and Ruin could not be built. |

A snapshot is a **frozen copy**, not a reference: editing a settlement today
must not rewrite history.

**Byte-identity for old files.** A timeline in which no year carries
`institutions` or `place_overrides` is written exactly as before they existed,
and an archive written before them reads back with neither -- the reading of a
past year then uses today's roster and overrides, as it always did. A year
created by carrying an earlier year forward inherits that year's two members
(its settlements are that year's), and overwriting a year from live state
replaces them with the live state's. A malformed value in either member fails
the whole `timeline.json` parse, as a malformed `settlements` row does.

Writers SHOULD bound the number of recorded years. This port caps it at 2000;
the cap is a writer policy, not part of the format, and readers MUST accept any
number.

### 10.2 `history/territory/<year>.i32`

One entry per recorded year that has a territory snapshot, where `<year>` is
the corresponding `year` value from `history/timeline.json`. Content and
validation are exactly §8's: `GW × GH` little-endian signed 32-bit integers,
row-major, faction id per cell, `0` = unowned. **Always the plain dump** —
§8.2's shuffle does not reach this directory, so a history entry has no
second spelling to go with the one grammar below.

**`<year>` has exactly one spelling.** It is the year's *canonical decimal*
form, and nothing else:

```
<year> ::= "0" | ["-"] ("1".."9") {"0".."9"}
```

That is: an optional leading `-` for a negative year, then digits with no
leading zero, and `0` written as the single character `0`. A leading `+`, a
leading zero (`007`), a decimal point, an exponent (`4.0e2`), a thousands
separator and surrounding whitespace are all **invalid names**, and a reader
MUST treat an invalid name as an unrecognised entry (§6.3) — ignore it, and
report it.

This is a rule about *names*, not about numbers, which is why §14.2's
"`1`, `1.0` and `1e0` are the same value" does not reach it: an entry name is
matched, not parsed, and two spellings of the same year are two entries
claiming one snapshot with no rule about which wins. Requiring one spelling
means the match is a string comparison in any language, and a year present in
`timeline.json` maps to at most one entry.

**Why this is not inside `timeline.json`.** A territory raster for a 512×512
world is 262 144 values. As a JSON array that is roughly 600 kB of text per
recorded year, parsed by a JSON parser; as a binary entry it is 1 MiB that
deflates to a few kilobytes, read by a typed-array view. At 4096² the JSON form
is tens of megabytes per year and is not viable in a browser. It is a raster,
so it is stored the way rasters are stored — and it is a *past* raster, so it
is not in `rasters/`.

A year listed in `timeline.json` with no corresponding territory entry is
valid; it means that snapshot recorded no territory. A territory entry whose
year is not listed in `timeline.json` MUST be ignored.

### 10.3 `history/events.json` — events imported onto the timeline

Added for Ruling GD (`CHRONOS_TIMELINE_DESIGN.md` §5, CT-5). **MAY**: a writer omits the member when no event was imported, an older reader ignores it (§14.3), and every older archive is unchanged. Engine-owned (its payload is `VaultSession::events`, so the shell does not round-trip it as text).

| Member | Type | Required | Meaning |
|---|---|---|---|
| `version` | integer | MUST | `1`. |
| `next_id` | integer ≥ 1 | MUST | The next row id to issue. Ids are issued by the writer and **never reissued**, even after a row is removed. A reader that finds a row id at or above it MUST treat `max(row id) + 1` as the counter. |
| `events` | array | MUST | The imported rows, below. |

Each row: `id` (integer, MUST), `entity_kind` + `entity_id` (the map item it belongs to, §13.3.4's vocabulary, MUST; **or** `entity_kind` `"world"` with `entity_id` **absent**, since 2026-12-06: an event imported as the world's own, belonging to no item, deduplicated by kind, normalised name, start and end; a reader before that date drops such a row as malformed, the 10.1 tolerance), `kind` (`event`, `period`, `point` or `marker`, MUST), `start` (integer **engine year**, `epoch_offset` already applied, MUST), `start_month` / `start_day` / `end` / `end_month` / `end_day` (MAY, **absent when unknown**, never `0`), `color`, `group`, `description` (MAY), `title` (MUST), `vault_id` + `relative_path` + `line_key` (where it came from; `line_key` is the hash of kind, start date, end date and name as written in the note, MUST), `epoch_offset` (integer, MUST), `private` (boolean, MAY, absent = false: the source note was private, so the row is hidden from the assistant and from exports) and `source_removed` (boolean, MAY, absent = false: a re-sync found the line gone from the note; the row is kept). Months and days use the 365-day calendar of `cartalith_vault::chronos::MONTH_DAYS`.

**Tolerance.** A malformed row costs that row and is reported; it is not a reason to refuse the document (§10.1's rule). An unreadable document leaves the project's events empty and says so. The imported list **never overrides** a snapshot: it is read-only context beside `years[]`.

**An import never edits the note it read.** Tests: `cartalith-vault` `timelines::tests::import_offsets_dedups_and_undoes`, `events_doc_round_trip_and_tolerance`, `resync_added_removed_changed`.

---

## 11. `annotations/` — marks on the sheet

### 11.1 `annotations/labels.json`

```json
{
  "labels": [
    { "x": 104.5, "y": 57.25, "name": "The Broken Coast",
      "angle": 0.0, "arc": 0.0, "size": 16.0,
      "font": null, "color": null, "size_mode": "zoom" }
  ]
}
```

`x`/`y` are fractional grid coordinates: the **point** the label is drawn at,
where cell `(i, j)` spans `[i, i + 1) x [j, j + 1)` and its centre is
`(i + 0.5, j + 0.5)`. This implementation has always written hand-placed labels
in that frame (the click point), so no stored label is migrated. Two producers
that are not saved here did not use it until 2026-09-28 and were corrected at
the source: generated labels (anchored at a cell's corner, half a cell up and
left of their feature; they are re-run, never saved) and the flat-layout
import (§15), whose reference stores `state.labels` in the frame it draws at
`x + 0.5` -- the importer now adds the half cell. A project saved from a flat
import before that date carries those labels half a cell up and left, and
nothing in the document distinguishes them from hand-placed ones, so they are
not migrated. `angle` is the baseline rotation in
degrees (`label_bridge::handle_circles` converts with `angle * PI / 180`; `MapLabel::angle` and the legacy importer carry the value through unchanged). `arc` bends the baseline; `0` is straight. `size` is the type size.
`font` and `color` are `null` for "use the renderer's default" — a reader MUST
NOT substitute a concrete default on load, because doing so would freeze
today's default into the file. `color`, when present, is a CSS colour string.
`size_mode` is `zoom` (the default) or `fixed`; an absent or unrecognised value reads
as `zoom`. **The meaning is this shell's, which is the REVERSE of the
reference's spelling** (verified at `project_bridge.rs::label_size_mode_key` /
`label_size_mode_from`, which write and read exactly these two strings, and at
`map_overlay.gd::_label_unit`, which gives them their behaviour): `fixed` is a
label that holds a **constant on-screen size** at every camera zoom, and `zoom`
is one that **grows with the map** like text printed on the terrain. The
reference's own `sizeMode` uses the same two words the other way round
(`'zoom'` constant on-screen, `'fixed'` grows with the terrain; see
`cartalith_civ::labels::LabelSizeMode`). A reader of this document who knows the
reference MUST NOT carry its meaning across: the string is the same, the
behaviour is not. Native saves store the two words as-is and never translate them; **the legacy importer does migrate** (Ruling BW item 2, 2026-10-10): the reference's `'fixed'` becomes this shell's `zoom` (grows with the map) and the reference's `'zoom'`, an absent value or any other string becomes `fixed` (constant on screen), so an imported label behaves as it did in the reference. §15.5 says what the
flat-layout import does with the reference's spelling.

Array order is significant — it is draw order.

`joined_lakes` (optional, boolean; added 2026-12-23, R1.5 OG-11d) stands beside `labels`: `true` when the lakes of this
planet are counted over its date line, so that a lake there is one lake with one name. Since 2026-12-27 the same flag gives a mountain range and a
river that cross the line one name each, their edits found the way a lake's are. So a planet that already carries the
flag, saved by a build of 2026-12-23 to 2026-12-26, shows the joined range and river names as soon as it is opened,
not only after a regenerate; its edits are kept. Generated labels are not saved, but
their names follow from that count, and `auto_overrides` (the user's edits of them) are keyed `class|generated name|x|y`.
Written only for a planet and only when `true`; a planet with it writes this document even when it holds nothing else.
**Absent means the older count**, a lake for each side: a reader MUST keep it, so that the names stay as they were, until the
world is generated again or turned. A reader that does not know the member loses no edit.

The key of an edit in `auto_overrides`, and of a lake's lock in `style.locks`, is its **origin**: the label the user gave it
to. A writer MUST NOT file it anew when the label is called otherwise or its lake is gone. This implementation shows a lake's
edit on the label of the lake its origin stands on (`label_bridge/lake.rs`), and lists it as waiting while there is none or
another edit has that label. `quiet` (optional, `[x, y]`; added with it) on an edit: the user reset the label at that point
while this edit waited on the same lake, so it waits on while its origin and the point are on one lake. Omitted when not
set; a reader that drops it shows the edit there again and loses nothing.

### 11.2 `annotations/icons.json`

```json
{
  "icons": [
    { "x": 40.0, "y": 12.0, "family": "feature", "slot": "mountain",
      "set": null, "scale": 1.0 }
  ]
}
```

`family` is one of `settlement`, `feature`, `poi`, `custom`, `seamarks`.
`slot` names the symbol within that family. `set` is the custom set name and
is non-`null` only when `family` is `custom`. `scale` is a per-instance size
multiplier, `1.0` for a plain click placement.

**`origin`** — optional, added 2026-09-06 under owner ruling 14. One of
`manual` or `generated`. **It is omitted when the icon is hand-placed**, so an
existing document re-serialises byte-identically and no project is silently
rewritten on open (§6.2). Therefore:

- **absent means `manual`** — a document written before the member existed
  predates generated icons having anywhere to be recorded, so hand-placed is
  the only honest reading and never "unknown";
- **`generated` marks a row the automatic placement owns**, and is the marker a
  regenerate needs to replace only its own rows;
- **an `origin` that is neither takes `family`'s answer below and costs its
  row** — a row a reader cannot classify cannot be routed by the regenerate the
  field exists for. Case-sensitive: `"Manual"` is unrecognised. A reader MUST keep an icon
whose `slot` it cannot resolve, and render a placeholder — dropping it
silently loses the author's work over an art-pack mismatch.

**`seamarks` was missing from that list until 2026-09-06, and this port
writes it.** It is the port's own fifth family (owner ruling 2026-09-02), so
the reference writes no icon with it and a reference export can carry none —
but a project saved by this build can, and under the `family` rule below a
reader working from the old four-name list would have dropped every sea mark
in it.

**`family` takes the opposite answer to `slot`, and both are §6.4a.** An
unresolvable `slot` has a stated substitution (the placeholder above) and is
rung 1; a `family` outside the list has none — there is nothing to place the
icon in and every consumer indexes by it — so it is rung 2 and costs its
element. **This build skips that icon, keeps the rest of the array, and reports
the skip**, and MUST NOT read it as `feature` or as any other family:
guessing puts the icon under art the author never chose, which is §6.4a's
"inventing the world" rather than reporting a gap.

> **OPEN — this describes behaviour, and was briefly written here as a `MUST`.
> Downgraded 2026-09-06, unresolved, pending the owner.** §13.3.5 answers the
> *same-shaped* question the opposite way for vault links: *"A reader that cannot
> use a link keeps it, reports it, and writes it back byte-equivalent."* An icon
> row is not information-free either — `x`, `y`, the family text, `slot`, `set`
> and `scale` all survive an unknown `family` and could be held inert exactly as
> `LinkKind::Unknown` holds a kind. **The concrete cost of the skip:** a later
> build adds a sixth manual family, a user saves in it, opens in this build and
> saves — every icon of that family is gone permanently. Two lanes of one batch
> reached opposite dispositions on this, and a cross-lane verification pass
> caught it; **no shipped behaviour changed either way**, so what is at stake is
> whether the format blesses a lossy round trip. That is an owner call. An absent `family` member
is the same case, since it resolves to no family either.

`scale` is rung 1 with a stated substitution: a reader MUST read an absent,
zero or negative `scale` as `1.0`, the value a plain click placement writes.

Array order is draw order.

### 11.2a `annotations/pois.json`

*Added 2026-11-14 (owner Ruling EW item 4, CL-11: "Yes, user-placed POIs", which reverses CV-01). **Optional**, a new slot.*

```json
{
  "next_id": 4,
  "pois": [
    { "id": 1, "x": 184.62, "y": 140.96, "kind": "tavern", "name": "The Gilded Mug" },
    { "id": 3, "x": 190.0,  "y": 150.5,  "kind": "well" }
  ]
}
```

A **point of interest** is a mark the *user* placed (a tavern, a shop, a smithy...). It is not generated, nothing simulated or
generated reads it, and it carries no simulation meaning. Members:

- `id` — an integer `>= 1`, **issued by the writer and never reissued**: it is the identity a vault note binds to
  (`entity_kind` `poi`, `entity_id` = this `id`, §13.3.4), so a move or a rename keeps the note. `0`, a missing `id` and an
  `id` already used by an earlier row are unreadable (below).
- `x`, `y` — continuous grid coordinates (a click's own, like an icon's), finite and inside the grid.
- `kind` — one of `tavern`, `shop`, `smithy`, `temple`, `shrine`, `guild`, `gate`, `well`, `ruin`, `camp`, `mine`, `other`.
  **An unknown value is not read as `other`**: it costs its row (§6.4a rung 2), because guessing would relabel a place the
  author named.
- `kind_name`, `free_label` — *added 2026-11-15 (Ruling FD, `archive/PIN_PALETTE_SCOPE.md` PP-2), both optional.* `kind_name` is the pin's
  real kind when it is **not** one of the twelve above: any icon name of the pin sets (`waterfall`, `capital`, `inn`...; the
  62 in `cartalith_civ::poi::KIND_NAMES`, a test compares them with `icons/pins/{glyph,painted}/`). It wins over `kind`; the writer
  then writes `kind: "other"` beside it so a build from before this member still opens the row (as the question mark). A
  `kind_name` outside the list costs its row like an unknown `kind`. **Omitted when the kind is one of the twelve**, so a world
  whose pins are all legacy kinds re-serialises byte for byte. **`inn` (since 2026-11-15, PP-7) is a thirteenth legacy kind in the
  engine (`PoiKind::Inn`) but not a thirteenth `kind` key: the writer keeps `kind: "other"` + `kind_name: "inn"`** (`PoiKind::is_original_wire_key`),
  so the format is unchanged, an older build still opens the row, and a save made by the kind-name path loads and re-saves identically (test
  `an_inn_saved_by_the_kind_name_path_loads_as_inn_and_re_saves_byte_for_byte`); the reader also accepts a bare `kind: "inn"` (test `a_save_from_before_kind_names_opens_unchanged_and_re_saves_byte_for_byte`).
  `free_label` is the user's own words for the kind ("Beehives", at most 60 characters), legal only with the `other` (question
  mark) or `notice` (exclamation mark) kind; a row pairing one with any other kind is unreadable and dropped. **Omitted when none.**
- `name` — the user's text. **Omitted when the user gave none** (an empty string is not a name; an unnamed point of interest
  is shown by its kind), and a reader MUST treat an absent `name` as unnamed, never as a default word.
- **Custom pins** (*added 2026-11-16, Ruling FP; `archive/PIN_PALETTE_SCOPE.md` "Custom pins"*). A pin's `kind_name` may be a **custom kind id**,
  `custom-<slug>-<8 hex>` (`<slug>` 1 to 32 of `[a-z0-9_]`; `cartalith_civ::poi::is_custom_kind_id`). **Shape only is checked on
  read**: a hyphen never occurs in a built-in name, so a custom id can never equal one, and a well-formed id with no picture in this
  world is **kept** and drawn as the missing-icon marker, never read as another kind. `kind` is written `"other"` beside it (as for
  any non-legacy name), so a build from before this opens the row as the question mark. The id is content-addressed by the library
  (a hash of the pin's slot id, name, colour and normalised icon), so an edited pin is a new id and a placed pin keeps its picture.
- `custom_pins` (document level) — *added 2026-11-16, Ruling FP, optional.* The pictures of the custom kinds the points above use:
  `[{"id", "name", "color", "png"}]`, `id` a custom kind id, `name` the user's name (1 to 40 characters), `color` `#rrggbb`, `png`
  the icon as standard base64 of a PNG (at most 256 x 256 pixels and 256 KiB decoded; the library writes 128 x 128, the tip at the
  bottom-centre pixel). **Only the ids a point still uses are written**, in registration order. **Omitted when there are none**, so a
  world with no custom pin re-serialises byte for byte (test `a_world_without_custom_pins_writes_no_key_and_an_old_document_loads`).
  **Reading:** a row with a bad id, name, colour, base64 or PNG, or a repeated id, is skipped and **counted and reported**
  (§6.4a); the points that use it are kept and draw the missing-icon marker. A reader that does not know the member ignores it
  (§6.3) and shows those points as the question mark. The world's own copy is what draws in that world, **whether or not the user's
  asset library holds the pin** (the library is the user's, not the world's: it lives per install, and a world opened on another
  device has none).
- `next_id` (document level) — the lowest id the writer will issue next. A reader MUST resume from the larger of this and one
  past the largest id it read, so a deleted point of interest's id is never handed to a different one (its note link stays in the
  vault as an absent entity, §13.3.5). Absent or `0` reads as "from the start".

**Optional, and absent for every older save.** A writer MUST omit the whole member when there is no point of interest **and**
none was ever placed (`next_id` is still `1`), so a world that never had one re-serialises byte for byte. It MUST write the member
when the list is empty but `next_id` has moved, so a retired id survives a reload. A reader that does not know the member ignores
it (§6.3) and opens the project without the points of interest; this build, opening an older save, finds none.

**Reading.** A row with an unknown `kind`, a non-finite or off-grid point, `id` `0` or a repeated `id` (the first wins) is skipped,
**counted and reported**, and the rest of the array is kept (§6.4a). Array order is placement order (the order the program lists
them in; an undo that restores a deleted row restores its place). The undo history is not saved (as for every annotation).

Custom-pin tests (Ruling FP): `cartalith-civ` `poi.rs` `custom_ids_have_one_shape_and_never_equal_a_builtin`, `base64_matches_the_rfc_vectors_and_refuses_noise`; `cartalith-godot` `poi_bridge.rs` `custom_pins_round_trip_and_only_the_used_ones_are_saved`, `a_world_without_custom_pins_writes_no_key_and_an_old_document_loads`, `an_unreadable_icon_drops_the_picture_and_keeps_the_point`, `a_custom_pin_is_checked_not_repaired`.

Tests: `cartalith-civ` `poi.rs` `kinds_round_trip_and_an_unknown_key_is_refused`, `issue_id_never_reuses_a_live_id_or_zero`, `kind_names_match_the_icon_folders`, `kind_names_labels_and_free_labels`;
`cartalith-godot` `poi_bridge.rs` `the_member_is_omitted_until_a_poi_was_ever_placed`, `a_saved_document_round_trips_byte_for_byte`,
`unreadable_rows_are_dropped_and_counted_not_repaired`, `a_save_from_before_kind_names_opens_unchanged_and_re_saves_byte_for_byte`, `a_kind_name_and_a_free_label_round_trip`; the windowed probe `_cl11_probe.gd` leg D (a save with and without a
point of interest, the zip entry present only in the first, a reload keeping ids, kinds, names and positions).

### 11.3 `annotations/regions.json`

```json
{ "region": { "x": 10, "y": 20, "w": 128, "h": 96 } }
```

The current region-of-interest marquee, in whole cells, or `region: null` for
none. `x`/`y` is the top-left cell, `w`/`h` the extent in cells; the marquee
covers the cells `x … x + w − 1` and `y … y + h − 1`.

A reader MUST clamp it to the grid rather than reject it: `x` and `y` into
`[0, GW − 1]` / `[0, GH − 1]`, then `w` and `h` down to what remains inside the
grid from that corner. A marquee saved against a larger world is recoverable
that way; rejecting it would lose a selection over an arithmetic detail.

**A `w` or `h` of `0`, or negative, means no region.** After clamping, a reader
MUST treat a marquee with `w < 1` or `h < 1` as though `region` were `null`,
and MUST NOT widen it to a minimum of one cell. An empty marquee selects
nothing, which is precisely what "no region" means, and inventing a one-cell
selection the author never made would hand a subsequent crop or export a
region of its own choosing. Writers SHOULD write `region: null` rather than a
zero-sized rectangle.

### 11.4 `annotations/measurements.json`

```json
{
  "gw": 2048, "gh": 1024,
  "measurements": [
    { "mode": "distance", "value": 120.25, "unit": "km",
      "points": [[10.5, 4.0], [88.0, 12.25]] }
  ]
}
```

Readings the author chose to keep. Registered 2026-09-03; like
`entities/journeys.json` (§9.6) this is a slot an implementation whose ruler
lives in its user interface **carries** rather than models, and §6.5's text
rule is then the whole of what it has to get right.

`mode` names what was measured — `distance`, `bearing`, `area`, `radius`,
`section` or `vertical` in this port. `points` are the fractional grid cells
that were clicked, in click order, and are the substance of the entry: the
reading can be taken again from them, and nothing else in the document can.

`value` and `unit` are the single number the reading came down to, and they
are **optional together**. `unit` is one of `km`, `km²` as `km2`, `m` or
`deg`. A writer that has no single number MUST omit both rather than write a
zero, because `0.0 km` is a measurement and "no reading" is not. A reader MUST
tolerate a `unit` it does not recognise by showing the value with the
producer's own unit string rather than assuming kilometres.

**Lengths and areas are canonical km and km², never a display unit.** This is
the same rule §13.1 states for `mapWidthKm` and the reference app states for
itself (*"units: display-only. Canonical storage stays km"*): an
implementation that offers miles converts at the readout, and a file whose
numbers moved with a preference would be unreadable by anything but the
session that wrote it.

**`gw`/`gh` are the grid the points were clicked on**, with the same names,
the same meaning and the same obligation as `drafts/paint.json`'s (§12): a
point is a grid-cell coordinate, so a reader MUST refuse a document whose
`gw`/`gh` are not the world's rather than showing a reading over ground it was
never taken on. Refusing means declining to *display* it; a reader MUST NOT
drop the document from an archive it rewrites (§6.2).

---

## 12. `library/` and `drafts/` — the five caller-owned slots

**This section said "reserved… not written today", and stopped being true on
2026-08-31.** All four original slots are written, and since 2026-09-03 all four
restore; `library/settlement_types.json` joined them on 2026-09-21 and was
added here on 2026-09-24.
They share one property that sets them apart from every other slot, and it is
the reason they are described together: each is a document a *caller* decides
about — save a copy without my drafts, import a library from another project —
rather than one the engine emits on every save. A conforming reader MAY ignore
any of them; none is required to display a world.

| Slot | Carries | Notes |
|---|---|---|
| `library/assets.json` | asset-pack info, collections, custom slots, per-slot metadata and scatter rules | **Since format 3 (Ruling GW) the pictures the world uses are in the archive, under `library/art/<key>.png`, not in this document (§16.5); an item that has one carries `"h": "<key>"`.** The rest of this cell is what formats 1 and 2 said, and is still how a save without `library/art/` reads. **The item images are not in it.** The record carries each item's image *index*; the bytes those indices point at have no channel in this format. A restore therefore rebuilds every slot and zero items. **Since Ruling FR (2026-11-17) the shell MERGES this record into the device's library instead of replacing it** (`AssetDB::merge_library_file`: it creates slots the library lacks, fills only default metadata, unions collections, never removes or replaces an item; since 2026-12-30 what of it holds no picture is there only while the project is open, §16.5), so an opening world no longer presents an empty library, and the old "reader MUST report zero items" duty is met by there being nothing to report: the library's pictures are the device's own (`archive/ASSET_LIBRARY_SCOPE.md` §12). The record of a picture that is not on the device is kept for the next save (§16.5, "Re-saving"). A reader that has no device library of its own still rebuilds slots with zero items and MUST say so. |
| `library/travel.json` | every **custom** animal, vehicle, vessel and party preset | Stock entries are deliberately absent: they are read-only by construction and rebuilt identically on every launch, so storing them would store one build's constants. A restore replaces the custom half and leaves stock alone. |
| `library/settlement_types.json` | the user's settlement types: `{"types": [{"id", "name", "kind", "specialisation", "traits": [...], "walls", "age_mode", "age_years", "name_pool", "usage_count"}], "faction_defaults": {"<faction index>": "<type id>"}}` | Written by the shell's `SettlementTypeStore.document()`, only when there is at least one type or faction default. An **absent** slot means "no types" and clears the outgoing project's on open; so does a document that does not parse. A type row with no `id` is skipped. |
| `drafts/paint.json` | the three committed paint layers, each a sparse `[index, value, …]` pair list, plus `gw`/`gh` | An index means nothing without the grid: a reader MUST refuse a document whose `gw`/`gh` are not the world's, because a layer decoded against a different grid is a scrambled picture, not a smaller one. |
| `drafts/sculpt.json` | the uncommitted stamp stack as *recipes* (feature key, seed, stroke points, globals, that feature's controls, `hidden`), plus the armed feature and next stroke's seed | Recipes, not height deltas — that is what makes a draft non-destructive. Same grid rule as `paint.json`, for the same reason: a stroke point is a grid-cell coordinate. **`committed` (Ruling JT item 2, 2026-12-08)**: an optional boolean, `true` when the world's heightmap holds a committed sculpt (a commit bakes the stamps into `rasters/heightmap` and empties the stack, so the stack alone cannot say so). Written **only when `true`**, so a save of an unsculpted world, and every document written before the ruling, is byte-identical; absent reads as `false`. The shell reads it on open so the reopened world locks Generate for any other seed, size or type (Ruling JR, as Ruling LC item 12 narrowed it); a new world starts a fresh editor, so its save omits it, while a regenerate of the same world applies the strokes again and keeps it. An importer of another file's draft (`sculpt_restore_document`) MUST NOT take it: those commits are another world's. **Since 2026-12-22 (FX-08)**, each left out when empty: **`baked`**, what was committed to the ground, in order: `{op: "sculpt", stamps}`, `{op: "Center landmasses", offset}` (columns turned), or `{op}` with the name of an edit that cannot be applied again; **`unlogged`**, `true` when strokes were committed before the app recorded them **and** `baked` holds a sculpt commit (without one `committed` alone says it); **`layer`** `{documents, claims?}`, the settlement layer while "Center landmasses" holds it off the map: the entity documents by slot, already turned, and each recorded year's borders as runs. |

See §16.3 for what a restored sculpt draft still cannot do, and §16.5 for why
the binary half of the asset library stayed out.

**Pins in the asset library and in packs (Ruling FP, 2026-11-16).** A custom pin is a slot of the open `custom` family in the reserved set
`Pins` (`cartalith_assets::pins::PINS_SET`), so it needs no new family and no new slot here. Two additive fields carry what an icon lacks:
(1) `library/assets.json`'s per-slot `meta` gains an optional `color` (`#rrggbb`; **omitted when empty**, so a library with no pin
re-serialises byte for byte; a value that is not `#rrggbb` is read as absent); (2) an exported asset pack's `pack.json` gains an optional
top-level `pins` object, `{"<slot id>": {"name": "...", "color": "#rrggbb"}}`, keyed by the slot's id in `custom.Pins` (omitted when the
library has no pin; a reader that does not know it ignores it, as for `seamarks`). An entry with a bad colour, an empty name or no art in
`custom.Pins` is refused per entry (a warning; the art stays an ordinary custom icon), never repaired. The pack carries the pin's
**normalised** icon (128 x 128, tip at the bottom-centre), so a pack round trip re-imports to the same kind id. Which worlds use which
pins is `annotations/pois.json`'s `custom_pins` (§11.2a), not this slot: a world carries its own copies.

---

## 13. Root-level single documents

### 13.1 `params.json` — generation parameters

```json
{
  "cartalith": { "tect.seed": 24601, "climate.lat_n": 55.0, "use_gpu": false },
  "reference": { "tect": { "seed": 24601, "plates": 9 }, "seaLevel": 0.42 }
}
```

Two views of the same settings, both optional, neither authoritative over the
other for a reader that understands only one of them:

- **`cartalith`** — a flat map of dotted parameter keys to values. This is the
  vocabulary the native port's own generator reads back. It is flat and dotted
  precisely so that adding a parameter is adding a key, never restructuring a
  document.
- **`reference`** — the same settings under the HTML app's own nested names,
  for an implementation that speaks that vocabulary. It carries settings the
  `cartalith` view has no equivalent for and vice versa; neither is a superset.

A reader MUST read whichever view it understands and MUST preserve the other
verbatim on write-back (§6.2). A reader that understands neither MUST still
open the archive: `project.json` alone carries everything needed to *display* a
world, and `params.json` is only needed to *regenerate* one.

**`cartalith.world_name_typed`** (boolean, MAY; added 2026-12-27) says that
`project.json`'s `world.name` (§7) was typed by the user. A writer sets it to
`true` then and omits it otherwise. A reader that offers to rename generated
names MUST leave a typed world name alone; absent or anything but `true` means
the name may be a generated one. The flat layout carries it at
`state.cartalith.world_name_typed`.

**`params.json` does not repeat the grid.** `GW`, `GH`, `sea_level`,
`map_width_km`, `wrap_x` and `seed` live in `project.json` and only there. The
flat legacy layout stored them in both places; that is the kind of duplication
this tree exists to remove.

### 13.2 `appearance.json` — presentation

```json
{
  "quality": "quality",
  "look": "vibrant",
  "territory_opacity": 0.32,
  "overrides": { "sun_azimuth": 315.0 },
  "ramp": null,
  "npr": {},
  "biome_cols": [[90, 147, 184], [58, 122, 74], [12, 200, 77], "... 15 in all"]
}
```

Everything here affects only how the world is drawn. A reader MUST be able to
ignore this file entirely and still render the world with its own defaults; a
reader that applies it MUST NOT let anything in it change a generated value.
All members optional. `overrides` is a flat map of appearance keys to numbers,
layered over whatever base the reader uses. Unknown keys are ignored (§14.3).
This port writes `overrides` with its keys sorted, so saving the same look
twice writes the same bytes; a reader MUST NOT depend on the order.

**`biome_cols`** (added 2026-09-24, CA-19 / Ruling P) is the biome colour
table: exactly **15** entries, each `[r, g, b]` with integer channels in
`0..=255`, in biome-class order (entry 0 is class 1, the order of
`CART_BIOME_COLS` and of the Biomes legend). It is the whole table, not a
sparse list of edits, and it has the shape a saved-look preset file already
uses for the same field. The example above is truncated for display; a real
member has fifteen triples and no string.

- **Absent means the reference table** (`CART_BIOME_COLS`, reference HTML
  `CART_BIOME_COLS`). It never means a table of zeros or "keep whatever the
  reader had". A document written before the member existed is therefore read
  exactly as it always was, and a project opened over a session with edited
  colours opens at the reference table.
- **A writer SHOULD omit the member when the table equals the reference
  table**, and this port does. Absent already says "reference table", so
  writing it would be a second spelling of the same state, and every untouched
  project would stop being byte-identical to one written before the member
  existed. An edit that sets a class to its own reference colour is dropped by
  the same rule.
- **Refused whole.** A member that is not exactly 15 triples of integers in
  range (wrong length, a pair, `256`, `-1`, `2.5`, a string, an object) MUST
  NOT be applied in part. This port uses the reference table, adds a warning
  to `project_open`'s `warnings`, and still applies every other member of the
  file: a bad table costs itself only (§6.4a). `null` is read as absent.
- It records the user's edits over the reference table, as `overrides` records
  them over the tier. A saved look (appearance preset) that the session has
  loaded is not project state (see `appearance_preset` in `project_bridge.rs`),
  so its own table is not written here either.

### 13.3 `vault.json` — links out to a Markdown vault

A record of which external Markdown notes are attached to which entities in
this project. It is at the root rather than under `annotations/` because it
points *outward*, at files the archive does not contain, which is a different
kind of thing from a mark drawn on the map.

```json
{
  "version": 1,
  "vaults": [
    { "id": "vault_9f2c1a04bb37de51", "display_name": "Elaris" }
  ],
  "links": [
    {
      "link_id": "link_5c8e11a0d3f47b62",
      "entity_kind": "settlement",
      "entity_id": 42,
      "entity_label": "Nareth",
      "vault_id": "vault_9f2c1a04bb37de51",
      "relative_path": "Locations/Nareth.md",
      "selection": { "type": "heading", "value": "The Old Quarter" },
      "source_modified": 1787605785,
      "source_hash": "3b1f9c2a77e04d18",
      "imported_text": "## The Old Quarter\n\nNarrow streets.\n",
      "edited_text": null,
      "imported_data": {
        "frontmatter": { "type": "town", "population": "8420" },
        "fields": { "Founded": "412", "Size / Population": "8,420" }
      }
    }
  ]
}
```

#### 13.3.1 The document

| Member | Type | Required | Meaning |
|---|---|---|---|
| `version` | integer ≥ 1 | MUST | The **link store's own** version, `1` today. Independent of `format_version` (§4): the two version different things, and a reader MUST NOT assume they move together. A reader that meets a higher value SHOULD read what it recognises, apply §14.3, and warn. |
| `vaults` | array | SHOULD | Every vault this project references. Absent or empty is valid — a project with links but no vault entry is damaged filing, not a parse error; see §13.3.4. |
| `links` | array | SHOULD | Every entity-to-note relationship. Absent or empty is valid and is the normal state of a project nobody has linked yet. |
| `snapshots` | object, string → string | MAY | Generated map snapshots of an entity, keyed `<entity key>\|<radius>` (e.g. `settlement:42\|local`; `cartalith-vault`'s `snapshot_key`), each valued with the image's path **relative to the vault root**. Keyed by entity, not by link: a snapshot exists whether or not a note is attached. Omitted, not written empty, when there are none; an older document without it is valid. Added to this table 2026-09-24 — `LinkStore::snapshots` had been written without being specified here. |
| `timelines` | array | MAY | What the user chose for each timeline found in a vault note (Ruling GD, `CHRONOS_TIMELINE_DESIGN.md` §4.4): objects `{vault_id, relative_path, form, ordinal, block_hash, decision, entity_kind?, entity_id?, epoch_offset?, decided}`. `form` is `chronos`, `frontmatter`, `year_list` or `table`; `decision` is `keep`, `ignore`, `link` or `import`; `entity_kind` `world` with no `entity_id` (since 2026-12-06) binds a Link or Import to the world itself: a world Link shows the block's events live as the world's, with no `links[]` entry; `decided` is Unix seconds. The key is `(vault_id, relative_path, form, ordinal)`; `block_hash` is `content_hash` of the block's text and detects a change after the decision (a changed block is a candidate again, its previous decision shown). A writer omits the member when it has none, an older reader ignores it (§14.3), and a row whose note no longer resolves is kept, never deleted. Old documents are unchanged. Tests: `cartalith-vault` `timelines::tests::link_store_carries_decisions_and_old_documents_are_unchanged`, `decision_json_omits_absent_members`. |
| `tl_start`, `tl_end` | integer | MAY | The world's timeline start and end year **only when the user set them** (Ruling HF); an absent member means that end follows the lowest/highest year in the vault's linked or imported timelines, and then today's rule (recorded years and conflicts). Each is omitted when unset, never written as `0`; an older reader ignores them (§14.3). Restored wholesale on open, so a project without them clears a previous world's. Tests: `cartalith-vault` `links::tests::timeline_range_override_round_trips_and_is_omitted_when_unset`. |

A writer MAY omit `vault.json` entirely when `vaults`, `links`,
`snapshots`, `timelines`, `tl_start` and `tl_end` are all empty (`LinkStore::is_empty`, the gate this port's writer
uses). It MUST NOT omit it merely because `links` is empty: a project whose
only vault state is a snapshot would lose it.

#### 13.3.2 `vaults[]` — a vault as the *project* knows it

| Member | Type | Required | Meaning |
|---|---|---|---|
| `id` | string, non-empty | MUST | Opaque, stable, unique within `vaults`. Referenced by `links[].vault_id`. A reader MUST NOT parse it. |
| `display_name` | string | MUST | What to call this vault to a person. May be empty. |

**There is deliberately no path here, and that is the point of the whole
document.** Where a vault lives is a property of *this machine*, not of the
project: the same project opened on a laptop and a tablet finds the same notes
at two different paths, and a stored path would be wrong on one of them the
first time it travelled. Binding an id to a location is the application's own
local state, stored outside the archive. A project whose vault is not bound on
this device is a normal, nameable condition (§13.3.5), not an error.

The consequence for id assignment: a writer SHOULD derive `id` from something
both devices can compute independently — the display name is the usual choice —
so that the same logical vault lands on the same id without either device
having seen the other's project file. A writer MUST NOT use a random or
clock-derived id, which makes the two devices' links permanently disjoint.

#### 13.3.3 `links[]` — one entity-to-note relationship

| Member | Type | Required | Meaning |
|---|---|---|---|
| `link_id` | string, non-empty | MUST | Opaque, unique within `links`. A reader MUST NOT parse it. If two links share one, the reader MUST keep the first and report the rest (§3's duplicate rule, applied inside a document). |
| `entity_kind` | string | MUST | One of `settlement`, `province`, `continent`, `faction`, `culture`, `landmark`, `label`, `icon`, `poi`. §13.3.4 fixes what each `entity_id` means. An unrecognised value MUST NOT drop the link — see §13.3.5. |
| `entity_id` | integer | MUST | The entity's own id, subject to §14.1. |
| `entity_label` | string | MUST | The entity's name **at the time the link was made**. May be empty. It is never used to resolve — §13.3.5. |
| `vault_id` | string | MUST | Matches a `vaults[].id`. |
| `relative_path` | string, non-empty | MUST | The note's path **relative to the vault root**, forward slashes, no leading `/`, no `.` or `..` segments. Case is preserved as written; a reader on a case-insensitive filesystem MAY match case-insensitively but MUST write back what it read. |
| `selection` | object | MUST | Which part of the note the link points at. §13.3.6. |
| `source_modified` | integer ≥ 0 | MAY | Seconds since the Unix epoch: the note's modification time as of the last import. `0` or absent means "not recorded". |
| `source_hash` | string | MAY | A digest of the imported bytes, as text. Compared **only for equality**, never interpreted; no algorithm is specified. Empty or absent means "not recorded". A writer that changes algorithm MUST clear every stored hash rather than leave two incomparable kinds in one document. |
| `imported_text` | string or `null` | MAY | What was read from the note. Absent or `null` means **linked but never imported** — a real state, distinct from "imported an empty file". |
| `edited_text` | string or `null` | MAY | The project-side working copy, present only once it differs from `imported_text`. Absent or `null` means "no local edit". |
| `imported_data` | object | MAY | The note's *structured* content. §13.3.7. |

Array order carries no meaning; a reader SHOULD preserve it anyway, so that a
load-and-save cycle produces a diffable file.

**No status member exists, and none may be added.** Whether a link is
connected, stale, cached, missing, unbound or locally edited is *derived* at
read time by comparing what is stored here against what the vault currently
holds. A stored status would be a second source of truth, stale the moment
anything outside the archive changed, and it would be believed. §13.3.5 gives
the derivation.

#### 13.3.4 What `entity_id` means, per kind

The link resolves against exactly one thing, and which one depends on
`entity_kind`:

| `entity_kind` | `entity_id` is |
|---|---|
| `settlement` | a `settlements[].id` from `entities/settlements.json` (§9.1) — an id, not an array index |
| `province` | a `provinces[].id` from `entities/provinces.json` (§9.4) |
| `continent` | a `continents[].id` from `entities/continents.json` (§9.5) |
| `faction` | a `factions[].id` from `entities/factions.json` (§9.2), which equals its array index |
| `culture` | a **0-based index into the implementation's own culture vocabulary** — see below |
| `landmark` | a **derived integer, not an id the generator issued** — see below |
| `label` | a **derived integer over the label's cell** (added 2026-11-11, Ruling EQ item 2) — see below |
| `icon` | a **derived integer over the icon's cell** (added 2026-11-11, Ruling EQ item 2) — see below |

`landmark` (added 2026-09-06) is the second odd one, and it is odd in the
opposite direction to `culture`: there is no id to carry. A generated landmark
is identified by its **kind and its cell** — this port composes
`"<kind>@<x>,<y>"`, e.g. `waterfall@120,64` — and the sequential number the
generator hands each placement is a position in one run's own result list that
moves the moment a cap moves or a type is switched off. Storing that number
would silently re-point every note.

So `entity_id` for a landmark is **the low 52 bits of a hash of that string**,
and the properties a reader needs are these:

- It is derived, so it is reproducible: a reader that can compute the same
  hash over the same key resolves the link without the archive carrying a
  registry. This port uses FNV-1a 64 over the UTF-8 key, written as 16
  lowercase hex digits, of which the **first 13** become the id. An
  implementation that hashes differently MUST treat these links as
  unresolvable (§13.3.5) rather than binding them to whatever it computes.
- It is **not injective**. A reader MUST resolve by recomputing the key of
  every landmark it has and comparing, and MUST treat *two or more* matches as
  unresolvable rather than choosing one.
- It respects §14.1 by construction: 52 bits is one bit under the 2^53
  ceiling.

`label` and `icon` (added 2026-11-11, Ruling EQ item 2) are derived the same way, for the same reason: a hand-placed map label or a placed icon has no id the engine issued, and the index the program holds shifts whenever an earlier one is deleted. The key is `label@<x>,<y>` or `icon@<x>,<y>` over the item's grid position, each coordinate in the shortest text that reads back as the same IEEE-754 double (an integral value has no `.0`: `label@12.5,40`), which is also how the archive stores the position. The `entity_id` is the first 13 hex digits of the same FNV-1a 64 over that key as a landmark's, so it is below 2^52. A reader MUST resolve by recomputing the key of every label (or icon) it has, and MUST treat two or more matches (two items in one cell) as unresolvable (§13.3.5). **A move changes the cell, so a writer that moves the item SHOULD re-point its links** (this port does, in `label_move` and `icon_move`); an item that is deleted leaves its link as an absent entity, never a deletion. **Old documents are unchanged:** they hold no such link, a vault with only the six older kinds re-serialises byte for byte, and a reader that does not know `label` or `icon` already keeps the link and reports it unresolved (§13.3.3, §13.3.5). Tests: `links.rs` `a_label_and_an_icon_are_filed_by_their_cell`, `label_links_round_trip_and_follow_a_move`; `vault_bridge.rs` `a_label_or_icon_resolves_by_its_cell_and_refuses_a_shared_one`.

`poi` (added 2026-11-14, Ruling EW item 4, CL-11) is **not derived from a position**: a user-placed point of interest (§11.2a) carries a stored `id`, and the `entity_id` **is** that id (a small integer `>= 1`). A reader resolves it by looking the id up among the points of interest it read; an id it does not hold (the point of interest was deleted, or this reader has no §11.2a) is an absent entity, never an error and never a deletion (§13.3.5). Because the id is never reissued, a move, a rename or a kind change leaves the link bound, and a deleted point of interest's link can never attach to a later one. **Old documents are unchanged:** they hold no `poi` link, a vault with only the eight older kinds re-serialises byte for byte, and a reader that does not know `poi` already keeps the link and reports it unresolved (§13.3.3, §13.3.5). Tests: `links.rs` `entity_keys_and_kinds_round_trip` (the `poi` row), `a_poi_link_is_filed_by_its_stored_id_and_survives_a_move`; `_cl11_probe.gd` legs B and C (create a note, move, rename, delete and undo, the link bound throughout).

`culture` is the odd one in the other direction and is worth naming as such.
A culture is not
generated with the world; it is a fixed row in a vocabulary the implementation
ships, which is why it is the only kind here whose id survives regenerating the
world *and* a save/load. That stability is a feature — a person's essay on a
people stays attached to that people — and it is also the one kind whose ids
two implementations must agree on out of band, because the archive does not
carry the vocabulary. An implementation whose culture vocabulary differs MUST
treat these links as unresolvable (§13.3.5) rather than binding them to
whatever sits at that index.

The other four ids — settlement, province, continent, faction — are **only as
stable as the entity**. Provinces may be
re-derived (§9.4) and renumbered; continents are ranked by size and renumber
when terrain edits merge or split a landmass; a faction's id is its row and
rows above a removed faction shift down. A landmark sits between the two
extremes: its derived id is stable while the feature keeps its kind and its
cell — across a re-run of the generation pass at the same seed, across a cap
change and across a type being switched off — and moves when the feature does.
This is not a defect in the format —
it is why `entity_label` is stored, and why §13.3.5 says what it says.

#### 13.3.5 Resolution, and a link whose target is gone

**Resolution is by `(entity_kind, entity_id)` and by nothing else.** A reader
MUST NOT fall back to matching `entity_label` against entity names. An earlier
revision of this document said it should; that was wrong and is corrected here.
Names are not unique, they are user-editable, and two settlements called
"Nareth" are exactly the case where a name-based fallback silently attaches a
person's notes to the wrong place — the one outcome worse than telling them the
link needs re-binding.

`entity_label` exists so that a reader can *say what was lost*: "this note was
linked to **Nareth**". It is what a person needs in order to re-bind the link
by hand, and it is never machine-resolved.

A link can fail to resolve in four independent ways, and a reader MUST keep the
link in all four, MUST report it, and MUST write it back unchanged:

| Condition | What it means |
|---|---|
| `vault_id` names no `vaults[]` entry, or that vault is not bound on this device | **unbound** — the project knows the vault; this machine does not |
| `(entity_kind, entity_id)` resolves to no entity, or `entity_kind` is a value this reader does not know | **unresolved** — show `entity_label` and offer a re-bind |
| The vault is bound but `relative_path` is not there | **missing** if `imported_text` is absent, **cached** if it is present |
| `source_hash` (or, if either side has none, `source_modified`) differs from the file as it is now | **stale** — the copy held here is older than the note |

Otherwise, if `edited_text` is present and differs from `imported_text`, the
link has **local changes**; if not, it is **connected**. Where both a hash and a
timestamp are available the **hash decides**: a file touched by a sync client
has a new modification time and identical bytes, and calling that stale trains
a person to ignore the warning.

**Nothing above is a reason to drop a link.** An unresolvable link is the
user's filing, and losing it quietly is the failure mode §14.2 already cost
this project once — an entire feature's data, on every launch, for its whole
shipped lifetime. A reader that cannot use a link keeps it, reports it, and
writes it back byte-equivalent.

#### 13.3.6 `selection` — which part of the note

A tagged object. Its `type` member names the shape of the rest:

| `type` | Other members | Meaning |
|---|---|---|
| `whole_document` | none | The link is to the entire note. |
| `heading` | `value`: string, MUST | The link is to the section under the heading whose text is `value` — the text alone, without the leading `#` characters or their count. |

`heading` is resolved by **matching the heading's text** in the note as it
currently reads, not by an offset into the file, so that an author editing the
paragraphs above a heading does not silently re-point the link at a different
section. If the heading is no longer present, the link is stale rather than
broken: the reader keeps it, reports it, and MAY fall back to showing whatever
`imported_text` holds.

An unrecognised `type` MUST be read as `whole_document` and reported. It MUST
NOT cost the link, and it MUST NOT cost the document: a `selection` shape added
by a newer writer is exactly the case §6.3 and §14.3 exist for, and refusing
the whole store over one would discard every link in the project to protect
against a narrower selection than the reader expected.

#### 13.3.7 `imported_data` — the note's structured content

Two maps taken from the same read as `imported_text`, both optional, each
absent or empty when the note has nothing of that kind:

| Member | Type | Meaning |
|---|---|---|
| `frontmatter` | object, string → string | Flat scalar keys from the note's leading metadata block. |
| `fields` | object, string → string | Labelled values from the note's own body template — the `**Name:** value` convention. |

They are **two maps, not one merged map**, because a note's metadata block and
its body can legitimately disagree (`type: town` in one, `Type: City` in the
other). Merging them needs a precedence rule this format has no business
inventing; the consumer decides, and to decide it must be able to see where a
value came from.

**Every value is a string, and that is a decision, not an oversight.** A note
whose metadata says `population: 8420` is stored here as the five characters
`"8420"`, never as the number 8420. Two reasons, and this project has already
paid for the first:

1. **It cannot be corrupted by a layer that floats numbers.** §14.2 records
   what happened when it could: a round trip through a component with one
   number type turned two integers into `1.0` and `1787605785.0`, the strict
   parser on the other side refused the document, and every link every user had
   ever made was discarded on each launch. JavaScript has exactly the same
   single number type, and an integer above 2^53 cannot round-trip through it
   at all (§14.1). A map of strings has no such failure mode.
2. **It is what the note said.** `8,420`, `~8000` and `8420` are three
   different things a person wrote. Parsing them into one number is the format
   deciding what the author meant, and it is not recoverable afterwards.
   Whoever consumes a value decides how to read it; the copy preserves it.

A reader MUST NOT coerce these values to numbers on load, and §14.2's
integer-shaped-float rule explicitly does **not** apply inside these two maps —
it governs values the format specifies as integers, and every value here is
specified as text.

Freshness is the link's, not the map's: `imported_data` is captured in the same
read as `imported_text`, under the same `source_hash`, so §13.3.5's status
answers "is this copy current" for both halves together. A reader MUST NOT add
a per-map timestamp; two freshness ideas that can disagree is a state nobody
can explain to a user.

#### 13.3.8 Ids and numbers

Every integer in this document — `version`, `entity_id`, `source_modified` — is
subject to §14.1's range rule and §14.2's integer-shaped-float rule. `link_id`,
`vault_id` and `source_hash` are **strings and MUST remain strings** even when
their content looks numeric; they are opaque tokens, and §14.1's closing
paragraph ("there are no string-encoded integers anywhere in this format") is
about integers stored as text, not about opaque identifiers that happen to be
hexadecimal.

### 13.4 `README.md` — for a human with a zip tool

Optional, plain UTF-8 Markdown. A short description of what the archive is and
what its directories hold. No program reads it; no program may depend on it.

### 13.5 `preview.png` — thumbnail

Optional PNG, of a size suitable for a file browser or a project picker
(this port writes at most 512 px on the long edge). **It is a thumbnail, not
map data**, and is named `preview.png` rather than the legacy `map.png` so that
no reader mistakes it for the latter. A reader MUST NOT derive anything from
it. A writer MAY omit it; an archive is not less valid without one.

---

## 14. JSON conventions

Every `.json` entry in the archive is **UTF-8, without a byte-order mark**. A
reader MUST tolerate a BOM by skipping it. Writers SHOULD pretty-print with
two-space indentation; readers MUST NOT depend on whitespace.

### 14.1 Numbers, and the 2^53 rule

**JSON has one number type, and in JavaScript it is a double.** Integers with
magnitude above 2^53 − 1 (`Number.MAX_SAFE_INTEGER`, 9 007 199 254 740 991)
cannot be represented exactly, and a JavaScript implementation of this format
would corrupt them silently.

Therefore:

- **Every integer in this format — every id, index, count, year, population and
  seed — MUST lie in the range −(2^53 − 1) … 2^53 − 1.**
- A writer MUST NOT emit an integer outside that range. A writer whose internal
  counter could exceed it MUST fail the save rather than write a value it
  cannot promise to read back.
- A reader MUST treat an out-of-range integer as a **damaged value**, and
  §6.4a decides what that costs: the value's own stated substitution if it has
  one, otherwise the array element it sits in, otherwise the document. An
  out-of-range `settlements[].id` costs one settlement, not the archive. Only
  `project.json` (§7) can reach the archive.

This is a deliberate constraint on the format rather than a warning to
implementers, because a warning does not survive contact with a second
implementation. There are no string-encoded integers anywhere in this format
and none should be added: keeping every id inside the safe range is cheaper
than a representation that half the implementations will forget to decode.

Non-integer numbers are ordinary doubles. `NaN` and infinities are not valid
JSON and MUST NOT be written; a writer that holds one MUST write `null` and a
reader MUST treat `null` in a numeric position as absent.

### 14.2 Integers that arrive as floats — the KV-04 rule

**A reader MUST accept an integer-valued number in any JSON numeric form.**
`1`, `1.0` and `1e0` are the same value and all three MUST be read as the
integer `1` wherever an integer is specified. A reader MUST reject only a
number with a genuine fractional part where an integer is required.

This is not pedantry. It is the exact bug that cost this project a shipped
subsystem, registered as **KV-04** in `archive/GUI_GAP_REGISTER.md` §49 and fixed on
2026-08-25. The Markdown Vault's link store was written to disk by a component
that re-parsed correct JSON through a layer with only one number type; two
integer fields came back as `1.0` and `1787605785.0`; the strict parser on the
other side refused the document; and **every link every user had ever made was
silently discarded on each launch**, for the whole shipped lifetime of the
feature. Bisection showed the round trip failed on two fields, not one, and
that the producing side had been correct all along.

Any language whose JSON layer types numbers as floats — JavaScript and GDScript
both do — will re-emit integers this way. Strictness here buys nothing and
costs data.

The reciprocal obligation: **a writer SHOULD emit integers without a decimal
point** where its language permits, so that a strict reader on the other side
is never tested.

### 14.3 Unknown members survive

§6.3's unknown-entry rule applies inside documents too, at every level of
nesting:

- A reader MUST ignore object members it does not recognise, and MUST NOT fail
  a document because of one.
- A reader that writes the archive back MUST preserve unrecognised members
  (§6.2). Round-tripping a project through an older implementation must not
  strip what a newer one wrote.
- An array element that is malformed MUST be skipped, not made to fail its
  whole array. A single bad label costs one label.

### 14.4 Strings

Vocabulary members (`kind`, `class`, `mode`, `family`, `size_mode`, `type`,
`entity_kind`, culture and government keys) are lowercase ASCII identifiers
with `_` as the separator. Each section states the closed set and what an
unrecognised value reads as. A reader MUST NOT crash on an unrecognised
vocabulary value.

**`sea_lane`, with an underscore — and the one collision this causes.** The
separator rule is applied without exception, including to the way kind
`sea_lane` in §9.3. The flat legacy layout's own way vocabulary spells the same
concept **`sea-lane`, with a hyphen**, and has done in every archive it has
ever written. The two are the same kind and MUST be translated at the boundary:
a reader normalising a flat archive into this format's vocabulary rewrites
`sea-lane` to `sea_lane`, and an interoperability writer (§1.1) rewrites it
back.

This is worth stating rather than leaving to be rediscovered because it is the
only place where this format's vocabulary collides with an existing key in the
very application the format was written to be implemented in — so it is the
one rename that a second implementer *will* meet, and will meet as a silently
unrecognised value (read as `track`, §9.3) rather than as an error. Nothing
else in §9-§13's vocabulary differs from the flat layout by punctuation alone.

The rule is not relaxed for it. A single-exception vocabulary is a vocabulary
every future member has to be checked against by hand, and one boundary rename
in one direction is cheaper than that, permanently.

Free text (`name`, `history`, label text) is arbitrary UTF-8 and may be empty.
Empty is a real value and MUST NOT be replaced by a placeholder on load.

---

## 15. The legacy flat layout — read-only

Every `Cartalith Gen1` export up to and including v2.10 uses this layout.
Readers MUST accept it (§1). **No writer produces it** except the explicitly
labelled interoperability export of §1.1.

Eight entries at the archive root, no directories:

| Entry | Contents |
|---|---|
| `params.json` | `{ "v": <number>, "GW": <int>, "GH": <int>, "state": { … } }`, plus an optional top-level `"origin"` — §7's `world.origin`, written by §1.1's interoperability export when it knows one. Top level, not inside `state`: `state` is merged wholesale into the reference app's own live state (§15.4), which is not a place to put a member of this format's invention. A reference export never carries it. |
| `heightmap.f32` | `GW × GH` little-endian f32, row-major |
| `heightmap_rg16.bin` | The **same** heightmap, 16-bit-packed. §15.2. |
| `temperature.f32` | as above, degrees Celsius |
| `rainfall.f32` | as above |
| `volcanic_field.f32` | as above |
| `impact_field.f32` | as above |
| `strahler_order.bin` | `GW × GH` unsigned bytes. Note the extension is `.bin`, not `.u8`. |

A real export carries a great deal more than these — a baked atlas, `map.png`,
a README, biome and lithology rasters, resource potentials, Köppen rasters,
wildlife regions, a tidal-range field, feature and settlement-seed documents
and an asset-library payload. §6.3's unknown-entry rule is what makes that
normal rather than corruption, and it has been in force since the first reader
existed. Of the extras, only `heightmap_rg16.bin` is read back by the flat
layout's own loader; the rest are written for downstream consumers and
recomputed on load.

**Mapping the flat layout onto the tree.** A reader that normalises everything
to the tree's model reads:

| Tree | Flat source |
|---|---|
| `world.grid_width` / `grid_height` | `params.json` → `GW` / `GH` |
| `world.seed` | `params.json` → `state.tect.seed` |
| `world.map_width_km` | `params.json` → `state.mapWidthKm` |
| `world.sea_level` | `params.json` → `state.seaLevel` |
| `world.wrap_x` | `params.json` → `state.world`, defaulting to `false` |
| `world.origin` | `params.json` → `origin` (top level), **absent when the file has none** — which is every export the HTML app itself has written |
| `params.json` → `reference` | the whole `state` object |
| `params.json` → `cartalith` | `state.cartalith` if present, else absent |
| `rasters/*.f32` | the same-named root entries |
| `rasters/heightmap.f32` | `heightmap.f32`, else `heightmap_rg16.bin` (§15.2) |
| `rasters/strahler_order.u8` | `strahler_order.bin` |
| `entities/settlements.json` | `params.json` → `state.places` |
| `entities/factions.json` | `params.json` → `state.civ.factionNames`, `.factionCulture`, `.factionReligion`, `.factionGovernment`, `.factionAgTech` — five parallel arrays indexed by faction, **plus a colour the file does not contain** (§15.3) |
| `entities/ways.json` | `params.json` → `state.civ.ways` (and `state.roads`, the older auto-network) |
| `entities/journeys.json` | `params.json` → `state.civ.journeys` |
| `rasters/territory.i32` | `params.json` → `state.civ.territory`, a **sparse** `[index, faction, index, faction, …]` array; cells not listed are `0` (§15.3) |
| `history/timeline.json` + `history/territory/<year>.i32` | `params.json` → `state.civ.timeline` and `state.civ.year` |
| `annotations/labels.json` | `params.json` → `state.labels` |
| `annotations/icons.json` | `params.json` → `state.mapIcons` |
| `appearance.json` | `params.json` → `state.viz` and the other presentation blocks |

### 15.1 The flat layout is not terrain-only, and assuming it is loses a project

**A flat archive does carry entities, history and annotations.** They are not
separate entries — they are nested inside `params.json`'s `state` object, which
is why an implementation that reads the flat layout as "seven rasters and a
parameter block" silently discards every settlement, faction, road, journey,
territory claim, recorded year, label and icon in the file. That is the single
most expensive mistake available when implementing §15, and this document
previously invited it by asserting the opposite.

The shapes under `state` are the flat layout's **own** vocabulary, not this
format's. Member names differ (`pts` for `points`, `km` for `length_km`, `pop`
for `population`, `brks` for `breaks`, `aIdx`/`bIdx` for `from`/`to`,
`villageAddon` for `village_seeded`, `type` for a way's `kind`), the way-kind
vocabulary differs by punctuation (§14.4), and territory is stored sparsely
rather than as a grid. A normalising reader translates; it MUST NOT assume a
member of the same meaning carries the same name.

Three consequences a second implementer should have in hand before starting:

- **`state.places` is not settlements-only.** The same array holds
  non-settlement points of interest, distinguished by `kind`. A reader
  normalising into `entities/settlements.json` MUST filter by §9.1's closed
  `kind` set and MUST NOT invent a settlement from a point that is not one.
- **A settlement's political role is in `kind`.** There is no separate
  `capital` member; §9.1 states the translation in both directions.
- **Provinces are absent by design.** The flat layout deliberately does not
  persist them, re-deriving them on demand instead — which is the behaviour
  §9.4 now permits explicitly rather than treating as a gap.

### 15.2 `heightmap_rg16.bin` — the flat layout's portable height fallback

Written by every flat export **alongside** `heightmap.f32`, and read only when
`heightmap.f32` is absent.

- **Length:** `GW × GH × 4` bytes — four bytes per cell, not two.
- **Per cell**, in order: the high byte of a 16-bit value, its low byte, then
  `0` and `255`. The last two bytes are padding to an RGBA pixel and carry no
  information; the packing exists so the field can be dropped into an image
  without re-encoding.
- **Decoding:** `height = ((byte0 << 8) | byte1) / 65535`, giving the same
  `[0,1]` normalised elevation `heightmap.f32` carries.
- **Encoding** is `round(clamp(height, 0, 1) × 65535)`, so a value is accurate
  to about 1.5 × 10⁻⁵ — lossy, and not bit-identical to the `.f32` beside it.

A reader normalising a flat archive MUST prefer `heightmap.f32` and MUST use
`heightmap_rg16.bin` only when the `.f32` is absent or unreadable, reporting
that it did — the elevations it produces are quantised, and a parity comparison
against a bit-exact engine will fail on them for that reason alone.

It has **no equivalent in the tree** and MUST NOT be written into one: §8.1
says why, and §18.4 records quantisation as a measured, deliberately unpulled
lever rather than an oversight.

### 15.3 Two things the flat layout cannot carry, and one that is not what it looks like

- **Faction colours are not in the file.** The flat layout stores faction
  names and attributes but no colour, regenerating each from a palette on load.
  A reader normalising into `entities/factions.json` therefore has no authored
  colour to copy and MUST supply one from its own palette and report that it
  did — see §9.2, which is the reason `color` is a stored member of the tree
  rather than a derived one.
- **Territory ids are 8-bit.** The flat layout's territory store holds one
  unsigned byte per cell, so a converted archive can carry faction ids `0`-`255`
  and no more. §8.1 states the reciprocal obligation for a narrow reader meeting
  a wide `territory.i32`.
- **`v` in the flat `params.json` is provenance, not a format selector.** The
  HTML app's own loader never branches on it — every compatibility shim it has
  tests for a missing *key* instead. A reader MUST NOT branch on it either, and
  MUST use §4's test.

### 15.4 The flat layout's shallow-merge hazard

Relevant to anyone writing the interoperability export of §1.1, and to nobody
else. The HTML app's loader merges the saved `state` into its own live state
**shallowly**. Any nested block the file contains therefore *replaces* the
app's whole default block rather than merging into it. A file that writes
`tect: { seed: N }` alone leaves the app with an undefined plate count, drift,
warp and blur radius.

An interoperability writer must therefore write each nested block **complete or
absent**. The blocks the app re-shims over a default literal (`climate`,
`stream`, `velo`, `glacial`, `coastal`, `planet`, `planet.tides`,
`world_structure`, `viz`) are safe to write partially; `tect`, `volc`, `crater`
and `erosion` are not.

The tree layout has no such hazard: `params.json`'s two views (§13.1) are each
read whole, and neither is merged into a live object.

### 15.5 What this port imports from a flat archive (owner Ruling AU)

Non-normative: this port's reading of §15.1, not a rule for other readers.
Owner Ruling AU (`LARGE_ITEM_RULINGS.md`, 2026-09-24): *"Legacy flat `.zip`
archives import their settlements, labels and icons, mapped onto today's
settlements, annotations and icons, with a report of anything that did not
map."* Until then a flat archive opened as terrain alone.

`cartalith_io::legacy::read_legacy` reads the records out of `state` and makes
every substitution; `cartalith_io::read_project` returns them as
`ProjectData::legacy` and puts the report in `ProjectData::warnings`, which
`project_open` returns as its `warnings` and the shell's open status line
shows the first of. `cartalith-godot`'s `legacy_import` turns them into the
civilisation layer, the Label tool's list and the icon layer, from
`WorldGen::load_save`. The world stays `Loaded` — §15 has no substrate (§8.3)
— so the imported records are drawn and edited, and every readout that needs
flow, channels or the tectonic grids refuses as it does for any other loaded
world.

| Flat source | Becomes | How |
|---|---|---|
| `state.places[]` whose `kind` is one of §9.1's six tiers | a settlement | `x`/`y` → cell (rounded if fractional, and reported; off-grid dropped and reported); `name`; `pop` → `population` (absent → 0, reported); `faction` (absent → Unclaimed, out of roster range → Unclaimed, both reported); `kind`; `capital` if present, else `kind == "capital"`; `coastal` if present, else the `port` trait; `suit` → `suitability` (absent → 0, §9.1's own default); `villageAddon` → `village_seeded`; `tid` → `id` when unique and positive, else a fresh id past the highest |
| … whose `kind` is `monastery`, `fortress`, `university` or `industrial` | a `town` | the reference's four extra settlement classes have no tier here; reported |
| … `traits`, `history`, `specialisation`, `umAge`, `umWalls` | the settlement's place-editor extras | a `specialisation` of `"none"` is the empty value |
| `state.places[]` of any other `kind` (the POI tool's `ruin`, `shrine`, …), or with none (the "designate places" tool) | **nothing** | §15.1: not a settlement, and this port has no hand-placed point-of-interest record; reported by kind |
| `state.civ.factionNames` and its four parallel arrays | the faction roster | a column the archive does not reach is this build's per-index default (reported); **every colour is this build's palette** (§15.3, reported). No `factionNames` → this build's default roster, as the reference does |
| `state.civ.territory` (sparse pairs) | the claim grid | a pair off the grid, or naming a faction outside the roster, is skipped and reported |
| `state.labels[]` | the Label tool's list, class `region` | `x`, `y`, `name`, `angle`, `arc`, `size` (absent → 16, the click literal), `font`/`color` carried or left absent, `sizeMode: "fixed"` → zoom, anything else fixed (**migrated since Ruling BW item 2, 2026-10-10: the behaviour is carried, the spelling is swapped**; before that the spelling was carried and the behaviour inverted: the reference's `fixed` grows with the terrain, this shell's `fixed` holds a constant on-screen size; see §11.1). Class `region` because the reference has one label kind and calls it a region name |
| `state.mapIcons[]` | the icon layer, `origin` manual | `x`, `y`, `fam` → `family` (outside §11.2's four: dropped, reported), `slot`, `set` for `custom` only, `scale` (absent or ≤ 0 → 1, reported). Manual because the reference had no generated pass writing into `mapIcons` |

Reported and **not** imported, whenever the archive carries any: every member
of a settlement, label or icon record not named above (a real Auto-populate
export carries `tradePop`, `tradeVolume` and `economicImportance`), each named
with how many records held it; `state.civ.ways` (and the older `routes`) —
outside the ruling, and a way's endpoints index the places array this import
filters; `state.civ.journeys`; `state.civ.timeline` and its `year`; any other
`state.civ` member; `state.roads`; painted `state.cartoPaint` cells;
`state.region`. Provinces are not in a flat archive (§15.1) and are not
invented.

An archive with none of these records — the repository's first real export,
written straight after `generate()` — imports nothing and reports nothing.
Both cases are tested from real HTML-app exports:
`crates/cartalith-io/tests/io_it/legacy_records_import.rs` against
`real_export_seed24601.zip` and `legacy_records_seed24601.zip`, the second
written by `tools/legacy_records_capture.js` from the unmodified v2.11
reference.

---

## 16. Deliberately not stored

Each of these is a decision with a reason, recorded so that a second
implementation does not "fix" it by adding a folder.

### 16.1 The tile pyramid — **optional since owner ruling 28**; the baked atlas, still not stored

**This subsection said "not in the archive at all" and no longer does.** Owner,
2026-09-06: *"the LOD tiles should be stored in the save, or at least optional
to include."* What changed is the decision; the three reasons behind it were
re-checked one at a time rather than dropped, and two of them are still true
and are now **mechanisms in the format** instead of arguments against it.

1. **It is derived** — unchanged, and it is what makes the rest safe. Every
   tile is a rendering of `rasters/`, so a reader may drop the whole directory
   at any time and lose nothing but the time to re-synthesize.
2. **It is enormous** — unchanged, and **measured** rather than asserted (see
   §18.5). This is why the slot is optional, why the depth is the writer's
   choice, and why a writer is expected to show the size before it is paid.
3. **It goes stale invisibly** — *"a reader cannot cheaply tell which is
   older"*. **It can now**: `cartography/tiles/index.json` carries a
   `source_key` computed from the heightmap the archive was written with, and a
   reader recomputes it from the heightmap it just read. On a mismatch the
   tiles are **dropped, not drawn** — the ruling's own instruction, and the
   only behaviour that is safe when the alternative is a stale relief drawn
   over a re-sculpted world.

#### `cartography/tiles/index.json`

Written by whoever writes the tiles; **absent when there are no tiles**, which
is the normal case. All four members are REQUIRED when it is present, and a
reader that cannot find or parse it MUST drop every tile under
`cartography/tiles/` rather than guess.

```json
{
  "source_key": "8b17c0e5d3a94f22",
  "producer":   "cartalith-lod/v1;px=256;zb=4;mid=128;gain=256;...",
  "tile_w":     256,
  "tile_h":     164
}
```

- **`source_key`** — an opaque hex digest of the world the tiles were made
  from. This document does not standardise the hash, because both sides of the
  comparison are written by the same implementation and a second implementation
  is free to use its own; what it standardises is the **rule**: the key MUST
  depend on every world-derived input the tile synthesizer reads, and a reader
  MUST recompute it and drop the tiles on any mismatch. This port's inputs are
  the heightmap, `grid_width`, `grid_height`, `seed` and `sea_level`, and its
  digest is FNV-1a-64. `map_width_km` and `wrap_x` are deliberately **not**
  inputs — no part of the synthesis reads them, and hashing them would discard
  a valid cache on a metadata edit.
- **`producer`** — an opaque string naming the writer and its own constants
  (tile size, encoding, detail schedule). A reader MUST drop the tiles unless
  it produced this exact string itself. The key above covers the *world*; this
  covers the *renderer*, and neither substitutes for the other. **This port's
  producer string also carries `;in=` and a digest of every other tile input
  the key does not cover** (since 2026-09-24): the appearance, the display
  colour space, the flow and lithology, the river ink, paint and pack, and the
  finished grid raster local contrast is measured from. So a reopened project
  is seeded from its stored tiles only when the session would draw exactly
  those bytes, and a pyramid written before that date — whose producer has no
  `;in=` — is carried as a cache but never seeded. A world saved from a fresh
  generation and reopened is **not** seeded today: the reopened world has no
  flow and no lithology (this format stores neither), so it draws different
  tiles, and the digest says so.
- **`tile_w`, `tile_h`** — one tile's pixel dimensions, the same for every
  level (a level changes a tile's **footprint**, not its pixel count). Every
  tile entry MUST be exactly `tile_w * tile_h * 3` bytes (RGB — see below); a
  shorter one is a truncated tile and MUST be skipped, exactly as §8's rasters
  are.

#### `cartography/tiles/<z>/<col>/<row>.u8`

One tile: **three `u8` bytes per pixel, R/G/B, row-major**, no header and no
length prefix — the same bare-dump rule §8 gives the rasters, and the same
reason the extension names the *element* type (one byte) rather than the pixel
width. `z` is the pyramid level, `col`/`row` the tile's index within that
level's `2^z × 2^z` grid. Leading zeros are not permitted in any of the three,
so one tile has exactly one name.

**This was one channel — a relief-detail shade multiplier the renderer applied
over the base raster — until `LOD_DETAIL_SCOPE.md` LOD-D2 (2026-09-21), and is
a colour picture now** (`renderBiomeTileRGBA`'s own output, alpha dropped since
it is always `255`): a deeper level shows real material boundaries, river bands
and crest strokes the base raster does not have, which a scalar shade multiplier
structurally could not. `producer` is the field that tells the two shapes apart
without a second extension — a reader MUST refuse a stored pyramid whose
`producer` string it does not recognise exactly (this section's own MUST,
above) rather than guess which layout it is from the byte count alone.

A producer whose tiles are some *other* encoding (not this RGB layout) must not
squeeze them in under this extension either: it needs its own extension under
the same prefix, and §6.3's unknown-entry rule carries anything unrecognised
through untouched. `cartography/tiles/0/0/0.png` is already exactly that case —
it is the entry §6.2's own round-trip fixture uses — and remains a foreign
entry. (The reference's *baked atlas* is also PNG, but under a path of its own
outside the archive entirely; it is a different payload, not this one in
another format.)

#### The baked atlas is still not stored

Unchanged, and for reason 2 taken to its conclusion: the atlas is the *whole
map* baked to a chosen depth, ahead of time, as colour PNGs, and it belongs
outside the project file — keyed so that reopening the same world finds it.
`project.json` carries `world.seed`, `world.origin` and the grid dimensions.
Since 2026-12-23 (refactor R1.5, AK-1) the key also holds a digest of the
heights (`bake_bridge::field_digest`), which a save restores bit for bit from
its heightmap, so a reopened project still finds its atlas and a regenerated
one with other land does not. Every key written before that date is orphaned.

### 16.2 Settlement placement inputs

The suitability rasters, coast distance fields and travel-cost surfaces a
settlement was placed from are not stored. They are inputs consumed during
generation, they are large, and `entities/settlements.json` already holds the
result. Storing both would be the same overlap in another costume.

The per-settlement "why here?" explanation is likewise not stored: it is a
diagnostic over rasters that no longer exist, and reconstructing one from
stored data would be inventing it rather than recalling it.

### 16.3 `drafts/` — **written and restored since 2026-09-03**

**This subsection said "reserved, empty today" and no longer applies.** Its
reasoning was that "those editors can only be constructed over a live
generated world — they hold buffers keyed to substrate the archive does not
carry", so persisting a draft "would produce a file that opens with a draft
nothing can commit". Both halves turned out to be narrower than stated:

- The Paint editor's only world-keyed input is the land-only gate's water-body
  classification, and the archive carries what computes it —
  `rasters/heightmap.f32` and `rasters/rainfall.f32`, both required by §5.1.
- The Sculpt editor's are the river lock masks, and *having none* is a legal
  state already reached by any world generated with river carving off, not a
  missing value being stood in for.

`drafts/paint.json` and `drafts/sculpt.json` were written from 2026-08-31 and
restored from 2026-09-03; between those dates every painted cell and every
sculpt stamp was in the archive and applied to nothing on open. §12 is the
normative shape of both.

The one part of the old reasoning that survived was the last clause: a
*sculpt* draft restored into a project opened from disk was visible and
editable but **could not be committed**, because baking it needs the world's
substrate. Since §8.3 (2026-09-24) that holds only for an archive without the
substrate. One with it reopens as the complete world, its Sculpt editor is
seeded with the saved carve lock (`river_mask`/`river_floor`), and the draft
commits as it would have before the save.

### 16.4 The reserved rasters

`biome`, `lithology`, `koppen` and `wildlife` are computed by the generator and
discarded after use in the current implementation; there is no live value to
write. They are named in §8.1 so the second implementation does not choose
`rasters/biomes.u8` or `climate/koppen.u8` instead.

### 16.5 `library/` — the **binary** half, stored from format 3 (Ruling GW, 2026-11-22)

**Until format 3 this subsection said the library's art was deliberately not stored, and
that was the case for formats 1 and 2.** `library/assets.json` carries each item's image
*index*, name and transform; the pixels live per device (§12; the app's
`user://asset_library/`, Ruling FR), so a world opened on another device drew from a
library that lacked its pictures. The owner's ruling (GW): *embed only the images the
world actually places.*

**The entries.** A format-3 writer MAY add, for each picture the world uses,

```
library/art/<key>.png
```

- `<key>` is `<16 lower-case hex digits>-<w>x<h>` (`w`, `h` decimal, at most six digits
  each): a 64-bit hash of the decoded RGBA pixels with the size mixed in, then the size.
  Two pictures with the same key are the same pixels; this port's hash is a
  multiply-xorshift over the pixel bytes, **not cryptographic**, and is the same key
  the device library files its pictures under. A reader that cannot recompute the hash
  MUST NOT rely on it for anything but naming.
- The entry is a PNG (method 0 or 8, never 93; a PNG is already compressed).
- **Only used art.** The picture of an item is written only if the world places a slot
  that holds it: a slot named by a row of `annotations/icons.json` (§11.2: family, slot
  and, for `custom`, set), or a custom pin used by a point of `annotations/pois.json`
  (§11.2a). A library item in no used slot is not embedded.
- **The link from record to picture** is an optional member of each item in
  `library/assets.json`'s `slots[].items[]`: `"h": "<key>"`, the same member the device
  store's own index uses. An item without `h`, or whose key has no entry, has no
  embedded picture. A reader that does not know `h` ignores it (§14.3).

**Opening.** The reader merges `library/assets.json` into the device library first
(§12, Ruling FR), then, for each `h`-tagged item whose picture is present:

1. Decode the PNG and recompute its key. A picture whose key is not the one it is
   filed under, or that does not decode, is **refused and reported**, never added.
2. If the slot already holds a picture with that key, do nothing. If the slot is a
   pin slot (custom set `Pins`) and already holds any picture, do nothing: the
   device's pin is the device's own, and the world draws its pin from
   `annotations/pois.json`'s copy (Ruling FP).
3. Otherwise add the picture to the slot with the record's name and transform.

**What holds no picture is the project's, not the device's** (Ruling LC item 80, this
port since 2026-12-30). A slot that the merge made or filled in and that has no picture
after step 3, and a place in a collection for a slot without one, are in the library
while the project is open, so that the user can fill the slot; the device does not store
them, and another world does not find them. A slot becomes the device's own, with the
project's name, metadata, rule and collections, when a picture comes into it or the user
changes it. Nothing the device had before is taken away, and a blank `pack.license`
replaces none. Until then every open left the project's empty slots in the device's
library.

**A reader never replaces, edits or removes a picture the device already holds.** There
is therefore nothing to ask the user: because a key is a hash of the pixels, "an existing
key with different bytes" can arise only by a 64-bit collision or a damaged file, which
step 1 refuses. This port shows no prompt for it.

**A save without `library/art/` opens as before**: the record merges, no picture is
added, and nothing is reported. A writer that embeds nothing writes `library/assets.json`
without any `h` and no `library/art/` entry, byte for byte as format 2 did.
A conforming reader of formats 1 and 2 that meets `library/art/*.png` treats them as
unknown entries (§6.3).

**Re-saving.** The pictures are written from the world as it is at save time. An opened
archive's `library/art/` entries are **not** carried through (§6.2's foreign-entry rule
does not apply to them): the next save embeds what the world then uses, and a picture
no longer used is dropped. The exception is a picture the reader did not add to its
library (step 1 or 2, or a record it cannot read): it is nowhere else, so it is written
back, byte for byte.

**A writer MUST NOT drop the record of a picture it does not have** (this port since
2026-12-30, `held_record.rs`; until then a save wrote only what the device's library
held, and on a device without the pictures the whole document was lost). The record an
opened project brought is kept beside the library and laid over it at every save:

- an item whose picture is neither in the archive nor in the library keeps its record,
  after the slot's other items; `img` is numbered anew over the whole document;
- **one picture is one record.** An item is found in the library by its `h`, or, without
  one, by its name in its slot, which is all the record says of it. A reader that lets the
  user rename or move pictures therefore SHOULD remember, on the device, what each was
  called before and where it stood (this port: `former` in the library store's own
  `index.json`, never in an archive), and look there too; once found, or once the picture
  is brought back, the item follows that picture through every change the user makes.
  **Known limit:** without `h`, another picture of the device that has or had the same name
  in the same slot is taken for the item's own, and what the user does with it is done to
  the item. Only an `h` on every item could tell them apart, which this format does not
  ask for;
- a slot's name, metadata and rule, an item's name and transform, and the `pack` fields
  are written as the project had them, unless the user changed them since the open; the
  device's own values for the same slot stay the device's. An item whose picture stands in
  another slot of the library is written in the project's slot, until the user changes the
  picture or the slot it stands in;
- members and slot records the reader does not know are written back (§14.3), and so is,
  as it was, a document whose shape it cannot read (what the user adds to the library is
  then in no record, and the writer says so);
- what the user deletes is gone, and a slot the user renames keeps its items' records;
- a slot of the device's library that has no picture, that the project does not name and
  that the user did not change since the open is left out, and so is a collection of such
  slots; that holds for a new world too.

Where the project and the library say the same, the document is the library's record, byte
for byte as before.

The travel library has no binary payload and is stored in full.

### 16.6 Ephemeral tool state

An in-progress measurement chain, a half-drawn polyline, the currently armed
brush. These are the state of a gesture, not of a project. Nothing that would
be discarded by clicking elsewhere is stored.

The Territory tool's painted cells are stored since 2026-12-22 (§9.1
`claim_paint`); `rasters/territory.i32` holds them merged with the computed
borders. An archive without `claim_paint` reopens with no paint over the saved
claim grid, and there a subtract
stroke restores the saved owner rather than the one the generator first
computed — the same base a jump to a recorded year gives it. An archive with
no `rasters/territory.i32` (§8.1: "No territory") reopens with no claim grid
and says so in `project_open`'s warnings; its Territory tool starts from
"nothing claimed", so the first committed stroke makes a whole grid holding
only what was painted. Until then nothing is written back: a re-save leaves
the raster absent rather than storing the unknown as unowned cells.

### 16.7 The edit history — and the save time, which is the file's own

The history ledger (`WorldGen::undo_ledger`) and the height-undo snapshots
behind it are session state. **Opening an archive clears them outright**:
`load_save` records a floor entry, and a floor entry's first act is to empty
the ledger, so no row written before a save can be read back after one. Storing
the rows would therefore be storing names for steps nothing could revert to —
the snapshots are 4 bytes per cell each and are not in the archive either.

**Nor is a "saved at" stamp**, and that is worth stating because it looks like
an obvious addition. The right dock's `COMMITTED` rule (`archive/GUI_GAP_REGISTER.md`
ED-02) needs two things when a project is reopened: *where* the boundary sits,
and *when* the file was written. The first is the floor row the load has just
created — the world on screen **is** the file, so the rule sits under that row
and every later edit lands above it. The second is the archive's own
filesystem mtime, read by `undo::file_written_at_ms`.

Both answers exist for **every archive any version of this port ever wrote**,
including a `Cartalith Gen1` browser export. A stamp inside the file would have
bought nothing the mtime does not, and would have had to be spelled *unknown*
for the entire installed base. Verified against two archives written before the
boundary existed — a committed reference export
(`crates/cartalith-io/tests/fixtures/real_export_seed24601.zip`, flat layout,
21 days old) and this port's own tree writer from an earlier session — both of
which place the rule and report their true age.

A writer that wants the save time *inside* the archive already has it: the zip
container stamps every entry, and this port's writer populates them from the
clock rather than leaving the 1980 epoch — `project.json`, `params.json` and
each raster in an archive written 2026-09-06 14:39 local all read
`(2026, 9, 6, 12, 39, 28)` UTC. Adding a JSON key for it would be a second,
weaker answer to a question two existing mechanisms already answer.

---

## 17. Notes for this repository's implementation

**Non-normative.** Nothing in this section constrains a second implementation.

- The reader and writer are `cartalith-io`'s `project` module
  (`crates/cartalith-io/src/project.rs`); the flat layout's reader remains in
  the same crate's `lib.rs` and its interoperability writer in `save.rs`.
- `cartalith-io` deliberately holds **no schema for §9-§13's documents**. It
  owns the container, the tree's slot registry, the raster encoding and §14's
  number handling; each document's shape is owned by the crate that owns the
  data. A document reaches the archive as JSON text against a registered slot
  name, and an unregistered slot is a write error — that registry is what keeps
  §5's "one concept, one home" a property of the code rather than of good
  intentions.
- §14.2's rule is implemented once, centrally, as a pass over every parsed
  document that rewrites integral-valued floats to integers before any schema
  sees them. Doing it per-field would mean remembering it per-field, and KV-04
  is what forgetting once costs.
- The Godot-facing surface is `crates/cartalith-godot/src/project_bridge.rs`.
  GDScript-owned payloads reach the archive through a document channel rather
  than through a schema in Rust, so a payload the shell owns needs no engine
  change to be persisted.
- **§16.1's `cartography/tiles/` is the one slot whose index this crate writes
  itself**, rather than accepting from a caller. `ProjectWrite::lod_tiles` is
  `Option<LodTiles>` and `None` by construction; `write_project` computes
  `source_key` from the heightmap it is writing and `read_project` recomputes
  it from the heightmap it just read, dropping the tiles and warning on a
  mismatch. A caller cannot skip that check, which is the point — the
  alternative was a rule each caller had to remember. The producer half
  (`cartalith-godot`'s `lod_bridge::synthesize_pyramid_masks`,
  `tile_producer_id`, `pyramid_mask_bytes`) is the caller's, because the
  constants a `producer` string has to name live there.
- ~~**`annotations/icons.json` has no `origin` member**~~ — **IT DOES, as of
  2026-09-06. The bullet below is kept because its migration rule is now the
  shipped behaviour and was written before the member existed, which is why it
  did not have to be invented twice.** What is stale in it is only the tense and
  the final paragraph: `ManualIcon` now carries `IconOrigin { Manual, Generated }`
  defaulting to `Manual`, `IconDto.origin` is an optional string
  (`skip_serializing_if`, so **`Manual` is written as an ABSENT member** and an
  existing document re-serialises byte-identically), and `icon_from_dto`
  resolves absent → `Manual`, an unrecognised value → the row is dropped.
  Owner ruling 14 (2026-09-06) said it would: *"ONE LAYER, TWO ORIGINS. One collection with
  an `origin` field. The renderer draws one layer; M6 spacing sees everything,
  so generation cannot place a landmark on top of a hand-placed icon; a
  regenerate replaces only the generated ones."* Recorded here **before** the
  member exists so the migration rule is not invented twice: when it lands,
  **an icon with no `origin` is hand-placed**, because a document written
  without the member predates the generated pass having anywhere to write.
  Absent must read as `manual`, never as unknown, and an `origin` value that
  is neither `manual` nor `generated` takes `family`'s answer above rather
  than being defaulted — a row a reader cannot classify cannot be routed by
  the regenerate the field exists for.

  ~~The member is not here yet because the *format* is not what blocks it…~~
  **Superseded 2026-09-06.** That paragraph was right when written — the blocker
  was that `ManualIcon` recorded no provenance — and the field landed once a lane
  was granted `cartalith-assets`. **What has NOT changed:** a project that has run
  the POI automatic placement still stores each landmark **twice**, once in
  `entities/landmarks.json`'s `results` and once as a `poi` row here. `origin`
  now makes the two **separable** — a reader can tell which rows generation owns
  — and nothing de-duplicates them **in the archive**. On screen they no longer
  draw twice: since `af0129c` (2026-09-06) `map_overlay.gd` suppresses a
  generated `poi` glyph whose cell a landmark ring already marks
  (`_icon_shadowed_by_ring`). This bullet said both passes still drew until
  2026-09-24.
- §6.5's partition is `project_bridge.rs`'s `ENGINE_OWNED_SLOTS` — the
  fifteen documents this port models (`entities/religions.json` joined
  2026-10-05, FH-R1; **twenty-one of `DOCUMENT_SLOTS`' thirty-one** when
  `entities/belief.json` joined 2026-12-07, counted from the two lists, so
  the figures in the rest of this bullet are of 2026-09-24) — against the six of `cartalith-io`'s
  twenty-one `DOCUMENT_SLOTS` it carries (`annotations/measurements.json`,
  `library/settlement_types.json`, `library/assets.json`,
  `library/travel.json`, `drafts/paint.json`, `drafts/sculpt.json`). Counted
  2026-09-24 from the two lists; this said eleven and six, with
  `entities/journeys.json` among the carried ones, until then —
  `entities/landmarks.json`, `entities/journeys.json` (SP-1) and
  `entities/conflicts.json` (SP-4) have all joined the engine-owned side. `caller_slot_refusal` is the one
  place that decides, and both directions of the channel go through it:
  `project_save_with_documents` refuses a modelled slot on the way in and
  `project_read_document` refuses one on the way out. `project_document_slots`
  and `project_engine_owned_slots` publish the two lists to GDScript.
- §6.5's text rule is why `ProjectData` keeps each document **twice**:
  `documents` holds the parsed, §14.2-coerced `serde_json::Value` the schemas
  in `project_bridge.rs` consume, and `document_text` holds the archive's own
  bytes with only a BOM stripped. Re-serializing a `Value` is not the same
  text — `serde_json`'s object map is a `BTreeMap`, so it sorts members, and it
  drops whitespace and re-emits the coercion. `project_open`'s `documents`
  return and `read_document` both come from `document_text`; the vault, which
  this port *models*, deliberately still goes through the coerced `Value`.
- Two readers, deliberately. `project_open` returns every carried document the
  archive held, which is the right shape when the caller is opening the project
  anyway; its keys are §6.5's "which documents did it contain" report.
  `project_read_document(path, slot)` answers the same question about a file
  the caller does **not** want to open — a shell reloading one of its own
  documents should not replace the world as a side effect (this example was
  saved journeys, which are engine-owned since SP-1 and so refused here) — and `cartalith-io`'s
  `read_document` gives it that without decoding a single raster.
- The writer's refusal of a document it would have to edit (§6.5's last
  paragraph) falls out of `write_project`'s existing validation: it parses each
  document to check it is JSON and writes the original bytes, so a BOM or a
  syntax error fails the save rather than being silently repaired.
- `strahler_order` is 8-bit in the archive and wider in memory; it saturates at
  255 on the way out, matching the reference exporter's own `o > 255 ? 255 : o`.
- **Which compression methods this build handles.** The `zip` crate is taken with
  its `deflate` and `zstd` features (`cartalith-io` and `cartalith-godot`
  `Cargo.toml`, 2026-11-22, Ruling GX). The `zstd` crate wraps the C Zstandard
  library, built by `zstd-sys`; `cargo ndk -t arm64-v8a build --release -p
  cartalith-godot` was run and builds it with the NDK's clang. This port writes
  method 93 (level 3, `RASTER_ZSTD_LEVEL`) for rasters, method 8 for documents and
  method 0 for `preview.png` and the `library/art/` PNGs. §3.3 is what a second
  implementation must satisfy. A reader built without the `zstd` feature meets
  method 93 as an undecodable entry (§6.4); the legacy PKZIP methods (1-6) are
  never decodable here, which is why §3.3's round-trip test uses method 1.
- **§8.2's shuffle** is `project.rs`'s `write_planes` / `Raster::from_planes`,
  with `raster_entry_name` deciding the stored name and `SHUFFLED_INFIX` the
  infix. The reader tries the shuffled name first and the plain one second,
  and applies the inverse **only** to what it found under the shuffled name.
  The writer streams one plane at a time, so a shuffled raster never exists
  as a second whole copy in memory; the reader decodes the planes straight
  into the element vector. `history/territory/<year>.i32` goes through
  `write_dump`, the plain §8 encoding. The shell's gallery thumbnail
  (`open_project_dialog.gd`'s `_render_thumbnail`) used to read the heightmap
  entry directly with `ZIPReader`, carrying the same two-name rule. **Format 3
  broke that, and it is the kind of break `cargo test` cannot see:** Godot's
  `ZIPReader` cannot decode method 93, so every new save would have drawn the
  placeholder. A tree-layout archive is now sampled by the engine
  (`cartalith_io::project::read_height_samples`, bound as
  `WorldGen.project_height_samples`: one inflate of the heightmap entry, the row
  delta summed only along the sampled rows); the `ZIPReader` walk remains for
  the flat layout, whose entries are deflate. The shell's reads of `project.json`
  and `params.json` through `ZIPReader` (method 8) are unaffected. Backward
  compatibility is pinned by `a_version_1_archive_reads_exactly_as_it_always_did`
  over `crates/cartalith-io/tests/fixtures/project_v1_7x5.ctl`, an archive the
  unmodified version-1 writer produced before the shuffle existed; the stored
  layout — not just the round trip — by
  `a_shuffled_raster_round_trips_bit_for_bit_and_is_stored_as_planes`.
- Round-trip coverage lives in `crates/cartalith-io/src/project.rs`'s own test
  module, `crates/cartalith-godot/src/project_bridge.rs`'s,
  `crates/cartalith-godot/tests/params_it/project_round_trip.rs`, and — for §6.5 —
  `crates/cartalith-godot/tests/params_it/project_document_channel.rs`, which saves an
  `entities/journeys.json` carrying an id at §14.1's ceiling and free text with
  escaped quotes and four non-Latin scripts in it, reopens the archive, and
  asserts the text comes back byte for byte. Its fixture is pretty-printed with
  its members deliberately out of alphabetical order, and it asserts that
  re-serializing the parsed value would *not* reproduce it: without that, the
  byte-identity assertion could pass by coincidence.

**Four divergences from the rules §6.4a, §10.2, §13.3.6 and §7 now state
explicitly**, found on 2026-08-26 when this document was corrected against its
first independent implementation. Recorded here because a known divergence is
cheaper than a rediscovered one; none is fixed in this document, which owns the
format rather than the code.

- **`world.seed` is narrowed to 32 bits on load.** §7 and §14.1 allow a seed
  anywhere in ±(2^53 − 1); the reader converts it to a 32-bit signed integer,
  which saturates rather than failing. A conforming archive with a large seed
  therefore loads as a *different world* with no report. §14.1's own rule for
  this is "treat an out-of-range integer as damaged" — the range in question
  being the reader's, not the format's.
- **`history/territory/<year>.i32` names are parsed, not matched.** §10.2 now
  requires the canonical decimal spelling and makes anything else an
  unrecognised entry. The reader parses the stem as an integer instead, so
  `+7`, `007` and `7` all resolve to year 7 and the last one read wins
  silently.
- **An unrecognised `selection.type` costs the whole vault document.** §13.3.6
  requires it to cost at most the link, and states the substitution
  (`whole_document`, reported). The reader deserialises `vault.json` as a whole
  and discards the store when any link fails to parse — which is §14.2's own
  failure shape, one layer up.
- **An absent `capital` or `color` defaults silently instead of being
  repaired and reported.** Every member of the entity documents is read with a
  type default, so a settlement with no `capital` reads as `false` rather than
  as §9.1's `kind == "capital"`, and a faction with no `color` reads as black
  rather than taking §9.2's palette fallback with a report. Type defaults are
  the right *shape* of leniency — they are what makes §6.4a rung 1 cheap — but
  they are only correct where the default is the stated substitution, and for
  these two it is not.

**The §6.2 gap is closed for the tree layout, 2026-09-03.** §6.2 asks a reader
that writes an archive back to either re-emit what it did not understand or
refuse to overwrite. Both halves now take the first option:

- **Registered documents this build does not model.** §6.5's verbatim text
  goes out through `project_open` and comes back in through
  `project_save_with_documents` unchanged, so a shell that hands back what it
  was given round-trips `library/travel.json` losslessly through a build that
  has never heard of a travel preset. That is the mechanism §6.2 asks for; it
  still requires the shell to *use* it.
- **Unrecognised entries.** This bullet used to say "are not", and that was
  the honest state until the census grew bytes. `read_project` now returns
  `ProjectData::foreign` — every entry it did not consume, keyed by name,
  **with its raw bytes** — `project_open` holds it on `WorldGen::
  carried_foreign` for the life of the open project, and
  `project_save_with_documents` hands it back to `ProjectWrite::foreign`,
  which `write_project` re-emits verbatim. A payload written by a newer build
  survives being opened and re-saved by an older one. The keys are still the
  census, so anything that only wanted the names kept working.

  Three details are load-bearing rather than incidental:

  - **A name the writer produces itself wins**, and the carried copy is
    skipped — not a preference: `ZipWriter` refuses a duplicate entry name,
    so without the skip the *save* fails rather than the stale copy losing.
  - **The bytes are project-scoped.** They are cleared wherever a world ends
    (`release_world`, `load_save`), because grafting one project's foreign
    entries onto the next is the same defect the landmark settings and the
    vault links were each fixed for.
  - **The flat layout is deliberately excluded**, and this is the one place
    §6.2 is knowingly not met. A flat archive re-saved comes out as a *tree*,
    so carrying its entries would mix one layout's payloads into the other's
    namespace. The shell says so instead: opening a flat archive reports that
    it was read as the older format and that saving converts it.

  **No `format_version` bump.** Nothing about the format changed — this is a
  reader/writer obligation §6.2 already stated, met at last.

---

## 18. Why the container was deflate, and what replaced it — measured, 2026-08-25 and 2026-11-22

**Non-normative.** This section is the evidence behind §3.3, and it exists
because the question it answers ("a dedicated application does not need the
browser's codec — so what should it use?") has a counter-intuitive answer that
is expensive to re-derive and easy to get wrong from first principles.

### 18.1 What was measured

Three real generated worlds (seed 24601, no civilisation layer), written as
the entries §5 and §8 define, each archive round-tripped and compared byte for
byte before its size was recorded. "shuffle" is an HDF5/Blosc-style byte-plane
transform applied to the 4-byte rasters before compression — all the byte-0s,
then all the byte-1s, and so on — which is lossless and exactly reversible.

Whole-archive size:

| Variant | 512² | 2048×1311 | 4096² | write @4096² | read @4096² |
|---|---|---|---|---|---|
| stored (raw payload) | 5.3 MiB | 53.8 MiB | 336.0 MiB | 0.09 s | 0.03 s |
| **deflate — what was written until 2026-09-23 (`format_version` 1)** | **2.3 MiB** | **24.9 MiB** | **152.7 MiB** | **3.04 s** | **0.43 s** |
| deflate, level 9 | 2.3 MiB | 24.5 MiB | 148.7 MiB | 4.17 s | 0.54 s |
| zstd, level 3 | 2.3 MiB | 24.8 MiB | 151.8 MiB | 0.44 s | 0.18 s |
| zstd, level 9 | 2.3 MiB | 24.6 MiB | 148.4 MiB | 1.59 s | 0.21 s |
| shuffle + deflate | 1.7 MiB | 16.7 MiB | 97.2 MiB | 1.92 s | 0.34 s |
| shuffle + zstd, level 3 | 1.7 MiB | 16.5 MiB | 95.4 MiB | 0.52 s | 0.24 s |
| shuffle + zstd, level 9 | 1.7 MiB | 15.6 MiB | 85.2 MiB | 1.57 s | 0.25 s |
| shuffle + zstd, level 19 | 1.7 MiB | 14.9 MiB | 79.4 MiB | 19.82 s | 0.29 s |

Per entry at 4096², against today's deflate, the whole difference is in three
files: `heightmap.f32` 53.6 → 33.9 MiB, `temperature.f32` 54.5 → 34.6 MiB and
`rainfall.f32` 42.2 → 26.7 MiB under the shuffle. `volcanic_field` and
`impact_field` are already near-empty (1.6 MiB and 0.7 MiB), `strahler_order`
is 28 KiB, and every JSON document in the archive together is under 5 KiB.
**Any change that does not move the three float grids is optimising nothing.**

### 18.2 Three findings

1. **Changing the codec changes almost nothing.** Deflate → Zstandard moves
   the archive by under 3% at every size and every level short of 19. Both are
   LZ77 plus entropy coding, and the low mantissa bytes of an IEEE-754 grid
   are close to random to either of them. Deflate at level 9 and Zopfli (a
   much slower deflate encoder: 1.2% better than shuffle+deflate at 4096², for
   54× the write time) confirm the same ceiling from the other direction.
2. **Rearranging the bytes before compressing does change it**, by 27% at
   512², 33% at 2048×1311 and 36% at 4096² — with deflate, unchanged. It also
   makes the *write faster* (3.04 s → 1.92 s at 4096²), because there are far
   fewer literals left to encode.
3. **Zstandard's real gain is time, not size**: 3.04 s → 0.44 s to write and
   0.43 s → 0.18 s to read, at 4096². If saving a large world ever feels slow,
   that is the lever — and it is a lever with a compatibility price, below.

### 18.3 Why per-entry method mixing does not rescue Zstandard

The tempting reconciliation is to keep `project.json` and `params.json` on
deflate — so that any reader, browser included, can at least open the manifest
and say what the file is — and use method 93 only for the big rasters a
browser was never going to want. **It does not work.** Both known JavaScript
readers reject the *whole archive*, eagerly, at open time, on the first entry
whose method they do not know:

- The reference app's own `unzipAny` walks the central directory and does
  `else throw new Error('unsupported zip method '+method+' for '+name)` inside
  that loop, before any entry's data is returned to the caller.
- JSZip throws `Corrupted zip : compression <n> unknown (inner file : <name>)`
  from `readLocalPart`, which runs for every entry during `loadAsync` —
  not lazily when the entry's content is requested.

So a single method-93 entry costs the browser the manifest too, and the
graceful-degradation story the mixing idea depends on never happens. Combined
with finding 1 — under 3% for the whole exercise — method 93 is refused
outright by §3.3 rather than made conditional.

### 18.4 Two levers that were owner decisions — both decided 2026-09-23 (Ruling AJ)

**The byte-plane shuffle — ADOPTED, owner Ruling AJ, 2026-09-23; now §8.2.**
The paragraph below is the case as it was put to the owner, kept because the
hazard it names is the one §8.2's design answers:

> It is the only measured change worth having, it keeps method 8 so every zip
> reader still opens the container, and it is about ten lines in either
> language. What it costs is §8's promise that a raster entry is a bare
> little-endian dump a JavaScript reader can put a typed-array view straight
> onto. That promise would have to be replaced by a `format_version` bump and
> an explicit marker — and the hazard is that a reader which ignored the
> marker would not fail, it would read *plausible-looking noise*, which is the
> one failure mode this format is built to avoid. Making it fail loudly instead
> would mean distinct entry names, and §8's rule that the extension names the
> element type has no room for a second axis. Not adopted here; it needs an
> owner decision, and it is worth putting to one.

What shipped takes that paragraph's own way out: distinct entry names, with the
second axis carried by an infix in the **stem** (`heightmap.shuffled.f32`)
rather than by the extension, which still names the element. The `format_version`
bump is there too, but it is the declaration of a revision, not the guard; the
guard is that no reader of any version finds shuffled bytes under a name it
reads as a dump (§8.2).

**Quantisation — DECLINED, owner Ruling AJ, 2026-09-23.** Put in the same
ruling as the shuffle and not taken; the case as it stood: Storing the heightmap as `u16` with a scale and an offset,
GeoTIFF-style, halves the payload before compression and compresses far better
than f32 afterwards — the largest available win by some distance. It is
**lossy**. `PARITY_TESTING.md` and `DECISIONS.md` §7a make bit-exact raster
values a property this port tests against the reference engine, and a save
that returns a different float than it was given would break that on the load
path as well as the save path. Costed and deliberately not built; moving that
bar is an owner decision.

### 18.5 What a stored tile pyramid costs — measured, 2026-09-06

**Non-normative**, and the evidence behind §16.1's "it is enormous" and behind
this port's decision to ship the slot **off by default**. Owner ruling 28 asks
for exactly this: *"measure a real pyramid before writing a default into the
UI."*

Three real generated worlds at **2048 × 1311** (seeds 1337 / 987654 / 24601),
every tile produced by the shipping synthesizer and written into a real
deflate archive, then read back for its **compressed** size — not a codec
measured in isolation. Reproduce with
`cargo test -p cartalith-godot --release --lib -- --ignored --nocapture
measure_a_stored_pyramid` and the `CARTALITH_LOD_*` environment overrides its
own doc comment lists.

| Levels | Tiles | Raw (1 B/px) | **Stored** | vs. the 24.9 MiB archive at this grid (§18.1) |
|---|---|---|---|---|
| 0..=3 | 85 | 3.40 MiB | 0.16 .. 0.18 MiB | under 1% |
| 0..=4 | 341 | 13.65 MiB | 0.81 .. 0.89 MiB | 3.3% .. 3.6% |
| 0..=5 | 1 365 | 54.65 MiB | **4.40 .. 5.12 MiB** | 18% .. 21% |
| 0..=6 | 5 461 | 218.65 MiB | **21.87 .. 27.75 MiB** | **88% .. 111%** |

Only the 0..=5 and 0..=6 stored figures are printed as totals by the harness;
the two shallower rows are sums of its per-level lines, so they carry that
rounding.

**Four findings, and each changes something.**

1. **A six-level pyramid roughly doubles the file.** §18.1's *"any change that
   does not move the three float grids is optimising nothing"* is still true of
   every *other* slot; this is the one that outgrows them. Each further level
   is ~5× the last — level 7 extrapolates past 100 MiB — so no fixed depth
   covers the zoom range the compositor can actually reach: `level_for_zoom`
   returns up to 10, and a 2048-wide world at this port's `ZOOM_MAX_FLOOR = 64`
   asks for level 8 at 32 screen pixels per grid cell, deeper on a wider
   viewport. **Storing "the pyramid" is not an option at any depth; storing a
   bounded prefix of it is.**
2. **The 4/3 rule holds for raw bytes and not for stored ones.** Ruling 28's
   *"a pyramid is ~4/3 of its base level"* is exactly right uncompressed
   (218.65 / 164.00 = 1.333). Compressed it is **1.23-1.26×** across the three
   worlds, because the deeper levels carry more sub-cell detail and compress
   less well — the base level alone is 80-82% of the stored total, not 75%.
3. **Deflate does far better on a bare mask than PNG does.** The same tiles as
   RGB PNGs, stored uncompressed in the container, are **65.18 / 69.92 / 81.10
   MiB** at levels 0..=6 — **2.9-3.0× larger** than the same tiles as `.u8`. A
   PNG carries its own deflate, so the container never sees the
   three-identical-channels redundancy, and per-tile streams cannot share a
   dictionary. This is why the format stores a single-channel bare dump rather
   than an image.
4. **The compression ratio is depth-dependent, so a single number would be a
   model.** Levels 0..=5 deflate to 8.1-9.4% of raw; 0..=6 to 10.0-12.7%. A
   writer showing an estimate should quote the raw figure (exact, and free —
   it is `sum(4^z) × tile_w × tile_h`) with the measured band, not a fixed
   ratio.

### 18.6 The shuffle as shipped — measured, 2026-09-23

**Non-normative.** §18.1 was measured on 2026-08-25 by a harness that is not
in this repository, so its figures are *cited* here, not re-asserted. These are
new: the same shape of world (the shell's own generator defaults, seed 24601,
no civilisation layer), written by this port's real `write_project` before the
change (at `064b724`, `format_version` 1) and after it (`format_version` 2),
each archive reopened and its heightmap compared bit for bit before its size
was recorded. Reproduce with
`CARTALITH_SAVE_SIZES=512x512,2048x1311,4096x4096 cargo test -p cartalith-godot --release --test params_it -- --ignored --nocapture project_round_trip::measure_a_real_save`.

| Grid | v1 archive | **v2 archive** | smaller by | v1 write, median (min..max, 5 runs) | **v2 write** |
|---|---|---|---|---|---|
| 512² | 2.30 MiB | **1.72 MiB** | 25.2% | 0.040 s (0.039..0.040) | **0.030 s** (0.030..0.031) |
| 2048×1311 | 24.74 MiB | **16.53 MiB** | 33.2% | 0.416 s (0.415..0.422) | **0.307 s** (0.304..0.327) |
| 4096² | 151.41 MiB | **96.42 MiB** | 36.3% | 2.790 s (2.553..2.825) | **1.770 s** (1.751..1.782) |

Per entry at 4096², v1 → v2: `heightmap` 53.73 → 34.05 MiB, `temperature`
54.40 → 34.58 MiB, `rainfall` 42.45 → 27.05 MiB, `volcanic_field` 0.55 →
0.46 MiB, `impact_field` 0.10 → 0.11 MiB; `strahler_order.u8` is untouched
at 0.16 MiB.

**What this confirms and where it differs.** §18.1's 33% at 2048×1311 and 36%
at 4096² reproduce to within a point. At 512² it measured 27% and this
measures 25.2%; §18.1's own rows for that size are rounded to 0.1 MiB (2.3 and
1.7), which by themselves allow anything from 22% to 30%, so the difference is inside that
rounding and no cause is claimed for it. The write is faster at every size, as
§18.1 found, by 25-37%. Read time was not measured this time. `impact_field`
grows by 0.01 MiB: a near-empty field has no run for the shuffle to lengthen,
and that is the one entry it costs anything on.

The before and after runs were separate invocations minutes apart on the same
machine, each run alone; they are not interleaved, so the timing columns are a
direction and a magnitude, not a controlled comparison.

### 18.7 Format 3: Zstandard with a row delta — measured, 2026-11-22

**Non-normative.** The evidence behind §3.3's method-93 exception and §8.5, written when owner Ruling GX
(*"update the underlying compression algorithm, keep it backwards compatible, but saves from today
should use the new compression"*) shipped it. Harness:
`crates/cartalith-godot/tests/params_it/save_compression_measure.rs` (`#[ignore]`d),
`CARTALITH_SAVE_SIZES=2048x1311,4096x4096 CARTALITH_SAVE_SEEDS=24601,7,424242 cargo test -p cartalith-godot --release --test params_it save_compression_measure:: -- --ignored --nocapture`.

**What was measured.** Real generated worlds (the shell's generator defaults, seeds 24601, 7 and 424242) at
2048×1311 and 4096², zipping the six core raster payloads (heightmap, temperature, rainfall, volcanic field,
impact field as `f32`, strahler order as `u8`: the entries that hold essentially all of an archive's bytes,
§18.1), each variant read back and **every `f32` bit pattern compared**, so a codec that loses a bit prints no
number. "delta" is §8.5's wrapping integer difference of the bit patterns along a row, then the §8.2 shuffle.
Size is the mean over the three seeds (range in brackets); write and read are the median of the three seeds'
own medians-of-three, in ms, on the owner's PC, release build, single-threaded. **The savings columns are
against format 2 (shuffle + deflate) and against format 1 (plain deflate).** Not interleaved, and the first 4096² seed
ran while a debug compile shared the machine, so timings are a direction and a magnitude, not a controlled comparison.

| Grid | Variant | Size, MiB (range) | Write ms | Read ms | Smaller than format 2 | Smaller than format 1 |
|---|---|---|---|---|---|---|
| 2048×1311 | deflate, no shuffle (format 1) | 23.55 (21.08-24.94) | 473 | 78 | -48.7% | +0.0% |
| 2048×1311 | shuffle+deflate (format 2) | 15.84 (13.62-17.11) | 371 | 59 | +0.0% | +32.7% |
| 2048×1311 | shuffle+zstd-3 | 15.78 (13.45-17.09) | 83 | 34 | +0.4% | +33.0% |
| 2048×1311 | shuffle+zstd-9 | 15.14 (12.57-16.53) | 307 | 49 | +4.5% | +35.7% |
| 2048×1311 | shuffle+zstd-15 | 15.04 (12.49-16.42) | 1302 | 45 | +5.1% | +36.1% |
| 2048×1311 | **delta+shuffle+zstd-3** | **14.22** (11.34-15.71) | **137** | **56** | +10.2% | +39.6% |
| 2048×1311 | delta+shuffle+zstd-9 | 13.61 (10.81-15.06) | 450 | 56 | +14.1% | +42.2% |
| 2048×1311 | delta+shuffle+zstd-15 | 13.40 (10.63-14.84) | 1821 | 43 | +15.4% | +43.1% |
| 4096×4096 | deflate, no shuffle (format 1) | 144.40 (128.29-154.72) | 3906 | 585 | -57.2% | +0.0% |
| 4096×4096 | shuffle+deflate (format 2) | 91.85 (77.94-100.77) | 2353 | 391 | +0.0% | +36.4% |
| 4096×4096 | shuffle+zstd-3 | 90.98 (75.70-100.68) | 574 | 309 | +0.9% | +37.0% |
| 4096×4096 | shuffle+zstd-9 | 85.45 (68.78-96.04) | 1786 | 261 | +7.0% | +40.8% |
| 4096×4096 | shuffle+zstd-15 | 84.17 (67.47-94.79) | 7854 | 240 | +8.4% | +41.7% |
| 4096×4096 | **delta+shuffle+zstd-3** | **79.42** (62.13-90.53) | **616** | **301** | +13.5% | +45.0% |
| 4096×4096 | delta+shuffle+zstd-9 | 75.09 (58.66-85.68) | 1971 | 284 | +18.2% | +48.0% |
| 4096×4096 | delta+shuffle+zstd-15 | 73.64 (57.13-84.24) | 9543 | 274 | +19.8% | +49.0% |

**Chosen default: delta + shuffle + Zstandard level 3** (`RASTER_ZSTD_LEVEL`). Against today's format 2 it is
**10.2% smaller at 2048×1311 and 13.5% smaller at 4096², and writes 2.7× faster (137 against 371 ms) and 3.8×
faster (616 against 2353 ms)**; against format 1 it is **39.6% and 45.0% smaller**. Reading is no slower (56 against
59 ms; 301 against 391 ms). Why this cell:

- **The delta is worth having**: at levels 3 and 9 it saves a further 10% over shuffle + zstd at 2048×1311 and 12-13%
  at 4096² (the owner allowed it "if measured better"), for +40-55 ms of write at level 3. It is exact (above) and
  it is the only predictor built: the owner declined any other.
- **Shuffle + zstd without the delta** is only 0.4% (2048) and 0.9% (4096²) smaller than format 2 at level 3. Zstandard's
  gain over deflate is time, as §18.2 found, and the size gain is the delta's.
- **Level 3 over 9 and 15.** Level 9 is a further 4.3% (2048) and 5.4% (4096²) smaller but writes 3.3× and 3.2×
  slower than level 3, which is no faster than today's format 2 at 2048×1311 (450 against 371 ms); level 15 saves 1.5-1.9%
  more again, at 1.8 s and 9.5 s to write. A save is a thing a person waits for, and the archive carries more than these six
  rasters, so the cheap level wins. A later build may raise the level without a format change: the level is not stored.
- **JSON stays deflate.** Every document together is under 5 KiB (§18.1): a codec moves nothing there, and deflate
  keeps `project.json` readable in any zip tool.

**What it costs: the HTML app cannot open a format-3 save** (§3.3, §18.3), accepted by Ruling GX.

## Lake basin-area floor (2026-10-11, Ruling CC)

The floor adds nothing to the save, but the civ classification it changes is already stored (`rasters/water_bodies.u8`), so projects saved from now on hold floored lakes. Any world regenerated, including from an old save, gets the floor: its ponds below the scaled floor (4 cells at 2048 x 1311, `lake_area_floor_cells`) become land. An old project reopened draws floored water, because `drawn_water_bodies` recomputes it, while its stored civ raster keeps the pre-floor ponds until the civ layer is recomputed. The floor only ever turns lake into land, so no stored settlement can end up in water. Worlds under about 1.0 M cells keep every lake.

## Adjustment stacks in `appearance.json` (2026-10-11, ET-C2)

Optional `terrain_adjust` and `water_adjust` members, each in `AdjustStack`'s saved form: `{"entries":[{"kind":{"levels"|"curves"|"hsl"|"gradient_map":{...}},"enabled":bool(=true),"opacity":0..1(=1)}]}`. Absent means no adjustment, and the writer omits a member whose stack is empty, so every existing save round-trips byte-identically. A refused member produces a warning and that layer opens with no stack; the rest of the look still loads. Saved-look preset files (`cartalith-appearance` v1) carry the same two optional keys inside `appearance`; an invalid stack refuses the whole file.

## `appearance_overlay_adjust.json` (2026-10-11, ET-C3/ET-C4)

A caller-owned document slot (registered in `cartalith-io`'s `DOCUMENT_SLOTS`) holding the labels/overlays adjustment stack in `AdjustStack`'s saved form, `{"entries":[...]}`, written by `app.gd::overlay_adjust_document()` and read by `restore_overlay_adjust_document()`. The shell writes it only when the stack has entries (a disabled entry counts as data), so older archives and untouched projects carry no such member and a project without it opens with no overlay stack. The Terrain and Water stacks are not in this slot: they are the optional `terrain_adjust` and `water_adjust` members of `appearance.json` (see above).

## `appearance_style.json` and a saved look's `style` (2026-10-12, ET-F3)

A caller-owned document slot (registered in `cartalith-io`'s `DOCUMENT_SLOTS`) naming the style-preset variant on screen: `{"preset": <style tile name, e.g. "Antique">, "variant": "dark"|"light"|"pastel"}`, keys sorted, written by `app.gd::style_document()` (from `RenderWorkspace.style_document()`) and read by `RenderWorkspace.restore_style_document()`. It records names only: the variant's raster effect is already in `appearance.json`'s `overrides`, and the overlay inks are re-derived from the two names on open. **Omitted when there is no variant** — a base preset, Custom or an untouched project writes no such member, so those archives stay byte-identical to ones written before it existed (measured 2026-10-12: every entry of an untouched and of an Antique-base archive, `preview.png` included, hashed equal across the pre- and post-change trees; only the zip headers' save timestamps differ). Reading: an absent slot means no variant (a variant lit in the session is dropped to its base preset); an unknown `variant` is the base preset, with no warning; an unknown `preset` or text that is not a JSON object adds a sentence to the open's notes and is otherwise ignored.

A saved-look file (`cartalith-appearance` v1) gains the same record as an optional **top-level** `"style": {"preset", "variant"}`, outside `appearance`, written by `WorldGen::save_appearance_preset_styled` and read by `peek_appearance_preset_style` (`export_options::parse_preset_style`, the one reader). Omitted with no variant, so such a file has exactly the four pre-ET-F3 keys. The appearance parser never reads it, so an older build loads a styled look unchanged.

## `appearance_paint.json` (2026-10-18, CP-3, Ruling CN)

An **engine-owned** document slot (registered in `cartalith-io`'s `DOCUMENT_SLOTS`, listed in `project_bridge.rs`'s `ENGINE_OWNED_SLOTS`, so a caller-supplied copy is refused) holding the colour-paint layer (`COLOUR_PAINT_SCOPE.md` §9): `ColourPaintDoc` `{"version":1,"visible":bool,"marks":[{"shape":{"kind":"line","points_km":[[x,y],...],"radius_km":r}|{"kind":"area","ring_km":[...],"edge_km":e},"rgb":[r,g,b],"opacity":o,"hardness":h,"blend":"colour"|"replace"|"multiply","land_only":bool,"emissive":{"ramp":"fire"|"ice"|"toxic","heat":h,"crack_density":d,"glow_radius_km":g,"heat_along":a},"strength":[s,...]}]}`. Coordinates are map kilometres from the map's top-left edge. `emissive` is omitted for a flat colour; a missing `land_only` reads `true`, a missing `ramp` `fire`, a missing `heat_along` `0`.

- **`strength` (2026-11-11, Ruling EQ item 1), optional, strokes only.** Per-point pen strength: one number per `points_km` entry, each `0..1` (clamped on read), the fraction of the mark's `opacity` that goes on at that point, interpolated along the segment a pixel is nearest to. **Absent means the whole stroke goes on at its own `opacity`**, and a mark drawn with a mouse, a finger or the Pressure controls choice `off` is written with no `strength` key, so every document written before this field, and every unpressured mark since, re-serialises byte for byte; a reader that does not know the field ignores it and paints the stroke at full strength. Written to 3 decimals (idempotent, so a re-save writes the same text). A `strength` whose length is not the point count, a non-finite value, or one on an `area` is refused whole like any invalid mark (`ColourPaintError::BadStrength`). Tests: `colour_paint.rs` `strength_round_trips_old_documents_are_unchanged_and_bad_strength_is_refused`, `no_strength_is_full_by_control_flow_not_a_stored_one`, `per_point_strength_scales_opacity_along_the_stroke`; `project_bridge.rs` `colour_paint_strength_round_trips_and_an_unpressured_layer_writes_no_key`; the tile and export paths read it through the same `apply_lit` (`lod_worker.rs` `per_point_strength_reaches_the_tiles_and_keys_them`, `export_session.rs` `per_point_strength_reaches_the_export`).

- **Written only when the layer has marks** (a hidden layer with marks is written with `visible: false`), so older archives and untouched projects carry no such member and stay byte-identical. Coordinates, radii, edges and glow radii are rounded to the metre on write; the rounding is idempotent, so re-saving an opened project writes the same text (`project_bridge.rs` `colour_paint_survives_a_real_archive_round_trip`).
- **Reading**: absent means no paint, with no warning (a real pre-slot archive, `project_pre_substrate_2026-09-24.zip`, opens so). A member that is not a document, an unknown `version`, an unknown blend or ramp key, a cap (5 000 marks, 4 096 points per mark, 250 000 points) or a non-finite value is refused whole: one warning on `project_open`'s `warnings`, no paint, the rest of the project opens.
- Opening another project drops the previous project's paint (`load_save`); a regenerate keeps it (marks stay at their kilometres).
- **Forward compatibility**: an older build ignores the unknown member (§14.3) and opens the project without the paint; saving from that build drops the slot. A build before 2026-10-19 refuses `version` 2 (below) rather than guessing at it: it warns and opens the project without the paint.
- **Paint layers, `version` 2 (2026-10-19, Ruling CS).** The payload is now `PaintLayers`: `{"version":2,"visible":bool,"layers":[{"name":s,"visible":bool,"locked":bool,"marks":[...as above...]}]}`, layers **bottom first** (composited in that order before the light; a hidden layer is saved, not composited). `visible` is the master switch. A missing `locked` reads `false`; a layer name is 1-64 characters and not blank; at most 32 layers; the mark and point caps above are totals over every layer, hidden ones included. **Version 2 is written only when version 1 cannot say the document**: one layer named `Paint 1`, visible and unlocked, is still written as the version-1 member above, byte for byte, so a pre-layers project opened and re-saved unchanged writes its own bytes, and such a file still opens in an older build. A version-1 member reads as that one `Paint 1` layer (its `visible` becomes the master switch). Layers that hold no marks write nothing (their names are not kept), as before. Any version other than 1 or 2, or a version without its own member (`marks` for 1, `layers` for 2), is refused with the warning above. Tests: `project_bridge.rs` `colour_paint_layers_round_trip_and_version_one_resaves_its_own_bytes` (a real archive round trip of a version-1 member re-saving its own bytes; a layered document with a hidden, renamed, locked layer round-tripping and re-saving byte-identically), `a_project_without_colour_paint_opens_and_saves_without_the_slot` (named layers without marks write nothing), and `colour_paint.rs`'s `version_one_reads_as_one_layer_and_writes_back_byte_identically`.
- Size: measured 2026-10-18, a two-mark layer added 459 bytes to a small test archive; 5 000 strokes of 40 points measure 3.98 MB of metre-rounded JSON before the archive's deflate (`COLOUR_PAINT_SCOPE.md` §9).

## Exported PNG colour tags (2026-10-11, ET-E1, Ruling CB item 1)

Exported picture PNGs carry exactly one `sRGB` chunk (13 bytes straight after IHDR, rendering intent perceptual) by default, or exactly one `iCCP` (the embedded Display P3 profile, ICC v4.3 with a `cicp` tag) when the `color_space` export option is `Display P3`; never both. Pixels are unchanged. The 16-bit heightmap PNG, the channel atlas PNG and BigTIFF output stay untagged, and BigTIFF in Display P3 is refused. This is an export-file format change, not a save-file change.

## `annotations/bookmarks.json` (2026-11-08, PC-10, Ruling DY)

A caller-owned document slot (registered in `cartalith-io`'s `DOCUMENT_SLOTS`, listed among the caller-owned slots in `project_bridge.rs`'s `the_document_channel_partitions_every_registered_slot`) holding the Context panel's bookmarks (`archive/PC_SHELL_PROPOSAL.md` §3.3, Recent & bookmarks; the owner's answer was that bookmarks are saved "In the world file"): `{"version":1,"bookmarks":[{"kind":"settlement"|"faction"|"landmark"|"conflict"|"culture"|"note","id":int,"name":string}]}`, oldest first, written by `app.gd::bookmarks_document()` and read by `restore_bookmarks_document()`. `id` is the subject's id in the shell's selection vocabulary (a settlement's index in the settlements list, a faction's id, a landmark's index); `name` is the subject's name when it was bookmarked, shown if the subject is gone.

- **Written only when there is at least one bookmark**, so older archives and untouched projects carry no such member and stay byte-identical.
- **Reading**: absent means no bookmarks (an open drops the outgoing world's). Text that is not a JSON object, or a `version` that is not a positive number, adds "The bookmarks in this project could not be read" to the open's notes; a `version` above 1 adds "…were saved by a newer version of Cartalith"; in both cases the project opens with no bookmarks and the member is left as it is in the file. An entry without a string `kind` or a numeric `id` is dropped and counted in the notes, never repaired. At most 200 bookmarks are read (`BOOKMARKS_MAX`); the rest are dropped and counted.
- A new world drops the bookmarks; a regenerate that keeps the user's data keeps them (FX-08, 2026-12-22); an open restores the project's own. While a bookmarked settlement is not on the map (it waits, or "Center landmasses" holds the layer), its `id` is **minus the settlement's own id**: no row, so an older build shows it as gone, with its name.
- **Not in this slot, and not in the world file at all**: the Context panel's arrangement (which tabs, in which order), which is per user, in the `[context_panel]` section of `cartalith_settings.cfg` (`DccSettings.context_panel_read()`); and the selection history the Recent list shows, which is session-only.
- Forward compatibility: an older build ignores the unknown member (§14.3) and opens the project without the bookmarks. Whether it keeps the member when it saves is §6.2's rule for unknown entries; this change did not test an older build.

## `assistant/conversation.json` (2026-11-16, PC-6, Ruling DY)

A caller-owned document slot (registered in `cartalith-io`'s `DOCUMENT_SLOTS`, listed among the caller-owned slots in `project_bridge.rs`'s `the_document_channel_partitions_every_registered_slot`) holding the assistant's conversation, saved "with the world" (`archive/PC_SHELL_PROPOSAL.md` PQ5): `{"version":1,"messages":[{"who":"You"|"Assistant","text":string,"model":bool}]}`, oldest first, written by `llm_assistant_window.gd::conversation_document()` and read by `restore_conversation_document()`. Only the two parties' own turns as text: never the API key, a request's context, a source, a card or a system line.

- **Written only when the `conv_save` preference ("Save the assistant conversation with the world") is on and there is at least one turn**, so older archives, untouched projects and every project saved with the preference off carry no such member and stay byte-identical. At most 200 turns are written (the newest).
- **Reading**: absent means "leave the session's conversation alone" (one conversation per session). Text that is not a JSON object, or a `version` other than 1, adds a sentence to the open's notes and restores nothing; an entry without a `who` of `You` or `Assistant` or without non-blank `text` is dropped, never repaired; a file with no readable turn restores nothing. A reply running at the time defers the restore with a note.
- Forward compatibility: an older build ignores the unknown member (§14.3) and opens the project without the conversation.

## `entities/name_styles.json` (2026-11-17, Ruling FZ, name styles from CSV)

An **engine-owned** document slot (registered in `cartalith-io`'s `DOCUMENT_SLOTS`, listed in `project_bridge.rs`'s `ENGINE_OWNED_SLOTS`) holding the world's name-style state: `{"version":1,"names_tracked":bool,"world_default":"<key>","styles":[{"key":"style:<id>","csv":"<canonical CSV>"}]}`.

- `styles` are **copies of the user-library styles this world uses** (the world default's and every faction's culture key that starts `style:`), each as the canonical CSV `cartalith_civ::name_style::export_style` writes (the format is `cartalith_civ::name_style`'s module doc; `Name style`, `Syllables`, `[Section]` blocks with weighted fragment columns and `Template,Weight` blocks). A world therefore opens and names the same on a device whose library lacks the style. `world_default` is a built-in culture key or one of those keys, and is omitted when none is set. The roster's `culture` member (`entities/factions.json`) may hold a `style:<id>` key, stored verbatim like any culture key.
- `names_tracked` says this build recorded which settlement names were hand-given (`settlements[].extras.name_given`). It is `true` for every world this build generated or re-populated and **absent (false) in every older save**. With it false no name is assumed generated: Rename all leaves every name alone unless the user ticks "also rename the names of unknown origin".
- **Written only when there is something to say** (a generated world always writes `names_tracked`), so an older save that is opened and re-saved without a style or a default writes the bytes it wrote before. **Reading**: absent means no styles, no default, untracked names, with no warning. A style whose CSV does not parse warns and is dropped (the faction that used it keeps its stored key and names in the built-in culture until reassigned); a default naming a style not in the file warns and leaves the world without a default. Nothing is repaired.
- Also written while "Center landmasses" holds the settlement layer off the map (§12, `drafts/sculpt.json`'s `layer`); `names_tracked` is then that layer's.
- Opening another project drops the previous project's styles. An older build ignores the member (§14.3) and the `style:` culture keys read as `common` there.
- Tests: `name_style_bridge.rs` (the document round trip, warnings, rename-all rules), `name_style.rs` (parser, bad rows by line, weights, export-import identity for all seven cultures), `params_mapping.rs` (`name_unnamed_kinds` loads off when absent).
