# Rust performance repository audit, with VROOOM and an Android/Windows architecture

**Research, not a scope and not a status file (2026-12-26, asked by the owner).** It adopts nothing: decisions stay in `DECISIONS.md`
and `LARGE_ITEM_RULINGS.md`. Ideas for Cartalith are input for phase R3 of `REFACTOR_PLAN.md` and are measured there first. No earlier
version of this file was found on the PC, so this is a new document. Nothing in it was built or benchmarked here unless a line says so.

## Executive summary

1. **VROOOM is a reference for CPU-side graphics, not a hardware GPU backend.** The source supports this directly: it
   reports itself as a CPU device. It has no Windows host, no release and no published benchmark. I found no evidence of
   Khronos conformance.
2. **For a new Rust app on Android and Windows, start with Option B (wgpu plus a UI framework).** Move to Option A
   (`ash`) only when a measurement shows a cost that wgpu cannot remove.
3. **Nothing here justifies moving Cartalith off Godot or wgpu.** The useful results are small, exact changes to
   Cartalith's own code (Part 4).
4. **The solid library base for Windows and Android is small**, and Cartalith already uses the parts that matter to it. For Cartalith the
   gain is in its own code and in profiling, not in new libraries (Part 1, "Cartalith").
5. **Licences:** the recommended projects are permissive. `triangle-rs` limits commercial use, GEOS is LGPL, Slint has conditions, and
   gdext (used here) is MPL-2.0 (Part 1, "Licences").

## Contents

