# 3D terrain render research — options explored, nothing decided

> **Lean since 2026-11-29 (Ruling IG).** The 1 708-line original is frozen as `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md`. This research was adopted by the owner as Ruling CS (2026-10-19) and turned into `3D_VIEWPORT_SCOPE.md`, which holds the design, the milestones (3D-0 to 3D-8) and `DECISIONS.md` §4a; read that first. What stays here is what the scope cites: the recommendation (B), capability detection and tiering, detail beyond geometry (C), the ranked build order and the answers of 2026-09-01. Status is `cartalith-native/docs/STATUS.md`.

Prompted by the owner, 2026-08-31: *"For 3d I'd like to first explore options... do some research on how to render the terrain as detailed as you can. Since we're in a game engine anyway."* Two owner corrections shaped it: the **Adreno 630 is a gate, not a ceiling** (3D is disabled by a runtime capability gate on insufficient hardware, never by shrinking the target; *"if a adreno 630 can't bring enough power 3D rendering should be disabled based on a machines power"*), and **visibility-driven rendering at world scale is the central question** (worlds up to 100 000 km wide and 8192 x 8192 cells, so the question is how to touch only what the camera can see).

## The reference already shipped a 3D view — read before proposing anything

`reference/FUNCTION_INDEX.md`'s "3D drape view" section (`Cartalith Gen1
v2.10.html` lines 14198-14513) documents the JS app's own answer to this
exact question, and it settles most of the "what should the simplest
version look like" question before this document has to guess:

| Function | What it does |
|---|---|
| `_v3dGrabColor` | Grabs the **already-rendered 2D map** as the drape texture — not a separate colour computation. |
| `_v3dGrabCiv` | Grabs the civ overlay layer as a second texture. |
| `_v3dHeightSource` | Chooses the height source: the base field, or a coarser LOD window — not necessarily full resolution. |
| `enter3D` / `exit3D` | Build the mesh and upload textures on entry; nothing persists while in 2D mode. |
| `_cam3dPos`, `_m4mul`/`_m4persp`/`_m4lookAt` | A hand-rolled orbit camera and hand-rolled 4×4 matrix math — no library. |
| `_v3dRender` / `drawSoft` | Render via WebGL2, or **a software rasteriser fallback when WebGL2 is unavailable.** |

This is a single displaced mesh, draped with the pre-rendered 2D colour
texture, with a fallback path for when the primary graphics API isn't
there — **and a capability fallback, not a hard requirement**, exactly the
shape the owner's first correction asks for. It is not a clipmap, not
chunked, not GPU-driven-from-a-heightmap in any sophisticated sense — and
it shipped, and users used it. That is real, load-bearing precedent for
candidate 1 in §A, and for the general principle that a degraded tier
should still show *something*, never nothing. `PROVENANCE.md`'s citation
discipline governs ported *algorithms*; a 3D mesh/camera/shader
implementation is presentation code the same way `render.rs` already is
(see §E) — nothing here is a port target, but the reference's own design
choice is worth taking seriously before reaching for something more
elaborate.

## What the engine already produces (the real inputs, named)

Section D of the task instructions this document was written against says
plainly: "a proposal that needs data the engine does not compute is worth
less than one that does." Read against the real code before proposing
anything, not assumed.

### Geometry and relief

What the engine already produces for 3D on 2026-08-31, read at its symbols (heights, slopes and normals, climate and hydrology rasters, biome and lithology classes, the 2D bake's colour and light); the inputs are the same fields the 2D renderer uses, and `3D_VIEWPORT_SCOPE.md` names them as built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Climate, hydrology and water

What the engine already produces for 3D on 2026-08-31, read at its symbols (heights, slopes and normals, climate and hydrology rasters, biome and lithology classes, the 2D bake's colour and light); the inputs are the same fields the 2D renderer uses, and `3D_VIEWPORT_SCOPE.md` names them as built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Classification and material

What the engine already produces for 3D on 2026-08-31, read at its symbols (heights, slopes and normals, climate and hydrology rasters, biome and lithology classes, the 2D bake's colour and light); the inputs are the same fields the 2D renderer uses, and `3D_VIEWPORT_SCOPE.md` names them as built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Colour, light and atmosphere (the existing 2D bake)

What the engine already produces for 3D on 2026-08-31, read at its symbols (heights, slopes and normals, climate and hydrology rasters, biome and lithology classes, the 2D bake's colour and light); the inputs are the same fields the 2D renderer uses, and `3D_VIEWPORT_SCOPE.md` names them as built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### What's notably absent

What the engine already produces for 3D on 2026-08-31, read at its symbols (heights, slopes and normals, climate and hydrology rasters, biome and lithology classes, the 2D bake's colour and light); the inputs are the same fields the 2D renderer uses, and `3D_VIEWPORT_SCOPE.md` names them as built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

## Visibility-driven rendering at world scale — the real question

Cartalith's own UI already reaches world sizes where "just render the whole
thing" stops being an option long before any shading question matters.
Real values, not hypothetical: `new_world_dialog.gd`'s size presets run
`Local · 200 km`, `Province · 800 km`, `Region · 2 000 km`, `Subcontinent
· 5 000 km`, `Continent · 12 000 km`, up to **`Planet · 40 075 km
(Earth's equator)`** — and the width field itself accepts up to
**`100,000 km`** manually (`new_world_dialog.gd` lines 26-31, 210), at
resolutions up to `8192×8192` (67.1M cells). No approach in §A survives
contact with a 40,075 km "Planet" world without some form of visibility-
driven rendering; this section is the actual engineering problem "as
detailed as you can" runs into first, and it is answered here before the
geometry-mechanism survey, per the owner's direct instruction.

### Frustum culling and its accelerators

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Occlusion culling

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Chunked terrain streaming: rings, hysteresis, seams

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Distance-based LOD and its modern replacements

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Virtual texturing / sparse virtual textures

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Impostors and billboards

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### How large-world MMOs and open-world titles actually do it

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Floating origin and large-coordinate precision

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Draw-call and batching strategy

Survey of the technique with sources; the verdict for this app is in "Ranked for this app" below and in `3D_VIEWPORT_SCOPE.md` (frustum culling over `QuadTree<T>`, CDLOD-style chunked LOD, camera-relative coordinates; no occlusion culling, virtual texturing or impostors at v1). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Ranked for this app — what to build, in what order, and what's wrong

The owner's instruction was explicit: don't just enumerate, rank for
*this* application — a procedurally generated world whose source data is a
heightfield plus classification layers the engine already computes, not
authored art.

**Wrong for this app, stated plainly, with the reason each time:**

- **Nanite-style virtualized geometry** — solves compressing enormous
  *authored* unique geometric detail. Cartalith's terrain has no authored
  micro-geometry; the LOD problem here is a smooth height function's own
  detail falloff, which CDLOD-style chunking already solves at a fraction
  of the engineering cost.
- **Full sparse virtual texturing / MegaTexture-style streaming** — solves
  fitting texture data larger than available memory. Computed directly
  (§"Virtual texturing" above): this app's entire texture set, at its own
  maximum resolution, is a few hundred MB, already smaller than what the
  2D pipeline already holds resident today. There is nothing here too big
  to fit.
- **Hierarchical vegetation impostors** — solves distant per-instance prop
  rendering. There is no per-instance vegetation placement system in this
  engine yet to make impostors *of*; building the impostor layer first
  would be infrastructure ahead of the thing it serves.
- **Star Citizen's Object Container Streaming (the network-relevance
  half)** and **MSFS's live cloud-tile streaming** — both solve
  distributing an unboundedly large or externally-sourced dataset across a
  network to many clients. Cartalith has no network layer and no
  externally-sourced dataset; its world is locally generated and, at
  maximum size, already fits in memory. Neither problem exists here.
