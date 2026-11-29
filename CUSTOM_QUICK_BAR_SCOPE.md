# Custom quick bar scope — user-pinned commands in the top bar and under the cartwheel

> **A proposal, written 2026-10-25 at the owner's request.** Owner, verbatim:
> *"in the top bar we have quick buttons to do measurements. And when an option
> that requires a brush is chosen we get brush settings. But I'd like to make the
> bar user adaptable as well so a user could put options there themselves like a
> quick button to access the planner, or the vault or other such functions that
> might often be used. Things we don't have below the cartwheel for example but
> are still relevant when used. We could also put an llm button under the
> cartwheel as soon as an api/llm has been added by the user."*
>
> Like every scope document here this one **defines** milestones and does not
> track them (no status column). Status is in `cartalith-native/docs/STATUS.md`.
> Evidence tags: **[verified]** opened at the named symbol on 2026-10-25;
> **[grep]** a text count that CQ-0 must re-measure live; **[judgement]** a
> labelled recommendation the owner may overrule. Nothing below is "measured";
> every number in a milestone is a bar to be met.
>
> **Per `DECISIONS.md` §7d this is divergence by addition**: the reference HTML
> has no user-configurable bar, so nothing of the reference is lost. It also
> **delivers part of `MAP_CONTEXT_SCOPE.md` fork F5** ("ring customisation:
> later", Ruling AX), which this scope asks the owner to lift for the dock and
> the shared sub-rings only (Q3).
>
> Read `MISTAKES.md`'s preflight first. The rows that bite here are named where
> they apply: *Move a command off the menu bar*, *Return/marshal a value that can
> be absent*, *Read a layout that overflows the screen*, *Add `clip_text`*,
> *Write a backward-compatibility test*, *Gate a write on "is there anything to
> save"*, *Declare the work green*, *Run `godot --headless --import`*.

---

## 0 · The recommendation in one screen

**One list of pinned commands, drawn in three places, edited in one.**

| | Desktop | Tablet | Phone |
|---|---|---|---|
| **Quick cluster** (the user's pins) | right end of the **tool palette bar**, after a rule | same bar, touch-scaled | a chip row at the top of the MAP sheet, and a *Quick* section first in MORE |
| **Overflow** | a `⋯` chip opens a `PopupMenu` of the pins that did not fit | same | the row scrolls horizontally; its last chip, `All…`, opens a list sheet |
| **Under the cartwheel** | a *ring dock*: up to 5 chips directly beneath the ring | same, at the ring's touch scale | no ring; the thumb fan (`MAP_CONTEXT_SCOPE.md` §8.2) is unchanged and not extended |
| **Assistant button** | first chip of the cluster and of the ring dock, **only** while the assistant is enabled and a provider is configured | same | same chip in the row and in MORE |
| **Customise** | `Preferences ▸ Quick bar…` window, `＋` chip, `⋯ ▸ Customise…` | same window at touch density | a sheet from MORE or the `＋`/`All…` chips |
| **Stored in** | `user://cartalith_settings.cfg`, a new `[quick_bar]` section. **Never in a world `.zip`** | same file on that device | same file on that device |

Three rules decide the rest:

1. **The pin is a pointer to an existing command, never a second implementation.**
   Pressing a chip runs the very handler the menu row runs. A command that is
   renamed, moved or removed shows as a greyed chip with a reason; it is never
   silently dropped and never silently re-pointed.
2. **Position is still meaning on the ring.** The compass keeps its eight slots
   and its four fixed cardinals. User items go *beside* the compass (the dock) or
   *inside a sub-ring that already exists*; they never move or replace a built-in
   slot in v1 (§4).
3. **No new surface the user has not asked for.** The shipped default is an empty
   cluster, so a user who ignores this feature sees today's bar unchanged apart
   from one small `＋` chip.

---

## 1 · What exists today (verified 2026-10-25, by opening the code)

| Thing | Where | State |
|---|---|---|
| The owner's "measurement quick buttons" | `tool_bar.gd` — `DccToolBar._build_measure_tools()`, `_measure_button()`, `MEASURE_GROUP_POINT`, `MEASURE_GROUP_VERTICAL`; the canvas is `archive/design/Cartalith Measurement Toolbar.dc.html` | Drawn as **button groups inside the tool options bar** (`DccShell` `tool_options_row`). **They exist only while Measure is armed** — `DccToolBar.mode` follows `app.tool_armed` |
| The brush settings | `tool_bar.gd` — `_build_sculpt_options()`, `_build_paint_options()`, and the ET-D5 third row `build_brush_controls(parent, app, tool)` (spacing, pressure, scatter, symmetry; called by the Way tool's row too) | Appear only when Sculpt or Paint (or Way) is armed. Driven by `tool_armed`, `generation_finished`, `world_loaded` |
| The tool palette bar | `app.gd` — `_install_tool_palette_bar()`, `tool_palette_bar`, `_tool_palette_row`, `set_domain_tools()`, `_strip_entries()`, `_rebuild_tool_strip()`, `_sync_tool_strip()`; `dcc_widgets.gd::tool_strip()` | A bar **of its own above the options bar**, **off the phone**, rebuilt on `workspace_changed`. Its comment records why it is not a prefix on the options bar: the palette (135–287 px) plus the options bar's up-to-1 440 px pushed the window's minimum width past 1 600 px |
| The options bar's fit rules | `dcc_shell.gd` — `tool_options_row`; on a tablet the row sits in a horizontal scroller; `DccApp.set_tool_options(build)` wraps `DccShell.set_tool_options` | Heights from `DccTheme.role_px("h_tool_options")` (40 desktop, 56 tablet per `DESIGN_HANDOFF.md`). On the phone the options bar is the **bottom sheet** (MAP / GENERATE tabs drive its detent; PLAN and MORE open overlays) |
| The command index | `command_index.gd` — `CommandIndex.build()`, `_add_parameters()`, `_add_menu_commands()`, `_walk_popup()`, `EXTRAS`, `search()`, `groups()` | One searchable list assembled from the app: parameters (`kind: "param"`), every leaf of the live `MenuBar` (`kind: "menu"`, or `"readout"`), and `EXTRAS` (`kind: "action"`: Zoom to fit, Point sample, Theme). Each row has `title, blurb, group, kind, key, available, why`. **It carries no handle to run anything**: a row does not record its popup or its item id |
| Stable command identity | `menus.gd` — the `ID_*` constants (128 `const ID_… := n` lines **[grep]**), e.g. `ID_VAULT := 45` (World ▸ Markdown vault…), `ID_STORY_JOURNEY_PLANNER := 726`; `shortcuts_dialog.gd` and `DccSettings.shortcut_binding(context, action_id, default)` key the owner's rebinds on `action_id` | The id is already the project's persisted identity for a menu command. `menus.gd` says ids are dispatched **per `PopupMenu`** ("two popups sharing an id do not cross-fire"), so uniqueness *across* popups is not guaranteed — CQ-0 measures it |
| Where the two named examples live | `menus.gd::_story()` (`Story ▸ JOURNEYS ▸ Journey planner`, `ID_STORY_JOURNEY_PLANNER`; `app.gd::open_journey_planner()`); `ID_VAULT`, `ID_VAULT_BROWSE` (716); `app.gd::open_vault()` | Both are real menu rows, so the walk indexes them. The Journey planner also has a CIVIL rail node and the `⇧J` key |
| Per-user persistence | `dcc_settings.gd` — `DccSettings`, one `ConfigFile` at `CONFIG_PATH := "user://cartalith_settings.cfg"`, one section constant per concern (`_SEC_LAYOUT`, `_SEC_HANDEDNESS`, `_SEC_LLM`, …), `_ensure_loaded()`, `_save()`, `_string_list()`; `layouts()`/`save_layout()` store named dictionaries; `asset_favourites()`/`remember_asset()` store capped string lists | Per machine, never in a world. The LLM section is the in-tree precedent for an **allow-listed** section (`LLM_DEFAULTS`, `set_llm_value()` refuses an unknown key or a wrong type) |
| The ring and its slot providers | `radial_ring.gd` (`DIRS`, `ANGLES`, `RING_RADIUS 92`, `SLOT_SIZE 60`, `SUB_RING_RADIUS 84`, `PUSH_PAST 18`, `arm(pos, slots, q)`, `_apply_touch_scale()`); `context_broker.gd::ring_collect()` merges `GlobalTools.ring_cardinals()` (N Inspect, E Measure ▸, S Undo, W Region) with each workspace's `ring_slots(req)` (NW, NE, SE, SW); `_ring_clearance()` gives the card the ring's reach | **Eight slots, all used, in every domain.** A slot is `{label, glyph, shortcut, armed, enabled, reason, callable \| children}`. Leaf diagonals today include CARTO's Label (`cartography_workspace.gd::ring_slots`); the others carry `children` **[grep, CQ-0 re-reads]**. Nothing is drawn below the S slot |
| The sub-ring ceiling | `cartography_workspace.gd::ring_slots` comment on `STYLE_PRESETS` | A sub-ring of `n` items at radius 84 with 56 px slots clears its neighbours only up to **n = 9** (chord `2·84·sin(π/9)` = 57.5 px; n = 10 is 51.9 px, an overlap). CARTO's Style slot already uses an "All styles…" overflow wedge for this reason |
| The assistant | `dcc_settings.gd` — `LLM_DEFAULTS` (`enabled`, `preset_id`, `base_url`, `model`, `local_allowed`, `remote_allowed`, …), `llm_value()`, `llm_gate_dict()`; `llm_settings_window.gd` (`_gate()` calls `bridge.llm_authorize(gate, "", consented)`); `app.gd::open_assistant_settings()`; `menus.gd` `Preferences ▸ Assistant…` | The settings and the gate are built (LLM-2). **The assistant panel is not** (LLM-3): `llm_settings_window.gd` says "The assistant panel is not in this build yet". So there is nothing yet for an Assistant button to open |
| Touch floor | `DESIGN_HANDOFF.md`: "Minimum touch target 44 px … no exceptions"; Android's 48 dp, "take the larger"; phone chips `min-height:44px` (`ANDROID_UI_SPEC.md`) | The phone has no tool palette bar; its tools are chips in the MAP sheet |

**A correction to the request's premise, stated plainly.** The measurement
buttons are not always visible: they and the brush settings are *contextual*
rows that appear when their tool is armed (`DCC_SHELL_SPEC.md` §4: "one row,
always reflecting the active tool or workspace"). A pinned command, by
contrast, is **always visible whatever is armed**. That is the point of it, and
it is why the pins live in the *palette* bar rather than inside the contextual
options bar (§3.1).

---

## 2 · What other applications teach

| Application | Mechanism | Take / refuse |
|---|---|---|
| **Blender** — Quick Favorites | Right-click any menu item ▸ *Add to Quick Favorites*; the list opens from `Q` and is stored in the user's preferences | **Take** the add-from-anywhere gesture and per-user storage. **Refuse** a second hotkey: the ring and the bar are the two entries |
| **Photoshop / Office** — Quick Access Toolbar | A strip of user-chosen commands; *Customize* lists every command; reorder, separators, reset | **Take** the whole model: a searchable command catalogue on the left, an ordered list on the right, a reset. This is the closest match to the owner's sentence |
| **Krita / Procreate** | Favourite brushes and actions on the radial / a configurable gesture | **Take** that favourites sit *beside* the fixed layout rather than reshuffling it |
| **Maya** — shelves | Drag a menu item onto the shelf to make a button | **Take** drag-to-pin from the search results on desktop (an addition to, never instead of, the explicit Add button) |
| **VS Code** — command palette ▸ pin / `Customize Layout` | Any palette command can be bound or surfaced; the palette is the catalogue | **Take**: `CommandIndex` *is* the palette; the Customise window reuses its `search()` |
| **Android launchers / Google Maps** | A bounded dock of user items with an overflow folder | **Take** the bounded dock and the overflow; **refuse** free positioning, which breaks the fixed-slot grammar |

---

## 3 · The design

### 3.1 Where the quick cluster sits (desktop and tablet)

**At the right end of the tool palette bar** (`app.gd::_tool_palette_row`),
after a `DccTheme.rule(true)` separator, not in the options bar. Reasons, all
from §1: the options bar is contextual and rebuilt on every arm; its width is
already the project's known layout hazard; the palette bar is short (135–287 px)
and has the room; and a pin must be visible whatever is armed. The cluster is
rebuilt by the same `workspace_changed` hook, and re-lit by nothing else (a pin
is a command, not a toggle, in v1 — §3.6).

A chip is the same height as the palette's cells (`role_px("h_tool_options")`
minus the bar's padding), icon plus short label, tooltip = full title, the
accelerator if `DccSettings.shortcut_binding` has one, and — when disabled — the
`why`. A chip whose command is unavailable stays and says why (the
`CommandIndex` rule, "never a dead button").

**Fit and overflow.** The cluster measures the width left in the bar after the
palette cells and shows as many chips as fit; the rest go into a `⋯` chip's
`PopupMenu` in pin order. The shown count is computed from the bar's actual
width, **not** from the window width, and the cluster **never raises the shell's
minimum width** (CQ-2's first bar). Do not use `clip_text` on a chip label
(*MISTAKES.md*: it collapses the minimum width to 1); truncate the string in
code and put the full title in the tooltip.

**Tablet:** the same bar at `DccTheme.TOUCH_SCALE`; chips are ≥ 44 dp on both
axes (the existing tablet scale table is keyed by bare desktop integers —
`h_tool_options` uses `role_px`, not `_scaled()`, for exactly that collision).

### 3.2 Phone

The phone has no tool palette bar (`_install_tool_palette_bar()` returns early
on `is_phone()`), and its tool options are the bottom sheet. So:

- **A chip row at the top of the MAP sheet's content**, visible from the *half*
  detent up. The *peek* detent (66 dp, `ANDROID_UI_SPEC.md`) keeps carrying only
  what it carries today; the peek is not enlarged. The row scrolls horizontally;
  its final chip `All…` opens a full-height list sheet of every pin (46 dp rows,
  the phone spec's row height) with the same Customise entry.
- **A *Quick* section first in `PhoneMenu` (MORE)**, 46 dp rows, so a pin is two
  taps from anywhere even with the sheet closed.
- Every tappable is **≥ 44 px on both axes** (the floor); the recommended size is
  **48 dp** because `DESIGN_HANDOFF.md` says to take the larger of the two
  platform minimums. The row is a horizontal scroller whose vertical axis is
  *disabled*: walk it for `get_combined_minimum_size().x` as *MISTAKES.md*
  ("Read a layout that overflows the screen") requires, so its content cannot
  widen the sheet.
- Phone chips are labelled (icon-only is not enough at that size).
- Search results (`CommandIndex` on the phone's search field) gain a **pin /
  unpin star** on each row, the phone's equivalent of Blender's right-click. Long
  press on a chip enters reorder (§3.5).

**CQ-6 built the phone form (2026-10-26); section 16 has the measurements.** What
differs from the sketch above is listed there as deliberate divergences: an empty
bar draws no row and no section (the owner's pixel-identity bar), so the first pin is
made from `MORE ▸ Preferences ▸ Quick bar…` or a star; reorder is the Customise
window's Up and Down, not a long press. **Superseded 2026-11-16: the long-press reorder was built** (`shell/quick_pin_reorder.gd`; the tablet bar's chips and the phone drawer's rows lift on a 0.4 s rest, drag, and commit on the lift through `DccSettings.quick_bar_move_visible_to`; `STATUS.md`).

### 3.3 The pin: identity, kinds, what is not pinnable

`CommandIndex` rows gain four fields, added in `_walk_popup()` and `build()`
where the row is made (the index stays built from the app, never a hand-kept
catalogue — its own header's principle):

| Field | Meaning |
|---|---|
| `pin_key` | the stable identity: `menu:<action_id>` for a menu row, `extra:<slug>` for an `EXTRAS` row. Stored in the config. The key follows the id `shortcuts_dialog.gd` already persists, so it survives a reword of the title |
| `run` | **not stored**; resolved at press time from the live index: the owning `PopupMenu` and item index, executed by emitting that popup's own `id_pressed(action_id)` — the signal its real handler (`_on_file`, `_on_edit`, `_on_assets`, `_on_landmarks`…) is connected to |
| `pinnable` | bool |
| `why_not` | required when `pinnable` is false |

**Pinnable in v1:** a leaf `menu` row that is an **action** (not a check or radio
item), has a stable `action_id`, whose popup has **no `about_to_popup` handler
with side effects**, and that is not one of the dynamic id ranges
(`ID_AUTOSAVE_FIRST + i`, the recent-projects list, the GPU-device list, the
pack list). And an `EXTRAS` row that registers a handler (CQ-0 decides which of
Zoom to fit / Point sample / Theme qualify; Theme is a pointer row and likely does
not). **Not pinnable, each with its reason shown in the Customise list:**

- parameters (`kind: "param"`): they apply on a generate and have a dock control;
- readouts (`kind: "readout"`);
- check and radio rows (state mirroring is CQ-8) — **45 `add_check_item` /
  `add_radio_*` / `set_item_as_checkable` mentions in `menus.gd` [grep]**;
- rows under the 36 `about_to_popup` handlers **[grep]** that evict baked chunks
  or enumerate GPU adapters — `command_index.gd`'s header forbids firing those
  from the index, and a chip cannot be allowed to do it either;
- dynamic rows (above).

**Availability of a pinned chip.** The index records the *built* state, and its
header is explicit that `Edit ▸ Undo`, `Redo` and `Reset generation parameters`
are decided only in `about_to_popup`. So a chip does **not** copy `available`
for a row like that: it stays enabled, and the shared handler reports "nothing
to undo" in the status line exactly as the menu does. Where a command has its
own availability function (`bridge.has_world`, `app.bridge.generating`), the
chip reads that function, not the index snapshot. CQ-0 lists, per pinnable row,
which of the two applies.

**Tools are not pins.** Arming a tool is the palette's job and already has a
home (§4.5 of `DCC_SHELL_SPEC.md`); pinning `arm_tool("measure")` would put a
second copy of the Measure cell in the same bar. If the owner wants it, it is
`tool:<id>` in CQ-8, lit from `app.tool_armed`.

### 3.4 Persistence (per user, never in a world)

A new `[quick_bar]` section in `cartalith_settings.cfg` via `DccSettings`
(`_SEC_QUICK_BAR := "quick_bar"`), written through an **allow-listed accessor
pair in the style of `llm_value()`/`set_llm_value()`**: an unknown key or a
wrong type is refused and writes nothing.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `version` | int | `1` | schema version; an unknown newer version is read as empty and **not overwritten** until the user edits |
| `bar` | Array of `{k: String, t: String}` | `[]` | ordered pins: `k` = `pin_key`, `t` = the title at pin time (display fallback for a pin whose command is gone) |
| `dock` | Array of `{k, t}` | `[]` | the ring dock's user pins, ordered |
| `share` | Dictionary `"<domain>.<DIR>" → Array of {k, t}` | `{}` | pins appended to a diagonal's existing sub-ring (§4.3) |
| `assistant_button` | bool | `true` | the user's switch for the conditional Assistant chip (§5); it can only *hide* the chip, never show it when the gate is closed |

Rules: **omit rather than default** a missing key (*MISTAKES.md* "Return,
marshal or default a value that can be absent" — a pin list of `[]` is real, a
missing list is "never configured", and the Customise window may say so). A
hand-edited file can make the bar *shorter*, never invent a command: unknown
`pin_key`s render as greyed "not in this build" chips. Caps are enforced on
read as well as write (bar 24, dock 4, share per §4.3). **Nothing from this
feature is written into a world `.zip`, a project archive or an export**; a
test lists the archive's entries and greps them (CQ-1). It is per device: the
phone and the desktop keep separate bars, because their pinnable sets and
densities differ (Q7).

*Gate a write on "is there anything to save"* (*MISTAKES.md*): clearing the last
pin must still write (the empty list), or an old list reappears on reload.

### 3.5 Customise mode

One window, three tabs, reached from `Preferences ▸ Quick bar…`, the `＋` chip,
the overflow's `Customise…`, and `MORE ▸ Quick ▸ Customise` on the phone. The
window is a menu row, so `command_index.gd` finds it with no `EXTRAS` row
(*MISTAKES.md* "Move a command off the menu bar": assert by **title**, not by
`search()` rank).

| Tab | Contents |
|---|---|
| **Bar** | left: the searchable catalogue (`CommandIndex.search()`, grouped by `groups()`, unpinnable rows shown disabled **with their `why_not`**); right: the ordered pins with a **drag handle, ▲ ▼ buttons, ✕ remove** and a count `n / 24`. Add = double-click, `＋ Add`, or drag. Footer: *Reset to empty* (confirmed) |
| **Ring dock** | same two columns; right column capped at 4, plus the fixed Assistant row shown dimmed with its current state (§5) |
| **Ring slots** | one row per domain × diagonal that has a sub-ring: its built-in children (read-only, from the live `ring_slots()`), the pins appended after them, and `n of 9` remaining; leaf diagonals show "no sub-ring — cannot share" |

Reorder and remove work with **no drag** (▲ ▼ ✕ at ≥ 44 px on touch), because a
drag-only reorder is unusable on a phone and invisible to a keyboard. The window
is fully keyboard operable (Tab order, Enter adds, Delete removes, Alt+↑/↓
reorders). A 25th bar pin is refused with the reason, not silently dropped.
Quick removal also lives on the chip itself: right-click (long-press on touch) ▸
*Remove from quick bar · Move left · Move right · Customise…*.

**CQ-3 builds the Bar tab only (2026-10-26).** The Ring dock and Ring slots tabs edit
lists that nothing draws until CQ-4 puts the dock and the shared sub-rings on the ring,
and a control that edits an invisible list is the dead control this project forbids, so
CQ-4 adds those two tabs together with their consumers. The window is one page, not a
one-tab `TabContainer`. It also leaves out the ~264 colour-picker preset rows (empty
group, section 11) rather than listing them disabled; its footer counts them. Drag is
not offered at all: the buttons and keys cover reorder, and a drag adds a gesture nobody
can reach from a keyboard. Section 13 has the measurements. **CQ-4 (2026-10-26) added the
Ring dock and Ring slots tabs together with their consumers; section 14 has the measurements.**

### 3.6 What a chip does when pressed

It resolves `pin_key` against the live index, checks the row is still present
and not disabled, and emits the popup's `id_pressed`. Result and side effects are
therefore *identical* to the menu click — CQ-2's first behavioural bar compares
them. It never reimplements a command, and never runs while the engine is busy
for a command the menu would refuse (the handler's own guard answers).

---

## 4 · The cartwheel: how user items and the eight slots share

The ring's grammar is "a slot's position is its meaning" and is **full**: all
eight slots are used in every domain, four global (N Inspect, E Measure ▸, S
Undo, W Region) and four domain-owned (`MAP_CONTEXT_SCOPE.md` §5.1). An
arbitrary pin cannot simply take a slot without breaking the muscle memory the
design exists to build, and F3 (Ruling AX) fixed the cardinals. So user items
reach the ring in two bounded ways, and a third is declined.

### 4.1 The ring dock — "under the cartwheel" (the owner's sentence, literally)

A row of up to **5 chips** drawn directly **beneath** the ring disc, outside the
eight slots, in the S direction beyond the disc margin. Contents, in order:
**conditional built-ins first** (today: the Assistant chip, §5), then the user's
dock pins (≤ 4). It is drawn only when non-empty, so the ring is pixel-identical
to today's for a user who has pinned nothing and has no assistant.

- **Selection.** On a held ring (sticky), a tap on a chip runs it. In a
  continuous drag (RMB drag on desktop, hold-then-slide on tablet), moving the
  pointer *below the disc's lower edge* into a chip's rectangle selects it on
  release. The hit test is **rectangle first, only when the pointer is outside
  the disc**; inside the disc the existing 45° sector rule is untouched. It does
  not collide with the `PUSH_PAST` sub-ring gate: the S slot is Undo, a leaf, so
  no sub-ring opens in that direction. **A no-wait flick never selects a dock
  chip** — the dock is not drawn during a flick and is not part of the compass
  (the expert path stays eight directions).
- **Readout.** Hovering a chip puts its full title, accelerator and `why` in the
  ring's centre caption, as a slot does.
- **Geometry.** Chip 40 px on desktop, scaled by `DccTheme.TOUCH_SCALE` on a
  tablet (the ring already scales slots from 60 px to 96 dp, i.e. ×1.6, giving
  64 px chips; ≥ 44 dp holds). `radial_ring.gd::_clamp_centre()` and
  `context_broker.gd::_ring_clearance()` must treat the dock as part of the
  ring's reach: the ring slides inward at an edge so the dock is not clipped, and
  the context card docks beside ring *plus* dock.
- **Disabled-with-reason**, never removed, exactly as a slot (§5.2 rule 1 of the
  map-context scope).

### 4.2 The cardinals and the diagonals

N, E, S, W stay global and fixed. The domain diagonals keep their built-in
families. **No user pin replaces a built-in slot in v1** (Q3 default). Reason:
the user would be trading a position that means *Uplift* in WORLD or
*Settlement* in CIVIL for one that means *Open vault*, in every domain at once,
and the displaced tool would then have no ring slot at all.

### 4.3 Sharing a diagonal's existing sub-ring

A diagonal that already has `children` (the `▸` slots) accepts user pins **after**
its built-in children, so a user can keep "Vault note" next to the Label tools.
The cap is the sub-ring ceiling: `built_in_children + user_pins ≤ 9`, so the
neighbour chord stays ≥ 56 px (§1). The built-in children never move or
disappear; the user's items are visually separated (a thin rule in the sub-ring
caption, a different border) so position-is-meaning holds for the built-ins. A
leaf diagonal (Label, Route and any other the live read finds — CQ-0 lists them)
**cannot** be shared: converting it to a `▸` slot would turn a one-flick tool
into a two-step one. Items are keyed per domain and direction (`"cartography.NE"`)
because a diagonal's meaning is per domain.

### 4.4 Declined for v1: replacing a diagonal

*Ruling FL item 2 (2026-11-16) asked for it after all and it is built: section 19. What follows is the reasoning for declining it in v1; the three costs it names are each answered there (the way back is `Remove`, the displaced family stays in the menus and palette, and `_fl2_probe.gd` covers the combinations).*

Letting a user overwrite NW/NE/SE/SW wholesale (Blender's and Procreate's
answer to power users, and what `MAP_CONTEXT_SCOPE.md` §5.2 rule 6 sketches as
"right-click a tool button ▸ Assign to ring slot"). It needs a way to restore
the built-in, a decision about the displaced family, and per-domain probes for
every combination. Q3 asks whether to schedule it later.

### 4.5 Counting the slots

| Surface | Capacity | Who owns it |
|---|---|---|
| Compass | exactly 8 (the existing probe asserts "exactly 8 slots with the §5.1 cardinals" — unchanged) | built-in only |
| Sub-ring of a `▸` diagonal | ≤ 9 children | built-ins first, user pins after |
| Ring dock | ≤ 5 chips | conditional built-ins first (Assistant), user pins after |

---

## 5 · The conditional Assistant button

Owner request: *"put an llm button under the cartwheel as soon as an api/llm
has been added by the user."* `LLM_ASSISTANT_SCOPE.md` and Rulings DC/DD do not
themselves say where a button goes; **this condition is the owner's 2026-10-25
request and should be recorded as a ruling when he confirms Q6** [judgement].

**It is a built-in conditional item, not a user pin.** It cannot be removed from
the pin list (it is not in it), only hidden by `assistant_button = false`.

| State | Condition (all read from `DccSettings`, no network) | Draws |
|---|---|---|
| **Hidden** | `enabled` is false, **or** no provider is configured, **or** `assistant_button` is false | nothing; no gap reserved |
| **Shown, disabled** | `enabled`, and a provider is configured (`preset_id` or `base_url` non-empty, **and** `model` non-empty), but `bridge.llm_authorize(DccSettings.llm_gate_dict(), "", DccSettings.llm_consented_origins())` refuses | the chip, greyed, tooltip = the gate's own reason (key missing, consent not given, local/remote not allowed) — never a bare "disabled" |
| **Shown, live** | the above, and the gate allows | the chip, enabled |
| **Missing build** | `bridge` lacks the binding (`llm_endpoint_info` etc.) | hidden, as the settings window's "this build has no assistant support" row does |
| **No panel yet** | LLM-3's assistant panel is not in the build | **hidden** — a button that opens nothing is exactly the dead control this project forbids. CQ-7 is gated on LLM-3 |

"Provider configured" deliberately does not require a key: a local server needs
none, and a missing key on a remote one is a *reason to show*, not a reason to
hide (the user just added a provider and should see why it is not live yet).

**It appears within one frame of the setting changing, without a restart.**
`DccSettings` is static and has no signal; the settings window's `_store()`
must emit one (`app.assistant_state_changed`), and the cluster and the ring
dock subscribe. **It opens** the assistant panel (LLM-3) at the desktop's docked
position, the tablet's right dock, or the phone's bottom sheet, and does nothing
else: no call is made by merely showing the chip. The zero-socket bar
(`LLM_ASSISTANT_SCOPE.md` §4.1) is asserted over a session in which the chip is
shown, hidden and toggled.

Placement: first chip of the quick cluster and first chip of the ring dock, so
it keeps one predictable place. Phone: first chip of the MAP-sheet row and first
row of MORE ▸ Quick.

---

## 6 · Forms at a glance

| | Desktop | Tablet (short side ≥ 900 dp) | Phone (< 900 dp) |
|---|---|---|---|
| Quick cluster | palette bar, right end; chips `h_tool_options − pad` high | same, touch-scaled, ≥ 44 dp | MAP-sheet row (half detent up) + MORE ▸ Quick; chips 48 dp, floor 44 |
| Overflow | `⋯` chip ▸ `PopupMenu` | same | horizontal scroll + `All…` ▸ list sheet |
| Ring dock | beneath the ring, 40 px chips | beneath the ring, 64 px chips (the ring's ×1.6) | none |
| Shared sub-rings | yes | yes | n/a (thumb fan unchanged) |
| Customise | window, three tabs | same, touch density | full-height sheet, tabs as segmented control |
| Reorder | drag, ▲▼, Alt+↑↓ | drag, ▲▼ | ▲▼ buttons, long-press then drag |
| Assistant chip | cluster + dock | cluster + dock | row + MORE |

---

## 7 · Milestones

Each *done means* is checkable in the tree. Status lives in `STATUS.md`. Effort:
S ≈ 1 day, M 2–4 days, L 1–2 weeks, one lane. IDs are unique to this scope.

| ID | Milestone | Done means (numeric / verifiable) | Effort |
|---|---|---|---|
| **CQ-0** | **Pin identity and the pinnable set** | `CommandIndex` rows carry `pin_key`, `pinnable`, `why_not` (a `run` handle is resolved, not stored). A probe walks the live index and prints: total rows, pinnable count, unpinnable count by reason (check/radio, `about_to_popup`, dynamic, param, readout). **Bars:** 0 duplicate `pin_key`s among pinnable rows (or the collision is resolved by a documented disambiguator); every unpinnable row has a non-empty `why_not`; the two named examples, *Journey planner* and *Markdown vault*, are pinnable and, when run, open their windows (`journey_planner_view` / `vault_window` visible); pressing a pinned row produces the **same** status/state as clicking the menu row for 10 sampled rows. Mutation: change `_walk_popup`'s check/radio filter, the probe goes red. Also lists which ring diagonals are leaves and which carry `children`, per domain | S–M |
| **CQ-1** | **The store** | `DccSettings` `[quick_bar]` accessors with an allow-list; round-trips bar, dock, share and flags; a wrong type, unknown key, unknown newer `version`, or a pin count above the cap reads as empty/clamped without throwing; an unknown `pin_key` survives a load/save (not dropped). **Bars:** a saved project `.zip`, an export and a project archive contain **0** `quick_bar` bytes (entry listing and grep, with a leak mutation that writes one and goes red); clearing the last pin persists the empty list; a backward-compat fixture built from a **real prior** `cartalith_settings.cfg` (`git show <sha>:`-style, not an empty one) opens, resolves and re-serialises byte-identically in its other sections | S |
| **CQ-2** | **Desktop cluster** | The cluster draws in `tool_palette_bar`; chips run their command; `⋯` overflow. **Bars:** shell root `get_combined_minimum_size().x` is **identical** with 0 and with 24 pins at 1280, 1600 and 1920 px (measured on three seeds/worlds, since width is content-dependent); shown + overflow counts equal the pin count at each width; a pin on an unavailable command is visible, disabled, with a non-empty tooltip; a pin whose command was removed renders as "not in this build" and is **not** deleted; rebuilding on `workspace_changed` loses no pin; tooltips carry the accelerator from `DccSettings.shortcut_binding`. The chip height equals the palette cells' | M |
| **CQ-3** | **Customise window** | Three-tab window per §3.5. **Bars:** add 3, remove 1, reorder 1 (by button and by keyboard), quit and reload — order equals; a 25th bar pin and a 5th dock pin are refused with a stated reason; every unpinnable catalogue row is disabled with its `why_not`; `Reset to empty` is confirmed and persists; fully operable with no pointer (probe drives Tab/Enter/Delete); the window's own entry is found by `CommandIndex` **by title**. Closes with `Preferences ▸ Quick bar…`, the `＋` chip and the overflow entry all opening the same window | M |
| **CQ-4** | **Ring dock and shared sub-rings** | Dock drawn only when non-empty; hit-test, hover caption, edge flip and card clearance include the dock; shared children appended after the built-ins. **Bars:** with no pins and no assistant the ring renders **pixel-identical** to today's (framebuffer diff 0 differing pixels, windowed — headless `ImageTexture.update()` is a no-op); `_ctxring_probe` still asserts exactly 8 slots with the N/E/S/W cardinals and stays green; a flick (≤ 150 ms) never selects a dock chip (positive control: a slow drag does); for each shared diagonal at its **maximum** child count (9) all pairwise slot distances ≥ 56 px, and a 10th pin is refused; a leaf diagonal offers no sharing and says why; the dock is not clipped at any of the four screen edges for a ring opened within 20 px of that edge | M–L |
| **CQ-5** | **Tablet** | Touch scale and gesture for the cluster, the dock and Customise. **Bars:** every chip and dock chip ≥ **44 dp** on both axes (measured, not read from a constant); hold → slide down into a dock chip → lift runs it; handedness (`DccSettings.dominant_hand`) does not put the card over the dock; the pen barrel button case follows `OUTSTANDING_WORK.md` §2.12's device check and is not re-claimed here | S–M |
| **CQ-6** | **Phone** | MAP-sheet chip row, `All…` list sheet, MORE ▸ Quick, search-result star, Customise as a sheet. **Bars:** every tappable ≥ **44 px** on both axes (target 48 dp) at three portrait viewports including 412 dp wide and one landscape; **no horizontal page scroll** (root `get_combined_minimum_size().x` ≤ viewport width, walked for the disabled-axis `ScrollContainer` trap); the peek detent's height is unchanged (66 dp); with 24 pins the row scrolls and `All…` lists all 24; the phone's `PHONE_TABS` behaviour is unchanged; tab switches lose no pin | M |
| **CQ-7** | **Assistant button** (**gated on LLM-3**) | The five states of §5 on all three forms. **Bars:** a table-driven test over (enabled × provider-configured × model × gate-allows × `assistant_button` × panel-present) = the expected state for every one of the 2⁶ = 64 rows; mutation: drop one conjunct, test red; appears/disappears within **1 process frame** of `set_llm_value()` with no restart; **0 outbound sockets** over a session that shows, hides and toggles the chip (`LLM_ASSISTANT_SCOPE.md` §4.1's test, extended); the key never appears in the new section or its tooltip; the disabled state shows the gate's own reason string | S–M |
| **CQ-8** | **Three extensions built 2026-11-08 (Ruling EH item 3): per-domain visibility (Q1), toggle pins (Q8), tool pins (Q10)** | See section 17. Deferred then, each needing its own owner answer: layout export/import; replacing a diagonal (§4.4); pinning a domain's own tools (*answered 2026-11-16 by Ruling FL item 2: all three wanted, **built the same day**, section 19*) | `_cq8_probe.gd` |

**Order:** CQ-0 → CQ-1 → CQ-2 → CQ-3 is the desktop path and each step ships
alone. CQ-4 needs CQ-1 and CQ-3. CQ-5 needs CQ-2 and CQ-4. CQ-6 needs CQ-1 and
CQ-3 and may run beside CQ-4. **CQ-7 needs LLM-3** (the panel) and CQ-2; it can
land before CQ-4 if the dock is not yet wanted. Nothing here changes generated
output; every milestone's "green" is `cargo test --workspace` **and** a
parse-check of every `.gd` touched plus `shell/app.gd` (*MISTAKES.md* "Declare
the work green"), with probe scenes for the shell, which `cargo test` cannot see.

Annotation (Ruling BK) applies to every file: each new function, constant and
branch cites this scope or its ruling.

---

## 8 · Risks

1. **A pin runs a handler that assumes its menu opened.** Some `PopupMenu`s
   prepare state in `about_to_popup` (undo/redo availability, atlas cache cap
   enforcement, GPU device enumeration). Running the id from a chip skips that.
   *Mitigation:* the pinnable filter (§3.3) excludes the destructive ones; CQ-0's
   10-row same-effect comparison includes at least one row per remaining
   handler family.
2. **Command identity drifts.** An `action_id` is stable but menu rows are
   re-homed (Journey planner moved to the rail, then back to `Story`). *Mitigation:*
   pins key on id, not title; a missing id greys the chip with the stored title;
   the id table is already the keymap's identity, so a re-homing that breaks it
   would break rebinds first.
3. **Width.** The palette bar was introduced *because* prefixing the options bar
   broke the window's minimum width at 1 600 px. *Mitigation:* CQ-2's
   identical-min-width bar at 0 and 24 pins; overflow is computed from available
   width.
4. **The ring grows crowded and stops being learnable.** *Mitigation:* the
   compass is untouched; the dock is bounded at 5 and absent when empty; shared
   sub-rings stop at the geometric ceiling of 9; flicks never reach the dock.
5. **Two sources for "what can this do".** A pin list is user state, not a
   catalogue; but a hand-maintained default list would be the stale-document trap
   `command_index.gd`'s header names. *Mitigation:* the shipped default is empty;
   the catalogue is the live index.
6. **Phone vertical budget.** The MAP sheet already carries tool options; a chip
   row costs ~48–56 dp at the half detent. *Mitigation:* peek is untouched; the
   row appears from half detent up; measured at CQ-6 on three viewports.
7. **Settings changes are silent.** `DccSettings` has no signal, so a cluster or
   dock built before the user enabled the assistant would stay stale.
   *Mitigation:* one change notice emitted by the writers that matter; CQ-7's
   one-frame bar. **Built as `DccSettings.assistant_hub` (section 15), not an `app` signal**: `DccSettings` is
   static, so the notice lives on it, and every writer of an input of the chip's state announces it.
8. **Pins of the assistant leak intent.** A visible Assistant chip tells a
   shoulder-surfer an LLM is configured. Minor; `assistant_button = false` hides it.
9. **Stale prose.** `MAP_CONTEXT_SCOPE.md` §5.2 rule 6 and F5, `archive/GUI_GAP_REGISTER.md`'s
   keymap-editor proposal and `shortcuts_dialog.gd` describe customisation as
   "later". *Mitigation:* when CQ-4 lands, fix those sentences in the same change
   (*MISTAKES.md* "Change behaviour").

---

## 9 · Owner questions

**All eleven answered 2026-10-25: every recommended default approved (Ruling DH, `LARGE_ITEM_RULINGS.md`).** Q6's answer also asked that the Assistant chip's condition be recorded as a ruling, which Ruling DH does. The table below is kept as the questions were asked; the "Recommended default" column is now the decision.

Defaults were recommendations, labelled [judgement]; answered by number.

| # | Question | Recommended default | Why |
|---|---|---|---|
| **Q1** | One global pin list, or one per domain (WORLD / CIVIL / CARTO)? | **Global**, with per-domain visibility as CQ-8 | Your two examples (planner, vault) are used in every domain; per-domain doubles the editing surface before anyone has asked |
| **Q2** | Pins in the palette bar (always visible) rather than in the contextual options bar? | **Yes, the palette bar's right end** | The options bar is contextual and already the width hazard; a pin must be visible whatever is armed |
| **Q3** | On the ring: dock plus sharing a `▸` diagonal's sub-ring — but **no replacement** of a built-in slot — in v1? This lifts F5 for those two only | **Yes** | Keeps position-is-meaning for all eight slots; "under the cartwheel" is the dock, literally |
| **Q4** | Ship the bar empty, or seeded with Journey planner and Markdown vault? | **Empty** (plus the `＋` chip) | A seeded bar changes every existing user's screen; you asked for users to choose |
| **Q5** | Caps: 24 bar pins, 4 dock pins (+ the Assistant chip), 9 children per shared sub-ring? | **As stated** | 9 is the geometric ceiling in the code; 24 and 4 are labelled judgements |
| **Q6** | Does the Assistant chip appear automatically once the assistant is enabled and a provider is configured (with a user switch to hide it), and should that condition be recorded as a ruling? | **Yes to both** | It is your request; a switch to hide it costs one boolean |
| **Q7** | Per-device storage only (no sync between desktop and phone)? | **Yes** | The pinnable sets and densities differ; sync is a separate feature |
| **Q8** | Toggle commands (check and radio rows — layers, autosave, theme) in v1? | **No, CQ-8** | A chip would have to mirror state it cannot read without opening the menu; the safe v1 is actions only |
| **Q9** | Phone: chip row in the MAP sheet **and** a section in MORE, or MORE only? | **Both** | Two taps from the map, but the row costs height; the peek is untouched |
| **Q10** | May a tool (Measure, Region…) be pinned, as well as a menu command? | **No, not in v1** | The palette already holds the tools; a second Measure cell is a duplicate |
| **Q11** | Should "Remove from quick bar" be offered from any menu row's own context (right-click a menu item), as Blender does? | **Add and remove from the Customise window and the chip; the menu-item gesture only if Godot's `PopupMenu` can report a right-click** | CQ-3 checks feasibility before promising it. **Checked windowed 2026-10-26: it can, so CQ-3 offers it** (section 13) |

---

## 10 · Considered and declined

| Idea | Why not |
|---|---|
| Putting the pins inside the tool options bar | Contextual, rebuilt on every arm, and the project's recorded width hazard (§1) |
| A ninth ring slot | The compass is 45° sectors; nine breaks the sector rule and every learned flick |
| Replacing the diagonals by default | Breaks position-is-meaning in all domains at once (§4.4) |
| Free-positioning chips | Breaks the bounded-dock grammar and cannot be made accessible by keyboard |
| Storing pins in the world file | They are a preference of the person, not a fact about the world; a shared `.zip` would carry one user's bar to another |
| A hand-written catalogue of pinnable commands | The stale-document trap; the index is built from the app |
| Showing a dead Assistant chip before LLM-3 | A control that opens nothing is the defect this project's index exists to prevent |
| Auto-pinning "recently used" | Makes the bar move under the user's hand; position must be the user's own |


---

## 11 · CQ-0 measurements (2026-10-25, live, by `_cmdindex_probe.gd` section 7)

Re-measured against the tree rather than copied; these replace the **[grep]** counts above where they differ. Method: build a `CommandIndex` over the booted shell and classify each row.

- **`ID_*` constants:** 127 `const ID_... := n` lines in `menus.gd` (the scope's 128 came from a slightly different pattern). Ids are per-`PopupMenu`: **small ids (0-7, 10-13) repeat across eight data-built popups** (the icon families, the texture sets, six landmark-family type lists), and `731` (`Places without notes`) is one command listed in both World and Story. Rule built: an item numbered from 0 marks an index popup (unpinnable, "generated row"); an identical id and title is one command (the second row is an unpinnable alias); any remaining collision is disambiguated as `menu:<group>/<id>`, which fires 0 times on this tree.
- **Check/radio:** 45 mentions in `menus.gd` text, but **116 live rows** are checkable (ladders generate many); all refused, each with a reason.
- **`about_to_popup`:** 36 connections in `menus.gd` text. Live, **every popup carries two baseline connections** (Godot's `MenuButton::_popup_visibility_changed`, and `dcc_widgets.gd`'s `style_popup` lambda), so the scope's "has a handler, so unpinnable" rule would have made **0 rows pinnable** (measured). Refined: only handlers that evict or enumerate (`_refresh_atlas_cache_menu`, `_on_gpu_devices_about_to_popup`) refuse a row; a handler that only refreshes enabled state leaves it pinnable and sets `refreshes_on_open`, so a chip must not copy `available` (**64 of the 65** pinnable rows). A lambda handler cannot be read by name; `command_index.gd::_open_handlers` states that limitation.
- **Finding, not fixed here:** `_gather_menu_buttons` also collects the `MenuButton`s inside every embedded `ColorPicker`, so **264 of the index's 693 rows** have an empty group and are colour-preset rows. They pollute search; they are marked unpinnable with that reason. Excluding them from search is its own change.
- **Totals:** 693 rows; **65 pinnable**. Unpinnable: 110 parameters, 112 check/radio, 101 generated, 19 readouts, 18 unavailable (`_todo`), 3 `EXTRAS` rows (no registered handler yet: Zoom to fit, Point sample, Theme), 264 embedded picker rows, 1 alias. (A row takes the first reason that applies, so a picker row that is also a check row counts once, under the picker.)
- **The two named examples:** `Story > Journey planner` (`menu:726`) and `World > Markdown vault` (`menu:45`) are pinnable and, run through `CommandIndex.run_row()`, open `journey_planner_view` and `vault_window`. A pressed row emits the owning popup's own `id_pressed`, the signal a menu click emits, so the "same state as a click" bar holds by construction; no separate 10-row comparison was made.
- **Ring diagonals (read at the `ring_slots` symbols, not run):** leaves are CARTO NW `Label` and CIVIL SW `Route`. Every other diagonal carries `children`: CARTO NE `Icon`, SE `View`, SW `Style`; CIVIL NW `Settle`, NE `Territory`, SE `Way`; WORLD NW `Uplift`, NE `Carve`, SE `Freehand`, SW `Paint`. Sharing (Q3) therefore offers 10 of 12 diagonals across the three domains.
- **Q11:** a scratch probe in an embedded viewport showed a right-click does **not** emit `id_pressed` and leaves the popup open, but `PopupMenu.window_input` **does** receive the right-button event, and `get_focused_item()` names the hovered row after a motion event. Feasible in principle; the probe's first right-click read `focused=-1`, so CQ-3 must confirm item identification with a windowed check before promising the gesture. **Settled in section 13: it works with a real cursor; the `-1` was the synthetic motion.**
- **Mutation:** weakening the check/radio filter in `_why_not_pinnable` turns the probe red (`no check/radio row is pinnable got=78`); restored, green.

---

## 12 · CQ-1 and CQ-2 measurements (2026-10-26, live, by `_quickbar_store_probe.gd` and `_quickbar_probe.gd`)

Produced by the two probes named, windowed, from a scratch worktree with its own `config/name` and a wiped user dir; the commands are in each probe's header. Numbers are what those runs printed on this machine; none is quoted from elsewhere.

- **Store (CQ-1).** `[quick_bar]` is written only through `DccSettings.set_quick_bar_value()`; the allow-list is `QUICK_BAR_DEFAULTS` (five keys, four user-settable; `version` is the format's). 22 refused writes (unknown key, `version`, wrong type, malformed or repeated pin, 25th bar pin, 5th dock pin, 10th share pin, cardinal or malformed share key) leave the file byte-identical. Reads are lenient and writes strict: a hand-edited file is cut to 24 / 4 / 9, malformed entries are dropped and a missing title reads as `""`. A stored `version` that is newer or not an int reads as an empty section, is not rewritten by reading, and the first user edit replaces the section (the newer build's other keys go with it; stated in `set_quick_bar_value()`'s comment). 114 checks.
- **Prior-format fixture.** `cartalith-native/docs/evidence/quick-bar-2026-10-26/prior_cartalith_settings.cfg` was produced by the pre-CQ-1 setters at `5047cc99` (hand, theme, units, recent, autosave, cpu, lod, atlas, landmark layer, a shortcut override, a named layout, asset favourites and recent, a window size, three `[llm]` keys, one lighting default: 15 sections). After quick-bar writes the text before `[quick_bar]` is byte-identical to it.
- **Leak (CQ-1).** With pins stored, a project saved from a generated world (39 zip entries, 1 124 926 bytes), the raw zip and a 2048 PNG export contain none of `quick_bar`, `QBLEAK`, the ghost pin's key or its title. The detector's positive control (the same zip with a `quick_bar` entry appended) is hit once. The scope's "leak mutation" would be a change to the Rust save path; none was made, so the control is the stand-in.
- **Width (CQ-2).** The shell's minimum width is the root `VBoxContainer`'s combined minimum (`_app` itself, a plain Control, reads 0). Identical with 0 and 24 pins at 1280 / 1600 / 1920 on seeds 1011, 2022 and 3033 (WORLD) and in CIVIL and CARTO on the first; run values 1067-1116 desktop, 975-1032 tablet, content-dependent as `MISTAKES.md` says. The cluster's own minimum is the `＋` chip's width whatever the pin count. Shown + overflow = 24 in every one of those cells; for example WORLD 10 + 14 at 1280, 12 + 12 at 1600, 17 + 7 at 1920.
- **Size (CQ-2).** Desktop: chip height equals the palette cell's, 39 as laid, floor 30. Tablet: 55 as laid, floor 44; every shown chip and the `＋` chip measured 44 x 44 or larger (`⋯` is not size-asserted by the probe).
- **Cost.** One `CommandIndex` build per refresh: median 7.7 ms (min 7.6, max 8.3) desktop, 7.8 (7.7 to 9.9) tablet, seven runs, 693 and 698 rows. A refresh runs on a workspace change, a world load and a generation finish; a press builds its own fresh index.
- **Divergences from sections 3.1-3.3, each deliberate.** (1) A chip is live exactly when the index calls its row pinnable *now*: a row of a menu that refreshes state on open and was built disabled stays disabled with its reason, where section 3.3 kept it enabled (a chip cannot run a disabled row, and `run_row()` refuses it). A refreshing row built *enabled* stays live and the handler answers. (2) Chips are text only: menu rows have no icons to reuse. (3) Until CQ-3, `＋` opens a plain menu of the pinnable commands grouped as `CommandIndex` groups them, and a chip's right-click menu offers Remove / Move left / Move right; `Customise…` is CQ-3's.
- **Not measured here.** Phone (CQ-6) and any on-glass pass; the Assistant chip (CQ-7). `menus.gd` now has an `Assistant panel` row (id 901, LLM-3), so CQ-7's gate on the panel is open; that is for its own milestone to re-verify.

---

## 13 · CQ-3 measurements (2026-10-26, live, by `_quickbar_window_probe.gd`)

Produced by the probe named, windowed, from a scratch worktree with its own `config/name` and a wiped user dir (command in the probe's header); the numbers are what that run printed on this machine. Real mouse clicks and real key events throughout, except where a line says otherwise.

- **The window.** `Preferences ▸ Quick bar…` (`ID_PREF_QUICK_BAR` 902) opens `QuickBarWindow` (`shell/quick_bar_window.gd`): the searchable `CommandIndex` catalogue on the left, the ordered pins on the right with Up, Down, Remove, a `n / 24` count and a confirmed "Reset to empty". **One window instance**; the Preferences row, a real click on `＋`, the `⋯` menu's `Customise…` and a pin's right-click `Customise…` all call `DccApp.open_quick_bar_window()` and open it. The interim grouped menu CQ-2 hung off `＋` is removed (the window lists the same rows). `＋` is now always live, including at 24 pins, because the window is where a pin is removed and where the refusal sentence is shown.
- **Index title.** `CommandIndex` strips a title's ellipsis, so the row is titled `Quick bar` and the probe finds it by that title (not by `search()` rank) in group `Preferences` on desktop and `☰` on a tablet, where the menu bar folds into one button. On a tablet the catalogue's `Group ›` prefix therefore reads `☰ ›` for every row; the index does not record the real menu name there. Left as it is.
- **Catalogue.** Default view: 67 pinnable commands (CQ-0 measured 65, LLM-3 added the Assistant panel row, this milestone adds its own), none with an empty group. The 264 colour-picker preset rows are left out and the footer says so; with "Show commands that cannot be pinned" on, every unpinnable row listed is disabled and carries its `why_not` in its own text (a tooltip alone is invisible to a keyboard and a touch screen), and no pinnable row is disabled. The inline reason is cut at 90 characters and then by the list's width; the whole reason is the tooltip. A real click on a disabled row selects nothing and leaves Add disabled.
- **Bars, desktop 1600x1000 and tablet 1280x800 `--force-touch`: 108 checks PASS each; phone 393x852: 3 PASS** (no `Quick bar` row, no cluster). Add three by real clicks (row, then Add), reorder by the real Down and Up buttons, remove by the real Remove button: stored order `[vault, planner]` literal, equal to the chips' order, equal after a reload of the settings file from disk. A 25th pin is refused with `The quick bar holds at most 24 pins; remove one first.` and stores nothing; a pinned command is refused with `Already pinned.`; an unpinnable row with `Cannot be pinned: <its why_not>`. Reset opens a confirmation naming the count, Cancel keeps both pins, OK writes `bar = []` (the key exists, value `[]`), which survives a reload. A pin whose command is gone is listed as `<stored title>  --  not in this build`, kept, and removable by hand. Keyboard only, as real key events: Tab visits search, the toggle, the catalogue; Down then Enter adds; Alt+Up and Alt+Down reorder; Delete removes and selects the neighbour, so repeating Delete empties the bar and still writes it.
- **Not done as scoped, each deliberate.** Only the Bar tab (section 3.5's note). No drag. The "5th dock pin is refused" bar is CQ-1's store bar (already green) until the dock tab exists in CQ-4. The 25th-pin bar and the others read the live store through `DccSettings`, whose caps and sentences are CQ-1's: the window adds no cap logic of its own.
- **Q11, answered windowed: the right-click on a menu row can be offered, and CQ-3 offers it** (`shell/quick_bar_menu_pin.gd`). With the real cursor over the World menu's `Markdown vault` row, a right-click reaches `PopupMenu.window_input`, `get_focused_item()` names that row (index 4 in that run), **no `id_pressed` is emitted** (nothing runs) and the menu stays open. The gesture pops a one-row menu at the cursor, `Pin to quick bar` or, once pinned, `Remove from quick bar`; choosing it pins and the chip appears. A check row (`Autosave`) offers nothing. **Corrects CQ-0's note (section 11):** the earlier `focused=-1` was not a Godot limit but the probe's synthetic motion: an `Input.parse_input_event` motion never updates a popup's hover (it read -1 down the whole popup), while an OS-level motion (`DisplayServer.warp_mouse`) does, so the probe moves the real cursor and a user's mouse behaves as the probe's.
- **Mutation: 22 of 22 mutants die** (15 in the window, 3 in the chip's wiring, 3 in the gesture, 1 in the phone gate of the menu row): the picker-row filter, the unpinnable filter, the unpinnable refusal, Up and Down swapped, Delete rebound, Alt+Up reversed, reset without confirmation, reset that writes nothing, a change that is not announced, Remove and Add always enabled, a stale search kept across opens, no neighbour selected after a removal, a ghost shown as live, `＋` doing nothing, either `Customise…` row ignored, the right-button test, the pinnable test of the gesture, the gesture never offering Remove, and the row present on the phone. Python harness, exact replace, occurs-once assertion, restore in a `finally` and a hash check; zero residue.
- **Also run, green on this tree:** `_cmdindex_probe`, `_quickbar_store_probe` (114 checks), `_quickbar_probe` (200 desktop and tablet, 6 phone; its section 1 now clicks `＋` into the window, and its two menu-row-count checks now expect the `Customise…` rows), `_toolstrip_probe` (fails=0), `_gsw_probe` (339 checks, 0 engine panics). Zero `SCRIPT ERROR` in every run (the `Couldn't open directory ... Worlds` line on a wiped user dir is an engine `ERROR`, not a script error, and is the welcome screen listing a folder a first launch has not made).
- **Found, not fixed.** One pin chosen by title in the probe's fill, `exports  /Exports`, was pinnable in the index the probe built and shown `unavailable: A readout shows a value` by the index the window built a moment later (screenshot `cq3_desktop_03_full_refusal.png`). A row whose readout marker or title changes between index builds is not a stable pin; CQ-0's rule keys on the id, so the chip still resolves, but the row's pinnable state flips. Worth a look before CQ-6.

---

## 14 · CQ-4 measurements (2026-10-26, live, by `_quickbar_ring_probe.gd` and `_quickbar_ringid_probe.gd`)

Produced windowed from a scratch worktree with its own `config/name` and a wiped user dir (commands in each probe's header). Numbers are what those runs printed on this machine. Real mouse events through `Input.parse_input_event` throughout, except where a line says the broker's own Q path opened the ring (a sticky ring, visible at once). Evidence: `cartalith-native/docs/evidence/quick-bar-2026-10-26/RESULTS_CQ4.txt` and `cq4_*.png`.

- **What was built.** `shell/quick_bar_ring.gd` (`QuickBarRing`) resolves the stored `dock` and `share` lists into ring rows against a fresh `CommandIndex`; `radial_ring.gd` draws and hit-tests the dock and the pinned sub-ring children; `context_broker.gd` passes the dock to `arm()` and appends pins in `ring_collect()`; `dcc_settings.gd` gains `quick_bar_share_add/remove/move/clear/pins/allowance`; `quick_bar_window.gd` gains the Ring dock and Ring slots tabs (a `TabBar` over one catalogue). No Rust changed.
- **Pixel identity (the empty case).** `_quickbar_ringid_probe.gd` captured the ring in 5 states in each of the three domains (open, a slot hovered, the Uplift-or-equivalent sub-ring open, 10 px from the bottom edge, 10 px from the top edge) on the pristine tree (`9a83061c`, a second worktree) twice, and on the changed tree. **Desktop 1600x1000 and tablet 1280x800 `--force-touch`: 16 of 16 states, 0 differing pixels** over the whole window. Controls: the same state captured twice differs by 0 px; hovering W instead of E moves 14 608 px (desktop) and 32 803 px (tablet), so the comparison can see the ring. **The first attempt was a whole-window hash and was wrong**: it differed in every state even between two runs of one tree, because the status bar prints the generation time and the left dock prints pipeline timings (all differing pixels were in those rows, by bounding box). The fix removes the cause: the probe makes every `Label` and `RichTextLabel` transparent (layout untouched) before each capture. Mutation: three identity mutants (a built-in sub-ring child treated as pinned, the clamp reserving dock room with no dock, a stray draw call in an empty dock) each turn it red. **Phone 393x852 `--force-touch`: 16 of 16 as well, after one correction:** with the window's `size_changed` connected in `setup()` the phone's CARTO states differed by 26 014 px (the phone never opens that window); connecting it in `open()` instead removed the difference (the pristine tree run against its own captures, and with every other change copied in, stayed identical; why a signal connection moved pixels was not traced). The ring is not reachable on a phone (it has the thumb fan), so the phone capture drives the broker directly.
- **Caps, read and written.** Dock: the store refuses a 5th (window real clicks: `The ring dock holds at most 4 pins; remove one first.`, nothing stored). Shared sub-rings: on all **10** shareable diagonals (World NW 6 built in + 3, NE 6 + 3, SE 8 + 1, SW 3 + 6; Civilization NW 5 + 4, NE 2 + 7, SE 4 + 5; Cartography NE 4 + 5, SE 8 + 1, SW 7 + 2) the ring places exactly 9 children, the built-ins first, in order and untouched, and a 10th pin is refused with a sentence naming the allowance. A hand-written 9-pin list for World SE (8 built in) is cut to 1 on read. The compass is still exactly the 8 slots with Inspect / Measure / Undo / Region in every domain with shares stored. Window: World SE refuses a 2nd pin (`at most 1 more fit`), Cartography SW takes 2 and refuses the 3rd.
- **Spacing at 9.** For each of the 10 diagonals at 9 children the closest pair of drawn slot centres is 57.5 px apart against a 56.0 px slot (desktop) and 87.9 px against 85.7 (tablet), read from the ring's own `sub_slot_centres`. Positive control: a ring built with 10 children packs its closest pair to 51.9 px (desktop) and 79.4 px (tablet), under the bar.
- **Flick.** Press, one large move and release delivered with no frame between them (0 ms measured, bar 150): the ring is never drawn, no chip is hovered, the vault does not open, and the gesture is read as the compass flick it is (chip 1 lies in the SW sector, so SW's sub-ring opens exactly as it does with no dock). Positive control: a slow drag (0.30 s dwell, then six steps) hovers chip 1, the caption reads `Dock · Markdown vault`, and releasing opens the vault window. Mutation: removing the ring-is-drawn condition from the dock hit test makes the flick open the dock command and turns the probe red.
- **Geometry.** Desktop chips 56 x 40 px, the first 157 px below the centre (disc 134 px); tablet 86 x 61 px as laid (disc 205 px, first chip 228 px below), so every tablet chip measures at least 44 x 44. Dock chips never overlap. Opened 12 px from each of the four edges and two corners, all four chips and the disc stay inside the window (desktop). At the bottom edge the docked ring sits 39 px higher than the dock-less one (positive control); at the top edge it does not move. The context card opened beside a docked ring overlaps no chip and no slot (desktop RMB hold; tablet `ring_touch_open`).
- **Unavailable pins.** A docked pin whose command is gone is drawn at 35 % opacity, the caption reads `Dock · <title>  — Not in this build`, and a click on it runs nothing, closes the ring and keeps the pin. A shared child likewise (`Paint ▸ Gone command  (pinned)  — Not in this build`). A shared child that is live runs through a real click (the vault opens).
- **Customise window.** Four real add clicks fill the dock in order, a 5th is refused, Up/Down/Remove by real clicks reorder and remove, and the list survives a reload from disk; the Ring slots tab lists all 12 diagonals, disables the two single-tool ones (Cartography Label, Civilization Route) with `a single tool with no sub-ring: cannot share`, and shows each diagonal's built-in items read-only from the live ring.
- **Totals.** `_quickbar_ring_probe.gd`: desktop 164 checks PASS, tablet (`--force-touch`) 165 PASS, phone 4 PASS (no row, no dock). Mutation: **15 of 15 mutants die** (dock hit test without the drawn condition, dock cap 5, share cap 10, no cut on read, no clamp room, pins before built-ins, share writes not stored, an unavailable pin made live, no push-past funnel, dock read as empty, a single tool accepting a pin, tabs not switching the list, and the three identity mutants above). Python harness, exact replace, occurs-once assertion, restore in a `finally`, sha256 check after each. Also run, green: `_quickbar_probe` 200 / 200 / 6, `_quickbar_window_probe` 108 / 108 / 3, `_quickbar_store_probe` 114, `_ctxring_probe` 132 of 132, `_toolstrip_probe` fails=0, `_gsw_probe` 339 checks 0 panics, `_cmdindex_probe` PASS, `_alignment_probe` 81 / 72 / 60. Zero `SCRIPT ERROR` from the changed code; `_alignment_probe` on the phone prints two from its own line `sb.get_draw_rect(...)` (a `StyleBoxFlat` has no such method), which this change does not touch.
- **Found, fixed: the Customise window's Add button and footer were unreachable with the full catalogue open (a CQ-3 defect).** Measured on `open()` with no search text: the dialog's content stayed 3 086 px tall inside a 580 px window (Add at y = 3 012), because its autowrap labels are measured at 1 px wide before the first layout and `AcceptDialog` keeps that height. CQ-3's probe never saw it: it searched first, which leaves a short list, and clicked list rows by their own rectangles. `quick_bar_window.gd::_fit_content()` now sets the content to the window's height after the first frame and on every resize (measured: Add at y = 486 in a 660 px window; the window is 820 x 660, was 820 x 580). The new probe asserts the Add button and the footer lie inside the window on both new tabs, with the full catalogue showing.
- **Found, not fixed.** (1) A real mouse click on a part of the ring that hangs over a dock panel reaches the panel, not the map overlay that owns the ring (**fixed 2026-11-17**: `app.gd::_input` gives the press to `context_broker.gd::ring_click_over_part` when `radial_ring.gd::hits_part` says it is on a sticky ring's disc, sub-ring or dock chip; `_ringoverhang_probe.gd`); on a tablet the narrow map strip makes this easy (the probe opens its shared-child clicks right of centre for that reason). (2) `_ctxpicks_probe` reads RED 127 of 140 (its RV river leg) on the pristine tree as on this one: not caused by this change. (3) `_quickbar_window_probe`'s real-cursor right-click row depends on where the real cursor is: on the pristine tree it passed 108 on desktop and failed 7 on tablet in one run; on this tree it passed 108 on both, twice.
- **Divergences from sections 4.1 to 4.5, each deliberate.** The chip is 56 x 40, not a 40 px square (a title does not fit a square; four chips and gaps, 242 px, stay inside the disc's 268 px). The dock sits under the caption pill, which CM-3 centres 6 px below the disc, not against the disc. The dock is hidden while a sub-ring is open, and a sub-ring is clamped without the dock's extra room. Over the dock row the compass is neutral, and inside the triangle from the ring centre to the row the push-past gate is suppressed, otherwise a straight drag to an outer chip opens SW's or SE's sub-ring on the way; a drag from the centre to any chip therefore works, and a release in that triangle behaves as before. The Ring slots tab needs a loaded world (a diagonal's built-in count is read from the live `ring_slots()`; before one, the tab says so instead of guessing). The cap is 4 (the Assistant chip's fifth place is CQ-7's). Not built here: the pen barrel case and a real touch hold-slide-lift on a tablet (CQ-5; the probe drives the mouse path and `ring_touch_open`), the phone (it has no cartwheel), the Assistant chip.

---

## 15 · CQ-7 measurements (2026-10-26, live, by `_quickbar_assistant_probe.gd`)

Produced windowed from a scratch worktree with its own `config/name` and a wiped user dir (commands in the probe's header); the numbers are what those runs printed on this machine. No assistant call is ever made: the configured endpoint is a port nobody listens on, and the chip only reads settings and asks the local gate. Evidence: `cartalith-native/docs/evidence/quick-bar-2026-10-26/RESULTS_CQ7.txt` and `cq7_*.png`.

- **What was built.** `shell/assistant_chip.gd` (`AssistantChip`): `decide()` is the whole rule as a pure function of seven booleans (assistant bindings present, panel present, enabled, provider, model, switch, gate allows); `state_for_app()` reads `DccSettings` and asks `bridge.llm_authorize()` only once every other conjunct holds; the gate's `reason` is carried through verbatim. `quick_bar.gd` draws it as the cluster's first chip; `quick_bar_ring.gd::assistant_item()` makes it the dock's first chip; `DccSettings.assistant_hub` announces a change from `set_llm_value`, `llm_add_consent`, `llm_withdraw_consent`, `set_quick_bar_value("assistant_button")` and, from the settings window, a key saved or forgotten; the Customise window gains a "Show the Assistant chip" checkbox with a note saying what the chip is doing and why; a right-click on the chip offers `Hide the Assistant chip`. No Rust changed.
- **It is not a pin.** In no pin list, not counted by `pin_count()`, and not against the caps: with nothing docked the dock is the chip alone (1 item, `dock_count` 1, store still `[]`); with four dock pins it is **five chips** and a 5th pin is still refused with the store's sentence.
- **The decision, 2^7 = 128 rows.** `decide()` against a hand-written table of 10 named literal rows (all true -> live, gate refuses -> greyed, and each of the six conjuncts flipped alone -> hidden) plus an independent statement of the rule swept over all 128 combinations: 0 mismatches, exactly 1 live, 1 greyed and 126 hidden. The scope's "2^6 = 64 rows" did not include the build having the bindings; with that conjunct the table is 2^7.
- **Live settings, real store and real gate** (desktop): enabled alone -> hidden; provider without model -> hidden; model set -> greyed, tooltip and `reason` equal to the real gate's string word for word (first obstacle the local-providers switch, then after that is on, "Consent needed for ..."); consent given -> live; consent withdrawn -> greyed within a frame; switch off -> hidden although the gate allows; assistant disabled -> hidden. The state follows each write **inside the same call**, and the chip is drawn **one `process_frame` later** (the bar was one).
- **Clicks.** A real click on the live chip opens the assistant panel; a real click on the greyed chip opens nothing, and `AssistantChip.open_panel()` refuses a non-live state itself; the real right-click menu (`Hide the Assistant chip`, `Customise…`) stores the switch off and the chip is gone within a frame (the row is chosen through its `id_pressed` signal, not a pointer); the Customise window's checkbox, clicked for real, stores it on and off and its note follows while the window is open; the switch survives a reload of the settings file from disk.
- **Width.** The shell's minimum width is identical hidden, live and greyed (1 039 / 1 039 / 1 039 desktop, 942 / 942 / 942 tablet) and the cluster's own minimum is exactly the `＋` chip's (30 and 44), as it was before the chip existed. In a 90 px bar the live chip does not fit and moves into the `⋯` menu's **first row** (enabled when live, disabled with the gate's reason in its tooltip when greyed), pin counts unchanged.
- **Size.** Desktop chip height 30 = the palette cell's; tablet 92 x 44 as laid; tablet dock chip 86 x 61 as drawn (every one at least 44 x 44).
- **The cartwheel.** The chip is the dock's first chip; a slow right-button drag onto it hovers it (caption `Dock · Assistant`) and releasing opens the panel; a no-wait flick selects nothing and opens nothing; greyed, the caption ends with the gate's own reason and a release runs nothing; hidden, the dock is gone (no rects, `dock_items` is `[]`). With four pins plus the chip all five chips stay inside the window at the four edges and two corners (desktop). **The five-chip row is wider than the disc**: 304 px against 268 on desktop, 465 against 410 on tablet. It still fits on screen (the clamp reads the row's width); on a tablet the row overhangs the narrow map strip, the same overhang CQ-4 recorded for the ring (a real click on a part over a dock panel reaches the panel). Left as built: a narrower chip would change CQ-4's verified geometry.
- **Zero sockets.** 0 non-listening TCP connections (IPv4 and IPv6 tables) and no new UDP socket before and after a session that shows, greys, hides and toggles the chip, opens the panel from it, opens the Customise window and opens the ring; the detector's positive control (a listening socket) is seen.
- **The key.** With a secret in the key environment variable, no label, button text or tooltip in the whole tree holds it (greyed chip, window open), the settings file holds no copy, and the `[quick_bar]` section holds no provider setting.
- **Pixel identity, assistant OFF (the default).** `_quickbar_ringid_probe.gd` against two captures of the pristine tree `408047a5`: **16 of 16 states, 0 differing pixels at desktop 1600x1000, tablet 1280x800 and phone 393x852**; determinism control 0 px, sensitivity control 14 608 px (desktop), 32 803 (tablet), 14 605 (phone). **A defect found and fixed on the way: with the new checkbox and its note created in `QuickBarWindow.setup()` the phone's Cartography states differed by 26 014 px, the same number CQ-4 recorded for a signal connected in `setup()`**, on a phone that never opens that window. They are now created on the first `open()`; the difference is gone. Why children of a never-shown dialog move pixels elsewhere is still not traced (a second case of CQ-4's note). Mutation: a hidden chip that is still drawn turns the probe red (DIFFERS 3 of 16).
- **Mutation: 21 of 21 mutants die** (each of the six conjuncts of `decide()` dropped, the gate ignored, `provider_configured` with `and` for `or` and with the model not required, the state ignoring the switch, the reason replaced by a constant, a setting write and a consent add not announced, the dock dropping the chip, the dock chip never disabled, the cluster chip never disabled, the chip not first, the hide row writing nothing, the window checkbox writing nothing, `open_panel` ignoring the state, the chip widening the bar). **Two first survived and the probe was strengthened**: the chip-not-first mutant (the first-child check ran with no pins, so it could not see it; it now runs beside six pins) and the chip-widens-the-bar mutant (the width check compared the chip's states with each other, which a constant widening passes; it now asserts the cluster's minimum is exactly the `＋` chip's). Python harness, exact replace, occurs-once assertion, restore in a `finally`, sha256 check after each.
- **Found while building, fixed.** The `⋯` menu set each pin row's state by its pin **id** used as an item **index**; that held only while pin ids and positions were the same, and the Assistant row at position 0 broke it (a pin row took the previous row's tooltip). It now uses the item's index. A probe helper that waited for the ring to become `active` before reading its dock let the still-hold timer fire, after which the map stopped forwarding the drag; it now reads the new ring's rects at the press.
- **Also run, green on this tree:** `_quickbar_ring_probe` 164 / 165 / 4 (desktop, tablet, phone), `_quickbar_probe` 200 / 200 / 6, `_quickbar_window_probe` 108 / 108 / 3, `_quickbar_store_probe` 114, `_llmset_probe` and `_llmpanel_probe` PASS (0 failed), `_alignment_probe` 81 / 72, `_gsw_probe` 339 checks 0 panics, `_ctxring_probe` 132 of 132, `_toolstrip_probe` fails=0. `_quickbar_assistant_probe`: **107 checks PASS desktop, 108 tablet (`--force-touch`), 24 phone**, zero `SCRIPT ERROR`. `--check-only` clean on every `.gd` touched. Not run: `cargo test` (no Rust changed).
- **Divergences from section 5, each deliberate.** (1) The decision has seven conjuncts, not six (the build's bindings). (2) The notice is `DccSettings.assistant_hub`, not an `app` signal (risk 7). (3) The switch also lives on the chip's right-click menu, beside the Customise checkbox, because a chip that can only be hidden from another window is a trap. (4) Phone: the cluster does not exist there (CQ-6 owns the phone's MAP-sheet row and MORE ▸ Quick), so on a phone the chip was not drawn anywhere at CQ-7; the decision itself answered there (the probe checks it follows the switch and the master switch). **CQ-6 then drew it on the phone, as the first chip of the MAP-sheet row and the first row of MORE ▸ Quick (section 16).**
- **CQ-5 and CQ-6 left as next.** CQ-5 is S-M and its remaining bars need a touch device (hold, slide down into a dock chip, lift on glass, the pen barrel case), which a mouse-driven probe cannot stand in for; the 44 dp floors it names are already measured (CQ-2, CQ-4 and above). CQ-6 is a new surface. Neither is a small coherent follow-on to this milestone. **CQ-6 was built afterwards: section 16.** **CQ-5 was built afterwards: section 18 (the windowed half; the on-glass half is the owner's).**


---

## 16 · CQ-6 measurements (2026-10-26, live, by `_quickbar_phone_probe.gd` and `_quickbar_phoneid_probe.gd`)

Produced windowed from a scratch worktree with its own `config/name` and a wiped user dir (commands in each probe's header); the numbers are what those runs printed on this machine. Evidence: `cartalith-native/docs/evidence/quick-bar-2026-10-26/RESULTS_CQ6.txt` and `cq6_*.png`. **Clicks are real mouse events through `Input.parse_input_event`, not touch events**: a finger's contact patch, a drag that scrolls the chip row, the on-screen keyboard, TalkBack and the OS gesture insets cannot be made here (the OnePlus 6T is not connected). The device-only bars are listed at the end.

- **What was built.** `shell/quick_bar_phone.gd` (`QuickBarPhone`: the controller and the shared `entries()` / `press()`), `quick_bar_phone_row.gd` (`QuickBarPhoneRow`, the chip row), `quick_bar_phone_list.gd` (`QuickBarPhoneList`, the `All…` sheet). `dcc_shell.gd` mounts the row between the MAP sheet's header and its scroller (`set_phone_quick_row`, `_phone_quick_wanted`, `refresh_phone_quick`), counts it in the half detent's content height, and draws a star beside a pinnable command in the phone's `.` search; `phone_menu.gd::_fill_quick` draws MORE's `Quick` section first; `menus.gd` no longer hides `Preferences ▸ Quick bar…` from the phone; `quick_bar_window.gd` gains its phone layout; `app.gd` owns the controller. No Rust changed (no `cargo test`; the engine `.dll` was rebuilt from this tree only so the probes load a current one).
- **Viewports.** `--resolution 1080x2340 --force-touch` does NOT classify as a phone on this machine: `_is_tablet_sized` divides the short side by the monitor's dpi/160, so a 1080 px window reads as a tablet, and the probe aborted with its own "this probe is for the phone form" (exit 2, measured). The phone runs are 393x852 (`phone_scale` 1.000), 412x915 (1.000, 412 dp wide) and 480x1031 (1.165; the window manager cut 1040 to 1031) in portrait and 852x393 in landscape. **So two distinct scales were measured, 1.000 and 1.165; the handset's 2.6 was not.**
- **Pixel identity, an EMPTY bar and the assistant off** (`_quickbar_phoneid_probe.gd`; method as CQ-4 and CQ-7: two captures of the pristine tree `31a5f6e9` by the SAME probe file as the baseline, text made transparent, differing pixels between the two baselines masked and counted). **393x852 and 412x915: 6 of 6 screens, 0 differing pixels** (the MAP sheet at peek, half and full, GENERATE at half and full, MORE's root); the cartwheel states of `_quickbar_ringid_probe.gd` on the phone **16 of 16, 0 px**. Controls: the same state twice differs by 0 px; peek against half moves 37 485 px (393) and 38 776 px (412), so the comparison can see the sheet. `MORE ▸ Preferences` is captured and reported but not counted: it differs by 32 px (393) and 40 px (412) on purpose, the new `Quick bar…` row. **The first compare run differed in `gen_half`, `gen_full` and `more_root` by 15 296 px, all in one 248 x 98 box**: a coach-mark toast mid-slide (its position is a function of the capture instant; the two baselines themselves differed there by 7 032 px). The cause was removed, not masked: the probe hides the shell's toasts (`z_index` 50) before each capture, and the baselines were re-captured. **Not disclosed by the identity bar:** with a non-empty bar or the assistant on, those screens change by design; and the phone search overlay in its `.` scope gains a star on each pinnable command whatever the bar holds (the one deliberate change to a screen with nothing pinned; it is not in the captured set).
- **Mutation on identity: 2 of 2 die.** A row mounted with nothing to show: `map_half` differs by 47 400 px. A `Quick` band drawn with nothing to show: `more_root` differs by 6 741 px.
- **The MAP-sheet row and the detent budget** (393x852; the other two portrait sizes print the same shape). Hidden at peek, on GENERATE, and with the sheet closed to peek again; shown from half up on the MAP tab. Peek 66.0 dp = 66.0 dp with no pin (exact); half 92.0 px with an empty bar, **154.0 px with the row** (the row is 62 px: a 48 dp chip, 6 above, 8 below), inside the 0.46 budget (cap 340.0 px); full 644.0 px, unchanged. At 480x1031 (scale 1.165) peek 77 px = 66.1 dp, half 108 to 180 px, cap 418. Removing the last pin while the sheet stays at half re-snaps it to 92.0 px at once. Landscape: the sheet is the docked drawer (345 px, no detents) and the row shows on the MAP tab.
- **Size.** Every chip is **48.0 x 48.0 dp at its smallest** (48.1 at scale 1.165), and a walk of every tappable in the row finds none under 44 dp on either axis; with the Assistant chip the same. The `All…` rows are 52 dp, the MORE rows 52 dp, the star 48 x 52 dp. Positive control: a 20 dp button added to the Customise page is flagged by the same walk.
- **No horizontal growth.** The row is a `ScrollContainer` with `horizontal_scroll_mode = SHOW_NEVER` (no scrollbar, so no added height) and its own minimum width is 0. The widest visible minimum in the whole phone tree is **350 px (393), 414 px (480): the same with 2 pins and with 24**, below the screen, and a walk that reads real minimums (> 100 px) confirms it is not vacuous. (`_app.get_combined_minimum_size()` reads 0 on the phone as on desktop; the first draft of the bar asserted on it and could not fail, which is why the walk replaced it. The walk does not descend into a scroller that scrolls sideways.)
- **24 pins.** The store takes 24 and refuses a 25th; the row holds 25 chips and scrolls (content 2 417 px against 393 visible); scrolled to the end `All…` lies fully inside the row; a real click on it opens the list sheet, which lists all 24 pins and `Customise…` (25 rows, 52 dp each) and fills the screen's width. Half stays 154.0 px.
- **A press runs the menu row's own handler.** Real clicks on the chips open the vault window (`menu:45`) and the planner view (`menu:726`); a real tap on a MORE row closes MORE and then runs it. A pin whose command is gone (`menu:99999`) is drawn dim with the reason `Not in this build. The pin is kept; remove it in Customise.`, a tap toasts it (0 to 1 toasts), the pin stays stored. Cycling MAP, GENERATE, MORE and back loses nothing.
- **A first pin by hand, on the phone.** `MORE ▸ Preferences ▸ Quick bar…` (a real tap on the row; the row is scrolled into view first) opens the Customise window full width (393 of 393 px) with no ring tabs and a `Commands` / `Pinned` strip. Three real adds store `[vault, planner, New world]` literally; Down on the first stores `[planner, vault, New world]`; Remove on the third stores `[planner, vault]`; the order survives a reload from disk. A catalogue row and a pinned row are hit-tested over **50.0 dp** (sampled with `ItemList.get_item_at_position` at the row's centre line, not read from a constant), every button, field and check box on both pages is at least 44 dp on both axes, no control has a minimum wider than the window, and the Close button ends above the 20 dp gesture inset every phone window uses. **Found by the landscape run and fixed: at 373 dp tall the stacked layout put Add and the pinned list below the window's edge, so the column is wrapped in a vertical `ScrollContainer`** (horizontal stays disabled; its minimum width is walked). The store's caps and refusals are CQ-1's; this probe reads them through the phone (a 25th pin is refused, a ghost is kept).
- **MORE ▸ Quick.** The `QUICK` band is the first thing in MORE's root (index 0); one row per pin in pin order; `Customise…` last (a real tap closes MORE and opens the window); an empty bar draws no band and no row (checked again after the last pin is removed).
- **The Assistant chip on the phone.** Hidden with the assistant off; set enabled, provider and model, and the row's entries follow **inside the same call**, the chip is drawn first **one process frame later**; with the real gate refusing (`This address is on this computer or your network, and "Local providers…`) it is dim and its reason is the gate's own sentence, a tap toasts it and opens nothing; MORE shows the row dim with the reason on its second line; after consent the gate allows, the chip is live, and **a real click opens the assistant panel**; it is not a pin (the store still holds 2); the switch off hides it within a frame although the gate allows. No socket test was re-run: the phone adds no code that reads or contacts anything (it calls CQ-7's `AssistantChip.state_for_app` and `open_panel`), and CQ-7's zero-socket bar stands for them.
- **The star.** `. vault` in the phone's search shows a star on the pinnable `Markdown vault` row at the row's right edge (373 of 393 px); a tap unpins that already-pinned command (2 stored to 1), a second tap pins it again and restores the store exactly.
- **A second launch.** With 2 pins stored and the app rebuilt in the same process, the row is mounted a few frames after launch from the stored pins alone, inside the MAP sheet's column, in the stored order, and shows at half. (The first design mounted nothing if the sheet did not exist yet; `_build_phone_tool_sheet` now takes a row handed over earlier.)
- **Totals.** `_quickbar_phone_probe.gd`: **123 checks PASS at 393x852, 412x915 and 480x1031, 115 in landscape 852x393**, zero `SCRIPT ERROR`. Mutation: **22 of 22 mutants die** (row shown at peek, row on every tab, chip 30 dp, row mounted when empty, an unavailable pin drawn live, MORE section missing, MORE band drawn when empty, Customise floor 20 dp, list separation 4, an unpin that writes nothing, the Assistant chip always shown, the last pin not unmounting the row, `All…` inert, ring tabs kept on the phone, the Preferences row re-gated off the phone, the hub not followed, cap 25, half ignoring the row's height, a remove that is not saved, a pin that stores no title, and the two identity mutants above). **Two survived the first time and the probe was strengthened:** the unmount mutant (the row was freed anyway, so only a missed re-snap showed it; the probe now removes the last pins with the sheet at half and asserts the sheet shrinks at once) and a ring-tabs mutant that was badly aimed (it set the tabs visible and the next line hid them again; re-aimed at the hiding line). Python harness, exact replace, occurs-once assertion, byte-exact restore in a `finally` with a sha256 check after each; zero residue. **A first harness restored a CRLF file as LF and tripped its own hash check (`dcc_settings.gd`); the file was put back with `git checkout --` and the harness now restores bytes.**
- **Also run, green on this tree** (sequential, windowed except `_cmdindex_probe`): `_quickbar_probe` 200 / 200 / 6 (desktop, tablet, phone), `_quickbar_store_probe` 114, `_quickbar_window_probe` 108 / 108 / 3 (its phone leg now expects the row), `_quickbar_ring_probe` 164 / 165 / 5 (its phone leg now opens the window and asserts no ring tab), `_quickbar_assistant_probe` 107 / 108 / 24, `_alignment_probe` 81 / 72 / 60 (the phone leg prints its two known `get_draw_rect` `SCRIPT ERROR` lines, which this change does not touch), `_gsw_probe` 339 checks 0 engine panics, `_cmdindex_probe` PASS, `_toolstrip_probe` fails=0. `--check-only` clean on every `.gd` touched.
- **Divergences from section 3.2, each deliberate.** (1) **An empty bar draws nothing on the phone**: no row, no `＋` chip, no `Quick` band, because the owner's bar is pixel identity; the first pin comes from `Preferences ▸ Quick bar…` (the one row that changes on a screen with nothing pinned) or a search star. The scope's "one small `＋` chip" is therefore desktop and tablet only. (2) MORE's rows are `_row()`'s 52 dp, not 46; the list sheet's rows are 52 too. (3) `All…` opens a full-screen dialog in the style of the phone's other windows (`DccWidgets.phone_window`), not a sheet inside MORE. (4) The Customise window on the phone shows only the Bar list, as two pages, and not the Ring dock and Ring slots tabs (the phone has no cartwheel). (5) **Long-press on a chip to reorder is not built**: reorder is Up and Down in the Customise window, which already works with a thumb. (6) A chip that cannot run is dim but tappable, so a tap can say why (a disabled `Button` swallows the tap and the phone has no tooltip). (7) The star appears on pinnable commands in the `.` search only.
- **Device-only bars, for the owner and the OnePlus 6T** (nothing here can stand in for them): a finger on every chip, row, star and list row at the 2.6 density (contact area, accidental taps beside the 48 dp chips); a real drag scrolling the chip row (it has no scrollbar by design, so the cut-off chip at the right edge is the only cue) and whether that drag fights the sheet's header grab or the map; the on-screen keyboard over the Customise window's search field and its buttons; the real gesture inset and cutout against the window's bottom edge; TalkBack reading the chips, rows and star; the haptic of a tap; handedness. Also not covered: 1080x2340 as a phone on this monitor (see Viewports).
- **Found, not fixed.** (1) The phone search overlay's results column sits in a scroller with no expand flag, so every result row (a `Button` whose text is a child label) is only as wide as its text and its hit area is narrower than the screen; the star line works round it with a screen-wide minimum. (2) Why creating a control or connecting a signal in a never-shown window's `setup()` moved the phone's pixels in CQ-4 and CQ-7 is still untraced; the phone layout is built on first `open()`, and the identity runs above are what show it held.

---

## 17 · CQ-8 built and measured (2026-11-08, Ruling EH item 3)

Q1, Q8 and Q10 were answered "build" by Ruling EH. What was built, read at the symbols:

- **Per-domain visibility.** One global list per surface still. A `bar` or `dock` pin may carry `d`, a non-empty proper subset of `DccSettings.QUICK_BAR_DOMAINS` (`world`, `civilization`, `cartography`). **A pin with no `d` is shown everywhere, which is what every pin stored before CQ-8 meant, so there is nothing to migrate and no value is invented: `d` is omitted while unrestricted** (all three ticked stores no `d`). The schema version stays 1 (`d` is additive). `quick_bar_pins_for(list, domain)` filters; `DccQuickBar.refresh()` (already run on every workspace change), `QuickBarPhone.entries()` and `QuickBarRing.dock_items()` use it. `quick_bar_set_domains` refuses an empty or unknown selection with its reason (a pin shown nowhere cannot be seen; Remove is the way). A chip's Move left/right hops over hidden pins (`quick_bar_move_visible`). **A corrupt entry never crashes and never silently drops:** a pin whose `d` is unreadable (a string, `[]`, an unknown or non-string id) is KEPT, unrestricted, and an entry that cannot be read at all is skipped, and `quick_bar_notices()` says both in words (naming the pins); the bar speaks them once in the status line and the Customise window shows them in a banner; a newer file's notice says it is not shown. The first user edit stores the repair.
- **Toggle pins.** A check or radio row is pinnable only when `DccMenus.state_source(id)` registers where its state really lives (Autosave, Theme Dark/Light/Follow system, the five Window region toggles, Session mode, Diagnostics overlay, 3D view, Open panels in their own window); every other one keeps its unpinnable reason, now "no live state source is registered for this one". The index row carries the getter itself (`_state`), never a copy of its answer. A chip shows `●` or `○`, lit like the palette's armed cell, and polls the getter every 0.25 s (`POLL_SECONDS`), so a change from the chip, the palette, a menu row, a popup's `id_pressed` or an accelerator all show without a hook per command. The ring dock's row and the phone's entry carry the mark as built.
- **Tool pins.** `CommandIndex._add_tools()` lists the palette's global tools (Inspect, Measure, Region select, from `DccWidgets.GLOBAL_TOOL_ENTRIES`, so no second list) as `tool:<id>` rows; `run_row` calls `DccApp.arm_tool`, the call the palette button makes. A domain's own tools are not offered: they exist only in their domain's palette and dock, and a chip in another domain would arm a tool with nothing to control it.
- **Customise window.** A `Shown in` row of three boxes under the pin list (Bar and Ring dock tabs), `only in ...` on a restricted pin's row, the notices banner; built on the first open (the phone pixel-identity lesson).

**Measured** (windowed, wiped user dir, under the lock): new `_cq8_probe.gd`: **55 of 55 at 1600x1000 desktop, 55 of 55 touch (tablet) at 1600x1000, 31 of 31 on the phone (1080x2340 @2.8125)**; every expectation a literal. Store (no shell): a pre-CQ-8 pin reads with no `d` and shows in all three domains; two-domain pins store sorted; all three stores no `d`; an empty or unknown selection writes not one byte; moves hop hidden pins; four kinds of corrupt `d` keep their pins and the notices name them and count the skipped entry; a repair persists on the first edit; a newer file's notice. Shell: the domain rail clicked for real (World and Cartography show Measure, Civilization does not; a corrupt-`d` pin shows everywhere); the notice is spoken and shown in the window; the ring dock pin appears only in Cartography; a real click on the Measure chip fires `tool_armed` and lights it, arming Inspect or Measure from the PALETTE unlights or lights it; Autosave follows a chip click and the File menu (real keys); the Dark chip follows the Theme popup's own `id_pressed`; the Diagnostics chip follows a real Shift+D; a radio row nobody registered stays unpinnable with its reason; the Customise window lists `only in ...`, a real click ticking the last domain stores no `d`, and unticking a pin's last domain is refused with its reason. **Mutants, 8 of 8 killed** (Python, exact literal, hash-restored): the domain filter, the empty-selection refusal, the getter read, the poll interval, the tool arm replaced by assigning `armed_tool`, the corrupt-`d` naming, the Autosave getter, the dock's filter. Regression on this tree: `_pc9menus` 86 / 76 / 9, `_m7flat` 30 / 30, `_quickbar` 200 / 200 / 6, `_quickbar_window` 108 / 108 / 3, `_quickbar_ring` 164 / 165 / 5, `_quickbar_phone` 123, `_quickbar_store` 114, `_landmark` desktop and touch, `_lmtypes` 29, `_ms4` phone walk 506. `_cmdindex_probe` asserted CQ-0's "no check/radio row is pinnable"; it now asserts exactly the 13 registered toggles (a deliberate change). `_quickbar_assistant` fails the same 3 checks on origin/main and here. Not run: a finger on a phone or tablet (a synthetic tap cannot reach the Customise dialog on a phone), and nothing was installed on the 6T.


## 18 · CQ-5 measurements (2026-11-15, live, by `_quickbar_tablet_probe.gd`)

Produced windowed, in a scratch worktree with a wiped user dir, under the shared window lock. The probe hosts the shell in a `--vp` SubViewport at the OnePlus Pad 3's pixel size and `--density 2.225` (landscape `3392x2400` and portrait `2400x3392`), `--force-touch`; the shell boots as a tablet at host stretch 2.2257, one canvas unit about one dp. **A finger is a real `InputEventScreenTouch` / `InputEventScreenDrag` plus the emulated mouse event Godot derives from it (`device = DEVICE_ID_EMULATION`)** pushed through the viewport, not a call into `ring_touch_open()` or `open_chip_menu()`. A control's size in dp is its size, times its window's content scale, times the host's stretch, over the density: measured per control, never read from `role_px` or `DOCK_*`.

- **Two defects the bars exposed, both fixed.** (1) **The hold-slide-lift gesture did not work on a touch screen at all.** The hold opens the ring and the context card in one frame; the card is an embedded `PopupPanel`, which is the focused window the moment it shows, and the viewport hands a focused embedded window every mouse event, so the finger's slide and its lift reached the card and never the map. Measured: after the hold, `map_overlay._last_mouse_local` stayed (0, 0) through a ten-step slide to a dock chip and nothing was ever hovered; with the card hidden the same slide hovered. `_ctxtablet_probe` and CM-4 never saw it because they call `ov._gui_input()` directly. `ContextCard._on_card_window_input` now hands the motion and the left button's lift back to the map (`map_overlay.touch_ring_active()`, `ring_touch_feed()`), only while the ring gesture is tracking a finger and only for an emulated mouse event or a handset, and marks them handled so a card row under the finger does not also fire. (2) **In a pane too narrow to put the card beside the ring, the card covered the ring.** At the Pad's portrait class the pane is 594 dp wide and the card 415 to 520 dp: `_target_rect()`'s clamp pulled a card that fits neither side back over the disc, the dock chips and a slot at four of the six holds (either hand). It now goes above the ring's footprint, or below it, dock included (`ring_down`, read off the dock's live rects), when the clamp would overlap; a wide screen never reaches that branch.
- **Floors, measured in dp.** Cluster: the Assistant chip 92 x 44, pins 125 x 44, 131 x 44 and 92 x 44, `＋` 44 x 44, and with 24 pins the overflow `⋯` 44 x 44. Dock: 85.7 x 61.2 dp each, five with the Assistant on and four with it off, so every dock chip is at least 44 x 44. The chip menu's rows are 44.0 dp tall. **In Customise, found and fixed:** the Catalogue and Pins lists' rows were 24 dp (`v_separation` 8; now `TABLET_LIST_SEPARATION` 30) and the three check boxes were 28 dp tall (floored with `_touch_floor`). After the fix every tab strip cell, button, check box, field and list row on all three tabs is at least 44 x 44.
- **The gestures.** A tap on a pin runs it. **A finger resting 0.4 s on a pin or the Assistant chip opens its menu** (new: the scope's "long-press on touch" was never built; `DccQuickBar._long_press_input`, `LONG_PRESS_SEC` 0.4 and slop 10, the platform's long-press timeout, labelled): the pin has not run while the finger is down, lifting runs nothing and leaves the menu open, a finger that wanders 40 dp opens none, a mouse press held 0.55 s opens none (touch only), and a finger then taps `Remove from quick bar` and the pin is gone. Dock: a 0.62 s still hold opens the ring drawn; sliding down hovers dock chip 0 (caption `Dock · Markdown vault  (Ctrl+Shift+V)`) and the lift opens the vault; the same on chip 2 (the Customise window) and chip 1 (the journey planner, last in the run since it swaps the main view); a lift on the chip of a removed command runs nothing and closes the ring; a swipe with no rest opens no ring and runs nothing; a lift in the dead zone leaves the ring open and sticky and a finger tap on a dock chip then runs it; the same hold-slide-lift on the compass W slot arms Region select. The dock and disc stay inside the screen for a hold at the map pane's four edges. Handedness: with either `dominant_hand()` the card opens beside the ring and overlaps no dock chip and no slot at three places on the map, landscape and portrait.
- **Probe.** `_quickbar_tablet_probe.gd`: **68 checks PASS landscape 3392x2400 and 68 PASS portrait 2400x3392**, 0 script errors. Also green after the change: `_quickbar_ring_probe` 165 (tablet), `_quickbar_window_probe` 108 (tablet), `_ctxtablet_probe` 67 of 67, `_ctxring_probe` 132 of 132, `_ctxcard_probe` 159 of 159, `_ctthru_probe` 26. `_quickbar_probe` at 1280x800 touch aborts with a script error (`get_combined_minimum_size` on a freed instance) **on the pristine tree too** (run on a second worktree of origin/main): not this change, not fixed here.
- **Mutation.** **5 of 5 literal mutants die**, each by the assertion meant for it (landscape unless noted): the long-press not cancelling the press (`lifting after the long-press does NOT run the pin`), the card's hand-back removed (`sliding down hovers dock chip 0` and 8 more), the list separation back to 8 (the Catalogue and Pins rows at 24.0 dp), the vertical fallback off (portrait: 4 handedness checks), and the touch-only gate dropped (`a mouse press held 0.55 s opens no menu`). Harness: exact replace, occurs-once assertion, restore in a `finally`, sha256 check after each.
- **Not done, and whose it is.** **Nothing here was run on glass**: the owner's Pad was off for this pass, so the physical hold, slide and lift, the long-press, the 44 dp targets under a real thumb and the card placement are the owner's to confirm (`adb shell input motionevent` was planned and not used). A pen barrel button is `OUTSTANDING_WORK.md` section 2.12's device check and is not claimed here (CQ-5's row says so). Handedness was checked in the probe only through the card's side and non-overlap, not with a real left thumb.

## 19 · CQ-8's three deferred extras built and measured (2026-11-16, Ruling FL item 2)

`STATUS.md`, "Ruling FL items 1 and 2 built", is the status; this section is the design as built, so section 4.4 and the CQ-8 row do not have to be read against the code.

- **Layout file (export and import).** The file is JSON: `format` `cartalith-quick-bar`, `version` 1, `bar`, `dock`, `share`, `replace`, `assistant_button`. It is the `[quick_bar]` settings only, never a world, and it is read and written by `DccSettings.quick_bar_export_text()`, `quick_bar_parse_layout()` and `quick_bar_import_text()`. Import is all or nothing: the whole file is parsed first, and the first problem refuses it with a sentence (not JSON, not a quick bar file, no or newer version, an unknown entry, an over-cap or malformed list, a bad diagonal key, a replacement in an unknown domain, a non-boolean switch). A key the file omits is the shipped default, so a file fully defines the layout it installs. The Customise window's `Export layout...` and `Import layout...` are on every form factor: desktop uses `DccBrowseDialog` (save path, overwrite confirmed; open file), a phone or tablet writes `user://cartalith-quick-bar.json` and hands it to `DccApp.share_user_file()` (the plugin call `share_project()` uses, `application/json`) and imports through `choose_file`, which on Android is the document picker; an import asks before it replaces the layout.
- **A pin replaces a diagonal (section 4.4's three costs).** Stored as `replace`: `"<domain>.<DIR>"` -> one `{k, t}`; at most one pin per diagonal, never a cardinal, an unknown domain or diagonal dropped on read. The way back: `Remove` in the Customise window's fourth tab, **Replace slot** (desktop and tablet only; the phone has no cartwheel), or `Put every built-in back`. The displaced family is not deleted: it stays in the menus and the palette, only its ring slot is not drawn while the pin stands, and a replaced diagonal's `share` pins are kept and return with the built-in. `ContextBroker._apply_replacements()` runs after `_append_shared_pins()`; the compass stays eight slots. A single-tool diagonal (Cartography Label, Civilization Route) can be replaced too; the tab lists all twelve. The pin's callable is `run_pin_on`, as for the dock: a pin is a pointer, never a second implementation.
- **A domain's own tools pinned.** `CommandIndex._add_tools()` lists each registry entry (`DccApp._domain_tools`, the table the palette bar and the phone sheet's palette row draw) under the same `tool:<id>` key as the three global tools, so `run_row()` arms through `arm_tool` and there is one pin path. A domain tool's row carries `domain`; `QuickBarWindow.add_row()` stores a Bar or Ring dock pin made from it limited to that domain (`d`), the answer to section 3.3's "a chip that armed it elsewhere would arm a tool with nothing to control it". The `Shown in` row widens it.
- **Bars, measured** (`_fl2_probe.gd`, every expectation a literal): store and refusals; the export text equals a literal layout and carries no world data; eleven invalid files refused with their reason and the settings file byte-identical; a half-valid file installs nothing; the ring with replacements at World NW (a `children` slot) and Cartography NW (a leaf) and the original rings restored exactly; the Replace tab, Add, Remove and the confirmed reset by real clicks; Point of interest stored `d` = `["cartography"]` with a chip that arms `poi` in Cartography and is absent in World; Export and Import through the picker and share-sheet seams, a confirm before replacing, an invalid file refused with the window's message; the phone's buttons at 44 dp inside the scrolled window. **63 desktop, 64 tablet, 34 phone**, and 14 of 14 literal mutants killed. Not run: the Android share sheet and document picker themselves, and a finger.