- [Part 1. Repository catalogue and licences](#part-1-repository-catalogue-and-licences)
  - [How to read this](#how-to-read-this)
  - [Main findings](#main-findings)
  - [1. GUI and rendering](#1-gui-and-rendering)
  - [2. GPU](#2-gpu)
  - [3. CPU and SIMD](#3-cpu-and-simd)
  - [4. Memory](#4-memory)
  - [5. Geometry and GIS](#5-geometry-and-gis)
  - [6. Compression and images](#6-compression-and-images)
  - [7. Serialization](#7-serialization)
  - [8. Profiling](#8-profiling)
  - [9. Licences](#9-licences)
  - [10. Grouped verdicts](#10-grouped-verdicts)
  - [11. Cartalith](#11-cartalith)
  - [Not verified](#not-verified)
  - [How Parts 2 to 4 are tagged](#how-parts-2-to-4-are-tagged)
- [Part 2. VROOOM](#part-2-vrooom)
  - [2.1 The claims, checked](#21-the-claims-checked)
  - [2.2 Where it runs](#22-where-it-runs)
  - [2.3 Architecture](#23-architecture)
  - [2.4 Modules as reuse candidates, in the priority order asked for](#24-modules-as-reuse-candidates-in-the-priority-order-asked-for)
  - [2.5 What each area does](#25-what-each-area-does)
  - [2.6 Algorithms worth adapting](#26-algorithms-worth-adapting)
  - [2.7 Recommendation](#27-recommendation)
- [Part 3. A high-performance Rust app on Android and Windows](#part-3-a-high-performance-rust-app-on-android-and-windows)
  - [3.1 Layers](#31-layers)
  - [3.2 Platform adapters](#32-platform-adapters)
  - [3.3 Graphics API](#33-graphics-api)
  - [3.4 Renderer](#34-renderer)
  - [3.5 User interface](#35-user-interface)
  - [3.6 Comparison](#36-comparison)
  - [3.7 Option A: maximum control (ash)](#37-option-a-maximum-control-ash)
  - [3.8 Option B: lower risk (wgpu and a UI framework)](#38-option-b-lower-risk-wgpu-and-a-ui-framework)
  - [3.9 Shaders](#39-shaders)
  - [3.10 Memory and resources](#310-memory-and-resources)
  - [3.11 Benchmark method](#311-benchmark-method)
  - [3.12 Six stages, each with an exit test](#312-six-stages-each-with-an-exit-test)
  - [3.13 Risks](#313-risks)
  - [3.14 Licence points for this choice only](#314-licence-points-for-this-choice-only)
- [Part 4. What this means for Cartalith](#part-4-what-this-means-for-cartalith)
  - [4.1 Does anything justify leaving Godot or wgpu?](#41-does-anything-justify-leaving-godot-or-wgpu)
  - [4.2 Ideas that could enter R3](#42-ideas-that-could-enter-r3)
  - [4.3 What to skip](#43-what-to-skip)
  - [4.4 Owner decisions, if ever reopened](#44-owner-decisions-if-ever-reopened)
- [Not verified](#not-verified-1)
- [Sources](#sources)

---

## Part 1. Repository catalogue and licences

Research only, 2026-12-26. No code was changed. VROOOM and the Android/Windows architecture are Parts 2 to 4.

### How to read this

**Tags.** `[M]` measured by the source project (their figure, not re-run here). `[D]` documented by the project, registry
or advisory database. `[R]` read in a source file or manifest this session. `[C]` measured earlier in Cartalith and
recorded in `PERFORMANCE_TECHNIQUES_RESEARCH.md`. `[J]` my judgement.

**Identity facts.** Release = newest non-yanked stable version on crates.io and its upload date. Commit = date of the
newest commit on the default branch (the repository's `commits.atom`). Licence = the licence files in the repository,
cross-checked with the crates.io `license` field. MSRV = the crate's declared `rust-version`; "-" means none declared.
All read 2026-12-26. Each project link is the repository; `crates.io/crates/<name>` is the second source.

**Platforms.** W Windows, A Android, L Linux. "port." = portable Rust with no platform backend; I did not check each
project's CI, so this is `[J]`.

**Effort.** S under a day, M days, L a week or more `[J]`. "Perf: none verified" means I quote no figure for it.

### Main findings

1. For a Windows plus Android app, the solid base is small: `wgpu`, `rayon`, `harfrust`/`skrifa`, `zstd`, `zlib-rs`,
   `png`, `postcard`, `geo`/`rstar`, and Tracy. `[J]`
2. No Rust GUI toolkit here is a safe default on both targets. GPUI has no Android backend; Iced has no mobile support;
   Xilem calls itself experimental; Slint documents Android but has licence conditions. `[D]`/`[R]`
3. Explicit non-commercial Rust projects in graphics, terrain and geometry are few. The one that matters is Shewchuk's
   Triangle, reachable through `triangle-rs`. `[D]`
4. Several familiar names are dead: `bincode`, `rustybuzz`, `generational-arena`, the original `jemallocator`,
   `ttf-parser` (still a GPUI dependency). `[D]`
5. For Cartalith the useful speed-up work is in its own code and in profiling, not in new libraries. `[J]`

---

### 1. GUI and rendering

| Project | Licence | Platforms | Release | Commit | MSRV | Verdict |
|---|---|---|---|---|---|---|
| [GPUI](https://github.com/zed-industries/gpui) | Apache-2.0 | W L, macOS, web; no A | 0.3.0, 2026-12-09 | 2026-12-26 | - (latest stable) | architecture reference; reject for A |
| [GPUI-CE](https://github.com/gpui-ce/gpui-ce) (fork) | Apache-2.0 | not verified | tag v0.3.0, 2026-10-16 | 2026-12-26 | not verified | watch only |
| [Slint](https://github.com/slint-ui/slint) | GPL-3.0 or Royalty-free 2.0 or commercial | W A L, macOS, iOS, embedded | 1.19.1, 2026-11-24 | 2026-12-24 | 1.95 | investigate |
| [Iced](https://github.com/iced-rs/iced) | MIT | W L, macOS, web | 0.14.0, 2025-12-07 | 2026-12-11 | 1.88 | investigate desktop; reject for A |
| [Masonry + Xilem](https://github.com/linebender/xilem) | Apache-2.0 | W L; A experimental | 0.5.0, 2026-12-03 | 2026-12-26 | **1.100** | study |
| [Vello](https://github.com/linebender/vello) (`vello_cpu`, `vello_gpu`, `vello` research) | Apache-2.0 or MIT | W A L, web | cpu/gpu 0.5.0, research 0.12.1, 2026-12-07 | 2026-12-21 | 1.89 | cpu: benchmark; gpu: investigate; compute: research |
| [Parley](https://github.com/linebender/parley) | Apache-2.0 or MIT | port. | 0.14.0, 2026-12-02 | 2026-12-24 | 1.96 | investigate |
| [cosmic-text](https://github.com/pop-os/cosmic-text) | MIT or Apache-2.0 | W L, macOS full; A needs font fallback work | 0.19.0, 2026-04-22 | 2026-12-15 | 1.89 | investigate |
| [HarfRust](https://github.com/harfbuzz/harfrust) | MIT | port. | 0.16.2, 2026-11-27 | 2026-12-26 | 1.85 | adopt |
| [Swash](https://github.com/dfrg/swash) | Apache-2.0 or MIT | port. | 0.2.11, 2026-12-14 | 2026-12-14 | - | investigate |
| [Fontations / skrifa](https://github.com/googlefonts/fontations) | MIT or Apache-2.0 | port. | 0.50.0, 2026-11-10 | 2026-12-24 | 1.85 | adopt |
| [rustybuzz](https://github.com/harfbuzz/rustybuzz) | MIT | port. | 0.20.1, 2024-11-12 | 2026-07-26, **archived** | - | reject |

- **GPUI.** Purpose: the Zed editor's GPU UI framework. Architecture: entities and views build an element tree, layout by
  `taffy`, drawing straight to the platform API, with per-platform and per-renderer crates (Direct3D 11 on Windows,
  Metal, wgpu) `[D]`/`[R]` ([README](https://github.com/zed-industries/gpui/blob/main/README.md)). Perf: the README
  states a 120 fps design goal; no measurement verified. Deps: large (77 required and optional normal entries on
  crates.io), including `ttf-parser`, flagged unmaintained
  ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)), plus `zed-font-kit` and `zed-scap`
  forks `[R]`. Pre-1.0 with breaking releases; suggests root `[patch]` entries for unfixed upstream bugs `[D]`. Open:
  RTL text rendering ([#36](https://github.com/zed-industries/gpui/issues/36)). Effort L.
- **Slint.** Purpose: declarative UI toolkit with its own `.slint` language. Renderers: femtovg (OpenGL ES 2.0), Skia,
  software; an `android-activity` backend `[D]`/`[R]`
  ([README](https://github.com/slint-ui/slint/blob/master/README.md)). Perf: none verified. Deps: own `i-slint-*`
  crates; Skia is a large C++ build. Open Android issues are mostly text entry (13 open with "android" in the title, for
  example [#15605](https://github.com/slint-ui/slint/issues/15605)) `[D]`. Effort M to L.
  **Licence, with care** `[D]` ([LICENSE.md](https://github.com/slint-ui/slint/blob/master/LICENSE.md),
  [Royalty-free 2.0](https://github.com/slint-ui/slint/blob/master/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md)):
  choose GPL-3.0, the Royalty-free licence or a paid one. Royalty-free covers proprietary desktop, mobile and web apps
  at no cost only with attribution (the `AboutSlint` widget or a badge on the download page); it excludes embedded
  systems, standalone redistribution of Slint, and apps that expose Slint's APIs. It is not an OSI licence. The 1.19.1
  crate metadata names commercial licence "Software-3.0" while `master` names "Software-4.0" `[R]`; read the text for
  the version you pin.
- **Iced.** Elm-style message/update/view; `iced_wgpu` with a `tiny-skia` software fallback; text via `cosmic-text` and
  its own `cryoglyph` `[D]`/`[R]` ([README](https://github.com/iced-rs/iced/blob/master/README.md), which calls it
  experimental). Perf: none verified. Open: mobile support ([#302](https://github.com/iced-rs/iced/issues/302), since
  2020), accessibility ([#552](https://github.com/iced-rs/iced/issues/552)), a Windows Japanese IME fault
  ([#3189](https://github.com/iced-rs/iced/issues/3189)). No release for over a year. Effort M desktop.
- **Masonry / Xilem.** Masonry is a retained widget tree with explicit event and update passes; Xilem is a reactive view
  layer over it. Built on winit, Vello and wgpu, Parley, AccessKit `[D]`
  ([README](https://github.com/linebender/xilem/blob/main/README.md)). Perf: none verified. MSRV 1.100 `[R]`. An Android
  example has a crash report ([#1377](https://github.com/linebender/xilem/issues/1377)). Effort L. Read the pass
  architecture even if you never ship it.
- **Vello.** Three 2D vector renderers: `vello_cpu` (SIMD via `fearless_simd`, multithreaded; the project calls it the
  most mature), `vello_gpu` (CPU path preprocessing, GPU raster, no compute shaders), and the compute-shader `vello`,
  now labelled experimental research `[D]` ([README](https://github.com/linebender/vello/blob/main/README.md)). Perf:
  none verified. Android issues for the compute renderer: glitches
  ([#723](https://github.com/linebender/vello/issues/723)), low frame rate
  ([#765](https://github.com/linebender/vello/issues/765)), Adreno 7xx pipeline failures in Chrome
  ([#1957](https://github.com/linebender/vello/issues/1957)). Effort M.
- **Text shaping and layout.** HarfRust is the HarfBuzz shaping port, now inside the HarfBuzz organisation, with no
  `unsafe` of its own `[D]`. Perf `[D]`: similar to HarfBuzz on common Latin, faster or slower by workload; the project
  gives no single figure ([README](https://github.com/harfbuzz/harfrust/blob/main/README.md)); it has no font-size
  property (scale the result yourself) and some known HarfBuzz test differences. `skrifa` parses fonts and loads
  outlines and is used by Chromium `[D]`. Layout on top: Parley (with `fontique` for font discovery) or cosmic-text
  (its own fallback lists, `swash` rasterising) `[D]`/`[R]`. rustybuzz is archived and flagged
  ([RUSTSEC-2026-0206](https://rustsec.org/advisories/RUSTSEC-2026-0206.html)). Effort M.

### 2. GPU

| Project | Licence | Platforms | Release | Commit | MSRV | Verdict |
|---|---|---|---|---|---|---|
| [wgpu](https://github.com/gfx-rs/wgpu) | MIT or Apache-2.0 | W (Vulkan, DX12, GL), A L (Vulkan, GL ES 3), macOS, web | 31.0.1, 2026-12-05 | 2026-12-23 | 1.87 | adopt |
| [naga](https://github.com/gfx-rs/wgpu/tree/trunk/naga) | MIT or Apache-2.0 | port. | 31.0.1, 2026-12-05 | with wgpu | 1.87 | adopt |
| [ash](https://github.com/ash-rs/ash) | MIT or Apache-2.0 | W A L | 0.38.0, **2024-04-01** | 2026-12-15 | 1.69 | investigate |
| [rust-gpu](https://github.com/Rust-GPU/rust-gpu) | MIT or Apache-2.0 | SPIR-V targets | 0.11.0, 2026-10-13 | 2026-12-09 | pinned toolchain not verified | research only |
| [Cranelift](https://github.com/bytecodealliance/wasmtime/tree/main/cranelift) | Apache-2.0 WITH LLVM-exception | x86-64, aarch64, s390x, riscv64 | 0.139.1, 2026-12-22 | 2026-12-24 | 1.98 | reject unless you generate code at run time |
| [gpu-allocator](https://github.com/Traverse-Research/gpu-allocator) | MIT or Apache-2.0 | W L, A not stated | 0.28.0, 2025-09-26 | 2026-11-23 | 1.71 | adopt with ash |
| [gpu-alloc](https://github.com/zakarumych/gpu-alloc) | MIT or Apache-2.0 | port. | 0.6.2, 2026-06-29 | 2026-06-29 | - | reject (prefer the two beside it) |
| [vk-mem-rs](https://github.com/gwihlidal/vk-mem-rs) | MIT or Apache-2.0 | W L, macOS listed | 0.5.0, 2025-08-12 | 2026-07-08 | - | investigate |
| [Basis Universal](https://github.com/BinomialLLC/basis_universal) | Apache-2.0 (third-party parts BSD-3, MIT) | W L; A via your own build, not verified | v2.5 line, v3.0 pending | 2026-12-24 | C++ | investigate if shipping textures |
| [basis-universal-rs](https://github.com/aclysma/basis-universal-rs) | MIT or Apache-2.0 | port. + C++ | 0.3.1, **2023-11-02** | 2023-11-02 | - | reject (stale) |
| [ktx2](https://github.com/BVE-Reborn/ktx2) | Apache-2.0 | port. | 0.5.0, 2026-04-19 | 2026-11-14 | 1.56 | adopt if you use KTX2 |

- **wgpu.** A safe WebGPU-shaped API over `wgpu-core` and `wgpu-hal`; backend table in the
  [README](https://github.com/gfx-rs/wgpu#supported-platforms) `[D]`. Android and Linux Vulkan are first class, GL is
  best effort. Perf: none verified. Deps: `wgpu-hal`, `naga`, and through hal `ash` and `gpu-allocator` `[R]`.
  A major version every few months (30.0.0 2026-07-01, 31.0.0 2026-12-04)
  ([changelog](https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md)) `[D]`. Pipeline caches work on Vulkan only and
  matter mostly on Android ([source](https://github.com/gfx-rs/wgpu/blob/trunk/wgpu/src/api/pipeline_cache.rs)) `[D]`.
  Effort M.
- **naga.** Shader front ends WGSL, SPIR-V, GLSL; back ends SPIR-V, HLSL (SM 5.0+), MSL, GLSL, WGSL; no DXIL output
  ([README](https://github.com/gfx-rs/wgpu/tree/trunk/naga)) `[D]`. Also usable alone to validate shaders without a
  GPU. Perf: none verified. Effort S.
- **ash.** Thin generated Vulkan bindings, no required dependencies `[R]`. You own lifetimes, synchronisation and
  `unsafe`. The repository is active but the last release is from April 2024 `[D]`. Effort L.
- **rust-gpu.** A `rustc` back end that compiles Rust to SPIR-V; the project calls itself early stage and not production
  ready ([README](https://github.com/Rust-GPU/rust-gpu)) `[D]`. Effort L.
- **Cranelift.** A code generator with its own IR; described as production ready inside Wasmtime
  ([README](https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md)) `[D]`. It does not make an
  ordinary ahead-of-time Rust app faster `[J]`. MSRV 1.98. Effort L.
- **Allocators.** `gpu-allocator` (Vulkan, D3D12, Metal; pure Rust) is what wgpu itself uses `[R]`. `vk-mem-rs` binds
  AMD's C++ VMA (linear and buddy pools, statistics) `[D]`. Perf: none verified. Effort M.
- **Basis Universal.** Supercompressed textures (ETC1S, UASTC and newer profiles) in KTX2 or `.basis`, transcoded to the
  device's block format, which is the useful part for one asset set on desktop and Android `[D]`
  ([README](https://github.com/BinomialLLC/basis_universal),
  [file licences](https://github.com/BinomialLLC/basis_universal/blob/master/.reuse/dep5)). The Rust binding vendors an
  old encoder, so a current build needs your own FFI `[J]`. Effort M to L.

### 3. CPU and SIMD

| Project | Licence | Platforms | Release | Commit | MSRV | Verdict |
|---|---|---|---|---|---|---|
| [rayon](https://github.com/rayon-rs/rayon) | MIT or Apache-2.0 | port. | 1.12.0, 2026-04-14 | 2026-10-27 | 1.80 | adopt |
| [crossbeam](https://github.com/crossbeam-rs/crossbeam) | MIT or Apache-2.0 | port. | 0.8.5, 2026-09-05 | 2026-12-25 | 1.61 | adopt where needed |
| [wide](https://github.com/Lokathor/wide) | Zlib or Apache-2.0 or MIT | x86, aarch64 NEON, wasm | 1.8.0, 2026-12-13 | 2026-12-26 | 1.90 | benchmark |
| [fearless_simd](https://github.com/linebender/fearless_simd) | Apache-2.0 or MIT | SSE2/4.2, AVX2, AVX-512, NEON, wasm | 1.4.0, 2026-12-21 | 2026-12-21 | 1.89 | investigate (first choice for dispatch) |
| [`std::simd`](https://github.com/rust-lang/portable-simd) | MIT or Apache-2.0 | port. | nightly only | 2026-11-10 | nightly | research only |
| [pulp](https://github.com/sarah-quinones/pulp) | MIT | x86, aarch64 | 0.22.3, 2026-06-20 | 2026-09-08 | - | study |

- **rayon.** Work-stealing fork-join with parallel iterators over `rayon-core` `[R]`. Perf: none verified. Known hazard:
  holding a mutex across a rayon call can deadlock ([#592](https://github.com/rayon-rs/rayon/issues/592)). Effort S.
- **crossbeam.** Channels, scoped threads, deques, epoch reclamation. Use `>= 0.9.20` of `crossbeam-epoch`
  ([RUSTSEC-2026-0204](https://rustsec.org/advisories/RUSTSEC-2026-0204.html)) `[D]`. Effort S.
- **wide.** Fixed-width vector types over intrinsics; instruction set chosen at compile time only, so x86-64 ships SSE2
  unless you raise the target ([README](https://github.com/Lokathor/wide)) `[D]`. Dep: `bytemuck`. Effort S per kernel.
- **fearless_simd.** Safe vector types generic over a detected level, with `dispatch!` choosing at run time; no required
  dependencies; Vello CPU depends on it `[D]`/`[R]`
  ([README](https://github.com/linebender/fearless_simd/blob/main/fearless_simd/README.md)). Perf: none verified.
  Effort M.
- **std::simd.** Still unstable: stable rustc 1.99.1 rejects it with E0658 `[C]`.
- **pulp.** Runtime-dispatched SIMD behind a closure. It depends on `paste`, flagged unmaintained
  ([RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436.html)) `[R]`. Effort M.

### 4. Memory

| Project | Licence | Platforms | Release | Commit | MSRV | Verdict |
|---|---|---|---|---|---|---|
| [mimalloc](https://github.com/microsoft/mimalloc) (crate now `3.x`) | MIT | W A L and more; A not verified | 3.7.3, 2026-12-23 | 2026-12-23 | 1.65 | benchmark |
| [tikv-jemallocator](https://github.com/tikv/jemallocator) | MIT or Apache-2.0 (jemalloc: BSD-2) | L, macOS, Windows GNU; not MSVC; A not in CI | 0.8.0, 2026-12-06 | 2026-12-06 | - | reject for W + A |
| [jemallocator](https://github.com/gnzlbg/jemallocator) (old) | MIT or Apache-2.0 | - | 0.5.4, 2023-07-27 (published from tikv) | 2019-12-11 | - | reject |
| [bumpalo](https://github.com/fitzgen/bumpalo) | MIT or Apache-2.0 | port. | 3.20.4, 2026-11-13 | 2026-12-24 | 1.71.1 | adopt where a profile asks |
| [slab](https://github.com/tokio-rs/slab) | MIT | port. | 0.4.12, 2026-01-31 | 2026-12-16 | 1.51 | adopt |
| [slotmap](https://github.com/orlp/slotmap) | Zlib | port. | 1.1.1, 2025-12-06 | 2026-09-04 | 1.58 | adopt |
| [thunderdome](https://github.com/LPGhatguy/thunderdome) | MIT or Apache-2.0 | port. | 0.6.1, 2023-06-25 | 2026-11-15 | 1.100 on `main` (commit title) | slotmap preferred |
| [generational-arena](https://github.com/fitzgen/generational-arena) | **MPL-2.0** | port. | 0.2.9, 2023-05-22 | **archived 2023-11-08** | - | reject |

- **mimalloc.** C allocator with sharded free lists; v3 recommended
  ([README](https://github.com/microsoft/mimalloc)) `[D]`. **The `mimalloc` crate changed hands:** 0.1.x was the
  purpleprotocol wrapper; 3.7.3 (2026-12-23) was published by mimalloc's author and points at Microsoft's repository
  `[R]` ([crates.io](https://crates.io/crates/mimalloc)). Three days old at reading: pin it. A `^0.1` requirement will
  not pick it up. Perf: none verified for any app but Cartalith's `[C]`. Effort S.
- **jemalloc.** The library is active again (5.4.0, 2026-09-17;
  [repository](https://github.com/jemalloc/jemalloc)) `[D]`. The Rust wrapper's own instructions exclude MSVC
  ([README](https://github.com/tikv/jemallocator/blob/main/jemallocator/README.md)) `[D]`.
- **When the standard allocator is enough** `[J]`: few large, long-lived buffers; allocation-heavy code not contended
  across threads; a profile shows allocation below a few percent; or a swap measured no difference. Try reuse or an
  arena before a global swap.
- **bumpalo** is phase-scoped bump allocation and does not run `Drop` by default; **slab** gives reusable `usize` keys
  (stale keys can alias); **slotmap** gives generation-checked keys. No required dependencies `[R]`. Effort S to M.
  Old `bumpalo` below 3.11.1 and `slab` 0.4.10 had memory faults
  ([2022-0078](https://rustsec.org/advisories/RUSTSEC-2022-0078.html),
  [2025-0047](https://rustsec.org/advisories/RUSTSEC-2025-0047.html)).

### 5. Geometry and GIS

| Project | Licence | Platforms | Release | Commit | MSRV | Verdict |
|---|---|---|---|---|---|---|
| [geo](https://github.com/georust/geo) | MIT or Apache-2.0 | port. | 0.34.0, 2026-11-30 | 2026-12-15 | 1.90 | adopt |
| [rstar](https://github.com/georust/rstar) | MIT or Apache-2.0 | port. | 0.14.0, 2026-11-01 | 2026-11-30 | 1.90 | adopt |
| [kiddo](https://github.com/sdd-org/kiddo) | MIT or Apache-2.0 | port. (its `simd` is nightly) | 6.4.0, 2026-12-14 | 2026-12-25 | 1.89 | benchmark |
| [geos](https://github.com/georust/geos) bindings | crate MIT; **GEOS LGPL-2.1** | W L; A cross-build not verified | 11.3.1, 2026-09-30 | 2026-09-30 | 1.65 | reject on A |
| [meshoptimizer](https://github.com/zeux/meshoptimizer) | MIT | W A L | v1.3, 2026-09-27 | 2026-12-13 | C++ | adopt for mesh pipelines |
| [meshopt-rs](https://github.com/gwihlidal/meshopt-rs) | MIT or Apache-2.0 | port. + C++ | 0.7.0, 2026-10-17 | 2026-12-14 | 1.87 | adopt with the above |
| [bvh](https://github.com/svenstaro/bvh) | MIT | port. | 0.13.0, 2026-10-12 | 2026-10-12 | 1.90 | benchmark |
| [obvhs](https://github.com/DGriffin91/obvhs) | MIT or Apache-2.0 | port. | 0.4.0, 2026-10-05 | 2026-10-05 | - | benchmark |
| [parry](https://github.com/dimforge/parry) | Apache-2.0 | port. | 0.31.1, 2026-09-18 | 2026-10-06 | - | investigate |
| [i_overlay](https://github.com/iShape-Rust/iOverlay) | MIT or Apache-2.0 | port. | 9.5.0, 2026-12-24 | 2026-12-24 | 1.88 | adopt (booleans) |
| [spade](https://github.com/Stoeoef/spade) | MIT or Apache-2.0 | port. | 2.15.1, 2026-03-24 | 2026-03-24 | - | adopt (triangulation) |
| [delaunator-rs](https://github.com/mourner/delaunator-rs) | ISC | port. | 1.1.0, 2026-05-12 | 2026-05-12 | 1.87 | adopt (points only) |
| [triangle-rs](https://github.com/rconan/triangle-rs) | **MIT AND Triangle licence** | port. + C | 0.3.1, 2026-12-04 | 2026-12-04 | 1.85 | reject (incompatible) |

- **geo.** 2D primitives and algorithms; uses `rstar`, `i_overlay`, `robust` predicates `[R]`. Effort S.
- **rstar / kiddo.** R*-tree for shapes and updates; k-d tree for points and nearest neighbour, with an immutable
  build-once form `[D]`. kiddo publishes [comparative benchmarks](https://sdd.github.io/kd-tree-comparison-webapp/);
  none re-read here. Effort S.
- **geos.** Binds the C++ GEOS library; its README warns that invalid input can crash it
  ([README](https://github.com/georust/geos)) `[D]`. GEOS itself is
  [LGPL-2.1](https://github.com/libgeos/geos/blob/main/COPYING). Effort M to L.
- **meshoptimizer.** Vertex cache, overdraw, simplification, meshlets and compression as separate source files `[D]`
  ([README](https://github.com/zeux/meshoptimizer)). Its README notes tiled mobile GPUs may not benefit from overdraw
  optimisation. Effort S to M.
- **BVH.** `bvh` builds with `rayon` and `wide`; its benchmarks use `target-cpu=native`, so do not quote them for a
  shipped build ([README](https://github.com/svenstaro/bvh)) `[D]`. `obvhs` has CPU traversal for BVH2 and compressed
  wide BVHs `[D]`. parry is collision detection with an `enhanced-determinism` feature `[R]`. Effort M.

### 6. Compression and images

| Project | Licence | Platforms | Release | Commit | MSRV | Verdict |
|---|---|---|---|---|---|---|
| [zstd-rs](https://github.com/gyscos/zstd-rs) | BSD-3-Clause (plus the C library) | W A L, needs a C compiler | 0.14.6, 2026-12-22 | 2026-12-22 | 1.64 | adopt |
| [ruzstd](https://github.com/KillingSpark/zstd-rs) | MIT | port. | 0.9.1, 2026-10-11 | 2026-11-17 | 1.87 | investigate (decode without C) |
| [lz4_flex](https://github.com/PSeitz/lz4_flex) | MIT | port. | 1.0.0, 2026-12-25 | 2026-12-26 | 1.81 | adopt for transient data |
| [oxipng](https://github.com/oxipng/oxipng) | MIT | port. + C (libdeflate) | 10.2.1, 2026-09-02 | 2026-12-19 | 1.88 | benchmark, offline |
| [zune-image](https://github.com/etemesi254/zune-image) | MIT or Apache-2.0 or Zlib | port. | 0.5.2 (zune-png 0.5.4), 2026-12 | 2026-12-26 | 1.87 | investigate |
| [image-png](https://github.com/image-rs/image-png) | MIT or Apache-2.0 | port. | 0.18.1, 2026-02-14 | 2026-12-10 | 1.73 | adopt |
| [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs) | Zlib | port. | 0.6.10, 2026-12-15 | 2026-12-15 | 1.75 | adopt |

- **zstd-rs.** Binds C zstd. Perf `[M]`, project's machine: multithreading about three times faster on a 33 MB input and
  a loss on small ones; pre-sizing the decompression buffer about twice as fast
  ([README](https://github.com/gyscos/zstd-rs)). A `rust-backend` feature exists, labelled experimental and slower.
  Require `>= 0.14.3` ([2026-0391](https://rustsec.org/advisories/RUSTSEC-2026-0391.html)). Effort S.
- **ruzstd.** Pure-Rust zstd; compression is not yet at the C library's speed or ratio. Decompression `[M]`: about 1.4
  to 3.5 times slower than C ([README](https://github.com/KillingSpark/zstd-rs)). Require `>= 0.9.1`, a decompression
  bomb fix ([2026-0344](https://rustsec.org/advisories/RUSTSEC-2026-0344.html)). Effort S.
- **lz4_flex.** Pure-Rust LZ4. Perf `[M]` on the project's Zen 5 and Graviton4 machines: decompression of several GiB/s,
  compression about 0.4 to 3 GiB/s depending on data ([README](https://github.com/PSeitz/lz4_flex)). 1.0.0 is one day
  old. Require `>= 0.12.1` if staying pre-1.0
  ([2026-0041](https://rustsec.org/advisories/RUSTSEC-2026-0041.html)). Effort S.
- **oxipng** recompresses PNGs losslessly, so it spends time to save bytes. **zune** decoders are fuzz tested with
  `unsafe` limited mainly to SIMD `[D]`. **png** documents no `unsafe` and OSS-Fuzz `[D]`. **zlib-rs** is the
  zlib-compatible Rust back end `flate2` can use. Perf: none verified. Effort S.

### 7. Serialization

| Project | Licence | Release | Commit | MSRV | Endianness | Schema evolution | Verdict |
|---|---|---|---|---|---|---|---|
| [postcard](https://github.com/jamesmunns/postcard) | MIT or Apache-2.0 | 1.2.0, 2026-11-21 | 2026-12-15 | 1.88 | fixed by spec: little-endian | not automatic; you version it | adopt |
| [rkyv](https://github.com/rkyv/rkyv) | MIT | 0.8.18, 2026-08-05 | 2026-09-25 | 1.81 | little by default, big by feature | needs same schema and format features | investigate |
| [Musli](https://github.com/udoprog/musli) | MIT or Apache-2.0 | 0.2.1, 2026-10-23 | 2026-12-26 | 1.85 | not verified | per format: `wire` skips unknown fields, `storage` tolerates missing | investigate |
| [wincode](https://github.com/anza-xyz/wincode) | Apache-2.0 | 0.6.3, 2026-10-13 | not read | 1.89 | not verified | bincode-compatible | investigate for bincode migration |
| [bitcode](https://github.com/SoftbearStudios/bitcode) | MIT or Apache-2.0 | 0.6.9, 2025-12-18 | not read | 1.70 | not verified | stability across majors is a stated non-goal | transient data only |
| [bincode](https://github.com/bincode-org/bincode) | MIT | 3.0.0, 2025-12-16 (a stub) | **archived 2025-08-15** | - | - | - | reject |

- **postcard.** Compact, non-self-describing serde format with a
  [written wire specification](https://postcard.rs/wire/1.1/spec.html) `[D]`: varints and IEEE floats are
  little-endian; adding, removing or reordering fields generally breaks compatibility. Deps `cobs`, `serde`. Effort S.
- **rkyv.** Zero-copy: the archived bytes are read in place; byte order, alignment and pointer width are Cargo features
  that change the format ([lib.rs](https://github.com/rkyv/rkyv/blob/main/rkyv/src/lib.rs)) `[R]`. Several 2026 faults on
  untrusted archives: use `>= 0.8.17` and keep validation on
  ([2026-0122](https://rustsec.org/advisories/RUSTSEC-2026-0122.html),
  [0233](https://rustsec.org/advisories/RUSTSEC-2026-0233.html),
  [0234](https://rustsec.org/advisories/RUSTSEC-2026-0234.html),
  [0235](https://rustsec.org/advisories/RUSTSEC-2026-0235.html)). Perf: none verified. Effort M.
- **Musli.** Own derive with several formats at different upgrade guarantees; documents its `unsafe` and uses Miri `[D]`
  ([README](https://github.com/udoprog/musli)). Pre-1.0. Effort M.
- **bincode.** Development ended after a harassment incident; the team considers 1.3.3 complete, and 3.0.0 only raises a
  compile error ([RUSTSEC-2025-0141](https://rustsec.org/advisories/RUSTSEC-2025-0141.html),
  [crate page](https://crates.io/crates/bincode/3.0.0)) `[D]`.

### 8. Profiling

| Project | Licence | Windows | Android | Release | Commit | Verdict |
|---|---|---|---|---|---|---|
| [Tracy](https://github.com/wolfpld/tracy) | BSD-3-Clause | yes | yes | 0.15.1, 2026-12-18 | 2026-12-23 | adopt |
| [rust_tracy_client](https://github.com/nagisa/rust_tracy_client) / `tracing-tracy` | MIT or Apache-2.0 | yes | with Tracy; not verified | tracy-client 0.19.1, 2026-11-27 | 2026-11-27 | adopt |
| [samply](https://github.com/mstange/samply) | MIT or Apache-2.0 | yes | not listed | 0.13.1, 2025-02-01 | 2026-12-17 | adopt on desktop |
| [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph) | MIT or Apache-2.0 | yes, ETW, administrator | not listed | 0.6.15, 2026-11-02 | 2026-12-14 | alternative to samply |
| [puffin](https://github.com/EmbarkStudios/puffin) | MIT or Apache-2.0 | port. | not verified | 0.20.0, 2026-03-18 | 2026-12-09 | investigate (egui apps) |
| [criterion.rs](https://github.com/criterion-rs/criterion.rs) | Apache-2.0 or MIT | port. | not verified | 0.8.2, 2026-02-04 | 2026-11-24 | adopt for micro-benchmarks |
| [cargo-criterion](https://github.com/bheisler/cargo-criterion) | MIT or Apache-2.0 | port. | not verified | 1.1.0, **2021-07-28** | 2025-05-17 | reject (stale) |
| [divan](https://github.com/nvzqz/divan) | MIT or Apache-2.0 | port. | not verified | 0.1.21, 2025-04-10 | 2026-07-19 | optional |

- **Criterion moved** from `bheisler/criterion.rs` to the `criterion-rs` organisation; the old repository redirects
  contributors (last commit 2025-11-29) `[D]`.
- **Tracy.** Instrumented plus sampling profiler with a remote viewer. Android ARM, ARM64 and x86 are listed, with most
  CPU features; some system data needs elevated rights `[D]`. Overhead `[M]`: about 2.25 ns per zone on the authors'
  test ([manual source](https://github.com/wolfpld/tracy/blob/master/manual/tracy.tex)). The Rust client warns that Tracy
  may broadcast on the local network and expose traces: gate it behind a feature
  ([README](https://github.com/nagisa/rust_tracy_client)). Client and viewer protocol versions must match. Effort S with
  `tracing` already in place.
- **puffin.** In-process scope profiler; a disabled scope costs about 1 ns on an M1 `[M]`
  ([README](https://github.com/EmbarkStudios/puffin)). Effort S.
- **samply** samples at 1 kHz by default and reports on- and off-CPU time on Windows
  ([README](https://github.com/mstange/samply)) `[D]`. **flamegraph** uses `blondie` on Windows, which needs an
  elevated shell ([blondie](https://github.com/nico-abram/blondie)) `[D]`. Effort S.
- **Android** beyond Tracy: `simpleperf` was not usable from the `adb shell` user on either Cartalith handset `[C]`.

---

### 9. Licences

**Group A, permissive** (MIT, Apache-2.0, BSD-2/3, ISC, Zlib, or a choice among them): everything above not listed in the
two groups below. Points to keep `[J]` on licence texts, not legal advice:

- MIT, BSD, ISC and Zlib need their notices kept. Apache-2.0 also has an express patent grant that ends on patent
  litigation, and requires passing on any `NOTICE` file.
- Apache-2.0 only (no MIT choice): GPUI, Xilem, Masonry, parry, ktx2, wincode, Basis Universal. Cranelift adds the LLVM
  exception.
- Dependencies differ from the headline: `jpeg-encoder` adds the IJG acknowledgement; `zstd-sys` carries C zstd's terms;
  GPUI's font crates are Zed forks; Basis bundles third-party code.

**Group B, non-commercial or source-available with commercial limits.** Few exist in this field; two searches and two
licence checks found these.

| Project | Terms | Relevance |
|---|---|---|
| [triangle-rs](https://github.com/rconan/triangle-rs) (C code by Shewchuk) | [Triangle's licence](https://www.cs.cmu.edu/~quake/triangle.html): commercial inclusion needs the author's licence | Quality meshing and constrained Delaunay. Use `spade` instead |
| [Fzcpp/audit](https://github.com/Fzcpp/audit) | [PolyForm Noncommercial 1.0.0](https://github.com/Fzcpp/audit/blob/main/LICENSE) | A UI rendering engine with a Rust layout kernel; active (2026-12-26). Not evaluated further |
| [refgraph](https://codeberg.org/bannmann/refgraph) | AGPL-3.0 or PolyForm Noncommercial | Graph library, not graphics; listed for completeness |

[cadcore](https://crates.io/crates/cadcore) 0.1.0 had a non-standard licence; current releases (0.2.7) are MIT.

**Copyleft (not non-commercial).** Commercial use is allowed if the obligations are met.

| Licence | Here | Obligation in short `[J]` |
|---|---|---|
| GPL-3.0 | Slint, as one of three choices | distributing the app requires the whole work's source under GPL terms |
| LGPL-2.1 | GEOS (via `geos`) | provide library source and allow relinking with a modified library; static linking on Android makes that harder |
| MPL-2.0 | `generational-arena`; also godot-rust `gdext` (used by Cartalith) | file-level: publish changes to MPL files, and [tell recipients how to get the source](https://www.mozilla.org/en-US/MPL/2.0/) (section 3.2) |
| AGPL-3.0 | `refgraph`, as one choice | GPL duties, extended to network use |

**Unverified:** none of the listed projects. `r-efi` offers an LGPL option among MIT and Apache; take MIT.

### 10. Grouped verdicts

- **Recommended for adoption:** wgpu, naga, rayon, crossbeam, HarfRust, skrifa, gpu-allocator (with ash), slab,
  slotmap, bumpalo (on evidence), geo, rstar, i_overlay, spade, delaunator, meshoptimizer with meshopt-rs, zstd-rs,
  lz4_flex, png, zlib-rs, ktx2, postcard, Tracy with `tracing-tracy`, samply, criterion.
- **Strong candidates needing evaluation:** Slint (licence and Android text entry), `vello_cpu`, `vello_gpu`, Parley,
  cosmic-text, Swash, fearless_simd, wide, mimalloc 3.x, ash, vk-mem, Basis Universal, kiddo, bvh, obvhs, parry, ruzstd,
  zune-image, oxipng, rkyv, Musli, wincode, puffin, divan.
- **Architectural references:** GPUI (entity and element model, direct platform renderers), Masonry and Xilem (retained
  tree and passes), Iced (message/update/view), pulp (runtime SIMD dispatch).
- **Research only:** rust-gpu, `std::simd`, the `vello` compute renderer, Cranelift for app code.
- **Incompatible licensing** (for a closed or commercial app without a separate deal): triangle-rs, Fzcpp/audit; GEOS
  and Slint-under-GPL only if their obligations are unacceptable.
- **Abandoned or unsuitable:** bincode, rustybuzz, generational-arena, gnzlbg/jemallocator, cargo-criterion,
  basis-universal-rs, gpu-alloc (slow releases), tikv-jemallocator (for Windows MSVC and Android).

---

### 11. Cartalith

Read: `cartalith-native/Cargo.toml`, the 20 crate manifests, `Cargo.lock` versions, `deny.toml`, and
`PERFORMANCE_TECHNIQUES_RESEARCH.md` (summary, sections 2 and 5, and the ranked table). The shell is Godot, so the GUI
toolkits, `ash` and `rust-gpu` are not candidates.

#### Already used `[R]`

| Area | What |
|---|---|
| CPU | `rayon` 1.12.0 throughout |
| GPU | `wgpu` 30.0.0 in `cartalith-gpu` (bringing `naga` 30.0.0, `ash` 0.38, `gpu-allocator` 0.28.0), `pollster`, `bytemuck` |
| Compression, images | `zip` 9.9.0 (deflate via `flate2` with `zlib-rs`; `zstd` 0.14.4), `png` 0.18.1, `image` 0.25.10, `tiff`, `jpeg-encoder`, `pdf-writer`, `moxcms` |
| Data | `serde`, `serde_json` |
| Diagnostics | `tracing`, `tracing-subscriber` (`cartalith-trace`) |
| Shell binding | `godot` (gdext) 0.5.6, MPL-2.0 |
| Build | fat LTO, `codegen-units = 1`; `cargo deny` configured |
| Own code instead of crates | grid spatial indexes, heaps, cache-blocked Gaussian blur, branch-light heap pop, packed routing key |

`cargo deny --offline check` today: advisories ok (local database of 2026-12-21) and licenses ok. No SIMD, allocator,
spatial-index, serialization or benchmark crate is a direct dependency.

#### Worth trying in the speed-up phase

In order. None of the gains is measured. "Identical" means the same bits out as today.

| # | Change | Symbol | Identical? | Effort and note |
|---|---|---|---|---|
| 1 | A `profiling` profile, then `samply` on the PC; `tracing-tracy` behind a feature for timelines and the handsets | `[profile.profiling]` in `Cargo.toml`; the subscriber in `cartalith-trace` | yes (no computation changes) | S. Do first; it decides what else is worth doing. Keep Tracy out of release builds |
| 2 | Block the second vertical box blur the way the first one already is | `cartalith_terrain::analysis::box_v` (used by `curvature_at` and `tpi`, called from `cartalith_civ::landmark` and `cartalith_engine::importance`) | yes, if each column keeps its own `f64` sum in the same order; test it against the old form | S. Still the column-at-a-time form `[R]`. `civ_it/landmark_timing.rs` can time it. Gain likely smaller than the 8x seen on `box_v` in `lib.rs`, because this one is O(radius) per cell `[J]` |
| 3 | Keep compiled compute pipelines per device | `cartalith_gpu::build_pipeline` / `build_pipeline_shared`, for example from `thermal_grid_gpu_with` | same shaders, so GPU results should not change `[J]`; drop the cache with a lost device | S to M. The shader module and pipeline are rebuilt on every call, with `cache: None` `[R]`. Time the two create calls first; drivers may cache. `wgpu::PipelineCache` (Vulkan, Android) is a later, separate step |
| 4 | `wgpu` 30.0.0 to 30.0.2 | `cartalith-gpu` | CPU untouched; GPU to be re-checked with its tests | S. Not a speed change: it fixes a use-after-free of a mapped buffer on a lost device ([changelog](https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md)) `[D]`. Leave 31 for a separate upgrade |
| 5 | Compress a save's rasters in parallel | `cartalith_io::project::write_project` | yes (same bytes) | S. `rayon` only; already rank 11 of the research doc. Matters at 16k and above |
| 6 | Explicit SIMD with `fearless_simd`, only for a float kernel that item 1 shows hot and that LLVM does not vectorise | not chosen yet | only if lane-wise operations keep their order, with no `mul_add`, no reordered reductions, and libm calls unchanged | M. A newer ISA level gave no gain `[C]`, so expect little |

#### Skip, and why

| What | Why |
|---|---|
| mimalloc, jemalloc | mimalloc measured no established difference `[C]` (0.1.52, which defaults to the v3 engine per its [README](https://github.com/purpleprotocol/mimalloc_rust)). The jemalloc wrapper does not target MSVC. Reopen only if a profile shows allocation, on a handset |
| x86-64-v3 / `target-cpu` | measured, no gain `[C]` |
| `std::simd` | nightly only `[C]` |
| `crossbeam`, `bumpalo`, `slab`, `slotmap` as direct dependencies | no measured need `[J]` |
| `rstar`, `kiddo` | own grids already serve the hot queries `[C]`; a tree changes visit and tie order, which moves results `[J]` |
| `geo`, `i_overlay`, `spade`, GEOS | new geometry algorithms would differ from the reference's numbers `[J]` |
| `rkyv`, `postcard`, `musli` for saves | the save format is a documented zip with JSON and compressed rasters; changing it buys compatibility risk `[J]` |
| `lz4_flex`, `ruzstd`, `oxipng` | a codec change is a format change; `ruzstd` is slower; `oxipng` adds export time |
| `meshoptimizer`, Basis Universal | Godot owns meshes and textures here `[J]` |
| criterion, divan | the interleaved harness and `device_stage_bench` already report median and range; add one only for a new micro-benchmark `[J]` |

#### One licence item for the owner

`godot-project/credits.gd` names gdext and MPL-2.0 but I found no URL in that file (`grep -c https://` gives 0). MPL-2.0
section 3.2 asks a binary distributor to tell recipients how to obtain the covered source. Adding the gdext repository
link and version to the credits would cover it. `[J]`, not legal advice.

### Not verified

- No project was built or benchmarked in this session. Every performance figure is the source's own.
- Platform support marked "port." was not checked against each project's CI.
- Android behaviour of mimalloc, puffin, criterion, `tracing-tracy`, gpu-allocator and the Basis Universal encoder.
- Endianness of Musli, wincode, bitcode and bincode 1.x; last commit dates for wincode and bitcode.
- Open-issue search covered only the problems cited; it was not a full triage.
- The Group B search was short (two web searches); crates.io cannot be filtered by licence.
- Zed's own application code (GPL parts) was not audited; only the `gpui` repository and its listed crates.

---

### How Parts 2 to 4 are tagged

Read on 2026-12-26. VROOOM was read at commit `aab46abe99225ad37ffc041e7adf01f990ea62a0`. Cartalith was read on
`claude/codebase-refactor` at `8408de540`. Nothing from VROOOM was built or run, and no Cartalith code was changed.

Every statement carries one of these tags, or sits in a table or list whose heading carries it:

- **[measured by the source]**: a number the source published.
- **[documented]**: stated in the project's or vendor's own documentation.
- **[read in source]**: seen in the code or manifest.
- **[judgement]**: my conclusion.

## Part 2. VROOOM

### 2.1 The claims, checked

| Claim | Result | Evidence |
|---|---|---|
| Apache-2.0 | Confirmed | [LICENSE][v-lic] [read in source] |
| Created 12 December 2026 | Confirmed: `2026-12-12T00:06:13Z` | [GitHub API][v-api] |
| No releases | Confirmed: no releases and no tags | [releases][v-rel] |
| Very active | Confirmed: last push on the day of reading; 768 stars, 62 forks. Two contributors made most commits | [GitHub API][v-api] |
| About 10.9 MB of Rust | Confirmed (10 939 292 bytes), but misleading: about 109 000 of 273 000 lines are generated Vulkan and SPIR-V bindings | [languages][v-lang]; line count of the clone |
| 64-bit software Vulkan 1.4 driver | Confirmed. `deviceType` is `VK_PHYSICAL_DEVICE_TYPE_CPU`; a compile check refuses 32-bit | [`entry/phys_dev.rs`][v-phys] [read in source] |
| Cranelift and `fearless_simd` | Confirmed: Cranelift 0.136, `fearless_simd` 1.4.0 | [Cargo.lock][v-lock] [read in source] |
| Linux host and Android SP-HAL | Confirmed | [DESIGN.md][v-design], [ANDROID.md][v-android] [documented] |

**Khronos conformance: no evidence found.** The driver reports `conformanceVersion` 0.0.0.0 ([`phys_dev.rs`][v-phys],
[read in source]). [DESIGN.md][v-design] lists full CTS certification as future work [documented]. The Khronos
[conformant products list][k-conf] has no VROOOM entry, although it does list two other software drivers, SwiftShader
and Mesa lavapipe. The repository has a CTS script that samples 1 test in 100 by default; no pass rate is published.

**Performance: no published figures found** in the documentation or the source.

### 2.2 Where it runs

| Host | State | Basis |
|---|---|---|
| Linux x86-64 and arm64 | Supported and in CI (Wayland, XCB, Xlib, headless) | [ci.yml][v-ci] [read in source] |
| Android 64-bit | As a vendor driver inside a system image; not in CI | [ANDROID.md][v-android] [documented] |
| Windows | **Not supported.** No Win32 surface, no `VirtualAlloc`, no `cfg(windows)` in hand-written code. The driver's `build.rs` needs `wayland-scanner` and links Wayland and XCB on every non-Android target | [`vrooom-icd/build.rs`][v-build] [read in source] |

**Can an ordinary Android app use it?** Not as documented. It installs as `/vendor/lib64/hw/vulkan.vrooom.so`, is
selected by `ro.hardware.vulkan`, needs an SELinux label for same-process drivers, and needs the build flag
`PRODUCT_REQUIRES_INSECURE_EXECMEM_FOR_SW_RASTERIZER`, because the shader JIT creates executable memory
([ANDROID.md][v-android], [documented]). All of that belongs to whoever builds the system image. Bundling it inside an
app is undocumented, and I did not test it.

**Intended uses** [documented, [README][v-readme] and [DESIGN.md][v-design]]: running unmodified Vulkan programs
without a GPU, CI, and trusted local workloads. A `hardened` feature exists for untrusted shaders; the default build
trusts them.

### 2.3 Architecture

```mermaid
flowchart TD
  A[vkCmd calls] --> B["TokenChunk command stream<br/>vrooom-cmd"]
  B --> C[vkQueueSubmit]
  C --> D["Command-processor thread, one per device<br/>vrooom-icd/device"]
  D --> E["Geometry batches<br/>vertex JIT, clip, setup"]
  D --> F["Compute units<br/>compute JIT"]
  D --> G[Transfer batches]
  E --> H["BinBlockPool<br/>triangles binned per super-tile"]
  H --> I["SuperTileScheduler<br/>one owner per super-tile, FIFO"]
  I --> J["Worker: Hi-Z, edge test, early Z,<br/>fragment JIT, late Z, blend, resolve"]
  J --> K[Framebuffer memory]
  L["Texture decode + SharedCachePool<br/>vrooom-tex"] --> J
  L --> F
```

[read in source, following [DESIGN.md][v-design]]

**Main limits** [read in source]: 8192 x 8192 maximum target, 4x MSAA only, ASTC LDR only, 64-bit only, no persistent
shader cache.

### 2.4 Modules as reuse candidates, in the priority order asked for

Lines are hand-written lines. "Unsafe" counts `unsafe {}` blocks and `unsafe fn` found by text search, so they are
approximate. All rows are [read in source] except the verdicts, which are [judgement].

| # | Area and crate | Lines | Unsafe blocks / fns | Tests | Depends on | Platform ties | Verdict |
|---|---|---:|---:|---:|---|---|---|
| 1 | Scheduling: [`vrooom-sched`][v-sched] | 3 626 | 67 / 8 | 12 | nothing | none seen | **The cleanest crate.** Learn from it; see the soundness note |
| 2 | SIMD rasterisation: [`vrooom-rast`][v-rast] | 5 384 | 11 / 18 | 22 | `fearless_simd`, sched | none seen | Good reference for tiled edge tests |
| 3 | Texture decoding: [`vrooom-tex`][v-tex] | 20 243 | 149 / 110 | 45 | `fearless_simd`, `libc`, vk | `mmap`, `madvise` | Not reusable as it stands |
| 4 | Tile processing: `tile_sched.rs`, [`vrooom-rop`][v-rop] | 19 557 (rop) | 113 / 182 | 44 | rast, sched, vk | none seen | Learn from Hi-Z and ownership |
| 5 | Memory: pools in sched, the arena in jit, the cache in tex | - | - | - | mixed | `libc` in jit and tex | Learn from the patterns |
| 6 | Command streams: [`vrooom-cmd`][v-cmd] | 1 447 | 12 / 7 | 4 | vk | none seen | Shaped entirely by Vulkan commands |
| 7 | Shaders: [`vrooom-jit`][v-jit], [`vrooom-spirv`][v-spirv] | 47 523; 3 192 | 108 / 22; 0 / 0 | 60; 15 | Cranelift; nothing | executable memory | JIT: no. The SPIR-V parser is self-contained |
| - | The driver: [`vrooom-icd`][v-icd] | 62 634 | 812 / 477 | 35 | all | Linux and Android | Not reusable |

"None seen" means no `libc` or OS calls in the crate. Those crates probably compile on Windows, but I built nothing, so
that is **not verified**.

**Public API and documentation.** These are internal crates of one driver. They use path dependencies at version
0.1.0, and I found no publishing instructions. The API offers no stability promise [judgement]. The design document is
good; `SAFETY` comments are rare for this amount of `unsafe` (1 to 16 per crate).

**Two defects found by reading:**

- **Soundness:** `MagazineIndexPool::{alloc_local, free_local, flush_local}` are safe functions that take
  `&self` and a caller-supplied worker id, then make a `&mut` from an `UnsafeCell`. Two threads passing the same id
  race from safe code ([`sched/lib.rs`][v-schedlib]). Anyone copying this must mark them `unsafe` or tie the id to a
  token.
- **Documentation drift:** DESIGN.md calls `SlotPool` fixed-size with a FIFO free queue. The source comment says it
  grows and uses a LIFO stack.

### 2.5 What each area does

[read in source]

- **Scheduling.** `BoundedRing` is a Vyukov multi-producer queue. `MagazineIndexPool` gives each worker 64 cached
  indices, so most allocations use no atomic operation. `DeviceScheduler` slows geometry when the pixel stage falls
  behind (starts at 75 % full, stops at 40 %). Idle workers spin 32 768 times by default before sleeping
  (`VROOOM_SPIN_ITERS`), which is a poor default for a phone battery [judgement].
- **Super-tile ownership.** `SuperTileScheduler` lets one worker own a 32 or 64 px tile at a time and drain its queue
  in order. Blending stays in order without per-pixel locks.
- **Rasterisation.** `evaluate_supertile_generic` classifies a tile as rejected, partial or full from its corners.
  `eval_rows_8x8_simd` then tests 8 x 8 pixels with integer arithmetic and falls back to `i64` for large coordinates.
- **Hi-Z.** `HiZTile` keeps the minimum and maximum depth per tile, and stays conservative when a value is not finite.
- **Render operations.** `SubpassDirtyTracker` clears only tiles touched since the last clear.
  `downsample_2x2_row_unorm8` is tested for equality with the scalar form.
- **Textures.** BC, ETC2 and ASTC decoding is per texel or per block through raw pointers, plus YCbCr conversion. There
  is no whole-image decoder and no encoder. `SharedCachePool` is an 8-way cache that invalidates everything by raising
  a generation number.
- **Shader JIT.** SPIR-V goes through Cranelift. `JitArenaPool` never leaves a page writable and executable together,
  and keys code by a SHA-256 of the shader.

### 2.6 Algorithms worth adapting

| Idea | Where (at the commit read) | Use it for |
|---|---|---|
| Corner classification before per-pixel work | `evaluate_supertile_generic`, [`rast/src/edges.rs`][v-edges] | Any large shape drawn over tiles |
| Conservative min/max per tile | `HiZTile`, `HiZTable`, [`rop/.../msaa_hiz.rs`][v-hiz] | Skipping work, where a skip is provably safe |
| Limit work in flight, with separate start and stop levels | `DeviceScheduler::backend_under_pressure`, [`sched/lib.rs`][v-schedlib] | Exports and streaming that now hold everything in memory |
| One owner per tile, in order | `SuperTileScheduler`, [`tile_sched.rs`][v-tile] | Ordered compositing over tiles |
| Invalidate by generation number | `SharedCachePool`, [`shared_cache.rs`][v-cache] | Large caches that are cleared often |
| Test every fast path against the plain one | [AGENTS.md][v-agents], practised in [`blit.rs`][v-blit] | All SIMD and parallel work |

### 2.7 Recommendation

**Use VROOOM as reading material. Do not depend on it, and do not ship it.** [judgement] It is two weeks old, has no
release, does not run on Windows, and contains a large amount of `unsafe` with few safety comments. If a tiny piece is
ever needed, take the idea and write it again. Copied code brings Apache-2.0 attribution duties.

It could later serve as a CI Vulkan device on Linux. Mesa lavapipe already appears on the conformance list, so it is
the safer choice for that job.

---

## Part 3. A high-performance Rust app on Android and Windows

### 3.1 Layers

```text
+--------------------------------------------------------------+
| UI: framework, or a small own UI                             |
+--------------------------------------------------------------+
| Renderer: render graph, streaming, culling, LOD, upload      |
|   narrow safe interface; all unsafe code stays below here    |
+-------------------------------+------------------------------+
| Graphics API                  | Platform adapters            |
|  wgpu (B) or ash (A)          |  Android | Windows           |
+-------------------------------+------------------------------+
| Core: data, algorithms, jobs, files. No GPU, window or JNI   |
+--------------------------------------------------------------+
```

The core must build and pass its tests with no window and no GPU. That one rule keeps both platforms honest
[judgement].

### 3.2 Platform adapters

**Android**

| Concern | What to do | Source |
|---|---|---|
| Entry point | Use `android-activity`. It supports `NativeActivity` and `GameActivity` | [README][aa] [documented] |
| Activity choice | Google recommends `GameActivity` for new native projects. Slint's Android backend needs `NativeActivity` or a subclass | [Android][a-vk], [Slint][s-and] [documented] |
| Surface creation and loss | Create the surface only after `Resumed`. Treat `Suspended` as surface destroyed: drop the swapchain, keep the device | [winit 0.30][winit] [documented] |
| Rotation | Pre-rotate in the renderer. Otherwise the compositor does it: Google saw 1 to 3 ms frame-time hits on a Pixel 4 XL | [Pre-rotation][a-rot] [measured by the source] |
| Memory pressure | Handle `onTrimMemory`. Compare levels with `>=`, not for equality. Drop rebuildable caches first | [ComponentCallbacks2][a-trim] [documented] |
| Stylus | Use every historical point in a `MotionEvent`. Predicted points must be replaced by the real ones | [Stylus][a-pen] [documented] |
| Heat | Poll `getThermalHeadroom` and reduce work before throttling begins | [Thermal API][a-heat] [documented] |
| 16 KB pages | Required on Google Play for 64-bit apps that target Android 15 or higher | [Page sizes][a-16k] [documented] |

**Windows**

| Concern | What to do | Source |
|---|---|---|
| DPI | Declare Per-Monitor V2 and handle `WM_DPICHANGED` | [High DPI][w-dpi], [WM_DPICHANGED][w-dpic] [documented] |
| Resize | Recreate the swapchain once per frame at most, not once per message | [judgement] |
| Pen and touch | Read merged points with `GetPointerInfoHistory` | [WM_POINTERUPDATE][w-ptr] [documented] |
| Device loss | Rebuild the device and all resources from CPU-side data. D3D reports it as `DXGI_ERROR_DEVICE_REMOVED`, Vulkan as `VK_ERROR_DEVICE_LOST` | [DXGI errors][w-dxgi], [Vulkan spec][k-lost] [documented] |

Surface loss and device loss are different events and need different code. Surface loss is routine on Android. Device
loss is rare and expensive [judgement].

### 3.3 Graphics API

**Do not assume the two platforms match.** Google's snapshot for the week ending 24 November 2025 gives handhelds as
[measured by the source, [dashboard][a-dash]]:

| Highest Vulkan version | Handhelds |
|---|---:|
| None | 7.37 % |
| 1.0.3 | 3.86 % |
| 1.1 | 62.09 % |
| 1.3 | 26.01 % |
| 1.4 | 0.67 % |

So Vulkan 1.3 as a hard minimum excluded about 73 % of handhelds at that date. These figures are thirteen months old.
The [Android Vulkan Profiles][a-avp] (2021, 2022, 2025) are a better target than a bare version number.

If `ash` is used directly:

| Topic | Recommendation |
|---|---|
| Features | Query once, build one `Caps` value, and choose code paths from it. Never test the operating system instead [judgement] |
| Memory | Make few large allocations and divide them; allocation is slow and the count is limited ([Vulkan Guide][k-mem], [documented]). Use `gpu-allocator`, or AMD's VMA through a binding |
| Unified memory | Phones share memory with the CPU, so write straight to mapped buffers and skip the staging copy where possible ([Vulkan Guide][k-mem], [documented]) |
| Tile GPUs | Clear or discard at the start of a pass, and do not store what is not needed later ([Khronos sample][k-pass], [documented]) |
| Synchronisation | Use `synchronization2` where present, with barriers written by the render graph and not by hand [judgement] |
| Swapchain | Keep one present semaphore per swapchain **image**, not per frame in flight. Khronos calls the latter a common mistake ([guide][k-sem], [documented]) |
| Descriptors | Start with ordinary sets and a small bindless table where supported. Descriptor heaps are too new to rely on across Android [judgement] |
| Pipelines | Create them at load time, off the main thread, with a saved pipeline cache ([guide][k-cache], [documented]) |
| Validation | Run validation layers in every debug and CI run. Android supports them too ([guide][a-val], [documented]) |

**Is a second D3D12 backend justified?** Not with `ash` [judgement]. Vulkan runs on Windows, and a second handwritten
backend roughly doubles the GPU test work. wgpu already gives D3D12 at no extra cost, which is a real argument for
Option B.

### 3.4 Renderer

All rows are [judgement].

| Part | Design |
|---|---|
| Interface | A few calls taking plain data: `create`, `update`, `submit(frame)`, `resize`, `lost`. No GPU type leaves the crate |
| Resources | Typed handles with generation numbers. Free only after the GPU has finished the frame |
| Render graph | Passes declare what they read and write. The graph orders them, writes barriers and reuses temporary memory. Keep it small |
| Streaming | Fixed memory budget, least recently used eviction, and a visible coarser tile until the fine one arrives |
| Upload | A ring buffer with a per-frame byte limit. A separate transfer queue only where one exists and measures faster |
| Culling and LOD | CPU culling by tile first. Move to GPU culling when draw submission shows up in a profile |
| Batching | Group by pipeline, then by texture array |
| Indirect draw | Optional path. The indirect-count form needs Vulkan 1.2 or an extension ([wgpu features][w-feat], [documented]), so keep a fallback |
| Compute | For data-parallel work that stays on the GPU. Reading results back often loses the gain |

### 3.5 User interface

| Option | Windows | Android | Own GPU content in the UI |
|---|---|---|---|
| **Slint 1.19** | Yes | Yes, official backend ([docs][s-and]) | Yes: shared wgpu device, texture import, or drawing below or above the UI. The feature is named `unstable-wgpu-30` and may change in minor releases ([docs][s-wgpu]) |
| **Iced 0.14** | Yes | Not official. A pull request for basic support was closed without merging ([#3245][i-pr]) | Yes, through the [`shader` widget][i-sh] (wgpu) |
| **GPUI 0.3** | Yes, on DirectX 11 | Not listed; iOS is experimental ([README][g-readme]). A third-party port exists | Limited: its Windows renderer is DirectX 11, so sharing with Vulkan needs OS-level interop [judgement] |
| **Masonry / Xilem 0.5** | Yes | Through a separate Android View repository ([README][x-mas]) | wgpu-based; self-described as experimental ([README][x-readme]) |
| **Native UI** (WinUI, Compose) | Yes | Yes | Best platform fit, but two user interfaces to write |
| **Own small UI** | Yes | Yes | Full control. Text input, IME and accessibility are the hidden cost |

**Hybrid: a UI framework plus an own Vulkan view.** There are three ways, from easiest to hardest [judgement]:

1. **One wgpu device for both.** Practical today with Slint or Iced. The app must use the wgpu major version its UI
   framework uses. That already bites: wgpu is at 31.0.1, Slint 1.19 offers 29 and 30, and Iced 0.14 uses 27.
2. **Two surfaces.** The UI and the view are separate windows or `SurfaceView`s, and nothing is shared. Robust, but
   overlays and transparency are awkward.
3. **Sharing memory between two devices.** Possible through external-memory extensions, but it needs different code on
   each platform. Avoid it unless copying is measured to be too slow.

### 3.6 Comparison

Versions are from crates.io on 2026-12-26. Facts come from the links in this document; the ratings are [judgement].

| | ash + Vulkan | wgpu | Slint | Iced | GPUI | VROOOM |
|---|---|---|---|---|---|---|
| What it is | Raw Vulkan bindings | Portable GPU API | UI framework | UI framework | UI framework | Software Vulkan driver |
| Version | [0.38.0][c-ash] (April 2024) | [31.0.1][c-wgpu] (December 2026) | [1.19.1][c-slint] | [0.14.0][c-iced] | [0.3.0][c-gpui] | none |
| Android | Yes | Yes, first class ([README][wgpu-readme]) | Yes | Not official | Not listed | System image only |
| Windows | Yes | Yes: Vulkan and D3D12 | Yes | Yes | Yes | **No** |
| Performance ceiling | Highest | High | Enough for UI | Enough for UI | High for UI | CPU-bound |
| CPU overhead | Lowest | Low to moderate, from validation and tracking | Not verified | Not verified | Not verified | Very high: the CPU does the rendering |
| GPU and memory control | Full | Partial: one queue, automatic barriers | Little | Little | Little | Not applicable |
| Complexity for you | Very high | Moderate | Low | Low to moderate | Moderate | Not applicable |
| API stability | Stable API, slow releases | A breaking major release about every 3 to 5 months | Stable 1.x; GPU interop is not | Pre-1.0, "experimental" | Pre-1.0 | None promised |
| Maturity | High | High | High | Medium | High in Zed, young as a library | Two weeks |
| Licence | MIT or Apache-2.0 | MIT or Apache-2.0 | GPL-3.0, royalty-free or paid | MIT | Apache-2.0 | Apache-2.0 |
| Integration effort | Very high | Moderate | Low | Low; high on Android | High on Android | Not practical |
| Maintenance | You own drivers' quirks | Regular upgrades | Low | Moderate | Moderate to high | High |

Two details behind the table:

- **wgpu gives one queue.** `request_device` returns one device and one queue ([docs][wgpu-adapter], [documented]).
  Multi-queue support is an open request ([#1066][wgpu-1066]) with an open design proposal ([#8844][wgpu-8844]). So
  true async compute or a transfer queue is a real reason to choose `ash`.
- **wgpu has an escape hatch.** `Device::as_hal` and `create_buffer_from_hal` reach the underlying API through
  `unsafe` ([docs][wgpu-device], [documented]). One hot path can use Vulkan without leaving wgpu.

### 3.7 Option A: maximum control (`ash`)

**Shape:** `ash`, `gpu-allocator`, a small render graph, SPIR-V compiled at build time, Vulkan on both platforms.

**Right when** at least one of these has been measured, not assumed:

- wgpu's CPU overhead takes a meaningful part of the frame on the slowest target phone.
- The app needs several queues, special memory types or a Vulkan extension wgpu lacks.
- Someone on the team can own synchronisation bugs and per-driver workarounds for years.

**Cost:** everything in the Vulkan table above becomes your code. Expect driver-specific faults on Android.

### 3.8 Option B: lower risk (wgpu and a UI framework)

**Shape:** wgpu with a UI framework on the same device. Slint is the only framework in the table with an official
Android backend, a stable main API and wgpu sharing.

**Right when:**

- The product needs both platforms soon, with a small team.
- D3D12 as a second path on Windows is useful.
- The GPU work fits ordinary render and compute passes.

**Cost:** regular wgpu upgrades tied to the UI framework's version, one queue, and Slint's licence choice.

**Recommendation: B first** [judgement]. Keep the renderer behind the narrow interface of section 3.4. If B later
fails a measured target, replace one pass through `as_hal`, and only then the whole backend.

### 3.9 Shaders

| Choice | For | Against |
|---|---|---|
| **WGSL with naga** | Native to wgpu. naga also writes SPIR-V, HLSL, Metal and GLSL ([README][naga]) | No 64-bit floats in standard WGSL; less modular |
| **Slang** | Modules, generics; targets SPIR-V, D3D12 and Metal; ships in the Vulkan SDK ([README][slang]) | An extra native compiler in the build |
| **rust-gpu** | Shaders in Rust | Its own README says it is at an early stage and not production-ready ([README][rgpu]) |

**Use WGSL for B and Slang or GLSL for A** [judgement]. In both, compile and validate shaders in CI. Do not assume
identical floating-point results across GPUs. Cartalith already found differing `f32` division between devices
(`GPU_LAYER_INTEGRATION_SCOPE.md`).

wgpu's `PIPELINE_CACHE` feature is Vulkan only ([docs][w-feat], [documented]).

### 3.10 Memory and resources

[judgement]

- Set one budget per device class, split between tiles, geometry, temporary targets and uploads.
- Keep the CPU copy, or a way to rebuild it, for every GPU resource. Device loss and Android trimming both need it.
- Choose texture compression by query: ASTC or ETC2 on phones, BC on desktop. Encode offline when quality matters.
- Reuse buffers by size class.
- Count bytes per category in debug builds and show them in the app.

### 3.11 Benchmark method

**Rules** [judgement]: release builds, fixed scenes, at least 5 runs, and median with 95th and 99th percentile frame
times. Record driver, OS version, resolution, power mode and refresh rate. Compare output images as well as times.

| Area | Windows (Radeon RX 7800 XT) | Android (one older phone, one current tablet) |
|---|---|---|
| CPU time | Tracing spans; Windows Performance Analyzer | Perfetto system trace |
| GPU time | Timestamp queries; [Radeon GPU Profiler][amd-rgp], which supports the RX 7000 series | Timestamp queries where supported; [Android GPU Inspector][a-agi]. Its page now points to the newer Android Performance Analyzer |
| Memory | Allocator totals and process working set | Allocator totals and process PSS |
| Compression | Encode and decode MB/s, size, image error | The same, on the device |
| Heat | Not needed | 20-minute run; log thermal headroom and frame time together |
| Battery | Not needed | [Perfetto battery counters][perf-bat], **unplugged** or over Wi-Fi: USB charging distorts the reading |

**Realistic workloads:** cold start to first frame; pan and zoom over a large tiled map; a stylus stroke with latency
measured; upload of 100 tiles while panning; a long compute job while the UI stays responsive; 50 suspend and resume
cycles; rotation; a window dragged between monitors of different DPI.

**Cross-platform check:** run the same scene file on both, and compare quality settings and pixels before comparing
times.

### 3.12 Six stages, each with an exit test

| Stage | Build | Exit test |
|---|---|---|
| 1. Core and harness | Core crate, scene files, benchmark runner | All tests pass with no GPU or window; two runs of one scene give the same digest |
| 2. Platform shells | Window, surface, input and lifecycle on both, clearing the screen | 100 suspend/resume cycles and 100 rotations or resizes with no crash, validation error or memory growth |
| 3. Basic renderer | Tiles, camera, upload ring, resource handles | The reference scene matches a stored image within the tolerance on both; forced device loss recovers |
| 4. Streaming and LOD | Memory budget, eviction, background loading | A 5-minute pan stays under budget, and the 99th percentile meets the frame target on the slowest phone |
| 5. UI and stylus | UI framework, shared device, text input, accessibility | All tasks work by touch, pen, mouse and keyboard; pen latency meets the agreed limit |
| 6. Tune and decide | Profile, compute, indirect draw; thermal and battery runs | The 20-minute run holds the target. **Decision:** stay on B, replace one pass, or start A, based on recorded numbers |

### 3.13 Risks

[judgement]

| Risk | Reduce it by |
|---|---|
| Android driver faults | A small device set tested from stage 2; a switch for every optional feature |
| wgpu and the UI framework need different versions | Upgrade both together; keep the GPU code in one crate |
| A framework drops or delays Android | Keep UI logic outside the framework's types |
| Shader compilation stutter | Create pipelines at load; save the cache |
| Good desktop numbers hide phone problems | Every exit test runs on the slowest phone |
| Heat makes short benchmarks wrong | Use the 20-minute run for decisions |
| `unsafe` spreads | One crate may use it; a lint denies it elsewhere |

### 3.14 Licence points for this choice only

The catalogue part has the full overview. These notes are not legal advice.

- **Slint** offers three choices: GPL-3.0, a royalty-free licence that requires you to disclose the use of Slint and
  excludes embedded systems, or a paid licence ([LICENSE.md][s-lic], [documented]).
- **GPUI** is Apache-2.0 today ([README][g-readme]).
- **VROOOM** is Apache-2.0: copied code needs its notices kept and changes marked.

---

## Part 4. What this means for Cartalith

### 4.1 Does anything justify leaving Godot or wgpu?

**No** [judgement].

- **Godot does what the UI table shows is hard in Rust today**: windowing, touch, UI, and packaging for both platforms.
  That was the reason for choosing it (`DECISIONS.md` section 3).
- **wgpu fits the GPU work Cartalith has.** It is a small set of one-shot compute kernels. The recorded cost was
  acquiring the device (about 198 ms), not building pipelines (2.60 ms) (`GPU_LAYER_INTEGRATION_SCOPE.md`). `ash` would
  not address that, and Cartalith already reuses the device.
- **The CPU path is the default** (Ruling HP), so a faster GPU API would not speed up normal generation.
- **VROOOM would make it slower.** It would run GPU kernels on the CPU that Cartalith already runs directly.

One real limit remains: Godot's `gl_compatibility` renderer and Cartalith's wgpu device cannot share textures, so
results cross through the CPU (`3D_VIEWPORT_SCOPE.md` section 2.1). Moving to a `RenderingDevice` renderer is an **owner
decision**. The owner chose to stay on `gl_compatibility` (Ruling EA item 14), and nothing in this audit is evidence
against that.

### 4.2 Ideas that could enter R3

`REFACTOR_PLAN.md` section 3.6 has three R3 steps: R3-1 (the serial floor), R3-2 (`lod_worker`) and R3-3 (a report on
data layout). Anything outside them needs a new row and the owner's approval. **No gain below has been measured.**

| Rank | Change | Symbol | Expected gain | Identical results? | How to measure | Where it fits |
|---|---|---|---|---|---|---|
| 1 | Skip cancelled work: check the generation number **before** rendering a tile, not only when it lands | `lod_worker::LodWorker::request_conformed`; look at `request_info` and `request_relief` too | Less CPU use, heat and delay after an edit. `invalidate` clears `in_flight`, so stale jobs run beside new ones | Yes for delivered tiles: these results are thrown away today | GT-lod, plus the count of stale renders and time to first new tile after an edit | **R3-2** |
| 2 | Swap the loops in the vertical window passes: walk whole rows and keep one accumulator per column | `cartalith_terrain::analysis::box_v` and `landmark::sep_min_max` | Fewer cache misses; the window reaches 40 cells each way | Yes, if each cell still adds samples in the same order with the same `f64` sum | Exact comparison with the old form; time the landmark pass | New row |
| 3 | Limit work in flight during tile export: write each PNG as it finishes | `cartalith_engine::slippy_export::export_slippy_tiles` | Lower peak memory; probably little time | Yes, if tiles are written in the same order | Archive bytes, and peak working set on the 6T | Existing row R41 |
| 4 | The same for baking: process `ids` in chunks | `cartalith_engine::bake::bake_tiles_inner` | Lower peak memory | Yes, if order and progress calls stay | Chunk bytes, peak working set | New row; low priority, since bake is hidden in the UI |
| 5 | Run the plain per-cell loops in parallel by row | `cartalith_terrain::analysis::curvature_at` | Small | Yes: each cell is independent | Exact comparison; landmark pass time | With rank 2 |

**Cautions**

- **Rank 2 is not the sliding-window trick.** A running sum rounds differently, and the module's own documentation
  refuses it. This function also has a different edge rule from the other `box_v`, so they must not be merged (duplicate
  audit, X-11).
- **Rank 2 needs care with memory.** Working on a block of rows per task keeps the accumulators small.
- **The slow `render::box_v` is already handled.** Step X1 in R2 merges it with the blocked
  `cartalith_terrain::box_v`. The Fable review says the merge must go to the terrain form, at the cost of a scratch
  buffer of about 172 MB at the 8192-wide ceiling. Check that direction; no new step is needed.
- **R3-1 gets nothing from VROOOM.** Its techniques address pixels and queues, not flood fills in priority order.

**A process idea:** VROOOM requires every fast path to be tested against the plain one. Cartalith already does this
(`blur_tests::box_v_matches_the_column_at_a_time_form`), and each row above should follow the same pattern.

### 4.3 What to skip

| Idea | Why |
|---|---|
| VROOOM as a dependency or backend | No Windows, no release, slower than running the CPU code directly |
| Its scheduler, queues or index pools | rayon already does this job; no contention has been measured |
| Morton or tiled grid storage | Already rejected in `PERFORMANCE_TECHNIQUES_RESEARCH.md` |
| A shader or expression JIT | Large dependency; ordinary Android apps are a poor fit for executable memory |
| Its texture decoders | Godot already handles texture formats, and these are decoders without encoders |
| Its 2 x 2 mip filter | `pack::area_resample_premultiplied` averages from the source in `f64`; the results would differ |
| A min/max hierarchy for `continuous_lod::max_over` | Would be exact, but nothing shows this function is slow. Profile first |
| Explicit SIMD now | No evidence yet that a hot loop needs it. If one does, `fearless_simd` (Apache-2.0 or MIT) is a candidate to compare |
| Upgrading wgpu 30 to 31 for speed | Not evaluated. Treat it as ordinary maintenance with its own identity check |

### 4.4 Owner decisions, if ever reopened

This audit recommends **no change** on any of these:

1. Leaving Godot for a Rust UI.
2. Replacing wgpu with `ash`.
3. Changing Godot's renderer to share GPU memory.

---

## Not verified

- Whether any VROOOM crate builds or runs on Windows; nothing was built.
- VROOOM's real speed and CTS pass rate: neither is published.
- Whether an ordinary Android app could bundle and load VROOOM.
- CPU overhead of wgpu against `ash`, and of the UI frameworks: no figures were found or measured, so those ratings are
  judgement.
- Slint, Iced, GPUI and Masonry on a real Android device.
- Current Android Vulkan shares; the public snapshot is from November 2025.
- Every expected gain in section 4.2.

[v-lic]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/LICENSE
[v-api]: https://api.github.com/repos/google/vrooom
[v-rel]: https://github.com/google/vrooom/releases
[v-lang]: https://api.github.com/repos/google/vrooom/languages
[v-readme]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/README.md
[v-agents]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/AGENTS.md
[v-lock]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/Cargo.lock
[v-design]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/docs/DESIGN.md
[v-android]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/docs/ANDROID.md
[v-ci]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/.github/workflows/ci.yml
[v-phys]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-icd/src/entry/phys_dev.rs
[v-build]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-icd/build.rs
[v-sched]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-sched
[v-schedlib]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-sched/src/lib.rs
[v-tile]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-sched/src/tile_sched.rs
[v-rast]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-rast
[v-edges]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-rast/src/edges.rs
[v-tex]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-tex
[v-cache]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-tex/src/shared_cache.rs
[v-rop]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-rop
[v-hiz]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-rop/src/depth_stencil/msaa_hiz.rs
[v-blit]: https://github.com/google/vrooom/blob/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-rop/src/blit.rs
[v-cmd]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-cmd
[v-jit]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-jit
[v-spirv]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-spirv
[v-icd]: https://github.com/google/vrooom/tree/aab46abe99225ad37ffc041e7adf01f990ea62a0/crates/vrooom-icd
[k-conf]: https://www.khronos.org/conformance/adopters/conformant-products/vulkan
[k-lost]: https://docs.vulkan.org/spec/latest/chapters/devsandqueues.html
[k-mem]: https://docs.vulkan.org/guide/latest/memory_allocation.html
[k-pass]: https://docs.vulkan.org/samples/latest/samples/performance/render_passes/README.html
[k-sem]: https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html
[k-cache]: https://docs.vulkan.org/guide/latest/pipeline_cache.html
[aa]: https://github.com/rust-mobile/android-activity
[winit]: https://docs.rs/winit/0.30.13/winit/application/trait.ApplicationHandler.html
[a-vk]: https://developer.android.com/ndk/guides/graphics/getting-started
[a-rot]: https://developer.android.com/games/optimize/vulkan-prerotation
[a-trim]: https://developer.android.com/reference/android/content/ComponentCallbacks2
[a-pen]: https://developer.android.com/develop/ui/views/touch-and-input/stylus-input/advanced-stylus-features
[a-heat]: https://developer.android.com/games/optimize/adpf/thermal
[a-16k]: https://developer.android.com/guide/practices/page-sizes
[a-dash]: https://developer.android.com/about/dashboards
[a-avp]: https://developer.android.com/ndk/guides/graphics/android-vulkan-profile
[a-val]: https://developer.android.com/ndk/guides/graphics/validation-layer
[a-agi]: https://developer.android.com/agi
[perf-bat]: https://perfetto.dev/docs/data-sources/battery-counters
[amd-rgp]: https://gpuopen.com/rgp/
[w-dpi]: https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows
[w-dpic]: https://learn.microsoft.com/en-us/windows/win32/hidpi/wm-dpichanged
[w-ptr]: https://learn.microsoft.com/en-us/windows/win32/inputmsg/wm-pointerupdate
[w-dxgi]: https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/dxgi-error
[w-feat]: https://docs.rs/wgpu/31.0.1/wgpu/struct.Features.html
[wgpu-readme]: https://github.com/gfx-rs/wgpu#supported-platforms
[wgpu-adapter]: https://docs.rs/wgpu/31.0.1/wgpu/struct.Adapter.html
[wgpu-device]: https://docs.rs/wgpu/31.0.1/wgpu/struct.Device.html
[wgpu-1066]: https://github.com/gfx-rs/wgpu/issues/1066
[wgpu-8844]: https://github.com/gfx-rs/wgpu/issues/8844
[s-and]: https://docs.slint.dev/latest/docs/rust/slint/android/index.html
[s-wgpu]: https://docs.slint.dev/latest/docs/rust/slint/wgpu_30/index.html
[s-lic]: https://github.com/slint-ui/slint/blob/master/LICENSE.md
[i-pr]: https://github.com/iced-rs/iced/pull/3245
[i-sh]: https://docs.rs/iced/0.14.0/iced/widget/shader/index.html
[g-readme]: https://github.com/zed-industries/gpui/blob/main/README.md
[x-readme]: https://github.com/linebender/xilem/blob/main/README.md
[x-mas]: https://github.com/linebender/xilem/blob/main/masonry/README.md
[naga]: https://github.com/gfx-rs/wgpu/blob/trunk/naga/README.md
[slang]: https://github.com/shader-slang/slang/blob/master/README.md
[rgpu]: https://github.com/Rust-GPU/rust-gpu/blob/main/README.md
[c-ash]: https://crates.io/crates/ash
[c-wgpu]: https://crates.io/crates/wgpu
[c-slint]: https://crates.io/crates/slint
[c-iced]: https://crates.io/crates/iced
[c-gpui]: https://crates.io/crates/gpui

---

## Sources

Every link used above, checked on 2026-12-26. crates.io pages answer a script with 404; those crates were confirmed through its API.

- <https://codeberg.org/bannmann/refgraph>
- <https://crates.io/crates/bincode/3.0.0>
- <https://crates.io/crates/cadcore>
- <https://crates.io/crates/mimalloc>
- <https://github.com/BVE-Reborn/ktx2>
- <https://github.com/BinomialLLC/basis_universal>
- <https://github.com/BinomialLLC/basis_universal/blob/master/.reuse/dep5>
- <https://github.com/DGriffin91/obvhs>
- <https://github.com/EmbarkStudios/puffin>
- <https://github.com/Fzcpp/audit>
- <https://github.com/Fzcpp/audit/blob/main/LICENSE>
- <https://github.com/KillingSpark/zstd-rs>
- <https://github.com/LPGhatguy/thunderdome>
- <https://github.com/Lokathor/wide>
- <https://github.com/PSeitz/lz4_flex>
- <https://github.com/Rust-GPU/rust-gpu>
- <https://github.com/SoftbearStudios/bitcode>
- <https://github.com/Stoeoef/spade>
- <https://github.com/Traverse-Research/gpu-allocator>
- <https://github.com/aclysma/basis-universal-rs>
- <https://github.com/anza-xyz/wincode>
- <https://github.com/ash-rs/ash>
- <https://github.com/bheisler/cargo-criterion>
- <https://github.com/bincode-org/bincode>
- <https://github.com/bytecodealliance/wasmtime/blob/main/cranelift/README.md>
- <https://github.com/bytecodealliance/wasmtime/tree/main/cranelift>
- <https://github.com/criterion-rs/criterion.rs>
- <https://github.com/crossbeam-rs/crossbeam>
- <https://github.com/dfrg/swash>
- <https://github.com/dimforge/parry>
- <https://github.com/etemesi254/zune-image>
- <https://github.com/fitzgen/bumpalo>
- <https://github.com/fitzgen/generational-arena>
- <https://github.com/flamegraph-rs/flamegraph>
- <https://github.com/georust/geo>
- <https://github.com/georust/geos>
- <https://github.com/georust/rstar>
- <https://github.com/gfx-rs/wgpu>
- <https://github.com/gfx-rs/wgpu#supported-platforms>
- <https://github.com/gfx-rs/wgpu/blob/trunk/CHANGELOG.md>
- <https://github.com/gfx-rs/wgpu/blob/trunk/wgpu/src/api/pipeline_cache.rs>
- <https://github.com/gfx-rs/wgpu/tree/trunk/naga>
- <https://github.com/gnzlbg/jemallocator>
- <https://github.com/googlefonts/fontations>
- <https://github.com/gpui-ce/gpui-ce>
- <https://github.com/gwihlidal/meshopt-rs>
- <https://github.com/gwihlidal/vk-mem-rs>
- <https://github.com/gyscos/zstd-rs>
- <https://github.com/harfbuzz/harfrust>
- <https://github.com/harfbuzz/harfrust/blob/main/README.md>
- <https://github.com/harfbuzz/rustybuzz>
- <https://github.com/iShape-Rust/iOverlay>
- <https://github.com/iced-rs/iced>
- <https://github.com/iced-rs/iced/blob/master/README.md>
- <https://github.com/iced-rs/iced/issues/302>
- <https://github.com/iced-rs/iced/issues/3189>
- <https://github.com/iced-rs/iced/issues/552>
- <https://github.com/image-rs/image-png>
- <https://github.com/jamesmunns/postcard>
- <https://github.com/jemalloc/jemalloc>
- <https://github.com/libgeos/geos/blob/main/COPYING>
- <https://github.com/linebender/fearless_simd>
- <https://github.com/linebender/fearless_simd/blob/main/fearless_simd/README.md>
- <https://github.com/linebender/parley>
- <https://github.com/linebender/vello>
- <https://github.com/linebender/vello/blob/main/README.md>
- <https://github.com/linebender/vello/issues/1957>
- <https://github.com/linebender/vello/issues/723>
- <https://github.com/linebender/vello/issues/765>
- <https://github.com/linebender/xilem>
- <https://github.com/linebender/xilem/blob/main/README.md>
- <https://github.com/linebender/xilem/issues/1377>
- <https://github.com/microsoft/mimalloc>
- <https://github.com/mourner/delaunator-rs>
- <https://github.com/mstange/samply>
- <https://github.com/nagisa/rust_tracy_client>
- <https://github.com/nico-abram/blondie>
- <https://github.com/nvzqz/divan>
- <https://github.com/orlp/slotmap>
- <https://github.com/oxipng/oxipng>
- <https://github.com/pop-os/cosmic-text>
- <https://github.com/purpleprotocol/mimalloc_rust>
- <https://github.com/rayon-rs/rayon>
- <https://github.com/rayon-rs/rayon/issues/592>
- <https://github.com/rconan/triangle-rs>
- <https://github.com/rkyv/rkyv>
- <https://github.com/rkyv/rkyv/blob/main/rkyv/src/lib.rs>
- <https://github.com/rust-lang/portable-simd>
- <https://github.com/sarah-quinones/pulp>
- <https://github.com/sdd-org/kiddo>
- <https://github.com/slint-ui/slint>
- <https://github.com/slint-ui/slint/blob/master/LICENSE.md>
- <https://github.com/slint-ui/slint/blob/master/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md>
- <https://github.com/slint-ui/slint/blob/master/README.md>
- <https://github.com/slint-ui/slint/issues/15605>
- <https://github.com/svenstaro/bvh>
- <https://github.com/tikv/jemallocator>
- <https://github.com/tikv/jemallocator/blob/main/jemallocator/README.md>
- <https://github.com/tokio-rs/slab>
- <https://github.com/trifectatechfoundation/zlib-rs>
- <https://github.com/udoprog/musli>
- <https://github.com/wolfpld/tracy>
- <https://github.com/wolfpld/tracy/blob/master/manual/tracy.tex>
- <https://github.com/zakarumych/gpu-alloc>
- <https://github.com/zed-industries/gpui>
- <https://github.com/zed-industries/gpui/blob/main/README.md>
- <https://github.com/zed-industries/gpui/issues/36>
- <https://github.com/zeux/meshoptimizer>
- <https://postcard.rs/wire/1.1/spec.html>
- <https://rustsec.org/advisories/RUSTSEC-2022-0078.html>
- <https://rustsec.org/advisories/RUSTSEC-2024-0436.html>
- <https://rustsec.org/advisories/RUSTSEC-2025-0047.html>
- <https://rustsec.org/advisories/RUSTSEC-2025-0141.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0041.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0122.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0192.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0204.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0206.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0233.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0234.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0235.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0344.html>
- <https://rustsec.org/advisories/RUSTSEC-2026-0391.html>
- <https://sdd.github.io/kd-tree-comparison-webapp/>
- <https://www.cs.cmu.edu/~quake/triangle.html>
- <https://www.mozilla.org/en-US/MPL/2.0/>