- **Godot's baked `OccluderInstance3D` system, as the primary occlusion
  strategy** — not wrong outright (its "sporadic move, e.g. procedural
  generation" carve-out genuinely fits this app's update cadence), but a
  poor structural match for organic terrain self-occlusion versus a
  height-range-hierarchy-driven coarse test built from data this project
  already has (`QuadTree<T>`). Worth keeping as a cheap fallback, not the
  target.

**Right for this app, in build order — this is the actual answer to "find
the best ones":**

1. **Camera-relative rendering (floating origin)**, because it is cheap,
   needed the moment anyone tests the existing "Planet" preset in 3D, and
   every other technique below is built on top of world-space coordinates
   that need to already be numerically sound.
2. **Frustum culling accelerated by a real height-range quadtree** — reuse
   `cartalith_spatial::QuadTree<T>` over `WorldState.field` rather than
   inventing a parallel structure; this is the single highest-leverage
   item on this list because it is already built, tested, and sitting
   unintegrated.
3. **CDLOD-style chunked, distance-based LOD with morphing or skirts at
   seams** — the organizing pattern every real terrain engine surveyed
   above converges on for exactly Cartalith's data shape (a smooth,
   bounded, fully-resident heightfield), and directly composable with
   step 2's culling structure (§A candidates 2 and 4 combined — this is
   the §B recommendation, argued in full there).
4. **Instancing (`MultiMeshInstance3D`) for the repeated chunk-patch mesh**
   and **Godot's built-in `visibility_range_begin`/`end` cross-fade** for
   both LOD swapping and the distant-terrain-as-flat-billboard technique
   named above — both free, both shipped, both directly applicable with
   no custom engine work.
5. **A coarse, hand-rolled occlusion pass over the same height-range
   hierarchy from step 2**, once steps 1-4 are built and profiled and
   still leave headroom worth spending — real value (a mountain-shadowed
   valley shouldn't cost a draw call), but the smallest-value item on this
   list relative to its engineering cost, and the first thing to cut if
   time runs short.
6. **A hand-built GPU-driven compute-culling/indirect-draw pipeline**
   (Ubisoft's pattern, on `RenderingDevice`) — real, and the natural
   ceiling of this list if the app ever needs *placed-object* density
   (real vegetation instances, structures) at the millions-of-instances
   scale Ghost of Tsushima/Horizon Forbidden West operate at. **Explicitly
   not needed for terrain geometry alone** at this app's numbers (§A) —
   listed last because it answers a problem (huge instance counts) this
   app doesn't have yet, only one it might have later if per-instance
   vegetation/settlement-building placement is ever built.

## A. Approach survey

Five candidates for the geometry/rendering *mechanism* — how a chunk of
terrain actually becomes triangles on screen — complementing the
organizational techniques (culling, streaming, LOD selection) surveyed
above rather than repeating them. Per the owner's first correction, each
candidate below reports a **minimum capability class**, what it looks like
**degraded**, and only then **where the Adreno 630 lands** — never a bare
pass/fail.

World sizes used below are real, not chosen for convenience:
**512×512** (262,144 cells, this port's own Android default), **2048×1311**
(2,684,928 cells, 800 km wide, 0.391 km/cell — the app's own "New world"
dialog default, `STATUS.md` 2026-08-30/`ANDROID_BUILD_SCOPE.md`
2026-08-25), and **8192×8192** (67,108,864 cells — the top of the
`Working resolution` segment). VRAM figures below are **computed from
known buffer layouts, not measured** — none of these candidates has been
built, so nothing here has been profiled on real hardware.

### 1. Single displaced mesh (whole world, one draw call)

Candidate approach, assessed with its minimum capability class and degraded tier; the choice is Section B (candidate 4's mechanism organised by candidate 2's chunking, hand-rolled, no Terrain3D or HTerrain dependency). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### 2. Chunked / quadtree LOD over `cartalith-spatial`'s existing tiling

Candidate approach, assessed with its minimum capability class and degraded tier; the choice is Section B (candidate 4's mechanism organised by candidate 2's chunking, hand-rolled, no Terrain3D or HTerrain dependency). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### 3. Geometry clipmaps

Candidate approach, assessed with its minimum capability class and degraded tier; the choice is Section B (candidate 4's mechanism organised by candidate 2's chunking, hand-rolled, no Terrain3D or HTerrain dependency). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### 4. GPU-driven mesh from a heightmap texture (vertex-shader displacement)

Candidate approach, assessed with its minimum capability class and degraded tier; the choice is Section B (candidate 4's mechanism organised by candidate 2's chunking, hand-rolled, no Terrain3D or HTerrain dependency). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### 5. Godot's own terrain options

Candidate approach, assessed with its minimum capability class and degraded tier; the choice is Section B (candidate 4's mechanism organised by candidate 2's chunking, hand-rolled, no Terrain3D or HTerrain dependency; HTerrain issue #105, flat terrain on Android GLES3, is the evidence that the plugins are unproven on this project's Android renderer, not re-verified). Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

### Summary

| Candidate | Minimum capability class | Degraded tier | Where the 6T lands |
|---|---|---|---|
| 1. Single displaced mesh | none (vertex/fragment only) | fixed-low-res, no LOD — its own floor | fine at fixed-low-res; not viable at 8192² on any device |
| 2. Chunked/quadtree LOD | none (organizing cost is CPU-side) | fewer LOD levels, smaller resident budget | the shape tile GPUs like this one want |
| 3. Geometry clipmaps | none strictly, cheaper with compute | fewer rings, slower updates | moot — wrong tool for a bounded, resident world |
| 4. GPU-driven mesh from heightmap | vertex texture fetch (core ES 3.0) | lower-res height texture, coarser patch | viable at any tier, confirmed core functionality |
| 5a. Terrain3D | Compatibility for base tier (confirmed) | its own region/texture-array caveats | plausibly its base tier; regen-bridge unresearched |
| 5b. HTerrain | effectively unknown on this exact combo | — | open, unverified GLES3/Android bug |

## Capability detection and tiering

The owner's first correction requires this as new, real infrastructure:
detect what a machine can actually do, turn it into named tiers, and
disclose a gated-off capability with a stated reason — never a silently
missing control.

### What Godot 4.7 can actually query at runtime, verified against current source

- **`RenderingServer.get_current_rendering_method() → String`** — returns
  exactly `"forward_plus"`, `"mobile"`, or `"gl_compatibility"`. The first,
  cheapest, and most decisive gate: candidates needing `RenderingDevice`
  (compute-driven culling, texture-driven clipmap updates) are simply
  unavailable under `"gl_compatibility"`, and this call answers that
  directly with no probing needed.
- **`RenderingServer.get_current_rendering_driver_name() → String`** —
  `"vulkan"`, `"d3d12"`, `"metal"`, `"opengl3"`, `"opengl3_es"`, or
  `"opengl3_angle"` — useful for recognizing the ANGLE fallback this
  project already hit once on desktop (`archive/GUI_GAP_REGISTER.md` §14.1's
  `gl_compatibility` crash on an AMD card, worked around with
  `--rendering-driver opengl3_angle`) as a distinct, loggable state.
- **`RenderingServer.get_video_adapter_name() → String`**,
  **`get_video_adapter_vendor() → String`**,
  **`get_video_adapter_type() → RenderingDevice.DeviceType`** (mirroring
  Vulkan's own discrete/integrated/virtual/CPU device-type classification —
  the same axis `HARDWARE_ACCELERATION.md`'s 2026-08-20 multi-GPU work
  already classified on the Rust/`wgpu` side, `device_weight`'s
  `IntegratedGpu` constant), and **`get_video_adapter_api_version() →
  String`** — real device identity, empty string on headless/server
  builds (documented behaviour, worth handling explicitly rather than
  treating an empty string as "unknown GPU, gate everything off").
- **Under Forward+/Mobile only** (`RenderingDevice` doesn't exist under
  Compatibility, per the confirmed renderer-differences finding above):
  `RenderingServer.get_rendering_device() → RenderingDevice`, then
  `RenderingDevice.limit_get(limit)` for hardware limits (max texture
  size, max storage buffers, workgroup limits — the same category
  `HARDWARE_ACCELERATION.md` §4 already asked for on the Rust/`wgpu` side,
  now the Godot-side equivalent), `RenderingDevice.has_feature(feature)`
  for boolean capability checks, and `get_device_total_memory()`/
  `get_driver_total_memory()` for GPU memory usage — the docs' own
  caveat: **Vulkan-only, debug-build-only, can return 0 when untracked** —
  matching this project's own prior finding on the Rust side
  (`HARDWARE_ACCELERATION.md` 2026-08-20: "there is no VRAM size on
  `AdapterInfo`... no system-wide utilisation query on any backend").
  Treat a `0` here the same honest way that finding already treats it:
  state what's actually known (this application's own usage, not a device
  ceiling), don't fabricate a percentage of an unknown quantity.

### Turning this into named tiers — extending, not inventing, existing precedent

This codebase already solved "detect, suggest, never auto-apply, disclose"
once, for the 2D renderer: `QualityTier` (`Performance`/`Balanced`/
`Quality`/`Ultra`, `render.rs:1169`) and `recommended_quality_tier()`
(`render.rs:1236`) — reads `available_parallelism()`, returns a
suggestion, is **never applied automatically**, caps at one rung below on
Android, and by explicit design **never recommends `Ultra`** on its own.
A 3D capability tier system should be this exact pattern extended, not a
new one invented:

| Proposed tier | Gate | What it offers |
|---|---|---|
| **Unavailable** | 3D view simply doesn't run | 2D map only — today's actual behaviour, unchanged |
| **Basic** | any renderer method, VTF present (guaranteed under Compatibility+) | candidate 1's fixed-low-resolution single mesh, or candidate 4's mechanism at a small fixed chunk count and low-res height texture, unlit drape (§C's shadow-strategy option (a)) |
| **Standard** | `gl_compatibility` at minimum, real device-class signal (not `DEVICE_TYPE_CPU`/software) | candidates 2+4 combined at a real chunk/LOD budget, one shadowed `DirectionalLight3D` (§C, on the confirmed-but-rough-edged Compatibility shadow path) |
| **Full** | `"forward_plus"` or `"mobile"` (`RenderingDevice` present) | GPU-driven culling/indirect draw (§"Draw-call and batching strategy"), any future GPU-side procedural detail |

Four tiers, matching `QualityTier`'s own count, is a deliberate echo, not
a coincidence — this project already has one worked example of how many
tiers is enough before the ladder itself becomes a maintenance burden.
Exact thresholds (what "real device-class signal" means numerically, where
Basic-vs-Standard actually splits) are calibration work for whoever
implements this, informed by real device passes (§D), not decided here.

### Disclosure — required by this project's own standing convention, not optional polish

`STATUS.md`'s 2026-08-30 entry records the exact rule this system must
follow: `CommandIndex` (generated from the live `MenuBar`) reports **"245
entries, 24 unavailable, all 24 carrying a reason"** — every disabled
control states *why*, mechanically, not by convention alone. A gated-off
3D viewport must follow the identical shape: never a silently missing menu
item, always a stated reason drawn from the actual detected gate — *"3D
unavailable: this GPU reports no compute shader support,"* *"3D running
in Basic mode: renderer is Compatibility (`gl_compatibility`),"* etc.,
sourced from the real `get_current_rendering_method()`/`get_video_adapter_type()`
values above, not a generic "not supported here" string.

### Force-enable escape hatch, and what it risks

A `Force enable anyway` control, available at every gate, is required by
the owner's instruction — and the risk it carries should be stated exactly
as plainly as the gate itself, drawing on this project's own real,
already-hit failure classes rather than a generic warning: a forced
`Full`-tier attempt on hardware that only actually has `Standard`
(`RenderingDevice` requested where the renderer doesn't provide one) fails
at the same kind of boundary `HARDWARE_ACCELERATION.md` §9/§27's GPU
self-test/fallback discipline already exists to catch on the Rust/`wgpu`
side — device/context creation failure, missing feature, shader compile
failure — and the honest answer under a forced-and-failing tier is the
same one that discipline already establishes: **fall back one tier and
say so**, never crash the process (`cartalith-rust-conventions`' own rule
that a panic crossing the gdext boundary can take the whole app down
applies with equal force to a forced-and-unsupported 3D code path). A
forced `Standard` attempt on genuinely `Basic`-only hardware risks the
kind of driver-specific instability this project has already measured
once for real: the Compatibility-renderer crash on an AMD desktop GPU
(`archive/GUI_GAP_REGISTER.md` §14.1, worked around with `opengl3_angle`) is a
concrete, real example of "the renderer runs, but not reliably" on
hardware that nominally supports the mode — the force-enable control
should say plainly that it may reproduce exactly that class of failure,
not merely "may run slowly."

## B. Recommendation

**Build it hand-rolled: candidate 4's mechanism (vertex-shader
displacement from a height texture) organized by candidate 2's chunking
and §"Visibility-driven rendering"'s ranked build order (camera-relative
coordinates → `QuadTree<T>`-accelerated frustum culling → CDLOD-style
chunked LOD → instancing/visibility-range fade → coarse occlusion →
GPU-driven culling only if a placed-object system ever needs it), gated by
the tier system in §"Capability detection and tiering," never assumed to
run everywhere. Do not adopt Terrain3D or HTerrain as a dependency.**

Not a shortlist — this is the pick, and the reasoning:

1. **It is genuinely the smallest real path to "detailed," at every
   tier.** Candidate 4 alone solves the VRAM problem that rules candidate
   1 out at scale; candidate 2 alone solves the per-frame-cost problem
   that makes candidate 1 wasteful even at small scale; the streaming
   section's ranked order adds exactly the pieces the owner's second
   correction asked for (visibility-driven rendering, not "draw the whole
   world"), in the order that pays back fastest. This composes into
   exactly the CDLOD/UDLOD architecture `archive/TERRAIN_ARCHITECTURE_RESEARCH.md`
   already recommended — this document independently arrives at the same
   shape from the project's real, current data, hardware-capability
   landscape, and MMO/open-world precedent, not from re-reading that
   research and taking its word for it.
2. **Every data source in §"What the engine already produces" plugs in
   with zero foreign-format bridging**, and the one genuinely reusable
   spatial structure this project already has (`cartalith_spatial::
   QuadTree<T>`) plugs in directly too — `WorldState.field` becomes both
   the height texture *and* the quadtree's own source data, no duplication.
   `build_color_texture`'s output becomes the albedo directly;
   `material_weights`'s six fractions become splat weights directly;
   `build_lithology`'s 7 rock types become a splat index directly.
   Terrain3D's region storage and HTerrain's own resource format both
   require translating into *their* format on every regenerate — real,
   currently unresearched integration cost, against a project that already
   regenerates its entire world on every `Generate()` click.
3. **Matches this project's own consistent pattern.** `REFERENCES.md`
   already treats `noise-rs`, `ndarray`, `bevy` and Vello as "read as
   design reference, not a dependency" for exactly this reason — the
   project ports/hand-builds where the reference algorithm or format
   matters and it has full control, and only reaches for a dependency
   where the win is unambiguous (`zip`, `serde`, `cargo-ndk`, `gdext`
   itself). A terrain-rendering GDExtension sits closer to the
   "hand-build" side of that line here specifically because of point 2 —
   this project's terrain data doesn't arrive from disk once, it is
   regenerated from scratch by code this project owns, every time.
4. **The capability-tier system is the honest way to reach "as detailed
   as you can" without silently punishing the OnePlus 6T or silently
   over-promising to it.** §"Capability detection and tiering" and §A's
   per-candidate minimum-class table both establish that nothing in the
   recommended `Basic`/`Standard` tiers needs a renderer-method change —
   staying on `gl_compatibility` at those tiers avoids reopening every
   prior Android device pass (`ANDROID_BUILD_SCOPE.md`'s multiple real
   hardware verifications) against a different rendering method, and
   avoids the already-known Compatibility-renderer crash class this
   project has hit once on desktop recurring in an unfamiliar new code
   path. `Full` tier (GPU-driven culling, only relevant once/if a
   placed-object system exists) is exactly where a `mobile` renderer
   switch becomes a live question — deferred to when it's actually needed,
   per the owner's own "revisit when a concrete need appears" standard
   (`ROADMAP.md`).
5. **What this costs, stated plainly, not hidden**: this is real
   engineering, not a quick win, and the streaming/tiering work this
   revision adds is real additional scope beyond the first draft's plain
   mesh-and-shader proposal. Terrain3D would very plausibly reach a
   working on-screen result faster for a first cut, at the cost of a
   second native GDExtension dependency with its own Godot-version
   compatibility surface to track independently of `gdext`, an
   authoring-workflow mismatch with this project's regenerate-everything
   pattern that is real but currently unmeasured, and the documented
   "experimental"/texture-array Android caveats. If the owner wants
   working 3D on screen sooner than the milestone plan in §D delivers and
   is willing to accept that tradeoff, Terrain3D is the legitimate
   fallback option, not a rejected one — it is simply not the
   recommendation here.

## C. Detail beyond geometry

The owner said "as detailed as you can." Read against what the engine
already computes, not against a wishlist.

### Normals and AO — mostly free, small new work

The engine has no baked normal texture, but has every input one needs
(`slope_at`/`grad_at`, and the height texture candidate 4 already
requires). The standard, cheapest approach for heightmap terrain —
computing normals in the fragment shader from neighbouring height-texture
samples (a Sobel-style finite difference, exactly what `slope_at`/`grad_at`
already do in Rust, just re-expressed in shader code) — needs **no new
Rust code at all**, only a shader. `build_ao`'s existing cavity map is
directly reusable as a material AO input, with the honest caveat already
in its own doc comment: it is a heightfield cavity approximation tuned for
a top-down 2D hillshade, not real horizon/hemispherical AO for an
oblique 3D camera. It will read *plausibly* from most 3D viewing angles
(it already encodes "this cell sits in a hollow") but was never designed
or verified for a freely-orbiting camera — a real thing to look at once
built, not to assume.

### Triplanar/splat texturing off biome and lithology — the best-covered item on this list

This is close to free. `material_weights` already computes exactly the six
blend fractions (`snow, rock, sand, wetland, canopy, grass`) a splat
shader wants, per cell, from real climate/terrain inputs — not decorative
noise. `build_lithology`'s 7 rock types add a real geological texture
index on top. The only new work is packing these already-computed
per-cell values into weight textures (a straightforward addition
alongside the existing colour-texture bake, not a new computation) and
writing a triplanar-projected 3D splat shader to consume them — the
*data* is the hard part of this kind of feature everywhere else, and here
it already exists, tuned across `archive/TERRAIN_APPEARANCE_SCOPE.md`'s five
appearance milestones.

### Water — real data exists; the 3D rendering integration is new

`sea_level`, `build_water_bodies` (ocean/lake classification),
`build_channels`/Strahler river hierarchy, and the tide/coastal-process
chain (`tidal_forcing`, `buildTideField`, `coastal_process`,
`apply_tidal_sedimentation`, the `tidal_flats` parameter) are all real,
computed, verified fields — not proposals. A 3D water surface (a flat or
gently curved plane at `sea_level`, depth-tinted by reusing
`sea_color_core`'s existing logic, its "wet band" width driven by the real
tidal-range field) is close to a direct reuse of existing math. **Rendering
rivers as 3D geometry is new work**: today rivers are a flat-tinted pixel
treatment in the 2D renderer; a 3D view wanting visible river channels
would need ribbon/strip geometry built from the already-extracted channel
polylines (`build_channels` + Strahler order supply the topology; nobody
has built the "channel polyline → 3D ribbon mesh" step). Real, bounded,
not started.

### Atmosphere and fog — the cheapest item on this list, because it's mostly a Godot feature, not an engine one

`archive/TERRAIN_APPEARANCE_RESEARCH.md` §19 and `VISION.md` both name atmospheric
distance effects as unstarted even in 2D. For a 3D scene specifically,
though, this is largely **free**: Godot's `WorldEnvironment` node ships
distance fog, sky and volumetric fog as built-in features requiring zero
Cartalith-side computation to get a baseline result. The one place engine
data genuinely helps is tuning fog colour/density from something the world
already knows (latitude band, `climate.lat_n`/`lat_s`, or the world's own
temperature field) rather than a flat constant — a small, optional
refinement, not a prerequisite.

### Shadow strategy — real, with a documented rough edge to budget for

The 2D renderer's `build_lights` (6 weighted directions, a dominant
NW sun) is a **baked, static** multi-light hillshade approximation — it
does not map onto a real-time 3D scene's lighting model, which typically
wants one or a few dynamic lights with real shadow maps, not six baked
weights. Two honest options, and they map directly onto the tier system
above: (a) stay unlit for the `Basic` tier — reuse the already-baked 2D
colour texture as pure albedo, sidestepping real-time lighting/shadows
entirely, matching the reference's own basic drape; or (b) add one
`DirectionalLight3D` at `Standard` tier and above, seeded from
`build_lights`' primary sun direction (already-computed data, not a new
parameter). Godot's Compatibility renderer **does support one shadowed
directional light** — added by
[`godotengine/godot` PR #77496](https://github.com/godotengine/godot/pull/77496)
("Implement 3D shadows in the GL Compatibility renderer") — with real,
documented rough edges in that code path (lit surfaces reading brighter
than expected with shadows enabled on some issues, shadowed lights needing
a separate render pass from non-shadowed ones on mobile). Budget a real
device pass to look at this directly before trusting it, matching this
project's own "verify on hardware" discipline (`DECISIONS.md` §5).

### What exists vs. what's new work — summary

| Detail | Data already computed | New work needed |
|---|---|---|
| Normals | slope/gradient/curvature math (Rust) | fragment-shader finite-difference from height texture (shader only) |
| AO | `build_ao` cavity map | reuse as texture channel; verify it reads well from oblique angles |
| Splat/triplanar material | `material_weights`, `build_lithology`, `SplatTextures` | pack weights into textures; write triplanar shader |
| Sea colour/depth | `sea_color_core`, `sea_level` | 3D water plane + shader reusing the same logic |
| Tidal wet band | `tidal_forcing`/`buildTideField`, `tidal_flats` | wire the field into the water shader |
| Rivers as 3D geometry | `build_channels`, Strahler order (topology only) | new: polyline → ribbon mesh |
| Atmosphere/fog | — (Godot built-in) | `WorldEnvironment` setup; optional data-driven tuning |
| Shadows | `build_lights`' primary direction (as a seed only) | new: real-time light + shadow map, device-verified |

## D. What it would cost — staged milestones

The staged milestones proposed here became `3D_VIEWPORT_SCOPE.md`'s 3D-0 to 3D-8, which supersede them. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

## E. Where this conflicts with existing decisions

The conflicts with existing decisions (`DECISIONS.md` §4, "2D only for v1") were resolved by Ruling CS and recorded as `DECISIONS.md` §4a beside §4. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

## Sources consulted

- [`kurtkuehnert/terrain_renderer`](https://github.com/kurtkuehnert/terrain_renderer) — UDLOD/Chunked Clipmap, already `archive/TERRAIN_ARCHITECTURE_RESEARCH.md`'s primary reference.
- [`fstrugar/CDLOD`](https://github.com/fstrugar/CDLOD) — quadtree/distance LOD reference.
- [`TokisanGames/Terrain3D`](https://github.com/TokisanGames/Terrain3D) and its [platform support docs](https://terrain3d.readthedocs.io/en/latest/docs/platforms.html).
- [`Zylann/godot_heightmap_plugin`](https://github.com/Zylann/godot_heightmap_plugin) and [issue #105, flat terrain on Android/GLES3](https://github.com/Zylann/godot_heightmap_plugin/issues/105).
- [Godot 4.7 renderer overview](https://docs.godotengine.org/en/4.7/tutorials/rendering/renderers.html) — Forward+/Mobile/Compatibility compute-shader and platform support, fetched directly.
- [`godotengine/godot` PR #77496](https://github.com/godotengine/godot/pull/77496) — 3D shadow support landing in the Compatibility renderer, and its known rough edges.
- [Godot occlusion culling tutorial](https://docs.godotengine.org/en/stable/tutorials/3d/occlusion_culling.html) — `OccluderInstance3D`, Embree-based CPU rasterization, documented limits.
- [Godot visibility ranges (HLOD)](https://docs.godotengine.org/en/stable/tutorials/3d/visibility_ranges.html) — `visibility_range_begin`/`end`, automatic mesh LOD.
- `RenderingServer`/`RenderingDevice` class docs (fetched from `godotengine/godot`'s own `doc/classes/*.xml`) — exact method names for capability queries (`get_current_rendering_method`, `get_video_adapter_*`, `limit_get`, `has_feature`, `get_device_total_memory`).
- [Godot: "Emulating Double Precision on the GPU to Render Large Worlds"](https://godotengine.org/article/emulating-double-precision-gpu-render-large-worlds/) — real precision-loss numbers (6.25 cm at 1,000 km; severe artifacts at 10,000 km), the split-float-pair technique, and the `precision=double` build option.
- [Nanite Virtualized Geometry](https://dev.epicgames.com/documentation/en-us/unreal-engine/nanite-virtualized-geometry-in-unreal-engine) (Epic's own docs) and secondary technical summaries — cluster/streaming/software-rasterizer mechanism, cited to say plainly why it doesn't fit Godot 4.7 or this app.
- [Intel `GameTechDev/MaskedOcclusionCulling`](https://github.com/GameTechDev/MaskedOcclusionCulling) and its [technical PDF](https://www.intel.com/content/dam/develop/external/us/en/documents/merging-masked-occlusion-culling-hierarchical-buffers-faster-rendering.pdf).
- Ubisoft's GPU-driven rendering pipeline pattern (SIGGRAPH 2015, Assassin's Creed Unity), via [`vkguide.dev`'s GPU-driven engines tutorial](https://vkguide.dev/docs/gpudriven/gpu_driven_engines/) and [compute culling tutorial](https://vkguide.dev/docs/gpudriven/compute_culling/).
- [reduz's GPU-Driven Renderer Proposal for Godot 4.x](https://gist.github.com/reduz/c5769d0e705d8ab7ac187d63be0099b5) — confirms no first-party GPU-driven pipeline ships with Godot.
- [Ghost of Tsushima, "Zen of Streaming" (GDC 2021)](https://gdcvault.com/play/1027545/Zen-of-Streaming-Building-and) and [slide PDF](https://media.gdcvault.com/GDC+2021/ghost_streaming_gdc2021.pdf); [Samurai Landscapes](https://gdcvault.com/play/1027352/Samurai-Landscapes-Building-and-Rendering).
- [Horizon Forbidden West, "Scaling Tools for Millions of Assets"](https://www.gdcvault.com/play/1028848/Scaling-Tools-for-Millions-of) and ["Adventures with Deferred Texturing"](https://gdcvault.com/play/1027553/Adventures-with-Deferred-Texturing-in).
- Guild Wars 2 GDC talks: ["Programming the Next Generation Online World"](https://gdcvault.com/play/1016640/Guild-Wars-2-Programming-the) and ["Scaling from One to Millions"](https://www.gdcvault.com/play/1018078/Guild-Wars-2-Scaling-from) (paywalled; confirmed from secondary summaries only, flagged in text).
- EVE Online's Trinity/Carbon engine GPU-driven pipeline, via [`nosygamer.blogspot.com`'s coverage](https://nosygamer.blogspot.com/2025/03/eve-onlines-trinity-graphics-engine.html); server tech via [GDC's "The Server Technology of EVE Online"](https://gdcvault.com/play/1030721/The-Server-Technology-of-EVE) (cited for completeness, not as rendering evidence).
- [Star Citizen's Object Container Streaming](https://starcitizen.tools/Object_Container_Streaming) — 64-bit precision + network-relevance streaming, and why only the precision half transfers to Cartalith.
- Microsoft Flight Simulator 2020's Bing Maps/Azure streaming, via [`mspoweruser.com`](https://mspoweruser.com/microsoft-flight-simulator-bing-maps/) and [`techtimes.com`](https://www.techtimes.com/articles/245531/20190930/microsoft-flight-simulator-2020-makes-use-of-bing-maps-azure-cloud-platform-for-added-realism.htm).
- The Witcher 3 / REDengine 3, Marcin Gollent's GDC 2014 talk ["Landscape Creation and Rendering in REDengine 3"](https://archive.org/details/GDC2014Gollent) — one figure in the source summary self-contradicted and is flagged unverified in text rather than silently resolved.
- `reference/FUNCTION_INDEX.md` lines 1114-1160 (`Cartalith Gen1 v2.10.html` 14198-14513) — the reference app's own 3D drape view implementation.

---

## Status: parked 2026-08-31 — three questions left open

Parked by the owner 2026-08-31 (*"let's keep that for later"*); approved and scheduled as Ruling CS on 2026-10-19, recorded as `DECISIONS.md` §4a. Where the build stands is `STATUS.md`; the open milestones are in `3D_VIEWPORT_SCOPE.md` and `OUTSTANDING_WORK.md`. Cut 2026-11-29 (Ruling IG); the full text is in `archive/3D_TERRAIN_RENDER_RESEARCH_2026-11-29.md` under the same heading.

## Answered 2026-09-01 — questions 1 and 2, the second by measurement

Prompted by the owner, 2026-09-01: *"check vulkan and direct
implementation."* Five investigations and three adversarial reviews.
**This section answers the three questions parked above and changes
nothing else.** The 3D work stays parked — that is the owner's ruling of
2026-08-31 and only the owner lifts it. No `project.godot` key, no
`Cargo.toml`, no shader and no source file was touched producing this;
the measurements below were taken with launch flags against the committed
`_shot.tscn` harness, which edits nothing.

### Question 1 — answered: inherited, and the rationale was never missing

`git log --all -S'gl_compatibility' -- godot-project/project.godot`
returns exactly one commit, `d1922fe` (2026-08-11 14:05), the Phase 0
walking skeleton that *created* `project.godot`. Both renderer keys have
been untouched since. `DECISIONS.md` contains no renderer decision at all
— a case-insensitive grep for `gl_compatibility|rendering_method|
forward_plus|RenderingDevice` returns nothing. So the setting was
inherited, not forced and not traded for.

But "no rationale was ever recorded" would be wrong, and it was the first
thing four of five investigations assumed. The rationale is in
`.claude/skills/godot-shell/SKILL.md` §"Choose the renderer before you
build the UI", which `git show d1922fe --stat` puts in the *same commit*
as `project.godot`: *"The MVP is a 2D map on desktop and Android, which
points at **Compatibility** — it reaches the most Android hardware and
asks the least of it… Compatibility has no compute shaders, and
`GPUParticles2D`/`GPUParticles3D` silently do nothing under it. Neither
matters for a terrain viewer whose work happens in Rust. Both would
matter if the later 3D phase wants GPU terrain work, so revisit the
choice there rather than inheriting it by default."* The cost was named,
knowingly accepted, and given a revisit trigger. **A `DECISIONS.md` entry
restating it would be a second source for one claim — the habit
`CLAUDE.md` §"One place holds state" exists to stop — so none is
proposed.**

**Correction, and it lands on this document rather than on
`ANDROID_BUILD_SCOPE.md`.** Question 1 above states that
`ANDROID_BUILD_SCOPE.md:707-717` *"attributes it to the `6a97911`
GL-context bug"*. It does not. Lines 704-718 there are a narrative of
tapping **Create a new world** and a logcat-cleanliness statement; the
quoted phrase is at 723-724, inside a section headed *"The `6a97911`
GL-context bug does not bite on Android — verified"*, which checks
whether a hazard *recurs* on Android and makes no claim about why the
renderer was chosen. That file is accurate as written. The false
attribution — and the mis-cited line range — originate in question 1's
own text on this page, and are corrected here rather than by rewriting
it. The chronology is also backwards: `6a97911` is 2026-08-20, nine days
after the setting.

### Question 2 — answered, and the answer is negative for the pairing that matters

Two different pairings have been confused under one question.

**Godot-on-GL alongside wgpu-on-Vulkan is answered, fixed, and shipping.**
`6b2c4d9` (2026-08-23) diagnosed the `6a97911` crash as wgpu standing up
a *second OpenGL context* inside Godot's own GL process via
`InstanceDescriptor::new_without_display_handle()`, whose `backends`
field defaults to `Backends::all()`. `cartalith-gpu/src/multi.rs`'s
`COMPUTE_BACKENDS` (`VULKAN | DX12 | METAL | BROWSER_WEBGPU`) now masks
GL off the descriptor, and `compute_instance()` is the crate's only
`wgpu::Instance` construction site. Note the mechanism: **the fix works
by keeping the two GPU stacks on different APIs.** Godot-on-GL is not an
untidy accident awaiting a renderer switch; it is half of the mitigation.

**Godot-on-Vulkan alongside wgpu-on-Vulkan — the pairing a renderer
switch would actually create, and the only one that can reach
`RenderingDevice` — had never been run. It has now, and it fails.**
Measured 2026-09-01 on the dev desktop (Godot 4.7.1 stable official, AMD
Radeon RX 7800 XT, driver 26.7.1, Windows 11), driving the committed
`_shot.tscn`/`_shot.gd` harness at 1280x800, generating 512 x 384 with
the shell's own GPU-on default:

| Godot renderer / driver | boot + render | boot + generate |
|---|---|---|
| `gl_compatibility` / opengl3 | clean | **clean**, exit 0, PNG saved |
| `forward_plus` / vulkan | clean | **`VK_ERROR_DEVICE_LOST`**, signal 4, 3 of 3 |
| `forward_plus` / d3d12 | clean, exit 0 | **`DXGI_ERROR_DEVICE_REMOVED` (0x887a0005)**, segfault, 1 of 1 |
| `mobile` / vulkan | not run | **`VK_ERROR_DEVICE_LOST`**, signal 4, 1 of 1 |

Four observations follow, and the third is the one nobody predicted.

1. **The 2D shell really is backend-portable.** Every RenderingDevice
   configuration boots, renders the full `app.tscn` and saves a
   screenshot. The grep-based audits — no `GPUParticles`, no
   `SubViewport` in the render path, both shaders `shader_type
   canvas_item`, three keys in `[rendering]` — were all correct about the
   node graph.
2. **They were measuring the wrong thing.** The failure is not in the
   shell's primitives; it is process-level GPU device loss during a
   generate. No enumeration of node types could have found it.
3. **It is not same-API contention.** Godot-on-D3D12 with wgpu-on-Vulkan
   puts the two stacks on *different* APIs — precisely the separation
   that makes today's arrangement work — and it still loses the device,
   reporting it as failed 2 688-byte and 992-byte canvas vertex/index
   buffer creations that cascade into RID failures and a segfault inside
   GDScript UI construction (`dcc_widgets.gd:438` ←
   `world_workspace.gd::_build_paint` ← `_on_generation_finished`).
   Under Vulkan the last breadcrumbs are `UI_PASS`/`BLIT_PASS` and
   `VK_EXT_device_fault` reports "No fault detected", consistent with a
   driver reset (TDR) rather than a page fault.
4. **Boot is clean and generate is not, on all three.** Whatever this is,
   it is triggered by the work a generation does, not by the renderer
   coming up.

**What is *not* isolated, stated plainly: whether wgpu causes it at
all.** The control is one generate under `forward_plus` with
`use_gpu=false`, and it cannot be run with launch flags —
`godot-project/shell/engine_bridge.gd` line 201 calls `param_set
("use_gpu", true)` unconditionally in `_ready`, overriding the Rust
`WorldParams::default()` of `false`. That is a one-line temporary edit
and one run, and this investigation was read-only, so it was not made.
Until it is, the honest statement is: **on this hardware, a Godot
RenderingDevice renderer and this application's generate do not survive
one process together, mechanism unattributed.**

### Question 3 — collapses, and not for the reason expected

Its own text says it branches on question 2. Question 2 resolved
negative, so the branch is taken: a raised device floor buys nothing,
because the floor was never the constraint. Godot 4.7's own system
requirements name the Adreno 630 — the OnePlus 6T's GPU — as the
*recommended* example for the Mobile renderer (and for Compatibility),
so the attached handset already clears the Mobile minimum comfortably
(verified in Godot 4.7 docs). What blocks Mobile on that handset is not
its hardware.

Two arguments offered for the floor question should be struck rather than
carried forward. **Android reach percentages do not price anything
here**: `godot-project/export_presets.cfg` has
`gradle_build/use_gradle_build=false` and the recorded distribution is a
sideloaded APK to the owner's own two handsets, so Play Store device
counts are not a cost this project pays in either direction. And
**Godot 4.7 already degrades per device at runtime**:
`rendering/rendering_device/fallback_to_opengl3` defaults true, so a
Vulkan-incapable handset falls back to Compatibility rather than being
excluded (verified in Godot 4.7 docs; the Android implementation detail
was reported by review from the engine source and is not re-verified
here).

### What remains open

- **The wgpu isolation control.** One line in `engine_bridge.gd`, one
  run. It converts "a renderer switch is dangerous on this machine" into
  either "wgpu and Godot-RD cannot share this process" or "this app's
  generate trips a GPU reset regardless of who else is on the device" —
  and the second would be a bug worth chasing on its own terms.
- **Whether any of this is true off this desktop.** Every failing run
  above is one RX 7800 XT on one driver. The same matrix on other
  hardware is unknown, and this GPU already has a recorded history of
  renderer-specific misbehaviour (`archive/GUI_GAP_REGISTER.md` §14.1).
- **What the GPU path actually does on the 6T.** Unchanged from the
  parked text, and still the highest-value cheap unknown in this area:
  wgpu, wgpu-hal and ash *are* compiled into the shipped
  `libcartalith_godot.so` (both arm64 binaries contain `libvulkan.so`
  and `vkGetInstanceProcAddr`), there is no `cfg(target_os = "android")`
  gate anywhere in `cartalith-gpu/src/`, and the shell turns GPU on at
  startup on every platform. The claim that Android "runs the CPU
  pipeline entirely" traces to a Performance readout taken thirteen
  hours *before* that GPU-on default landed, and the device passes' PASS
  condition — zero `wgpu` lines in logcat — cannot fail, because no
  logger is installed anywhere in the workspace, so wgpu's `log` output
  goes to the default no-op logger and `cartalith-gpu`'s own
  `eprintln!` failure path is not routed to logcat. Opening
  **View ▸ Performance** on the handset after one generate answers it.
- **Two stale cross-references, noted not fixed** (this document is not
  their home): `archive/TERRAIN_APPEARANCE_SCOPE.md:44` and `:814` both cite
  `STATUS.md` for a finding that `gl_compatibility` cannot dispatch
  compute; `STATUS.md` contains no such statement, and the finding lives
  in the retired `archive/CHANGELOG_native_retired.md`.

**Nothing here unparks 3D, and nothing here proposes changing
`renderer/rendering_method`.** The Milestone 0 decision in §D — stay on
`gl_compatibility`, because switching means re-verifying every prior
Android device pass — stands, and now stands on a measurement rather than
on caution.
