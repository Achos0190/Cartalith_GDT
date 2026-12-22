extends AcceptDialog
class_name FactionRosterWindow

## `civOpenFactionsBtn` → `civFactionsModal` (`_civOpenFactionsModal`,
## reference 16177; `_civRenderFactionList`; `_civPopulateFactionEditor`,
## 16247) -- `PARITY_AUDIT.md` §5 items 9 and 10, `GUI_GAP_REGISTER.md`
## CV-07 / MS-13.
##
## The register said add/remove faction was absent and `CIV_FACTION_COUNT`
## "a compile-time constant … so there is no roster to add to or remove
## from -- get_factions() enumerates a fixed set, it does not own one." That
## is no longer true: `CivData::faction_roster` owns one, and this window is
## the reference's three-part modal over it -- world overview, faction list,
## and the Inspector drawer with its five editable fields, its procedural
## banner, its Territory-fit verdict and its settlement sublist (each now on its
## own tab, see above) -- plus, since
## 2026-09-27, the faction's currency (Ruling AU; `_build_currency`).
##
## ## The Faction hub's tabbed shell (FH-0, `FACTION_HUB_DESIGN.md`)
##
## The inspector used to be one long scroll of eight sections. It is now seven
## tabs over the selected faction -- Identity, Territory, Settlements,
## Economy, Military, Relations, History (`TAB_IDS`) -- and the sections moved
## **unchanged**, only to the tab that owns them. Economy and Relations were
## placeholders-in-part until FH-6: Economy now opens on a read-only per-faction readout
## (`_build_economy_readout`) and Relations lists the faction's derived pairs,
## a read-only tariff mention per pair and the Faith group
## (`_build_tab_relations`) -- still with no treaty, war or tariff-editing
## control (tariffs are edited on Economy only, owner decision 3).
## FH-7 completes Military: the figures, then the faction's garrisons
## (`_build_garrison_block`, one row per place, capped, opening the Place editor)
## and the conflicts it is a side of (`_build_conflicts_block`, rows opening the
## right dock's Conflict context -- sides are edited THERE, never here).
## FH-8 builds History (`_build_tab_history`): ownership periods rolled up across
## the faction's settlements from the recorded timeline, the faction's linked
## vault notes, and one line saying hand-written political entries are NOT BUILT.
## It carries no entry, edit or add control -- navigation buttons only.
##
## **Lazy by tab.** Only the active tab is built, on its first show, and the two
## O(cells) engine passes now run on the tab that reads them
## (`_ensure_fits()` for Territory, `_ensure_military()` for Military,
## `_ensure_history()` for History) instead of
## in `open()`. A hidden tab is a built pane that is merely not visible; any
## change that could make it stale (a different faction, a new world, an edit to
## culture/government/ag. tech, a roster add/remove) frees every pane but the
## visible one (`_drop_panes`) and the next show rebuilds it.
##
## **FR-02 holds across tab switches.** `_select_tab()` flushes the focused
## field *before* the tab changes and every teardown goes through `_clear()` /
## `_drop_panes()`, both of which raise `_rebuilding` so a dying focused field
## cannot write its text into whichever faction is current by then.
##
## **Phone.** A phone gets a segmented chooser (a 4 + 3 grid of 44 px cells)
## rather than a `TabContainer` or a scrolling strip: seven labels do not fit
## one row at 393 dp, a horizontally scrolling strip hides tabs behind a drag,
## and the window keeps exactly one scroller (below).
##
## **The Culture profiles window is folded in (FH-2, owner decision 2,
## 2026-10-05).** `culture_profiles_window.gd` is retired: its profile, "Name
## pool -- real settlements" (with the reroll chips) and "Assigned factions" now
## hang off the Culture picker on the Identity tab (`_build_culture_card`). The
## card follows the faction's current culture; the one thing it gives up is
## browsing a culture NO faction has -- the dock's Culture category still lists
## all seven read-only.
##
## ## What is real, and what is not
##
## Real: name/culture/religion/government/ag-tech editing (all five persist
## and all five are validated against the engine's own vocabularies), the
## currency's name/symbol/rate (user-set, display only -- `_build_currency`),
## add/remove faction (with the reference's own revert-to-Unclaimed side
## effect), the procedural banner (a port of `_civFactionBannerCanvas`'s
## actual composition, not a redesign), Territory fit (a real
## `civ_culture_terrain_fit` verdict over a real `civ_faction_aggregates`
## terrain mix), settlement count / population / territory km² / capital.
##
## Not built, and said so in-window rather than only here: the Power
## breakdown's four non-military axes, tax and trade income and craft share
## (`_civFactionAggregates`' economy half; `_build_gaps`). Food capacity and
## surplus, exports, imports and strategic resources ARE drawn, on the Economy
## tab, off `civ_faction_economy` (FH-6). **Diplomacy** has no model at all, in
## either codebase; the reference's own inspector says "not yet implemented"
## there and so does this (the Relations tab's one "Diplomacy: not built" line).
##
## ## Nothing draws this window; here is what it derives from instead
##
## Stated because it was got wrong here once (see `setup()`'s corrected
## nesting comment). `design/dcc-environment-2026-08-31/README.md`, verbatim:
## the two DCC files specify the shell frame and its information architecture
## and *"do not specify the dedicated windows: Faction roster, Place editor,
## City viewer, Data manager, Vault, Travel library, Asset library."* So every
## choice below is derived from the canvases' own vocabulary, and named:
##
## - **`§`-headed sections** — `DccTheme.header()`'s `§ TITLE`, the L3 sigil the
##   DCC Environment markup uses for its own panels (`§ TOOLS`, `§ LAYERS`,
##   `§ RESULTS`, `§ BRUSH · GLOBAL`). "Not built" keeps its wording because it
##   is the shell's own settled title for that block — **ten** other
##   `DccWidgets.section(…, "Not built")` call sites across four workspace files
##   (cartography 3, civilization 5, infrastructure 1, world 1; counted at HEAD,
##   not in a working tree other lanes are editing) — and matching them beats
##   matching a canvas that draws no such block at all.
## - **The phone header's title/subtitle voice** — `06-phone.md` §6.6's
##   `_moreTitle()` table: an upper-cased title beside a lower-case
##   `·`-separated list of what the screen holds (`files · autosave · storage`;
##   `import · export · sources · conversion · validation`).
## - **One scroller per phone screen** — §5.5 (`flex:1; overflow-y:auto;
##   overscroll-behavior:contain`).
##
## **Open, and deliberately not resolved here.** On a phone, is this a window
## or a `moreStack` sub-screen? §6.6's `_moreTitle()` answers that for **three**
## of those seven windows and no more: the Data manager, the Travel library and
## the Asset library each get a sub-screen (`data`, `travel`, `assets`, plus
## their own leaves), reached by a `nav` row on the `root` screen. There is no
## row for the Vault, and none for the faction roster, the place editor or the
## city viewer — and §6.6's own `civ` screen, which is where a CIVIL surface
## would sit, lists the three place tools, Landmark generation and the Journey
## Planner and nothing else. The stack exists and these three are not in it.
## That silence is not a licence to rebuild them as sheets, so the window shape
## is unchanged and the question is recorded instead of guessed.

## The one reason every claim-derived figure here can be missing once a world
## exists: a project opened from an archive with no `rasters/territory.i32`
## (`project_bridge.rs::civ_from_project`, which also warns on open). The
## engine omits those figures rather than report the zero an empty claim grid
## sums to; this is what the dash beside each one says.
const NO_CLAIM_GRID := "Not known: this project was opened without its territory map. Paint territory, or run Recompute civilisation, to rebuild it."
## Ruling GI (owner, 2026-11-21): what a world with every faction deleted is. Shown wherever a
## faction list would be, so "no faction" never reads as "no world" (both give `get_factions()` `[]`).
const NO_FACTIONS := "No factions: every settlement is loose (Unclaimed) and keeps its own garrison; there are no faction armies, levies or wars. + Add faction makes one."

## The hub's tabs, in strip order (`FACTION_HUB_DESIGN.md` FH-0). These ids are
## the public vocabulary: `open(select_faction, tab)` and
## `DccApp.open_faction_roster(faction, tab)` take one, and an id not in this
## list is treated as "no tab asked for", never as an error and never as a
## blank pane.
const TAB_IDS: Array[String] = ["identity", "territory", "settlements", "economy",
		"military", "relations", "history"]

## The strip's captions. Mixed case, because a segmented cell at `FS_MICRO` is
## narrow and capitals cost a quarter more width; the phone chooser uses the
## same strings.
const TAB_LABELS := {
	"identity": "Identity", "territory": "Territory", "settlements": "Settlements",
	"economy": "Economy", "military": "Military", "relations": "Relations",
	"history": "History",
}

## Smallest strip cell height off a phone. 28 is a labelled judgement: one
## `FS_SMALL` line plus the button's own padding, level with the roster list's
## 30 px rows. A tablet takes `DccTheme.role_px("btn_min_h")` instead (44, its
## finger target) and a phone `DccTheme.PHONE_TAP_MIN` -- see
## `_build_tab_strip()`.
const TAB_MIN_H_POINTER := 28

## PC-7: the non-blocking, follow-until-pinned rules shared by the five context windows.
const ContextWindow := preload("res://shell/context_window.gd")
const WindowRepresent := preload("res://shell/window_represent.gd")
const NameStyleLibrary := preload("res://shell/name_style_library.gd")

var app                       ## `DccApp`
## The `EngineBridge` given to `setup()`; every `civ_*` call here goes through it, and `setup`
## connects `generation_finished` to `_on_world_changed` while visible.
var bridge: EngineBridge

## Id of the selected faction (assigned from `fid`, `select_faction`, and `_faction(_selected)`
## reads it); reset to 1 in `_on_world_changed`. No source found for the default 1 at the
## declaration.
var _selected := 1
## PC-10. Set only on a detached instance that builds a Context panel module (`context_modules.gd`):
## what `_rebuild()`, `_rebuild_overview()`, `_rebuild_list()` and `_rebuild_inspector()` run instead
## of redrawing this window. Invalid (the default) on the window itself.
var module_refresh: Callable
## The roster list's `VBoxContainer`, created in `setup`.
var _list_body: VBoxContainer
## The "− Remove last" button, disabled only when no faction is left (`_sync_remove_button`).
var _remove_btn: Button
## The inspector pane's `VBoxContainer`, created in `setup`; the selected faction's tabs are
## rebuilt into it.
var _inspector_body: VBoxContainer
## The one-line roster overview `Label` made in `setup` (word-smart autowrap, `text_dim` colour).
var _overview: Label
## `civ_faction_terrain_fits()`. Fetched by `_ensure_fits()` the first time the
## Territory tab is built after an `open()`, a new world or an edit that moves
## it -- **not** in `open()`, because the pass is O(cells).
var _fits: Array = []
## Whether `_fits` has been fetched; cleared by `_mark_data_stale`, tested and set by
## `_ensure_fits`.
var _fits_ready := false
## `civ_military_summary()`, fetched by `_ensure_military()` on the Military
## tab's first show for the same reason `_fits` is lazy: one call carries
## `power.military`, the fortification counts and the whole of
## `cartalith_civ::manpower`'s answer for every faction at once, and it is O(cells).
var _military: Dictionary = {}
## Whether `_military` has been fetched; cleared by `_mark_data_stale`, tested by
## `_ensure_military`.
var _military_ready := false
## `civ_territory_influence()` for EVERY faction, fetched by the Territory tab's
## "Analyse influence" button and never otherwise (FH-4). One Dijkstra per
## capital over the whole map, so it is behind a click exactly as
## `Territories > Borders & influence` is. Cached across selection changes
## (the answer is whole-world; only the filter by faction differs) and dropped
## by `_mark_data_stale()`. `_influence_ready` is the "was it run" flag, because
## `{}` is also a real answer (a loaded save, or a world with no capital) and
## must read as "ran, and the engine had nothing", not as "not run".
var _influence: Dictionary = {}
## Whether `_influence` has been fetched; cleared by `_mark_data_stale`, set by
## `_build_influence_block` (see the comment above on empty versus not-run).
var _influence_ready := false
## The container the influence readout is (re)filled into, freed with its pane.
var _influence_body: VBoxContainer = null

## `civ_faction_economy()` for EVERY faction (FH-6, the Economy tab's readout).
## Two full-grid passes on the engine side (its own doc), so it is fetched by
## `_ensure_economy()` the first time the readout fills after a staleness and
## cached across faction switches -- the answer is whole-world, only the row
## differs. Dropped by `_mark_data_stale()`. `_economy_ready` is the "was it
## fetched" flag because `[]` is also a real answer (a loaded save, or no
## world) and must not be re-fetched on every tab show.
var _economy_rows: Array = []
## Whether `_economy_rows` has been fetched; tested and set by `_ensure_economy`.
var _economy_ready := false
## `civ_faction_relations()` for every pair (FH-6, the Relations tab). O(cells)
## on the engine side for the same reason, cached and dropped the same way.
var _relations: Array = []
## Whether `_relations` has been fetched; tested and set by `_ensure_relations`.
var _relations_ready := false
## `province id -> cells` (the Territory tab's Provinces list), one grid pass on the
## engine side, fetched by `_province_cells()` after a staleness and dropped by
## `_mark_data_stale()`. `{}` is the honest "grid not known" answer, told apart
## from "not fetched" by `_province_cells_ready`.
var _province_cells_by_id: Dictionary = {}
## Whether `_province_cells_by_id` has been fetched; cleared by `_mark_data_stale`, tested by
## `_province_cells`.
var _province_cells_ready := false
## The History tab's whole-world ownership rows (FH-8): one
## `{"tid": int, "spans": Array}` per settlement the timeline ever recorded, each
## `spans` exactly as `civ_settlement_ownership_periods(tid)` returned it. Fetched
## by `_ensure_history()` on the tab's first show after a staleness and cached
## across faction switches (the data is whole-world; only the filter by faction
## differs), dropped by `_mark_data_stale()` flag and payload together (RF-03).
## `_history_years` is the recorded years, ascending; `[]` is the honest "no
## timeline" answer and is told apart from "not fetched" by `_history_ready`.
var _history_rows: Array = []
## The year list built by `_ensure_history` (reset to `[]` there and appended per year).
var _history_years: Array = []
## Whether the history has been fetched; tested and set by `_ensure_history`, which is what tells
## "not fetched" from an empty timeline.
var _history_ready := false
## How many settlements the timeline recorded (`_history_total`), how many of them
## `_ensure_history()` read (`_history_scanned`, below `_history_total` only when
## `HISTORY_TID_CAP` bit) and how long the fetch took in microseconds
## (`_history_usec`, `Time.get_ticks_usec()`). Kept as members so the on-screen
## truncation line and `_factionhub_probe.gd`'s timing report read the same numbers.
var _history_total := 0
## How many timeline ids `_ensure_history` scanned: `mini(_history_total, _history_tid_cap)`, 0
## when none (see the comment above).
var _history_scanned := 0
## Microseconds the last `_ensure_history` fetch took, assigned there and read only by the probe
## the comment above names; no other reader in the shell scripts.
var _history_usec := 0
## The cap in force; a member only so the probe can lower it to exercise the
## truncation line on any world. Nothing in the shell writes it.
var _history_tid_cap := HISTORY_TID_CAP
## FH-R1 (`FACTION_HUB_DESIGN.md` §6 R1): the project's custom religions as
## `civ_custom_religions()` last answered, fetched once per staleness and
## cleared with the other caches in `_mark_data_stale()` (RF-03). A world-wide
## list, not per faction.
var _custom_religions: Array = []
## Whether `_custom_religions` has been fetched; cleared by `_mark_data_stale`, tested by
## `_ensure_custom_religions`.
var _custom_religions_ready := false
## Which Religions-library editor is open: `-1` none, `0` a new religion,
## `> 0` that religion's id. Not data, so `_mark_data_stale()` leaves it; a
## world change closes it (`_on_world_changed`), since its id named a religion
## of the world that is gone.
var _religion_edit_id := -1
## The line under the Religion picker that says what the current choice
## behaves as; refreshed in place after a pick so the picker itself is kept.
var _religion_note: Label
## FH-R2 R2-6: the line under the Religious policy picker.
var _policy_note: Label
## The Religions library group's body, so a Religion pick can refill it alone.
var _religion_lib_box: VBoxContainer
## The other party of the pair the hub was opened on (`open()`'s `pair_with`),
## or `-1`. Set only by `open()` when it also landed on a faction, cleared by a
## different faction pick and by a new world, so the Relations tab only ever
## marks a pair the reader actually named. It is a highlight, never a filter.
var _pair := -1

## The tab on screen. Deliberately a member that **survives `open()`**: an
## unknown or empty `tab` argument means "the last tab used this session", so
## reopening the hub after looking at Economy returns to Economy. The first
## ever open is Identity.
var _tab := "identity"
## tab id -> its built pane (a `VBoxContainer` child of `_inspector_body`).
## Holds only the tabs built since the last invalidation; the visible one is
## always present after `_show_active_tab()`.
var _tab_panes: Dictionary = {}
## tab id -> its strip/chooser `Button`, named `Tab_<id>` for the probes.
var _tab_buttons: Dictionary = {}

## Phone (§13). The window's own treatment is
## `DccWidgets.phone_window()`'s; what is specific to *this* window is that
## master-detail does not survive the width. The list pane is 250 px and the
## inspector wants the rest, which at a 393 dp reference leaves the inspector
## 140 -- narrower than a single one of its own vocabulary pickers. So phone
## runs the classic master-*then*-detail: the list is a screen until a faction
## is picked, after which it folds into a 52 dp bar carrying that faction's
## banner, its name and its place in the roster, and the bar is what reopens it.
var _phone := false
## The roster list pane (`left` in `setup`); on phone `_set_phone_list_open` shows or hides it.
var _phone_list_pane: Control
## The 52 dp bar the list folds into on phone, built by `_build_phone_list_bar` and added to
## `outer` in `setup`.
var _phone_list_bar: PanelContainer
## The faction-name label inside that bar, created in `_build_phone_list_bar`.
var _phone_bar_name: Label
## The secondary label (the faction's place in the roster) inside that bar, created in
## `_build_phone_list_bar`.
var _phone_bar_sub: Label
## The `FactionBanner` inside that bar, created in `_build_phone_list_bar`.
var _phone_bar_banner: Control
## The inspector head's own banner, held so the colour picker can repaint it
## live without rebuilding the inspector under the open picker (CV-21).
var _head_banner: FactionBanner

## Emitted whenever the roster changes in a way that moves map data (a
## removed faction reverts settlements and territory to Unclaimed).
signal roster_changed

## Emitted for every tick of a drag in the identity-colour picker, after the engine holds the colour: only what draws a
## faction colour need follow. `roster_changed` follows once, when the picker closes. Until 2026-12-22 every tick
## emitted `roster_changed`, whose listeners re-read every place and refill the CIVIL dock.
signal faction_colour_dragged

## Emitted after a tariff edit (Ruling AE). Deliberately its own signal, not
## folded into `roster_changed`: `civilization_workspace.gd::_on_roster_changed`
## documents that signal as "a rate changes no flow" and only re-labels the
## held trade match -- true for currency and colour, false for a tariff, which
## changes real matched volume. This one re-runs the match when one is held.
signal tariff_changed

## Emitted when the Relations tab's Faith group asks for the belief model to be
## run (FH-6). The hub never calls `civ_belief_run` itself: the run's status
## (years, seeded) and its overlay refresh live in
## `civilization_workspace.gd::_religion_run`, which is the one existing
## consumer and which connects to this, so a run from here and a run from
## Civilization > Religion are the same call with the same side effects. Emitted
## only from the button, never from opening a tab.
signal belief_run_requested


## Build the Factions window once: size and minimum size, the phone variant
## (`DccWidgets.phone_window`, one scrolling column), the world overview strip, the
## faction list and the inspector tabs. `a` is the `DccApp`, `b` the engine bridge;
## both are stored before anything is drawn. Never sets `max_size` (see the note
## inside). Call once; later changes go through `_rebuild` and its parts.
func setup(a, b: EngineBridge) -> void:
	app = a
	bridge = b
	title = "Factions"
	size = Vector2i(880, 620)
	min_size = Vector2i(620, 420)
	## No `max_size` (2026-09-24, the vault window's `3736fe7` fix repeated). The
	## cap treated `wrap_controls` growing the window to its content, which
	## `phone_window()` below turns off at the cause; all the cap still did was
	## stop a user from making the window bigger.
	_phone = DccWidgets.phone_window(self, a)
	## PW-2 (`POPOUT_WINDOWS_SCOPE.md`, Ruling DK Q2): the per-window "Pop out / Dock" button, in the
	## dialog's own button row beside Close. It exists on the desktop form only (`PopoutHost.supported()`;
	## `null` on a phone or a tablet, which add nothing here) and is what lets a user pop this window out
	## with the global setting off. It never changes the window's contents: `PopoutHost.toggle()` hides,
	## flips and re-shows this same node, so the selected faction, the tab and the scroll positions below
	## survive the move.
	PopoutHost.add_toggle_button(self)
	## PC-7 (`PC_SHELL_PROPOSAL.md` §3.6): on the desktop the roster no longer blocks the map, and it
	## follows the selection's faction until its FOLLOWING chip pins it (`follow_selection()`). The
	## phone and the tablet keep the modal window (`ContextWindow.applies()`).
	ContextWindow.make_context(self, a, true)

	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 6)
	## Phone: **one** scrolling column, not two nested scrolling panes inside a
	## third expanding one. Desktop's shape -- a `SIZE_EXPAND_FILL` split holding
	## two `SIZE_EXPAND_FILL` `ScrollContainer`s -- does not survive an
	## `AcceptDialog` on a phone: the dialog laid this column out at 377 x 2 619
	## inside a 393 x 852 window, so the panes had nothing to scroll and their
	## lower two thirds were simply off the screen. The place editor, whose body
	## is a single scroll with no nesting, comes out at 377 x 797 in the same
	## window from the same helper -- which is what identified the nesting as the
	## cause rather than the window size. Phone follows that shape.
	##
	## It is also what the phone canvas settles for every screen it *does* draw:
	## `06-phone.md` §5.5 gives a sheet exactly one scroller, `flex:1;
	## overflow-y:auto; overscroll-behavior:contain`, and §6.0's screen graph
	## has no screen with two. Nested scroll regions on a touch screen also make
	## every drag ambiguous, which is the reason behind the rule.
	##
	## **Corrected 2026-09-05.** This clause used to read "the design canvas's
	## own roster artboard is one column from the overview to the settlement
	## list". There is no roster artboard. `design/` was grepped whole: the only
	## hits for "roster" are menu rows naming `#civOpenFactionsBtn` in
	## `Cartalith Menu Structure v2/v3.dc.html` and `cartalith-menu-structure.md`
	## -- a menu entry, not a drawing -- and
	## `design/dcc-environment-2026-08-31/README.md` says the opposite in as
	## many words: *"They do not specify the dedicated windows: Faction roster,
	## Place editor, City viewer, Data manager, Vault, Travel library, Asset
	## library."* The conclusion held; the authority cited for it did not exist.
	if _phone:
		var root := ScrollContainer.new()
		root.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		root.size_flags_vertical = Control.SIZE_EXPAND_FILL
		add_child(root)
		outer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		root.add_child(outer)
	else:
		add_child(outer)

	_overview = DccTheme.label("", "text_dim", DccTheme.FS_SMALL)
	_overview.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	outer.add_child(_overview)
	outer.add_child(DccTheme.rule())

	if _phone:
		_phone_list_bar = _build_phone_list_bar()
		outer.add_child(_phone_list_bar)

	## Side by side on a pointer; stacked on a phone, where only one of the two
	## panes is ever visible at a time.
	var split: BoxContainer = VBoxContainer.new() if _phone else HBoxContainer.new()
	split.add_theme_constant_override("separation", 10)
	if not _phone:
		split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	outer.add_child(split)

	var left := VBoxContainer.new()
	if not _phone:
		left.custom_minimum_size.x = 250
	left.add_theme_constant_override("separation", 4)
	split.add_child(left)
	_phone_list_pane = left
	var list_host: Control = left
	if not _phone:
		var list_scroll := ScrollContainer.new()
		list_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		list_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
		left.add_child(list_scroll)
		list_host = list_scroll
	_list_body = VBoxContainer.new()
	_list_body.add_theme_constant_override("separation", 2)
	_list_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	list_host.add_child(_list_body)

	var roster_row := HBoxContainer.new()
	roster_row.add_theme_constant_override("separation", 6)
	DccWidgets.action(roster_row, "+ Add faction", _add_faction)
	_remove_btn = DccWidgets.action(roster_row, "− Remove last", _confirm_remove)
	## Stays under the list it acts on, on both form factors. Pinning it to the
	## window foot on the phone was tried first and is what found the layout
	## trap underneath: an `AcceptDialog` sizes its content child from a resize
	## notification, so anything laid out *after* a `SIZE_EXPAND_FILL` pane can
	## be pushed past the bottom of a window that was resized while hidden --
	## measured at 2 611 px of content in an 852 px window. Below the list is
	## also where these two belong: they change the roster, and the roster is
	## what the list is.
	left.add_child(roster_row)
	if not _phone:
		split.add_child(DccTheme.rule(true))

	## The detail column: the tab strip over the inspector. On a pointer it is a
	## plain `VBoxContainer` holding the strip and the one scroller (still the
	## only `SIZE_EXPAND_FILL` scrolling pane on that side of the split, so the
	## `AcceptDialog` sizing trap above is not re-opened). On a phone the strip
	## is simply the next row of the one root scroller.
	var inspector_host: Control = split
	if not _phone:
		var right := VBoxContainer.new()
		right.add_theme_constant_override("separation", 6)
		right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		right.size_flags_vertical = Control.SIZE_EXPAND_FILL
		split.add_child(right)
		right.add_child(_build_tab_strip())
		var right_scroll := ScrollContainer.new()
		right_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
		right_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		right_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
		right.add_child(right_scroll)
		inspector_host = right_scroll
	else:
		split.add_child(_build_tab_strip())
	_inspector_body = VBoxContainer.new()
	_inspector_body.add_theme_constant_override("separation", 4)
	_inspector_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	inspector_host.add_child(_inspector_body)

	if _phone:
		## Subtitle in §6.6 `_moreTitle()`'s voice — lower case, `·`-separated,
		## naming what the screen holds rather than describing it. It read
		## "world politics", which is a topic; the canvas's own subtitles are
		## contents lists (`files · autosave · storage`).
		DccWidgets.phone_head(outer, "Factions", "roster · identity · territory · economy · military")
		_set_phone_list_open(true)

	## `GUI_GAP_REGISTER.md` **RF-03**. §23 asked "what re-runs this, and on
	## which signal?" of every panel built at launch; this window is built on
	## `open()` instead, which is correct only if nothing can change while it is
	## up. A world can. Left open across a generate the roster went on showing
	## the previous world's factions -- measured Aurelia:27 / Veldmark:49 /
	## Mirelle:57 against a live engine reading Aurelia:57 / Veldmark:27 /
	## Mirelle:7 -- and every editable control in it writes by faction **id**,
	## which the new world reuses. So a rename or a culture change committed
	## from that stale pane lands on a different faction than the one on screen:
	## FR-02's data-corruption mode with a generate as the trigger instead of a
	## click.
	bridge.generation_finished.connect(func(ok: bool): if ok and visible: _on_world_changed())
	bridge.world_loaded.connect(func(): if visible: _on_world_changed())
	## PC-7 (finding: no window listened to the year). Every figure here is the engine's at the year
	## the civilisation layer shows (`get_factions()` after `civ_goto_year`), so a move of the year
	## redraws an open roster, and a following roster whose selection is a settlement moves to the
	## faction holding it in that year (§3.6, "the holder in the shown year"). Desktop only, like the
	## rest of PC-7: on the phone and the tablet the window is modal, so the year cannot move under it.
	if ContextWindow.applies(a) and a.has_signal("timeline_changed"):
		a.timeline_changed.connect(_on_year_moved)
	## PC-7's leftover (§3.6, one host with a back stack): the Back / Forward row above the content, last, once the
	## content exists (`ContextWindow.attach_nav()`).
	ContextWindow.attach_nav(self, a)


## Both O(cells) caches are per-world, so both are marked stale here and
## re-taken lazily by the tab that reads them -- the rebuild below builds the
## **active tab only**, so a world change while on Identity runs neither pass,
## and every other tab is invalidated and rebuilt on its next show rather than
## showing the previous world's numbers.
## `_selected` is reset because it is an id into a roster the new world has
## replaced -- the same reason `civilization_workspace._on_world_changed()`
## resets its own `_selected_index`.
##
## Nothing commits on the way out: `_rebuild()` goes through `_clear()`, whose
## `_rebuilding` guard is exactly what stops a dying focused field writing its
## text into the world that just replaced the one it was typed for (FR-02).
func _on_world_changed() -> void:
	_mark_data_stale()
	_selected = 1
	_religion_edit_id = -1
	## The marked pair named factions of the world that is gone (FH-6).
	_pair = -1
	_rebuild()


# -- Phone: the folded master pane -------------------------------------------

## The bar the list folds into: the selected faction's own banner, its name,
## its position in the roster, and a chevron. It *is* a list row -- the one row
## still worth showing once a choice has been made -- so it is built as one,
## against `06-phone.md` §6.6's `nav` row, which is the only list row the phone
## canvas specifies:
##
## | canvas (`nav`) | here |
## |---|---|
## | `min-height:52px` | `custom_minimum_size.y = 52` |
## | `gap:12px` | separation 12 |
## | glyph, `width:18px` | the faction banner, 22 px (it carries the identity colour, which a glyph cannot) |
## | label `12.5px`, `var(--ink)` | `text_bright`, `FS_SMALL` |
## | sub `9.5px mono`, `var(--dim)`, ellipsised | `_phone_bar_sub` |
## | chevron `›`, `var(--faint)` | `DccIcons.SYMBOLS["expand"]` is `›`, `text_faint` |
##
## Two deviations, both deliberate. The canvas's `padding:0 12px` sits *inside*
## §5.5's scroller, which already pays `padding:2px 14px`; this bar has no
## scroller around it, so its own 14 is that outer inset and not a second one.
## And the canvas's `nav` row ends in a badge slot, which has nothing to carry
## here -- an empty badge is a column of air, so there is none.
##
## **The sub line is new, 2026-09-05, and the comment above is why.** It has
## claimed "its position in the roster" since the bar shipped, and the bar drew
## a banner, a name and a chevron. The canvas settles what a `nav` sub looks
## like, so the fix is to draw the thing the comment promised rather than to
## delete the promise.
func _build_phone_list_bar() -> PanelContainer:
	var bar := PanelContainer.new()
	bar.add_theme_stylebox_override("panel", DccTheme.panel("raised", {"bottom": 1}))
	bar.custom_minimum_size.y = 52
	bar.mouse_filter = Control.MOUSE_FILTER_STOP
	bar.gui_input.connect(func(ev: InputEvent):
		var tapped: bool = (ev is InputEventMouseButton and (ev as InputEventMouseButton).pressed) \
			or (ev is InputEventScreenTouch and (ev as InputEventScreenTouch).pressed)
		if tapped:
			_set_phone_list_open(true))

	var m := MarginContainer.new()
	m.add_theme_constant_override("margin_left", 14)
	m.add_theme_constant_override("margin_right", 14)
	m.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bar.add_child(m)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	row.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	m.add_child(row)

	_phone_bar_banner = FactionBanner.new()
	_phone_bar_banner.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(_phone_bar_banner)

	## Label over sub, which is the `nav` row's own stack. The column takes the
	## expand so the chevron stays pinned right.
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 1)
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	col.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(col)
	_phone_bar_name = DccTheme.mono_label("", "text_bright", DccTheme.FS_SMALL, 0)
	_phone_bar_name.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_phone_bar_name.clip_text = true
	_phone_bar_name.mouse_filter = Control.MOUSE_FILTER_IGNORE
	col.add_child(_phone_bar_name)
	## `9.5px mono, var(--dim), ellipsised` — the canvas's own sub, at the
	## nearest whole pixel this theme carries. `OVERRUN_TRIM_ELLIPSIS` is set
	## here for the "ellipsised", not left to `DccShell.phone_fit`, which sets
	## the same pair on every expanding non-wrapping `Label` it walks: the
	## property belongs with the row it was derived for rather than arriving as
	## a side effect of a walk.
	##
	## `clip_text` is *not* set here and is expected to be true at runtime,
	## because that walk sets it — measured, `_entwinphone_probe.gd` FR6 reads
	## `clip=true` on a bar this file never clipped. That is safe in a
	## `VBoxContainer`: `clip_text` does collapse a `Label`'s minimum width to 1
	## (MISTAKES), which strands a label beside an expanding *horizontal*
	## sibling, and this one stacks under the name rather than beside it, so the
	## column hands it the full width regardless.
	_phone_bar_sub = DccTheme.mono_label("", "text_dim", DccTheme.FS_MICRO, 0)
	_phone_bar_sub.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_phone_bar_sub.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	_phone_bar_sub.mouse_filter = Control.MOUSE_FILTER_IGNORE
	col.add_child(_phone_bar_sub)

	## `text_faint` (`--faint`), the colour §6.6 gives a `nav` chevron. It was
	## `text_ghost`, which is `--dis` -- this shell's disabled ink, on a bar
	## whose entire purpose is that it is tappable.
	var chev := DccTheme.mono_label(DccIcons.SYMBOLS["expand"], "text_faint", DccTheme.FS_SMALL, 0)
	chev.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(chev)
	return bar

## Exactly one of the two panes is on screen. The bar exists only while the
## list is folded, so it is never a second copy of a row already visible.
func _set_phone_list_open(open: bool) -> void:
	if not _phone:
		return
	_phone_list_pane.visible = open
	_phone_list_bar.visible = not open
	if not open:
		var d := _faction(_selected)
		_phone_bar_name.text = String(d.get("name", "?")) if not d.is_empty() else "—"
		if not d.is_empty():
			(_phone_bar_banner as FactionBanner).configure(_selected, _color_of(d), 22)
		_phone_bar_sub.text = _phone_bar_sub_text(d)
		## Hidden, not blank, when there is nothing to say. A `Label` holding ""
		## still claims a line of the 52 dp row and would push the name off
		## centre for no information.
		_phone_bar_sub.visible = _phone_bar_sub.text != ""


## The `nav` sub for the folded bar: where this faction sits in the roster, and
## how much of the world it holds. `·`-separated in §6.6's own voice
## (`129384 · stages 01–07 · 5 d ago`).
##
## **The position is looked up, not assumed.** `_selected` is a faction *id* and
## the roster is an array; `civ_remove_faction` can leave the two out of step,
## and a bar that printed the id as an ordinal would be wrong exactly when the
## roster has been edited -- which is the only time anyone reads this window.
## When the id is not in the roster there is no position, so the clause is
## omitted rather than defaulted to a plausible `1 of n`.
func _phone_bar_sub_text(d: Dictionary) -> String:
	if d.is_empty():
		return ""
	var roster := bridge.get_factions()
	var parts: Array[String] = []
	for i in roster.size():
		if int((roster[i] as Dictionary).get("id", -1)) == _selected:
			parts.append("%d of %d" % [i + 1, roster.size()])
			break
	var n := int(d.get("settlement_count", 0))
	parts.append("%d settlement%s" % [n, "" if n == 1 else "s"])
	return " · ".join(parts)

## `select_faction`: the faction id to land on, or `-1` (the default) to reopen
## on whichever faction was last selected, exactly as every caller did before
## this parameter existed. It exists for the context card's CIVIL "Open <name>
## in roster" row (`MAP_CONTEXT_SCOPE.md` §4.3, CM-2 follow-ups), which already
## knows which faction controls the right-clicked cell (`sample_cell`'s
## `controlling_faction`). An id not in the roster is **ignored, not clamped**:
## selecting a neighbour would show the wrong faction as if it were the one asked
## for, so the window just opens where it last was. On the phone a landed-on
## faction opens its inspector directly -- the pick IS the navigation there, the
## same rule the list rows' own press follows -- rather than the master list.
##
## `tab`: one of `TAB_IDS`, or `""` (the default) for the tab last used this
## session -- Identity on the very first open. An id that is not a tab is
## treated exactly like `""`: it falls back rather than leaving the hub on a
## tab that does not exist. A faction id and a tab id are independent, so
## either may be given alone.
##
## `pair_with` (FH-6): the other party of a faction pair the caller was looking
## at -- the Civilization > Relationships "Every pair" rows and the dock card's
## "Open in Factions..." with a pair carried. The Relations tab marks that row.
## Honoured only when `select_faction` also landed (a pair needs its first
## party selected to mean anything) and only when it is a real faction id;
## anything else clears the mark, so a bare reopen never inherits the last pair.
##
## **Nothing O(cells) runs here any more.** Both engine passes used to be
## fetched on every open, in front of a window that might then be shown on
## Identity and never read either; they are now marked stale
## (`_mark_data_stale()`, so a roster that changed while the hub was hidden is
## re-read) and fetched by the tab that needs them.
func open(select_faction: int = -1, tab: String = "", pair_with: int = -1) -> void:
	## PC-7: every open follows again; the caller named what to show (or the last faction).
	ContextWindow.reset_on_open(self)
	_mark_data_stale()
	var landed := select_faction > 0 and not _faction(select_faction).is_empty()
	_pair = pair_with if (landed and pair_with > 0 and pair_with != select_faction) else -1
	if landed:
		## FR-02: flush a half-typed field against the faction it was typed for
		## before `_selected` moves, in case the hub was already up with a field
		## focused (the context card can re-open it onto another faction).
		_commit_focused_field()
		## Before `_rebuild()`, so the list highlight and the inspector are
		## built for the faction asked for, not rebuilt after.
		_selected = select_faction
	if TAB_IDS.has(tab):
		_tab = tab
	_rebuild()
	## Reopens on the master, the way a phone list screen does -- picking up
	## mid-inspector on a faction chosen in a previous session would hide the
	## only control that says which faction this is. A faction asked for BY ID
	## (`landed`) is not a previous session's choice: the caller named it, so
	## the phone shows its inspector.
	_set_phone_list_open(not landed)
	if not DccWidgets.phone_present(self, app):
		## PW-2: re-decides native versus docked now, so the global setting changed since `setup()`
		## (or the user's last button press) applies to this open. With the setting off and no manual
		## choice this leaves `force_native` false and changes nothing; a window already showing (a
		## re-open onto another faction) is left as it is.
		PopoutHost.prepare(self)
		popup_centered()
		## `AcceptDialog` sizes its content child once, at popup, from the
		## child's minimum -- and at that moment `_overview` (autowrap) has no
		## width yet, so it reports one glyph per line and the column came out
		## 2 602 px tall in a 620 px window: "+ Add faction" / "− Remove last"
		## sat 2 000 px below the frame and OK floated over the inspector.
		## Nothing re-runs that sizing when the label shrinks, so ask once
		## more after the first layout pass (measured: 2 602 -> 581).
		child_controls_changed.call_deferred()
		## PC-7's leftover: the open is a visit on the Back / Forward trail (`ContextNav`).
		ContextWindow.arrived(self, app)


## PC-7's leftover (`ContextNav`): what this window shows, for Back / Forward to put it back. The faction, the
## tab and the pair mark; whether it was pinned is kept too, so Back does not silently start following.
func context_state() -> Dictionary:
	return {"sel": _selected, "tab": _tab, "pair": _pair, "pinned": not ContextWindow.is_following(self)}


## Re-opens on a `context_state()`. Through `open()`, the one path that builds this window; the pin it had is put
## back after (an open follows again).
func context_restore(st: Dictionary) -> void:
	open(int(st.get("sel", -1)), String(st.get("tab", "")), int(st.get("pair", -1)))
	if bool(st.get("pinned", false)):
		ContextWindow.pin(self)


## The words for this visit on the trail: the faction it showed.
func context_label(st: Dictionary) -> String:
	var f := _faction(int(st.get("sel", -1)))
	return "Factions: %s" % String(f.get("name", "?")) if not f.is_empty() else "Factions"


## MS-1 S4.5 (`window_represent.gd`): what a class swap carries across the window's rebuild. Committed first, so a
## half-typed field lands on the faction it was typed for (FR-02, as `open()` does). The inspector's scroll is read from
## the pane that holds `_inspector_body`, the phone's one column or the desktop's detail pane. `_religion_edit_id` is not
## carried: an open religion editor is a held change (`held_changes()`), which makes a swap wait instead.
func represent_capture() -> Dictionary:
	if _inspector_body != null and is_instance_valid(_inspector_body) and visible:
		_commit_focused_field()
	return {"open": visible, "selected": _selected, "tab": _tab, "pair": _pair,
		"scroll": WindowRepresent.scroll_value(_inspector_body) if _inspector_body != null and is_instance_valid(_inspector_body) else 0}

## The other half, on the NEW window (built for the class the shell is in now). An open window opens onto the carried
## faction and tab (`open()`, which also reads `DccWidgets.phone_present()` for the new class); a closed one only has
## its selection and tab put back for its next open. A coroutine: the scroll waits for the new layout.
func represent_restore(bag: Dictionary) -> void:
	if bool(bag["open"]):
		open(int(bag["selected"]), String(bag["tab"]), int(bag["pair"]))
		await WindowRepresent.restore_scroll(_inspector_body, int(bag["scroll"]))
	else:
		_selected = int(bag["selected"])
		if TAB_IDS.has(String(bag["tab"])):
			_tab = String(bag["tab"])

## Set for the duration of a pane teardown. The inspector's name field commits
## on `focus_exited`, and removing a focused `Control` from the tree fires that
## signal **synchronously** -- so a rebuild was itself an "edit"
## (`GUI_GAP_REGISTER.md` FR-02). Measured before it was believed: with
## Aurelia's name field focused, clicking Veldmark in the list left the roster
## reading `1:Aurelia, 2:Aurelia` -- `_selected` is reassigned before
## `_rebuild_inspector()`, so the dying field's text was written to the faction
## the user had just switched TO.
var _rebuilding := false

## Remove and free every child of `node` with `_rebuilding` held true, so a
## focused field's `focus_exited` commit cannot fire against the dying form
## (FR-02). Restores the previous flag value rather than forcing it false, so a
## nested clear inside an outer rebuild keeps the outer guard.
func _clear(node: Control) -> void:
	var was := _rebuilding
	_rebuilding = true
	for c in node.get_children():
		node.remove_child(c)
		c.queue_free()
	_rebuilding = was

## Commit whatever the inspector's focused field holds **before** the caller
## changes `_selected`, so a half-typed rename lands on the faction it was
## typed for rather than being dropped by the guard above. Returns having
## released focus, which is what makes the `focus_exited` commit fire here,
## against the right id, instead of during the teardown.
func _commit_focused_field() -> void:
	var vp := _inspector_body.get_viewport()
	if vp == null:
		return
	var fo := vp.gui_get_focus_owner()
	if fo != null and _inspector_body.is_ancestor_of(fo):
		fo.release_focus()


## Redraw all three parts from the engine: the world overview, the faction
## list and the selected faction's inspector. The full-refresh entry point; the
## narrower `_rebuild_*` calls exist for edits that cannot move the others.
func _rebuild() -> void:
	## PC-10: on a detached module host the panel redraws instead (`module_refresh`).
	if module_refresh.is_valid():
		module_refresh.call()
		return
	_rebuild_overview()
	_rebuild_list()
	_rebuild_inspector()

## FH-5: an edit made OUTSIDE this window moved what it shows -- the Place
## editor's Polity picker repaints claims and moves a settlement between
## factions (`civilization_workspace.gd::_on_polity_moved`). Unlike
## `_on_world_changed` it keeps `_selected` and the active tab: the roster is
## the same roster, only its numbers moved. The O(cells) caches are marked
## stale so the Territory tab re-takes them; any focused field is committed
## against the faction it was typed for first (FR-02), and `_rebuild()`'s
## `_clear()` teardown runs under the `_rebuilding` guard as every rebuild does.
func refresh_after_edit() -> void:
	_commit_focused_field()
	_mark_data_stale()
	_rebuild()


# -- PC-7: following the selection and the year (`context_window.gd`) ---------------------------

## PC-7. Called by `ContextWindow` when the selection moves while this roster is visible and
## FOLLOWING: shows the selection's faction (`DccApp.current_faction()`: the faction itself, or for a
## settlement the faction holding it at the shown year). A selection with no faction (a landmark, a
## conflict, nothing) leaves the roster where it is: there is nothing to follow to, and showing no
## faction would hide the list's own subject. Keeps the tab, like a pick in the list. A focused field
## is committed first, against the faction it was typed for (FR-02, the shipped switch path).
func follow_selection(_sel: Dictionary) -> void:
	var fid: int = app.current_faction() if app != null else -1
	if fid <= 0 or fid == _selected or _faction(fid).is_empty():
		return
	_commit_focused_field()
	_selected = fid
	_pair = -1
	_mark_data_stale()
	_rebuild()

## PC-7. What this roster holds that a follow would discard: an open religion editor (its fields are
## written only by its Save, so a rebuild for another faction would drop them). `""` when nothing.
func held_changes() -> String:
	return "an open religion editor" if _religion_edit_id != -1 else ""

## PC-7. The user agreed to follow (`ContextWindow.follow()` asked): closes the religion editor.
func discard_held_changes() -> void:
	_religion_edit_id = -1

## True while a year refresh is queued for the next idle frame, so a scrub or ▶ Animate, which move
## the year many times a second, redraw the roster once per frame rather than once per step.
var _year_refresh_queued := false

## PC-7. `timeline_changed`: queues one redraw (see `_year_refresh_queued`). Ignored while hidden (the
## next open re-reads) and while a generation runs (the engine is the worker's; `generation_finished`
## redraws).
func _on_year_moved() -> void:
	if not visible or _year_refresh_queued:
		return
	_year_refresh_queued = true
	_year_refresh.call_deferred()

## PC-7. The queued year redraw. A following roster whose selection is a settlement first moves to the
## faction holding it now (the holder can change with the year). A field the user is typing in is not
## torn down: the redraw waits until it gives up the focus (`ContextWindow.defer_while_typing()`).
func _year_refresh() -> void:
	_year_refresh_queued = false
	if not visible or bridge == null or bool(bridge.generating):
		return
	ContextWindow.defer_while_typing(self, func() -> void:
		if ContextWindow.is_following(self) and held_changes() == "" and app != null \
				and String(app.selection.get("kind", "")) == "settlement":
			var fid: int = app.current_faction()
			if fid > 0 and not _faction(fid).is_empty():
				_selected = fid
		_mark_data_stale()
		_rebuild())


# -- World overview (`_civRenderFactionsWorldOverview`) ----------------------

## Redraws the world summary paragraph at the top of the window from `bridge.get_factions()`:
## faction count, total population and settlements, claimed cells, the agrarian land line and the
## largest faction. `claimed_cells` is omitted by the engine while the claim grid is unknown, so the total
## then shows a dash plus `NO_CLAIM_GRID` rather than a sum of the rows that carry it. With no world it
## shows a "Generate a world" prompt.
func _rebuild_overview() -> void:
	## PC-10: on a detached module host the panel redraws instead (`module_refresh`).
	if module_refresh.is_valid():
		module_refresh.call()
		return
	var factions := bridge.get_factions()
	if factions.is_empty():
		_overview.text = NO_FACTIONS if bridge.has_world else "Generate a world to see a faction summary here."
		return
	var total_pop := 0
	var total_settle := 0
	var total_cells := 0
	## `claimed_cells` is omitted, not `0`, while the claim grid is unknown
	## (`get_factions()`' own doc) -- so the total is a dash, not a sum of the
	## rows that happen to carry it.
	var cells_known := true
	var top_name := ""
	var top_pop := -1
	for f in factions:
		var d: Dictionary = f
		var pop := int(d.get("population", 0))
		total_pop += pop
		total_settle += int(d.get("settlement_count", 0))
		if d.has("claimed_cells"):
			total_cells += int(d["claimed_cells"])
		else:
			cells_known = false
		if pop > top_pop:
			top_pop = pop
			top_name = String(d.get("name", "?"))
	var agr := bridge.civ_agrarian_regional_total()
	var land_line := ""
	if not agr.is_empty():
		land_line = "  ·  Land sustains ≈ %s across %s km²" % [
			_thousands(int(agr.get("sustains", 0))), _thousands(int(agr.get("land_km2", 0)))]
	var cells_text := ("%d claimed cells" % total_cells) if cells_known else "claimed cells —"
	_overview.text = "%d factions  ·  %s total settled population  ·  %d settlements  ·  %s%s\nLargest by population: %s (%s)" % [
		factions.size(), _thousands(total_pop), total_settle, cells_text, land_line,
		top_name, _thousands(top_pop)]
	if not cells_known:
		_overview.text += "\n" + NO_CLAIM_GRID


# -- Faction list (`_civRenderFactionList`) ---------------------------------

## Rebuilds the faction list: a banner plus one button per faction, the selected row
## outlined. A press commits any pending inspector edit (`_commit_focused_field`), selects that faction,
## clears the marked pair, rebuilds list and inspector and, on phone, navigates to the inspector. An empty
## world shows a note pointing at `DccShell.new_world_route()`.
## Ruling GI (owner 2026-11-21) removed F2's floor of one faction: every faction may be deleted
## (`FactionRoster::remove_last` refuses only Unclaimed). The button is disabled only when none is
## left, and says so on itself. Run from `_rebuild_list`, because the row is built once, before any
## world exists, and the count it reads changes with every Add and Remove.
func _sync_remove_button() -> void:
	if _remove_btn == null:
		return
	var none_left: bool = bridge.civ_faction_count() <= 0
	_remove_btn.disabled = none_left
	_remove_btn.tooltip_text = ("No faction is left to remove: every settlement is loose and keeps its own garrison. "
		+ "+ Add faction makes one.") if none_left else "Removes the highest-numbered faction; its settlements and territory become Unclaimed."


## Rebuilds the faction list: one row per faction with its banner, name, settlement count and population, the selected
## one drawn as the selected-row shape. With no factions it says why (no world, or none). On a detached module host it
## redraws that host's panel instead and returns.
func _rebuild_list() -> void:
	_sync_remove_button()
	## PC-10: on a detached module host the panel redraws instead (`module_refresh`).
	if module_refresh.is_valid():
		module_refresh.call()
		return
	_clear(_list_body)
	var factions := bridge.get_factions()
	if factions.is_empty():
		if bridge.has_world:
			DccWidgets.note(_list_body, NO_FACTIONS)
		else:
			DccWidgets.note(_list_body, "No world generated -- %s to begin."
				% DccShell.new_world_route())
		return
	for f in factions:
		var d: Dictionary = f
		var fid := int(d.get("id", 1))
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 6)
		## The banner is a `Control` with its own `_draw()`, so it goes
		## beside the button rather than into `Button.icon` (which wants a
		## `Texture2D` and would need a `SubViewport` round trip to get one).
		var banner := FactionBanner.new()
		banner.configure(fid, _color_of(d), 22)
		row.add_child(banner)
		var b := Button.new()
		b.flat = true
		b.focus_mode = Control.FOCUS_NONE
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.custom_minimum_size.y = 30
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		b.text = "%s — %d settlements, %s pop" % [
			String(d.get("name", "?")), int(d.get("settlement_count", 0)),
			_thousands(int(d.get("population", 0)))]
		if fid == _selected:
			## `flat` has to come off for the same reason `layers_popover.gd`'s own
			## active row does: a flat `Button` skips `normal`/`hover`/`pressed`
			## entirely, so this override -- `DccTheme.flat(c("sunken"))`, alone on
			## "normal" -- had never drawn. This window has no canvas of its own
			## (`design/dcc-environment-2026-08-31/README.md` names it undrawn), so
			## the derived treatment is `DccTheme.outline()`'s own documented
			## "selected row" shape -- accent-outlined, `accent_wash` fill -- the
			## same one `browse_dialog.gd`'s `_paint_row()` already uses for its
			## selected folder row, rather than the layers popover's solid-accent
			## slab, which `GUI_GAP_REGISTER.md` §48 (DS-02) found to be the
			## canvas's *one* deliberate full-fill surface, not a general pattern.
			b.flat = false
			var slab := DccTheme.outline("accent", "accent_wash")
			for sb_name in ["normal", "hover", "pressed"]:
				b.add_theme_stylebox_override(sb_name, slab)
			for color_key in ["font_color", "font_hover_color", "font_pressed_color"]:
				b.add_theme_color_override(color_key, DccTheme.c("text_bright"))
		b.pressed.connect(func():
			## FR-02: flush the inspector's pending edit against the faction it
			## was typed for, before `_selected` moves. These list rows are
			## `FOCUS_NONE`, so without this the name field keeps focus right up
			## until `_rebuild_inspector()` frees it -- under the new id.
			_commit_focused_field()
			_selected = fid
			## A pair marked for the previous faction is not this one's (FH-6).
			_pair = -1
			_rebuild_list()
			_rebuild_inspector()
			## Phone: the pick IS the navigation. Desktop leaves both panes up.
			_set_phone_list_open(false))
		row.add_child(b)
		_list_body.add_child(row)
	## `_set_field("name")` rebuilds this list on its own, so it needs its own
	## fit rather than relying on the inspector's.
	if _phone:
		app.phone_fit(_list_body, 1.0)


# -- Inspector (`_civPopulateFactionEditor`) --------------------------------

## Rebuilds the **visible tab** for the current faction and invalidates every
## other tab. This is the whole teardown, so it runs under `_clear()`'s
## `_rebuilding` guard (FR-02) and nothing built here is reachable from a
## previous faction's pane. It is also what a probe or a caller means by "redraw
## the inspector"; it never builds a tab that is not on screen.
func _rebuild_inspector() -> void:
	## PC-10: on a detached module host the panel redraws instead (`module_refresh`).
	if module_refresh.is_valid():
		module_refresh.call()
		return
	_clear(_inspector_body)
	_tab_panes.clear()
	_show_active_tab()


## Makes `_tab`'s pane the visible one, building it first if it has not been
## built since the last invalidation, and restyles the strip. Hiding a pane is
## safe against FR-02 because `_select_tab()` has already released any focus
## inside it; this function must never be the first to do so.
func _show_active_tab() -> void:
	var d := _faction(_selected)
	if d.is_empty():
		## No world (or an id the roster no longer holds): one note, whatever the
		## tab. Cleared with the guard so a stale pane cannot commit into it.
		_clear(_inspector_body)
		_tab_panes.clear()
		## Ruling GI: a world with every faction deleted says what it is, not "select".
		DccWidgets.note(_inspector_body, NO_FACTIONS if bridge.has_world and bridge.civ_faction_count() <= 0 else "Select a faction.")
		_style_tab_buttons()
		return
	for id in _tab_panes:
		(_tab_panes[id] as Control).visible = (id == _tab)
	if not _tab_panes.has(_tab):
		_tab_panes[_tab] = _build_tab_pane(_tab, d)
	_style_tab_buttons()
	## The panes are rebuilt from scratch on a switch, so the touch fit is
	## re-applied over the window each time; idempotent, per `DccShell.phone_fit`.
	if _phone:
		app.phone_fit(self, 1.0)


## Builds one tab's pane and adds it to `_inspector_body`. Every tab is
## guaranteed a non-empty pane: a builder that has nothing to say for this
## faction (the Military block returns nothing for a faction with no row) gets
## a plain note instead of a blank tab, because a blank page reads as a broken
## one. Never builds more than the tab it is asked for.
func _build_tab_pane(id: String, d: Dictionary) -> VBoxContainer:
	var pane := VBoxContainer.new()
	pane.name = "Pane_" + id
	pane.add_theme_constant_override("separation", 4)
	pane.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_inspector_body.add_child(pane)
	match id:
		"identity":
			_build_tab_identity(pane, d)
		"territory":
			_build_tab_territory(pane, d)
		"settlements":
			_build_settlement_sublist(pane)
		"economy":
			_build_tab_economy(pane)
		"military":
			_build_military_block(pane)
		"relations":
			_build_tab_relations(pane)
		"history":
			_build_tab_history(pane)
	if pane.get_child_count() == 0:
		DccWidgets.note(pane, "Nothing to show for this faction on this tab.")
	return pane


## The Economy tab's content: the readout, the currency, the tariffs and the gaps. One function
## because two hosts call it: this window's `_build_tab_pane()` and the Context panel's Economy module
## (`context_modules.gd::build_economy`, PC-10).
func _build_tab_economy(pane: Control) -> void:
	_build_economy_readout(pane)
	_build_currency(pane)
	_build_tariffs(pane)
	_build_gaps(pane)


## The Identity tab: the faction's banner and name, then the five identity
## rows, with the **Culture profile card** (FH-2, `_build_culture_card`) hung
## directly under the Culture picker, and the **Default settlement type** picker
## (FH-3, `_default_type_choice`) as the last row. The first five moved verbatim
## out of the old single-scroll inspector; the head's name field still commits on
## `focus_exited` unless `_rebuilding` (FR-02).
func _build_tab_identity(pane: VBoxContainer, d: Dictionary) -> void:
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	_head_banner = FactionBanner.new()
	_head_banner.configure(_selected, _color_of(d), 48)
	head.add_child(_head_banner)
	var name_edit := LineEdit.new()
	name_edit.text = String(d.get("name", ""))
	name_edit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	name_edit.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	name_edit.text_submitted.connect(func(t: String): _set_field("name", t))
	## Guarded against its own teardown -- see `_rebuilding` (FR-02).
	name_edit.focus_exited.connect(func():
		if _rebuilding:
			return
		_set_field("name", name_edit.text))
	head.add_child(name_edit)
	pane.add_child(head)

	var sec := DccWidgets.section(pane, "Identity")
	_colour_row(sec, d)
	_government_choice(sec, d)
	_culture_choice(sec, String(d.get("culture", "common")))
	_build_culture_card(sec, String(d.get("culture", "common")))
	_religion_choice(sec, d)
	_religious_policy_choice(sec, d)
	_build_religion_library(sec)
	_ag_tech_choice(sec, String(d.get("ag_tech", "traditionalAgrarian")))
	_default_type_choice(sec)
	_build_identity_paint_notes(sec)


## FH-9: the two pieces of the CIVIL dock's old "Identity colour" and "Not built"
## sections that the colour row above does not already say, moved here when that
## category collapsed to one "Open factions..." button (`FACTION_HUB_DESIGN.md`
## FH-9). Both are pointers, not controls, and neither changes behaviour:
## - which colour a faction *is* is set above; **how heavily the wash is laid on
##   belongs to Cartography** (v3's own split), so the row routes there with the
##   same `select_domain_category` call the dock row made. It closes this window
##   first, like every other hand-off from it, or the category would switch
##   behind an open window (modal on the phone and the tablet; on the desktop,
##   since PC-7, a non-blocking one that still draws over the dock).
## - the faction **emblem** (`GUI_GAP_REGISTER.md` CV-21) is unbuilt, and the
##   note says what is missing rather than offering an image slot nothing reads.
func _build_identity_paint_notes(sec: Control) -> void:
	var paint := DccWidgets.action(sec, "How heavily it paints → Cartography ▸ Feature style", func():
		hide()
		app.select_domain_category("cartography", "Feature style"))
	paint.name = "PaintLink"
	paint.alignment = HORIZONTAL_ALIGNMENT_LEFT
	paint.tooltip_text = "Which colour a faction is belongs here; how heavily the wash is laid on belongs to CARTO."
	DccWidgets.note(sec,
		"Not built: a faction emblem. The banner is drawn from the faction's id and colour -- a "
		+ "fixed composition, driven by the faction id and its "
		+ "colour -- and there is no way to attach an image or an asset-library "
		+ "piece as an authored emblem.").name = "EmblemNotBuilt"


## The Relations tab (FH-6, `FACTION_HUB_DESIGN.md` §3.6): the pairs this
## faction is a party to, the Faith group, and one honest line saying what is
## not built.
##
## **Read-only by construction.** Standing is derived per call by
## `cartalith_civ::relations` and stored nowhere, so there is nothing here to
## edit; the tariff on each row is a MENTION, never a control (owner decision 3:
## tariffs are edited on the Economy tab only, where the `Tariff_<id>` fields
## live). **Must stay treaty-free and war-free until a model backs it** -- a
## control for something the engine cannot do is a lie the shell would be
## telling. Builds only this tab; the pair list is behind
## `DccWidgets.fill_when_visible` because `civ_faction_relations()` is O(cells)
## (`_ensure_relations()`).
func _build_tab_relations(pane: VBoxContainer) -> void:
	var sec := DccWidgets.section(pane, "Relations")
	var body := VBoxContainer.new()
	body.name = "RelationsBody"
	body.add_theme_constant_override("separation", 6)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sec.add_child(body)
	DccWidgets.fill_when_visible(body, _fill_relations_body.bind(body))
	_build_faith_group(pane)
	var dip := DccWidgets.section(pane, "Diplomacy")
	var line := DccWidgets.note(dip,
		"Diplomacy: not built. There are no treaties, alliances, vassalage or war "
		+ "declarations to make, and nothing changes over time -- standing is a derived "
		+ "reading of the world as it is, recomputed on every open and stored nowhere.")
	line.name = "DiplomacyNotBuilt"


## Fills the pair list from the cache. **Self-contained** (clears its own body
## first), as `DccWidgets.fill_when_visible`'s contract requires, and reads the
## engine only through `_ensure_relations()`.
##
## Rows are ordered by standing, highest first, with a pair whose standing is
## unknown (no claim grid) last and ties broken by the other party's id so two
## reads of one world draw the same order. The pair `_pair` names is marked,
## never moved: the reader keeps their place in the list.
func _fill_relations_body(body: VBoxContainer) -> void:
	if not is_instance_valid(body):
		return
	_clear(body)
	_ensure_relations()
	if _selected <= 0:
		DccWidgets.note(body, "Unclaimed is not a party to any relation: a relation needs two factions with a government.")
		return
	var mine: Array = []
	for p in _relations:
		var d: Dictionary = p
		if int(d.get("a", -1)) == _selected or int(d.get("b", -1)) == _selected:
			mine.append(d)
	if mine.is_empty():
		DccWidgets.note(body,
			"No other faction to stand with or against. A relation needs two parties; add one with + Add faction.")
		return
	mine.sort_custom(func(x, y):
		## -2.0 sits below the engine's own -1..1 range, so an unknown standing
		## sorts last without being mistaken for a real value.
		var vx := float(x.get("value", -2.0))
		var vy := float(y.get("value", -2.0))
		if vx != vy:
			return vx > vy
		return _other_party(x) < _other_party(y))
	var claims_absent := false
	for d in mine:
		var other := _other_party(d)
		var other_name := String(d.get("b_name", "?")) if int(d.get("a", -1)) == _selected \
			else String(d.get("a_name", "?"))
		if String(d.get("absent", "")) == "no_claim_grid":
			claims_absent = true
		_relation_card(body, d, other, other_name)
	if claims_absent:
		DccWidgets.note(body, NO_CLAIM_GRID)
	DccWidgets.note(body,
		"Derived, not simulated: shared culture, shared or opposed faith, what each side lacks "
		+ "that the other exports, and friction along a shared border. Civilization ▸ "
		+ "Relationships lists every pair.")
	if _phone:
		## The body is filled after the tab's own fit when the fill was deferred
		## to first visibility, so the 44 px floor is applied here too
		## (`phone_fit` is idempotent by meta).
		app.phone_fit(body, 1.0)


## The id of the party of `d` that is not the selected faction.
func _other_party(d: Dictionary) -> int:
	return int(d.get("b", -1)) if int(d.get("a", -1)) == _selected else int(d.get("a", -1))


## One pair: swatch, name, standing score and stance chip (the Right dock's
## Faction > Relations row, `right_dock.gd::_relation_row`, in the hub's idiom),
## the four terms, and the read-only tariff mention with its link to Economy.
##
## Wording is the dock's and Civilization > Relationships': the stance word is
## the engine's own (`FactionRelation::stance`, the band `stance_for()` puts
## the score in), so this invents no label; the term weights 30/20/25 are
## `cartalith_civ::relations`' own, as `right_dock.gd::_build_faction_relations`
## prints them. A pair with no claim grid (`absent == "no_claim_grid"`) carries
## no value or stance, so both read "—" and the unknown terms are named, never
## zeroed (`MISTAKES.md`: never encode "no value" as a plausible value).
##
## The marked pair (`_pair`) is drawn on an accent-wash panel with the dock's
## own "▸ " prefix; `set_meta("marked", true)` is for the probe.
func _relation_card(parent: Control, d: Dictionary, other: int, other_name: String) -> void:
	var marked := other == _pair
	var absent := String(d.get("absent", "")) == "no_claim_grid"
	var card := PanelContainer.new()
	card.name = "Relation_%d" % other
	card.set_meta("marked", marked)
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	if marked:
		card.add_theme_stylebox_override("panel", DccWidgets.box("accent", "accent_wash", 8, 4))
	else:
		var sb := StyleBoxEmpty.new()
		sb.content_margin_left = 8
		sb.content_margin_right = 8
		sb.content_margin_top = 4
		sb.content_margin_bottom = 4
		card.add_theme_stylebox_override("panel", sb)
	parent.add_child(card)
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 3)
	card.add_child(v)

	var terms_known := "culture %+d · faith %+d" % [
		int(round(30.0 * float(d.get("culture_term", 0.0)))),
		int(round(20.0 * float(d.get("religion_term", 0.0))))]
	var terms: String
	if absent:
		terms = "%s · border, trade and rivalry unknown (no claim grid)" % terms_known
	else:
		terms = "Border %d cells (%d%% of the widest on this map) · %s · trade %+d · rivalry %d%%" % [
			int(d.get("border_cells", 0)),
			int(round(100.0 * float(d.get("border_fraction", 0.0)))),
			terms_known,
			int(round(25.0 * float(d.get("trade_term", 0.0)))),
			int(round(100.0 * float(d.get("rivalry_term", 0.0))))]
	card.tooltip_text = terms + ("" if absent else
		". The stance label is just the standing score sorted into a named range, not a separate fact.")

	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 9)
	head.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.add_child(head)
	var other_row := _faction(other)
	var sw := ColorRect.new()
	sw.custom_minimum_size = Vector2(11, 11)
	sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	## No roster row means no colour -- the dock's own inset rather than a
	## plausible black (the dock's `_relation_row` does the same).
	sw.color = _color_of(other_row) if not other_row.is_empty() else DccTheme.c("sunken")
	head.add_child(sw)
	var n := DccTheme.mono_label(("▸ %s" % other_name) if marked else other_name,
		"accent" if marked else "text_secondary", DccTheme.FS_SMALL)
	n.name = "RelationName"
	n.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	n.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
	head.add_child(n)
	var score := DccTheme.mono_label(
		"—" if absent else "%+d" % int(round(100.0 * float(d.get("value", 0.0)))),
		"text_ghost", DccTheme.FS_MICRO)
	score.name = "RelationScore"
	score.custom_minimum_size.x = 26
	score.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	head.add_child(score)
	if absent:
		## No stance to draw: a chip reading "NEUTRAL" would be the plausible
		## value an unknown standing must never become.
		var dash := DccTheme.mono_label("—", "text_ghost", DccTheme.FS_MICRO)
		dash.name = "RelationStance"
		head.add_child(dash)
	else:
		var chip := _stance_chip(head, String(d.get("stance", "neutral")))
		chip.name = "RelationStance"

	var tl := DccWidgets.note(v, terms)
	tl.name = "RelationTerms"

	## The tariff mention. **Direction:** `civ_trade_tariff(importer, exporter)`
	## is the rate the importer's customs levies on goods arriving from the
	## exporter (`Tariff` is stored on the importer's row). So the selected
	## faction's own rate -- "charges X on goods from B" -- is
	## `civ_trade_tariff(_selected, other)`, and the other's rate on the selected
	## faction's goods -- "B charges Y on yours" -- is `civ_trade_tariff(other,
	## _selected)`. Read-only: the only editor is the Economy tab's `Tariff_<id>`.
	var trow := HBoxContainer.new()
	trow.add_theme_constant_override("separation", 8)
	trow.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	v.add_child(trow)
	var tt := DccWidgets.note(trow, _tariff_mention(
		bridge.civ_trade_tariff(_selected, other), other_name,
		bridge.civ_trade_tariff(other, _selected)))
	tt.name = "RelationTariff"
	tt.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var link := DccWidgets.chip(trow, "Economy", func(): _select_tab("economy"))
	link.name = "EconomyLink"
	link.tooltip_text = "Tariffs are edited on this faction's Economy tab. Nothing is edited here."


## "Charges X% on goods from B · B charges Y% on yours". `charges` is the
## selected faction's own rate on the other's goods, `charged` the other's rate
## on the selected faction's goods -- see `_relation_card` for which engine call
## is which. A rate of 0 (or below) reads "0%": the engine's own encoding for
## "no tariff" (`set_tariff`'s doc).
static func _tariff_mention(charges: float, other_name: String, charged: float) -> String:
	return "Charges %s%% on goods from %s · %s charges %s%% on yours" % [
		_tariff_pct(charges), other_name, other_name, _tariff_pct(charged)]


## A fraction `0..=1` as a percentage for prose: whole numbers without a
## decimal point ("15"), anything else to one place ("12.5"), none as "0". Not
## `_tariff_text()`, which is the edit field's text and keeps `String.num`'s
## trailing ".0" ("15.0") that reads oddly mid-sentence.
static func _tariff_pct(rate: float) -> String:
	if rate <= 0.0:
		return "0"
	var pct := rate * 100.0
	return "%d" % int(round(pct)) if absf(pct - round(pct)) < 0.05 else "%.1f" % pct


## The pill the stance word sits in -- `right_dock.gd::_stance_chip`'s shape,
## drawn from the dock's own `RightDock.STANCE_INK` table so the word-to-ink
## mapping has one home. The word is the engine's; only the ink is decided there.
func _stance_chip(parent: Control, stance: String) -> Label:
	var ink := String(RightDock.STANCE_INK.get(stance, "text_dim"))
	var bg := DccTheme.c("sunken")
	if ink == "accent":
		bg = DccTheme.c("accent_wash_2")
	elif ink != "text_dim":
		bg = Color(DccTheme.c(ink), 0.16)
	var l := DccTheme.mono_label(stance.to_upper(), ink, DccTheme.FS_MICRO, 1)
	var sb := DccTheme.flat(bg, 999)
	sb.content_margin_left = 8
	sb.content_margin_right = 8
	sb.content_margin_top = 2
	sb.content_margin_bottom = 2
	l.add_theme_stylebox_override("normal", sb)
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	parent.add_child(l)
	return l


## The Faith group (FH-6): which faiths the people of THIS faction's settlements
## hold, read off `bridge.settlements()` -- the same data path as Civilization >
## Religion's BY FACTION rows (`civilization_workspace.gd::_religion_by_faction`
## / `_religion_faction_row`), whose static formatters it reuses so a share
## cannot print two ways.
##
## **Never runs the model.** The `religion` / `adherents` keys exist only after
## `civ_belief_run` (`CivData::belief` is built on demand; saved with the project since Ruling EA item 1), so a
## world nobody has run reads "not run" here, with the Run button the Religion
## category also offers; opening this tab calls nothing heavy. The button emits
## `belief_run_requested` and the workspace's `_religion_run` does the run, so
## its status line and the overlay stay in step. A discarded layer (a settlement
## or religion edit) looks identical to a never-run one from here -- the status
## that tells them apart is the workspace's -- so the prose names both.
##
## Dashed with a reason, never zero: no settlements, and population 0, are two
## different absences (`_religion_faction_row`).
func _build_faith_group(pane: VBoxContainer) -> void:
	var sec := DccWidgets.section(pane, "Faith")
	sec.name = "FaithBody"
	var places := bridge.settlements()
	var mine: Array = []
	var any_key := false
	for p in places:
		var d: Dictionary = p
		if d.has("religion"):
			any_key = true
		if int(d.get("faction", 0)) == _selected:
			mine.append(d)
	var row := _faction(_selected)
	var state_rel := String(row.get("religion", "")).strip_edges()
	var head := DccWidgets.note(sec, "%s — state religion %s · %d settlement%s" % [
		String(row.get("name", "?")),
		"—" if state_rel.is_empty() else CivilizationWorkspace._faction_religion_label(row),
		mine.size(), "" if mine.size() == 1 else "s"])
	head.name = "FaithHead"

	if not bridge.has_belief_api():
		DccWidgets.note(sec,
			"Faith readouts are not available in this version of Cartalith. "
			+ "Update Cartalith to see them.")
		return
	if places.is_empty():
		DccWidgets.note(sec, "No settlements -- generate a world first.")
		return
	if not any_key:
		var nr := DccWidgets.note(sec,
			"The belief model has not been run in this world, or its last run was discarded when "
			+ "a settlement, faction or religion changed. A run is saved with the world; "
			+ "running it is deterministic, so the same world reproduces the same adherence.")
		nr.name = "FaithNotRun"
		_faith_run_button(sec)
		return

	var counts := {}
	var counted := 0
	for d in mine:
		if int((d as Dictionary).get("population", 0)) > 0:
			counted += 1
		var ad: Dictionary = (d as Dictionary).get("adherents", {})
		for k in ad.keys():
			counts[k] = int(counts.get(k, 0)) + int(ad[k])
	var total := 0
	for k in counts.keys():
		total += int(counts[k])
	if mine.is_empty():
		DccWidgets.note(sec, "— no settlements, so no population to hold a faith").name = "FaithNone"
	elif total == 0:
		DccWidgets.note(sec, "— no adherents to count (population 0); the shares exist, the head-counts round to nobody").name = "FaithNone"
	else:
		var parts := PackedStringArray()
		for r in CivilizationWorkspace._religion_sorted(counts):
			parts.append("%s %s %s" % [CivilizationWorkspace._religion_swatch_glyph(r[1]),
				CivilizationWorkspace._religion_label(r[1]),
				CivilizationWorkspace._religion_pct(r[0], total)])
		var comp := DccWidgets.note(sec, "%s people · %s" % [_thousands(total), " · ".join(parts)])
		comp.name = "FaithComposition"
		if counted < mine.size():
			DccWidgets.note(sec, "— from %d of its %d settlements; the other %d have no population to count"
				% [counted, mine.size(), mine.size() - counted])
		var lead := CivilizationWorkspace._religion_faction_plurality(counts)
		if not state_rel.is_empty() and lead != state_rel:
			DccWidgets.note(sec, "Its state religion is %s; %s leads its people."
				% [CivilizationWorkspace._faction_religion_label(row), CivilizationWorkspace._religion_label(lead)])
	_faith_run_button(sec)


## The Faith group's one action. Present whenever the model can be run, because
## a second press continues a live run (the Religion category's own tooltip).
## Emits `belief_run_requested` -- the run itself is the workspace's -- then
## rebuilds this tab so the readout shows the result. FR-02: the focused field
## is committed first; the rebuild goes through `_drop_panes()`'s guard.
func _faith_run_button(sec: Control) -> void:
	var run := DccWidgets.action(sec, "Run belief model", func():
		_commit_focused_field()
		belief_run_requested.emit()
		_drop_panes()
		_show_active_tab())
	run.name = "RunBelief"
	run.alignment = HORIZONTAL_ALIGNMENT_LEFT
	run.tooltip_text = "Seeds the faith layer from the faction roster if it is missing or stale, then runs the Civilization > Religion category's year count (default 50). A second press continues rather than restarting. Nothing is written to the save file."


# -- Economy tab: the per-faction readout (FH-6) ------------------------------

## The Economy tab's top block: this faction's food, surplus, strategic
## resources, exports and imports, from `civ_faction_economy()` -- the same row
## Civilization > Economy > By faction draws, filtered to the selection, in its
## wording. Read-only; Currency and Tariffs below it are unchanged.
##
## The body is behind `DccWidgets.fill_when_visible` (the call is O(cells), see
## `_ensure_economy()`) and the "Trade flows" link closes the modal on the way,
## the same shape the Military and Settlements links use -- leaving a roster
## window open over the category it just sent the reader to would hide it.
func _build_economy_readout(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Economy")
	var body := VBoxContainer.new()
	body.name = "EconomyReadout"
	body.add_theme_constant_override("separation", 2)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sec.add_child(body)
	DccWidgets.fill_when_visible(body, _fill_economy_readout.bind(body))
	var go := DccWidgets.action(sec, "Trade flows →", func():
		hide()
		app.select_domain_category("civilization", "Economy"))
	go.name = "TradeFlowsLink"
	go.alignment = HORIZONTAL_ALIGNMENT_LEFT
	go.tooltip_text = "Closes this window and opens Civilization ▸ Economy, where the trade match and every faction's flows are."


## Fills `EconomyReadout` from the cache; self-contained (clears first). With no
## claim grid the engine omits every claimed-cell figure (`absent` ==
## `"no_claim_grid"`), so only the population is given and the rest is dashed
## with `NO_CLAIM_GRID` -- never a zero a reader would take for an answer.
func _fill_economy_readout(body: VBoxContainer) -> void:
	if not is_instance_valid(body):
		return
	_clear(body)
	_ensure_economy()
	var row := {}
	for r in _economy_rows:
		if int((r as Dictionary).get("faction", -1)) == _selected:
			row = r
	if row.is_empty():
		DccWidgets.note(body,
			"—   The engine has no economy figures for this faction: Unclaimed has none, and there are "
			+ "none before a world is generated or for a project opened without its civilisation layer.")
		return
	if String(row.get("absent", "")) == "no_claim_grid":
		DccWidgets.note(body, "%s people. Territory, food and resources: —" % _thousands(int(float(row.get("pop", 0.0))))).name = "EconomyFigures"
		DccWidgets.note(body, NO_CLAIM_GRID)
		return
	var surplus := float(row.get("food_surplus", 0.0))
	## The sign is the whole point of the pair, so it is said in words rather
	## than left as a leading minus (`_fill_faction_economy`'s own reasoning).
	var verdict := "feeds itself with %s to spare" % _thousands(int(surplus))
	if surplus < 0.0:
		verdict = "short by %s" % _thousands(int(-surplus))
	var fig := DccWidgets.note(body, "%s, %s people · food capacity %s · %s." % [
		DccUnits.format_area(float(row.get("territory_km2", 0.0))),
		_thousands(int(float(row.get("pop", 0.0)))),
		_thousands(int(float(row.get("food_capacity", 0.0)))), verdict])
	fig.name = "EconomyFigures"
	var strat := _join_keys(row.get("strategic", []))
	var ex := _join_keys(row.get("exports", []))
	var im := _join_keys(row.get("imports", []))
	var res := DccWidgets.note(body, "Strategic: %s.  Exports: %s.  Imports: %s." % [
		"none" if strat.is_empty() else strat, "none" if ex.is_empty() else ex,
		"none" if im.is_empty() else im])
	res.name = "EconomyResources"
	if _phone:
		app.phone_fit(body, 1.0)


## `PackedStringArray` or `Array` of keys -> "a, b, c" (empty string when none).
## The engine hands a `PackedStringArray`; the `[]` default is a plain `Array`,
## so both shapes arrive and a loop is the one form that takes either.
static func _join_keys(v: Variant) -> String:
	var out := PackedStringArray()
	for k in v:
		out.append(String(k))
	return ", ".join(out)


## Fetches `civ_faction_economy()` once per staleness. O(cells): one pass over
## the claim grid per call. Only the Economy tab asks.
func _ensure_economy() -> void:
	if _economy_ready:
		return
	_economy_rows = bridge.civ_faction_economy()
	_economy_ready = true


## Fetches `civ_faction_relations()` once per staleness. O(cells): shared border
## lengths come from a walk of the claim grid. Only the Relations tab asks.
func _ensure_relations() -> void:
	if _relations_ready:
		return
	_relations = bridge.civ_faction_relations()
	_relations_ready = true


## The most settlements `_ensure_history()` reads ownership periods for. Each is one
## `civ_settlement_ownership_periods(tid)` call, which walks every recorded year
## (`O(years x settlements)` in the engine, its own doc), so the cost is
## `tids x years`. Measured 2026-10-05 on the probe world (`_factionhub_probe.gd`'s FH-8
## leg prints it, run alone, median of 7): 488 settlements and ways over 3 recorded years
## 0.9 ms, over 50 years 4.6 to 5.2 ms across runs (min..max), about 10 us per tid; the
## per-faction rollup is a further 0.2 ms. The brief's bar is about 50 ms for the biggest
## faction, so 2000 (about 19 ms at 50 years by linear extrapolation) is a labelled
## judgement with a margin of about 2.5x, not a derived bound; nothing above 488 tids was
## measured. When the timeline names more settlements than this the
## tab says how many were read and how many were left out; it never truncates silently.
const HISTORY_TID_CAP := 2000

## The most year-span rows and change rows the History tab draws. A labelled
## judgement of what a person scans in one sitting, the same reasoning as
## `GARRISON_ROW_CAP`: a 2 000-year timeline could otherwise build thousands of
## nodes. The LATEST are kept (what happened last is what a reader opens this for)
## and the omitted count is stated on screen.
const HISTORY_ROW_CAP := 30


## The History tab (FH-8, `FACTION_HUB_DESIGN.md` §3.7): the faction's ownership
## history, rolled up from the per-settlement periods the Place editor's Political
## history tab already reads, then the faction's linked vault notes, then one line
## saying what is NOT built.
##
## **Read-only, and it must stay so.** There is deliberately no entry, edit, add or
## delete control on this tab: a hand-written political entry has no precedence rule
## against a derived period (see `_build_history_manual_note`), so a control for it
## would be a lie the shell tells. The only buttons are navigation -- a row that opens
## the Place editor for a place that still exists, and the vault link -- and
## `_factionhub_probe.gd` asserts that set exactly.
##
## Builds only this tab. The ownership body is behind `DccWidgets.fill_when_visible`
## because `_ensure_history()` loops once per recorded settlement.
func _build_tab_history(pane: VBoxContainer) -> void:
	var sec := DccWidgets.section(pane, "History")
	sec.name = "HistorySection"
	var body := VBoxContainer.new()
	body.name = "HistoryBody"
	body.add_theme_constant_override("separation", 3)
	body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sec.add_child(body)
	DccWidgets.fill_when_visible(body, _fill_history_body.bind(body))
	if _selected > 0:
		_build_history_vault_row(pane)
	_build_history_manual_note(pane)


## Fetches the whole world's ownership periods once per staleness, timing the loop.
##
## The settlements to ask about are the union of every recorded year's
## `civ_year_diff(y).added` -- the only complete list of tids the timeline ever held,
## including a settlement deleted live after its last snapshot (which `settlements()`
## no longer lists). `added` also names way tids; `civ_settlement_ownership_periods`
## answers `[]` for those (it reads settlements only), so they cost a call and add no
## row. A settlement with no spans is not stored (it was never recorded under anyone).
## Reads snapshots only: never the live state, never the territory raster.
## At most `_history_tid_cap` tids are read, oldest tid first; `_history_total` and
## `_history_scanned` carry what was and was not.
func _ensure_history() -> void:
	if _history_ready:
		return
	var t0 := Time.get_ticks_usec()
	_history_years = []
	for y in bridge.get_civ_timeline_years():
		_history_years.append(int(y))
	_history_years.sort()
	_history_rows = []
	_history_total = 0
	_history_scanned = 0
	if not _history_years.is_empty():
		var seen := {}
		for y in _history_years:
			for t in (bridge.civ_year_diff(y).get("added", PackedInt64Array()) as PackedInt64Array):
				seen[int(t)] = true
		var tids: Array = seen.keys()
		tids.sort()
		_history_total = tids.size()
		_history_scanned = mini(_history_total, _history_tid_cap)
		for i in _history_scanned:
			var spans := bridge.civ_settlement_ownership_periods(int(tids[i]))
			if not spans.is_empty():
				_history_rows.append({"tid": int(tids[i]), "spans": spans})
	_history_usec = Time.get_ticks_usec() - t0
	_history_ready = true


## Fills `HistoryBody`; self-contained (clears its own body first, as
## `fill_when_visible` requires) and reads the engine only through `_ensure_history()`
## plus the live place and faction lists for names.
##
## Honest states, each ONE line and never an empty table: no timeline recorded;
## Unclaimed (holds no recorded history of its own); a single recorded year (no change
## is derivable from one snapshot). A recorded year is never shown as a "founded" year:
## a settlement whose first span starts after the first recorded year is said to
## *appear in the records* then, which is all the snapshots can know.
func _fill_history_body(body: VBoxContainer) -> void:
	if not is_instance_valid(body):
		return
	_clear(body)
	if _selected <= 0:
		DccWidgets.note(body, "Unclaimed has no history of its own: it is the absence of a faction, and a settlement leaving or joining a faction is recorded against that faction.").name = "HistoryNote"
		return
	_ensure_history()
	if _history_years.is_empty():
		DccWidgets.note(body, "No timeline is recorded, so there is no ownership history to show. Record years under Civilization ▸ Timeline.").name = "HistoryNoTimeline"
		return
	var rollup := _history_rollup(_history_rows, _history_years, _selected)
	var runs: Array = rollup["runs"]
	var changes: Array = rollup["changes"]
	DccWidgets.note(body, "Recorded years: %d, %s. Read from the timeline's snapshots only; between two recorded years nothing is known." % [
		_history_years.size(), _history_span_text(int(_history_years[0]), int(_history_years[-1]))]).name = "HistoryYears"
	var head := DccWidgets.note(body, "Settlements held, by recorded year span")
	head.name = "HistoryRunsHead"
	var first_run := maxi(0, runs.size() - HISTORY_ROW_CAP)
	for i in range(first_run, runs.size()):
		var r: Dictionary = runs[i]
		var n := int(r["held"])
		var l := DccWidgets.note(body, "%s: %s" % [_history_span_text(int(r["y0"]), int(r["y1"])),
			"none held" if n == 0 else "%d settlement%s held" % [n, "" if n == 1 else "s"]])
		l.name = "HistoryRun_%d" % i
	if first_run > 0:
		DccWidgets.note(body, "Showing the latest %d of %d year spans; the %d earlier are omitted." % [
			HISTORY_ROW_CAP, runs.size(), first_run]).name = "HistoryRunsTruncated"
	var chead := DccWidgets.note(body, "Ownership changes involving this faction")
	chead.name = "HistoryChangesHead"
	if _history_years.size() < 2:
		DccWidgets.note(body, "None can be derived from one recorded year; record another to compare.").name = "HistoryChangesNone"
	elif changes.is_empty():
		DccWidgets.note(body, "None between the recorded years.").name = "HistoryChangesNone"
	else:
		var names := _history_faction_names()
		var places := _history_live_places()
		var removed_names := {}
		var first_change := maxi(0, changes.size() - HISTORY_ROW_CAP)
		for i in range(first_change, changes.size()):
			_history_change_row(body, changes[i], names, places, removed_names, i)
		if first_change > 0:
			DccWidgets.note(body, "Showing the latest %d of %d changes; the %d earlier are omitted." % [
				HISTORY_ROW_CAP, changes.size(), first_change]).name = "HistoryChangesTruncated"
	if _history_scanned < _history_total:
		DccWidgets.note(body, "Read %d of the %d settlements the timeline recorded (oldest first); the other %d are left out, so the figures above may undercount." % [
			_history_scanned, _history_total, _history_total - _history_scanned]).name = "HistoryScanCapped"
	DccWidgets.note(body, "A change is placed between the last recorded year under the old owner and the first under the new one; the exact year inside that window is not recorded.").name = "HistoryCaveat"
	if _phone:
		app.phone_fit(body, 1.0)


## One change row. A place that still exists is a button that opens its Place editor
## (the garrison rows' action, `_open_place`); one that no longer does is a plain
## label, because opening "whatever now sits at that index" would be wrong. A removed
## settlement is named from the snapshot it vanished from where the row is a
## `vanishes`, and otherwise by its stable id, never by a guess.
func _history_change_row(body: VBoxContainer, c: Dictionary, names: Dictionary,
		places: Dictionary, removed_names: Dictionary, i: int) -> void:
	var tid := int(c["tid"])
	var place: Dictionary = places.get(tid, {})
	var pname := String(place.get("name", ""))
	if pname.is_empty() and String(c["kind"]) == "vanishes":
		## A settlement gone from the live roster still has its name in the snapshot
		## it vanished from: `civ_year_diff_removed(y1)` reads the PREVIOUS recorded
		## year's snapshot, which is exactly the one holding it. Fetched per year on
		## demand, at most one call per distinct row year (rows are capped).
		var y1 := int(c["y1"])
		if not removed_names.has(y1):
			var m := {}
			for r in bridge.civ_year_diff_removed(y1):
				m[int((r as Dictionary).get("tid", 0))] = String((r as Dictionary).get("name", ""))
			removed_names[y1] = m
		pname = String((removed_names[y1] as Dictionary).get(tid, ""))
	if pname.is_empty():
		pname = "a removed settlement (#%d)" % tid
	var from_txt := "not in the records" if not c.has("from") \
		else _history_faction_name(int(c["from"]), names)
	var to_txt := "not in the records" if not c.has("to") \
		else _history_faction_name(int(c["to"]), names)
	var txt := "%s: %s → %s (%s)" % [pname, from_txt, to_txt,
		_history_span_text(int(c["y0"]), int(c["y1"]))]
	if place.is_empty():
		DccWidgets.note(body, txt).name = "HistoryChange_%d" % i
		return
	var b := DccWidgets.action(body, txt, _open_place.bind(int(place["index"])))
	b.name = "HistoryPlace_%d" % i
	b.alignment = HORIZONTAL_ALIGNMENT_LEFT
	b.tooltip_text = "Centres the map on it and opens its editor, where its full ownership history is."


## Live places by tid -> `{index, name}`, `index` being the position in
## `bridge.settlements()` that `_open_place` takes.
func _history_live_places() -> Dictionary:
	var out := {}
	var roster := bridge.settlements()
	for i in roster.size():
		var s: Dictionary = roster[i]
		var tid := int(s.get("tid", 0))
		if tid != 0:
			out[tid] = {"index": i, "name": String(s.get("name", ""))}
	return out


## Faction id -> name from the roster. Not cached: the roster is a short list and a
## cache would be one more thing `_mark_data_stale()` has to remember.
func _history_faction_names() -> Dictionary:
	var out := {}
	for f in bridge.get_factions():
		out[int((f as Dictionary).get("id", -1))] = String((f as Dictionary).get("name", ""))
	return out


## A faction's name for a history row. Id 0 is Unclaimed; an id the roster no longer
## holds (a faction removed since the snapshot) is "Faction N", the Place editor's own
## fallback, never a blank.
static func _history_faction_name(fid: int, names: Dictionary) -> String:
	if fid == 0:
		return "Unclaimed"
	var n := String(names.get(fid, ""))
	return n if not n.is_empty() else "Faction %d" % fid


## "year A" for one year, "years A-B" for a span. Years are the engine's own integers,
## printed as they are; this never invents or defaults one (so never year 0 by default).
static func _history_span_text(y0: int, y1: int) -> String:
	return "year %d" % y0 if y0 == y1 else "years %d-%d" % [y0, y1]


## The History tab's pure aggregation: `rows` are `_history_rows`-shaped
## (`{"tid", "spans"}`, spans as `civ_settlement_ownership_periods` returns them),
## `years` the recorded years ascending, `fid` the faction. Returns
## `{"runs": [{y0, y1, held}], "changes": [{tid, kind, y0, y1, from?, to?}]}`.
##
## **runs**: for each recorded year the number of settlements whose span under `fid`
## covers it (a span covers the recorded years from `start_year` to `end_year`, or to
## the last recorded year when it carries no `end_year` -- the engine omits the key
## for a current span), merged into maximal runs of equal count. Done as a difference
## array over year indexes, so the cost is the number of spans, not years x spans.
##
## **changes**: per settlement, walk consecutive spans `a`, `b`. When no recorded year
## lies strictly between `a.end_year` and `b.start_year` it is an immediate transfer,
## so the owners differ: `lost` (from `fid`) or `gained` (to `fid`), window
## `a.end_year`..`b.start_year`. When a recorded year does lie between, the settlement
## was absent from it: that is `vanishes` (from `fid`, window `a.end_year`..the next
## recorded year) and/or `appears` (to `fid`, at `b.start_year`). A settlement whose
## first span under `fid` starts after the first recorded year `appears` there; a last
## span under `fid` that is not current `vanishes`. A span starting at the first
## recorded year is the baseline and yields no event -- in particular, nothing here
## is ever a "founding" year, which the snapshots cannot know. `from`/`to` are OMITTED
## (not given a sentinel) where the settlement was not in the records.
## Sorted by `y1`, `y0`, `tid`. Never touches the engine.
static func _history_rollup(rows: Array, years: Array, fid: int) -> Dictionary:
	var out := {"runs": [], "changes": []}
	if years.is_empty():
		return out
	var idx := {}
	for i in years.size():
		idx[int(years[i])] = i
	var delta: Array = []
	delta.resize(years.size() + 1)
	delta.fill(0)
	var changes: Array = []
	for r in rows:
		var tid := int((r as Dictionary)["tid"])
		var spans: Array = (r as Dictionary)["spans"]
		for k in spans.size():
			var s: Dictionary = spans[k]
			var s_end := int(s["end_year"]) if s.has("end_year") else int(years[-1])
			if int(s["faction_id"]) == fid and idx.has(int(s["start_year"])) and idx.has(s_end):
				delta[idx[int(s["start_year"])]] += 1
				delta[idx[s_end] + 1] -= 1
			if k == 0 and int(s["faction_id"]) == fid and int(s["start_year"]) != int(years[0]):
				changes.append({"tid": tid, "kind": "appears", "to": fid,
					"y0": int(s["start_year"]), "y1": int(s["start_year"])})
			if k + 1 < spans.size():
				var b: Dictionary = spans[k + 1]
				var gap := idx.has(s_end) and idx.has(int(b["start_year"])) \
					and int(idx[int(b["start_year"])]) - int(idx[s_end]) > 1
				if gap:
					if int(s["faction_id"]) == fid:
						changes.append({"tid": tid, "kind": "vanishes", "from": fid,
							"y0": s_end, "y1": int(years[int(idx[s_end]) + 1])})
					if int(b["faction_id"]) == fid:
						changes.append({"tid": tid, "kind": "appears", "to": fid,
							"y0": int(b["start_year"]), "y1": int(b["start_year"])})
				elif int(s["faction_id"]) == fid:
					changes.append({"tid": tid, "kind": "lost", "from": fid, "to": int(b["faction_id"]),
						"y0": s_end, "y1": int(b["start_year"])})
				elif int(b["faction_id"]) == fid:
					changes.append({"tid": tid, "kind": "gained", "from": int(s["faction_id"]), "to": fid,
						"y0": s_end, "y1": int(b["start_year"])})
			elif s.has("end_year") and int(s["faction_id"]) == fid and idx.has(s_end) \
					and int(idx[s_end]) + 1 < years.size():
				changes.append({"tid": tid, "kind": "vanishes", "from": fid,
					"y0": s_end, "y1": int(years[int(idx[s_end]) + 1])})
	var runs: Array = []
	var held := 0
	for i in years.size():
		held += int(delta[i])
		if not runs.is_empty() and int((runs[-1] as Dictionary)["held"]) == held:
			(runs[-1] as Dictionary)["y1"] = int(years[i])
		else:
			runs.append({"y0": int(years[i]), "y1": int(years[i]), "held": held})
	changes.sort_custom(func(x, y):
		if int(x["y1"]) != int(y["y1"]):
			return int(x["y1"]) < int(y["y1"])
		if int(x["y0"]) != int(y["y0"]):
			return int(x["y0"]) < int(y["y0"])
		return int(x["tid"]) < int(y["tid"]))
	out["runs"] = runs
	out["changes"] = changes
	return out


## The "Linked notes" row: the faction's vault summary and the one action that opens
## the Vault scoped to it. Reuses `vault_entity_summary` and `app.open_vault` -- no
## vault logic is forked here (`place_editor_window.gd::_build_knowledge` is the
## pattern; `CivilizationWorkspace._knowledge_row` is workspace-private). Read-only
## plus that open action. Closes this window on the way, like the other hand-offs.
func _build_history_vault_row(pane: VBoxContainer) -> void:
	var sec := DccWidgets.section(pane, "Linked notes")
	sec.name = "HistoryVault"
	var fid := _selected
	var fname := String(_faction(fid).get("name", "Faction %d" % fid))
	var summary := bridge.vault_entity_summary("faction", fid)
	var n := int(summary.get("link_count", 0))
	var line: Label
	if n == 0:
		line = DccWidgets.note(sec, "No Markdown notes linked.")
	else:
		line = DccWidgets.note(sec, "%d linked note%s — %s" % [n, "" if n == 1 else "s",
			String(VaultWindow.STATUS_TEXT.get(String(summary.get("status", "")), ""))])
	line.name = "HistoryVaultSummary"
	var open := DccWidgets.action(sec, "Linked notes…" if n > 0 else "Attach a Markdown note…", func():
		hide()
		app.open_vault("faction", fid, fname))
	open.name = "HistoryVaultOpen"
	open.alignment = HORIZONTAL_ALIGNMENT_LEFT
	open.tooltip_text = "Closes this window and opens the Vault on this faction's notes."
	## FH-9: the CIVIL dock's old "Linked notes" prose, moved here with its rows.
	## Culture, Government and Religion shape the world, which is why they are
	## worth writing where an author's own prose about them is
	## (`ALIGNMENT_AUDIT.md` B13 corrected the earlier "drives nothing" claim).
	DccWidgets.note(sec,
		"A faction's history, notes and lore live in an external Markdown vault (any folder of "
		+ ".md files), the same as a settlement's, a province's and a continent's. Cartalith "
		+ "reads on demand and writes only on an explicit, previewed action. "
		+ "Cartalith can fill Name, Culture, Government, Religion, its capital's coordinates, "
		+ "member settlements, total population and claimed area into its own block in that "
		+ "note. Culture, Government and Religion also shape the world -- culture its "
		+ "settlement names, government its military manpower, culture and religion its "
		+ "relations with other factions -- so they are worth writing where an author's "
		+ "prose about them is.").name = "HistoryVaultFillNote"


## The manual-entries line. Hand-written political entries (a founding, a ruler, a war,
## a collapse typed against a faction) are NOT BUILT, and the reason is a missing
## rule, not missing effort: there is no precedence between a typed entry and a
## period derived from the timeline's snapshots, so whichever the tab drew would
## contradict the other. One line, no control (`FACTION_HUB_DESIGN.md` §3.7).
func _build_history_manual_note(pane: VBoxContainer) -> void:
	var sec := DccWidgets.section(pane, "Manual entries")
	sec.name = "HistoryManual"
	DccWidgets.note(sec,
		"Not built: hand-written political entries. There is no rule for which wins when one "
		+ "disagrees with a period derived from the recorded timeline, so none can be entered.").name = "HistoryManualNotBuilt"


# -- Tabs: strip, chooser, switching -----------------------------------------

## The strip (pointer and tablet) or the segmented chooser (phone): one
## `Button` per `TAB_IDS`, in the segmented shape the retired Culture profiles window's
## phone switcher already uses -- an accent-wash fill on the active cell, a
## `FS_MICRO` mono caption, no focus ring (`FOCUS_NONE`, so a tab press never
## steals the focus FR-02 reasons about).
##
## **Phone:** a 4 + 3 `GridContainer` of cells each at least
## `DccTheme.PHONE_TAP_MIN` (44) tall. Not a `TabContainer`, and not a
## horizontally scrolling strip: at 393 dp seven captions do not fit one row,
## and the hub must stay a single vertical scroller. **Elsewhere:** one
## `HBoxContainer` row whose buttons clip their caption rather than demand its
## width -- a button's minimum width is its whole label, and seven of them
## would otherwise push the `AcceptDialog` wider than its window (the
## disabled-axis trap `DccWidgets.action` documents). A tablet's cell height is
## `DccTheme.role_px("btn_min_h")`, not a literal.
func _build_tab_strip() -> Control:
	var wrap := PanelContainer.new()
	wrap.name = "TabStrip"
	wrap.add_theme_stylebox_override("panel", DccTheme.panel("bg", {"bottom": 1}))
	var row: Container
	if _phone:
		var grid := GridContainer.new()
		grid.columns = 4
		grid.add_theme_constant_override("h_separation", 0)
		grid.add_theme_constant_override("v_separation", 0)
		row = grid
	else:
		var hb := HBoxContainer.new()
		hb.add_theme_constant_override("separation", 0)
		row = hb
	row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	DccWidgets.pad(wrap, 4, 2, 4, 2).add_child(row)
	var cell_h: int = DccTheme.PHONE_TAP_MIN if _phone \
		else maxi(DccTheme.role_px("btn_min_h"), TAB_MIN_H_POINTER)
	for id in TAB_IDS:
		var key: String = id
		var b := Button.new()
		b.name = "Tab_" + key
		b.text = String(TAB_LABELS[key])
		b.tooltip_text = String(TAB_LABELS[key])
		b.focus_mode = Control.FOCUS_NONE
		b.clip_text = true
		b.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		b.custom_minimum_size = Vector2(0, cell_h)
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		b.add_theme_font_override("font", DccTheme.mono(0))
		b.add_theme_font_size_override("font_size", DccTheme.FS_MICRO)
		b.pressed.connect(func(): _select_tab(key))
		row.add_child(b)
		_tab_buttons[key] = b
	return wrap


## Restyles every cell: accent-wash fill and accent ink on the active one,
## nothing and `text_dim` on the rest. Idempotent; called from
## `_show_active_tab()` so the strip can never disagree with the pane.
func _style_tab_buttons() -> void:
	for id in _tab_buttons:
		var b: Button = _tab_buttons[id]
		var on: bool = id == _tab
		var fill: StyleBox = DccTheme.flat(DccTheme.c("accent_wash")) if on else DccTheme.empty()
		for sb_name in ["normal", "hover", "pressed"]:
			b.add_theme_stylebox_override(sb_name, fill)
		b.add_theme_stylebox_override("focus", DccTheme.empty())
		b.add_theme_color_override("font_color",
			DccTheme.c("accent") if on else DccTheme.c("text_dim"))
		b.add_theme_color_override("font_hover_color",
			DccTheme.c("accent") if on else DccTheme.c("text"))
		b.add_theme_color_override("font_pressed_color", DccTheme.c("accent"))


## Switch to `id`. **Order matters (FR-02):** the focused field is committed
## first, against the faction and tab it was typed for; only then does `_tab`
## change and the old pane get hidden. An unknown id is ignored. Never frees a
## pane -- panes are only freed by `_drop_panes()` / `_clear()`, which carry the
## `_rebuilding` guard.
func _select_tab(id: String) -> void:
	if not TAB_IDS.has(id):
		return
	_commit_focused_field()
	if id == _tab and _tab_panes.has(id):
		return
	_tab = id
	_show_active_tab()


## Frees every built tab pane except `keep` (or all of them when `keep` is
## empty). The invalidation half of the lazy build: used when something the
## hidden panes show may have changed. Freed under `_rebuilding` so a pane's
## dying field cannot commit (FR-02); the kept pane is never touched, so an
## edit in progress in it survives.
func _drop_panes(keep: String = "") -> void:
	var was := _rebuilding
	_rebuilding = true
	for id in _tab_panes.keys():
		if id == keep:
			continue
		var pane: Control = _tab_panes[id]
		if is_instance_valid(pane):
			_inspector_body.remove_child(pane)
			pane.queue_free()
		_tab_panes.erase(id)
	_rebuilding = was


## Marks every O(cells) cache stale so the next tab that reads one re-fetches.
## Cheap by construction -- it fetches nothing. FH-6 added the Economy readout's
## and the Relations list's caches (RF-03: a visible-tab refresh after a roster,
## culture or world change must not draw the previous answer); they are cleared
## the way `_influence` is, flag and payload together, so a stale payload cannot
## outlive its flag.
func _mark_data_stale() -> void:
	_fits_ready = false
	_military_ready = false
	_influence_ready = false
	_influence = {}
	_economy_ready = false
	_economy_rows = []
	_relations_ready = false
	_relations = []
	_province_cells_ready = false
	_province_cells_by_id = {}
	## FH-8: the History tab's whole-world ownership rows (RF-03: a refresh after a
	## regenerate or an edit must not draw the previous world's periods).
	_history_ready = false
	_history_rows = []
	_history_years = []
	_history_total = 0
	_history_scanned = 0
	## FH-R1: the custom-religion list (a regenerate empties it; a library edit
	## renames or removes rows).
	_custom_religions_ready = false
	_custom_religions = []


## Fetches `civ_faction_terrain_fits()` once per staleness. O(cells): it
## rebuilds a biome raster and an ocean-distance field (see the Rust doc
## comment on the call), which is why only the Territory tab asks.
func _ensure_fits() -> void:
	if _fits_ready:
		return
	_fits = bridge.civ_faction_terrain_fits()
	_fits_ready = true


## Fetches `civ_military_summary()` once per staleness. O(cells): one call
## rebuilds the biome/lithology/resource passes `civ_faction_aggregates` needs,
## and every faction's row comes out of that one answer. Only the Military tab
## asks.
func _ensure_military() -> void:
	if _military_ready:
		return
	_military = bridge.civ_military_summary()
	_military_ready = true


## The faction's identity colour — `GUI_GAP_REGISTER.md` **CV-21**, and v3's
## "CIVIL owns the colour, CARTO owns the paint" split at the CIVIL end.
##
## Registered as unbacked during the v3 pass, on the reading that
## "`FactionRoster` stores no colour field". It stored one already; what it
## had no way to do was let anyone *set* it, and nothing read it — the
## renderers went to `FACTION_RGB` by index. `civ_set_faction_color` writes
## the override and the three surfaces that draw a faction (territory wash,
## Political-control field, this banner) all read `CivData::faction_rgb`.
##
## `color_changed` rather than `popup_closed`: the map updates while the
## wheel is dragged, which is the whole point of a colour picker over a map.
func _colour_row(parent: Control, d: Dictionary) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = 24
	row.tooltip_text = "The colour this faction is drawn in: its territory wash on the map, the Political control analysis field, and its banner here. Unset, it takes the palette's own colour for this index."
	var l := DccTheme.mono_label("Colour", "text_dim", DccTheme.FS_SMALL, 0)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.clip_text = true
	row.add_child(l)

	var picker := ColorPickerButton.new()
	picker.custom_minimum_size = Vector2(64, 20)
	picker.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	picker.color = _color_of(d)
	picker.edit_alpha = false
	## Live, not on close: `faction_colour_dragged` repaints the claim wash and
	## the pins, so dragging the wheel drags the map's colour with it.
	picker.color_changed.connect(func(c: Color):
		if _rebuilding:
			return
		if bridge.civ_set_faction_color(_selected, c):
			_repaint_banners(c)
			faction_colour_dragged.emit())
	## OK / Cancel / was-now (`DccWidgets.confirmable_color`). Cancel, Escape, an
	## outside click or the picker leaving the tree sends the opening colour back
	## through `_revert_faction_colour`, the same engine write the live drag uses.
	## `fid` and `was_custom` are captured at build so a revert that fires during
	## a rebuild (selection already moved on) still restores THIS faction.
	var fid := _selected
	var was_custom := bool(d.get("color_custom", false))
	DccWidgets.confirmable_color(picker, func(c: Color): _revert_faction_colour(fid, c, was_custom),
		Callable(), func(): roster_changed.emit())
	row.add_child(picker)

	var reset := DccWidgets.text_button(row, "Reset", func():
		if bridge.civ_clear_faction_color(_selected):
			roster_changed.emit()
			_rebuild())
	reset.disabled = not bool(d.get("color_custom", false))
	reset.tooltip_text = ("Back to the palette colour for faction %d." % _selected) if not reset.disabled \
		else "Already on the palette colour — nothing to reset."
	parent.add_child(row)


## **Cancel path of the faction colour picker.** Puts faction `fid` back on the
## colour it had when the popup opened, through the same `civ_set_faction_color`
## write the live drag uses. If the faction had NO override before (`was_custom`
## false) the override is cleared instead, so a cancelled preview does not leave
## a palette-coloured faction silently pinned as "custom". Never rebuilds the
## inspector (that would free the picker mid-close); banners are repainted in
## place and the map is told via `roster_changed`: a frame later while `_rebuilding`
## (the picker is being torn down by a rebuild, which tells the map nothing).
func _revert_faction_colour(fid: int, c: Color, was_custom: bool) -> void:
	var ok: bool = bridge.civ_set_faction_color(fid, c) if was_custom \
		else bridge.civ_clear_faction_color(fid)
	if not ok:
		return
	if fid == _selected:
		_repaint_banners(c)
	if _rebuilding:
		roster_changed.emit.call_deferred()
	else:
		roster_changed.emit()


## The two banners on screen for the selected faction (the inspector head and,
## on phone, the bar) repainted in place. Rebuilding the whole inspector on
## every wheel movement would tear the picker down mid-drag.
func _repaint_banners(c: Color) -> void:
	if _head_banner != null and is_instance_valid(_head_banner):
		_head_banner.configure(_selected, c, 48)
	if _phone_bar_banner != null and is_instance_valid(_phone_bar_banner):
		(_phone_bar_banner as FactionBanner).configure(_selected, c, 22)


## Shown for a stored government key this build's vocabulary does not hold (a
## save from a newer build, or a hand edit). `SAVEFILE_COMPAT.md` §9.2: the key
## is kept on write-back and MAY be shown as-is, but a reader MUST NOT
## substitute a default silently. So it is named, with its reason, and is not
## offered as a choice (G1-3, `GOVERNMENTS_SCOPE.md` §4.4).
const GOV_UNKNOWN_FMT := "Unknown form (%s), from a newer build"
## Shown when the faction record carries no government at all (absent, not
## blank: a blank key is just another unknown key).
const GOV_ABSENT := "— (no government recorded for this faction)"

## The Government picker (G1-3, Ruling CZ Q9, `GOVERNMENTS_SCOPE.md` §6):
## `civ_government_vocabulary()`'s forms grouped by axis, each group under a
## disabled header row, in the vocabulary's own order inside each group; the
## stored keys and their order never change, only the display groups them.
## Unclaimed (`none`, the one ungrouped entry) heads the list. Below the
## picker sits the selected form's one-line `hint`, rewritten on every pick
## (the Identity pane is kept, not rebuilt, by `_set_field`'s government
## branch).
##
## **Never shows an unknown or absent key as a real form.** It replaced
## `_vocab_choice`, whose `maxi(0, keys.find(current))` displayed any key this
## build does not know as entry 0, "None / Unclaimed" -- the plausible-value
## substitution `MISTAKES.md` forbids, and one G1 made reachable (an older
## build opening a G1 save). An unknown key is an extra disabled entry naming
## the key ([`GOV_UNKNOWN_FMT`]); an absent one is dashed with its reason
## ([`GOV_ABSENT`]). Neither can be picked, and picking a real form replaces it.
func _government_choice(parent: Control, d: Dictionary) -> void:
	var vocab := bridge.civ_government_vocabulary()
	if vocab.is_empty():
		return
	var current := String(d.get("government", "")) if d.has("government") else ""
	var labels: Array = []
	var keys: Array = []  ## "" for a header or the unknown/absent entry
	var hints := {}
	var groups: Array = []  ## display order: first appearance in the vocabulary
	for e in vocab:
		var v: Dictionary = e
		hints[String(v.get("key", ""))] = String(v.get("hint", ""))
		if not v.has("group"):
			labels.append(String(v.get("label", "?")))
			keys.append(String(v.get("key", "")))
		elif not groups.has(String(v.get("group"))):
			groups.append(String(v.get("group")))
	for g in groups:
		labels.append(String(g).to_upper())
		keys.append("")
		for e in vocab:
			var v: Dictionary = e
			if v.has("group") and String(v.get("group")) == g:
				labels.append(String(v.get("label", "?")))
				keys.append(String(v.get("key", "")))
	var sel := keys.find(current) if current != "" else -1
	var stray := -1
	if sel < 0:
		labels.append(GOV_UNKNOWN_FMT % current if d.has("government") else GOV_ABSENT)
		keys.append("")
		stray = labels.size() - 1
		sel = stray
	## A one-slot holder: a GDScript lambda captures a local by value when it
	## is created, so the hint label made after the picker is reached through
	## this shared Array.
	var hint_ref: Array = [null]
	var ob := DccWidgets.choice(parent, "Government", labels, sel,
		func(i: int):
			if String(keys[i]) == "":
				return
			_set_field("government", String(keys[i]))
			var hl: Variant = hint_ref[0]
			if hl != null and is_instance_valid(hl):
				(hl as Label).text = String(hints.get(String(keys[i]), "")),
		"Live since 2026-08-25, and this is its first consumer in either codebase — the reference's own comment says no simulation reads it there. It sets how much of the surplus this faction's state can actually capture, which drives the standing army and half of the mobilization reach (see the Military tab). Forms are grouped by kind; a fresh faction is only ever given one of the reference's nine.")
	ob.name = "GovernmentPicker"
	for i in keys.size():
		if String(keys[i]) == "":
			ob.set_item_disabled(i, true)
			## A group header draws as the popup's titled separator band
			## (`DccWidgets.style_popup`), not as a dimmed radio row; the
			## unknown/absent entry stays an ordinary disabled row so the
			## closed picker can show it.
			if i != stray:
				ob.get_popup().set_item_as_separator(i, true)
	var hint_text := String(hints.get(current, ""))
	if stray >= 0:
		hint_text = ("This faction's government is not one this version of Cartalith knows; it is kept as saved. Pick a form to replace it."
			if d.has("government") else "No government is recorded for this faction. Pick a form to set one.")
	var hint_label := DccWidgets.note(parent, hint_text)
	hint_label.name = "GovernmentHint"
	hint_ref[0] = hint_label


## The `civ_government_vocabulary()` row for `key`, or `{}` when this build
## does not know it (never a substitute row).
func _government_row(key: String) -> Dictionary:
	for e in bridge.civ_government_vocabulary():
		var v: Dictionary = e
		if String(v.get("key", "")) == key:
			return v
	return {}


# -- Religion picker and Religions library (FH-R1, `FACTION_HUB_DESIGN.md` §6 R1)

## The plain statement owed to the user about what a custom religion is.
## FH-R2 R2-3 (2026-10-24): it is its base religion plus the beliefs set on it
## (base-plus-overrides, `FH_R2_PLAN.md` Q6's default). Which beliefs the
## simulation reads is said in words, so a recorded-only belief never looks
## like it does something (`civ_religion_axes_vocabulary()`'s `read` flag is
## the engine's own list; this sentence names the same two).
const RELIGION_R1_LIMIT := "A custom religion behaves as its base religion except for the beliefs you set on it. Belief spread reads its exclusivity and membership, in the lands of factions that hold it; object of worship, locus and institution are recorded but nothing reads them yet. Relations and the religious power axis read the base."

## Fetches `civ_custom_religions()` once per staleness (`_mark_data_stale`).
func _ensure_custom_religions() -> void:
	if _custom_religions_ready:
		return
	_custom_religions = bridge.civ_custom_religions()
	_custom_religions_ready = true


## The faction's Religion picker: the built-ins first (their own
## vocabulary order), then the project's custom religions, each labelled with
## what it behaves as. It selects the STORED choice (`religion_choice`, which
## `get_factions()` carries only for a custom one), never the engine key in
## `religion`, or a custom pick would show as its base.
##
## A dangling choice (`religion_missing`: the record is gone) is shown as its
## own "Missing religion" entry so the picker does not pretend the faction
## holds a built-in; picking that entry again changes nothing. Any other pick
## goes through `_set_field("religion", ...)`, whose engine call refuses a key
## the library cannot vouch for.
func _religion_choice(parent: Control, d: Dictionary) -> void:
	var vocab := bridge.civ_religion_vocabulary()
	if vocab.is_empty():
		return
	_ensure_custom_religions()
	var current := String(d.get("religion_choice", d.get("religion", "none")))
	var keys: Array = []
	var labels: Array = []
	for e in vocab:
		keys.append(String((e as Dictionary).get("key", "")))
		labels.append(String((e as Dictionary).get("label", "?")))
	for r in _custom_religions:
		var rd: Dictionary = r
		keys.append(String(rd.get("key", "")))
		labels.append("%s (as %s)" % [String(rd.get("name", "?")), String(rd.get("base_label", "?"))])
	var stale_index := -1
	if not keys.has(current):
		stale_index = keys.size()
		keys.append(current)
		labels.append(String(d.get("religion_name", current)))
	var ob := DccWidgets.choice(parent, "Religion", labels, maxi(0, keys.find(current)),
		func(i: int):
			if i == stale_index:
				return
			_set_field("religion", String(keys[i]))
			_refresh_religion_note()
			_refill_religion_library(),
		"The faction's state religion. Built-in religions come first; custom religions from the Religions library below follow. " + RELIGION_R1_LIMIT)
	ob.name = "ReligionPicker"
	_religion_note = DccWidgets.note(parent, "")
	_religion_note.name = "ReligionBehavesAs"
	_refresh_religion_note()


## Rewrites the line under the picker from the roster as it now stands: what a
## custom choice behaves as, or that a dangling one reads as no religion.
## Hidden for a built-in, which needs no gloss.
func _refresh_religion_note() -> void:
	if _religion_note == null or not is_instance_valid(_religion_note):
		return
	var d := _faction(_selected)
	var text := ""
	if bool(d.get("religion_missing", false)):
		text = "%s: the custom religion this faction held is not in this project any more, so it behaves as having no religion. Pick another." % String(d.get("religion_name", "Missing religion"))
	elif d.has("religion_choice"):
		var own := _religion_axes_summary(String(d.get("religion_choice", "")))
		text = "Behaves as %s%s." % [CivilizationWorkspace._religion_label(String(d.get("religion", "none"))),
			(", except: " + own) if own != "" else ", with no belief of its own set"]
	_religion_note.text = text
	_religion_note.visible = text != ""
	_refresh_policy_note()


## FH-R2 R2-6: the faction's Religious policy picker, under the Religion
## picker. The four policies from `civ_religious_policy_vocabulary()`; a stored
## key this build does not know (a newer archive's) is listed as itself and
## picking it again changes nothing. Draws nothing on an engine without the
## vocabulary, and nothing for Unclaimed (the engine refuses it a policy).
func _religious_policy_choice(parent: Control, d: Dictionary) -> void:
	var vocab := bridge.civ_religious_policy_vocabulary()
	if vocab.is_empty() or _selected == 0:
		return
	var current := String(d.get("religious_policy", "plural"))
	var keys: Array = []
	var labels: Array = []
	for e in vocab:
		keys.append(String((e as Dictionary).get("key", "")))
		labels.append(String((e as Dictionary).get("label", "?")))
	var stale_index := -1
	if not keys.has(current):
		stale_index = keys.size()
		keys.append(current)
		labels.append("Unknown policy (%s)" % current)
	var ob := DccWidgets.choice(parent, "Religious policy", labels, maxi(0, keys.find(current)),
		func(i: int):
			if i == stale_index:
				return
			_set_field("religious_policy", String(keys[i]))
			_refresh_policy_note(),
		RELIGIOUS_POLICY_TIP)
	ob.name = "ReligiousPolicyPicker"
	_policy_note = DccWidgets.note(parent, "")
	_policy_note.name = "ReligiousPolicyNote"
	_refresh_policy_note()


## The Religious policy picker's tooltip (FH-R2 R2-6).
const RELIGIOUS_POLICY_TIP := "How this faction's rulers treat faiths other than the state religion. It changes belief spread only, in this faction's lands, from the next run: minorities leave their faith faster or slower and win converts more or less easily. It never converts anyone by itself."


## What the policy does, in words, for the policy as it now stands: the
## direction of its two modifiers, or that it is inert because the faction has
## no state religion. The multiples are `cartalith_civ::religious_policy`'s
## labelled judgements (out-flow 0.5 / 2 / 4, conversion 0.5 / 0.25 / 0.1),
## written out so a reader sees the size of each, not only its direction.
func _refresh_policy_note() -> void:
	if _policy_note == null or not is_instance_valid(_policy_note):
		return
	var d := _faction(_selected)
	var p := String(d.get("religious_policy", "plural"))
	var text := ""
	if String(d.get("religion", "none")) == "none":
		text = "No state religion: a policy has nothing to establish, so it changes nothing."
	else:
		match p:
			"plural":
				text = "No established faith: every religion spreads on its own terms (the default)."
			"tolerant_establishment":
				text = "Protected minorities: they lose members at half the usual rate but win converts at half the usual rate."
			"exclusive_establishment":
				text = "Other faiths restricted: they lose members twice as fast and win converts at a quarter of the usual rate."
			"persecuting":
				text = "Other faiths persecuted: they lose members four times as fast and win converts at a tenth of the usual rate."
			_:
				text = "This build does not know this policy, so it changes nothing here; it is kept as saved."
	_policy_note.text = text


## "Membership: Birth / ethnic; Locus: Portable" for a custom religion's
## overridden beliefs (FH-R2 R2-3), from `civ_custom_religions()` and the axes
## vocabulary; "" for a built-in, an unknown key, or no override.
func _religion_axes_summary(key: String) -> String:
	_ensure_custom_religions()
	var axes := {}
	for r in _custom_religions:
		if String((r as Dictionary).get("key", "")) == key:
			axes = (r as Dictionary).get("axes", {})
	if axes.is_empty():
		return ""
	var parts := PackedStringArray()
	for ax in bridge.civ_religion_axes_vocabulary():
		var a: Dictionary = ax
		var k := String(a.get("key", ""))
		if not axes.has(k):
			continue
		var label := String(axes[k])
		for v in a.get("values", []):
			if String((v as Dictionary).get("key", "")) == String(axes[k]):
				label = String((v as Dictionary).get("label", label))
		parts.append("%s: %s" % [String(a.get("label", k)), label])
	return "; ".join(parts)


## The Religions library group, under the Religion picker: every custom
## religion with what it behaves as and who holds it, Edit and Delete per row
## (Delete is disabled while any faction holds it, and the engine refuses it
## too), and "New religion...". At most one inline editor is open
## (`_religion_edit_id`); there is no separate window, so the phone keeps one
## scroller. Editor fields commit only on Save -- no `focus_exited` commit --
## so a tab or faction switch drops a half-typed draft rather than writing it
## anywhere (FR-02 cannot misfile it). The library is world-wide, not the
## selected faction's.
func _build_religion_library(sec: Control) -> void:
	var box := VBoxContainer.new()
	box.name = "ReligionsLibrary"
	box.add_theme_constant_override("separation", 4)
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sec.add_child(box)
	_religion_lib_box = box
	_fill_religion_library(box)


## Re-fills only the library group -- after a Religion pick, whose rows' "held
## by" text and Delete state moved -- leaving the picker (and its focus) alone.
## Cleared under `_rebuilding` via `_clear()`; phone-fitted again like a build.
func _refill_religion_library() -> void:
	if _religion_lib_box == null or not is_instance_valid(_religion_lib_box):
		return
	_clear(_religion_lib_box)
	_fill_religion_library(_religion_lib_box)
	if _phone:
		app.phone_fit(self, 1.0)


## Fill the Religions library box: heading, the R1 limit note, one row per custom
## religion (with its inline editor when open) and a New religion button or the
## open new-religion editor. Needs the custom-religion binding; without it, says the
## native library needs a rebuild instead of presenting the feature as missing.
## Clear the box first.
func _fill_religion_library(box: VBoxContainer) -> void:
	var head := DccTheme.mono_label("Religions library", "text_dim", DccTheme.FS_SMALL, 0)
	head.name = "ReligionsLibraryHead"
	box.add_child(head)
	if not bridge.has_custom_religion_api():
		DccWidgets.note(box, "Custom religions are not available in this version of Cartalith.").name = "ReligionsNoApi"
		return
	DccWidgets.note(box, "Custom religions are named variants of the built-in religions. " + RELIGION_R1_LIMIT).name = "ReligionsLimitNote"
	_ensure_custom_religions()
	if _custom_religions.is_empty():
		DccWidgets.note(box, "No custom religions in this project yet.").name = "ReligionsEmpty"
	for r in _custom_religions:
		var rd: Dictionary = r
		_religion_library_row(box, rd)
		if _religion_edit_id == int(rd.get("id", -1)):
			_religion_editor(box, rd)
	if _religion_edit_id == 0:
		_religion_editor(box, {})
	else:
		var add := DccWidgets.action(box, "New religion...", func(): _open_religion_editor(0))
		add.name = "NewReligion"
		add.tooltip_text = "Name a new religion and choose which built-in it behaves as. " + RELIGION_R1_LIMIT


## One library row: swatch, "Name -- as Base", who holds it, Edit, Delete.
func _religion_library_row(parent: Control, r: Dictionary) -> void:
	var id := int(r.get("id", 0))
	var row := HBoxContainer.new()
	row.name = "Religion_%d" % id
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = 24
	var sw := ColorRect.new()
	sw.custom_minimum_size = Vector2(12, 12)
	sw.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	sw.color = Color8(int(r.get("color_r", 150)), int(r.get("color_g", 150)), int(r.get("color_b", 150)))
	sw.mouse_filter = Control.MOUSE_FILTER_IGNORE
	row.add_child(sw)
	var users: Array = Array(r.get("used_by", PackedInt32Array()))
	var held := "held by no faction" if users.is_empty() else "held by " + _faction_names(users)
	var own := "" if (r.get("axes", {}) as Dictionary).is_empty() else " · own beliefs"
	var l := DccTheme.label("%s — as %s%s · %s" % [String(r.get("name", "?")), String(r.get("base_label", "?")), own, held],
		"text", DccTheme.FS_SMALL)
	l.name = "ReligionLabel_%d" % id
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.custom_minimum_size.x = 120
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.mouse_filter = Control.MOUSE_FILTER_PASS
	l.tooltip_text = String(r.get("notes", ""))
	row.add_child(l)
	var edit := DccWidgets.text_button(row, "Edit", func(): _open_religion_editor(id))
	edit.name = "ReligionEdit_%d" % id
	var del := DccWidgets.text_button(row, "Delete", func(): _delete_religion(id))
	del.name = "ReligionDelete_%d" % id
	del.disabled = not users.is_empty()
	if users.is_empty():
		del.tooltip_text = "Delete %s. Its id is never reused." % String(r.get("name", "?"))
	else:
		del.tooltip_text = "Held by %s: give %s another religion first." % [_faction_names(users),
			"it" if users.size() == 1 else "them"]
	parent.add_child(row)


## "Aurelia, Veldmark" for a list of faction ids, from the roster as it stands.
## An id the roster no longer holds reads "faction N", never a guessed name.
func _faction_names(ids: Array) -> String:
	var names := PackedStringArray()
	for i in ids:
		var f := _faction(int(i))
		names.append(String(f.get("name", "faction %d" % int(i))))
	return ", ".join(names)


## The inline editor, for a new religion (`r` empty) or an existing one. Reads
## its fields only when Save is pressed. The colour default for a new religion
## (200, 150, 60) is a labelled judgement: a mid amber, visible on both
## palettes; it is the user's to change.
func _religion_editor(parent: Control, r: Dictionary) -> void:
	var creating := r.is_empty()
	var ed := VBoxContainer.new()
	ed.name = "ReligionEditor"
	ed.add_theme_constant_override("separation", 4)
	ed.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(ed)
	## No phone sizing here: `app.phone_fit()` (run by every rebuild of this
	## pane) raises fields and the picker to the tap floor itself, and sizing
	## them first was measured doubling them (a ~300 px Name field at 1080x2340).

	var name_le := _religion_line(ed, "Name", "ReligionName", String(r.get("name", "")),
		"e.g. Church of the Dawn")
	var base_keys: Array = []
	var base_labels: Array = []
	for e in bridge.civ_religion_vocabulary():
		base_keys.append(String((e as Dictionary).get("key", "")))
		base_labels.append(String((e as Dictionary).get("label", "?")))
	## A new religion starts as a variant of the first FAITH (index 1, past
	## "None / secular"), the likelier intent; an existing one shows its own.
	var start := String(r.get("base_key", base_keys[1] if base_keys.size() > 1 else "none"))
	var draft := {"base": start}
	var axis_obs := {}
	var base_ob := DccWidgets.choice(ed, "Behaves as", base_labels, maxi(0, base_keys.find(start)),
		func(i: int):
			draft["base"] = String(base_keys[i])
			_religion_axes_relabel(axis_obs, String(base_keys[i])),
		"Which built-in religion this one behaves as in the engine, wherever a belief below is left as base. " + RELIGION_R1_LIMIT)
	base_ob.name = "ReligionBase"
	draft["axes"] = _religion_axes_editor(ed, r.get("axes", {}), start, axis_obs)

	var crow := HBoxContainer.new()
	crow.add_theme_constant_override("separation", 8)
	var cl := DccTheme.mono_label("Colour", "text_dim", DccTheme.FS_SMALL, 0)
	cl.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	cl.clip_text = true
	crow.add_child(cl)
	var pick := ColorPickerButton.new()
	pick.name = "ReligionColour"
	pick.edit_alpha = false
	pick.custom_minimum_size = Vector2(64, 20)
	pick.color = Color8(int(r.get("color_r", 200)), int(r.get("color_g", 150)), int(r.get("color_b", 60)))
	pick.tooltip_text = "The swatch this religion is listed with. Display only: nothing in the engine reads it."
	## OK / Cancel / was-now. This swatch writes nothing live (it is read at Save),
	## so the revert callback has nothing to undo: `confirmable_color` itself puts
	## `pick.color` back to the opening colour on any non-OK close.
	DccWidgets.confirmable_color(pick, func(_c: Color): pass)
	crow.add_child(pick)
	ed.add_child(crow)

	var notes_le := _religion_line(ed, "Notes", "ReligionNotes", String(r.get("notes", "")), "optional")

	var status := DccWidgets.note(ed, "")
	status.name = "ReligionEditorStatus"
	status.visible = false
	var buttons := HBoxContainer.new()
	buttons.add_theme_constant_override("separation", 8)
	ed.add_child(buttons)
	var save := DccWidgets.action(buttons, "Create religion" if creating else "Save", func():
		_save_religion(int(r.get("id", 0)), name_le.text, String(draft["base"]), pick.color,
			notes_le.text, status, draft["axes"]), true)
	save.name = "ReligionSave"
	var cancel := DccWidgets.text_button(buttons, "Cancel", func(): _open_religion_editor(-1))
	cancel.name = "ReligionCancel"


## FH-R2 R2-3's belief rows: one dropdown per axis (`civ_religion_axes_vocabulary()`
## order), each "As base (value)" first and then the axis' values. Returns the
## draft dictionary `{axis: value_key or ""}` the Save press sends whole, so the
## engine's wholesale replace sees all five. `obs` collects the dropdowns so a
## base change can relabel their "As base" entries. A heading names which two
## the simulation reads (the vocabulary's `read` flag), and each row's tooltip
## says whether it is read.
func _religion_axes_editor(ed: VBoxContainer, current: Dictionary, base_key: String, obs: Dictionary) -> Dictionary:
	var draft := {}
	var vocab := bridge.civ_religion_axes_vocabulary()
	if vocab.is_empty():
		return draft
	var head := DccTheme.mono_label("Beliefs", "text_dim", DccTheme.FS_SMALL, 0)
	head.name = "ReligionBeliefsHead"
	ed.add_child(head)
	var read := PackedStringArray()
	for ax in vocab:
		if bool((ax as Dictionary).get("read", false)):
			read.append(String((ax as Dictionary).get("label", "")).to_lower())
	DccWidgets.note(ed, "Leave a belief as base to inherit it. Belief spread reads %s; the rest are recorded only." % " and ".join(read)).name = "ReligionBeliefsNote"
	for ax in vocab:
		var a: Dictionary = ax
		var k := String(a.get("key", ""))
		var keys: Array = [""]
		var labels: Array = [""]
		for v in a.get("values", []):
			keys.append(String((v as Dictionary).get("key", "")))
			labels.append(String((v as Dictionary).get("label", "?")))
		var cur := String(current.get(k, ""))
		draft[k] = cur if keys.has(cur) else ""
		var tip := ("Read by belief spread, in the lands of factions holding this religion." if bool(a.get("read", false))
			else "Recorded with the religion; nothing in the simulation reads it yet.")
		var ob := DccWidgets.choice(ed, String(a.get("label", k)), labels, maxi(0, keys.find(draft[k])),
			func(i: int): draft[k] = String(keys[i]), tip)
		ob.name = "ReligionAxis_%s" % k
		obs[k] = {"ob": ob, "values": a.get("values", [])}
	_religion_axes_relabel(obs, base_key)
	return draft


## Rewrites each belief dropdown's first entry as "As base (Value)" for
## `base_key` (the built-in's own axis from `civ_religion_vocabulary()`), or
## "As base (not classified)" where the built-in's profile leaves it open --
## the honest reading of a `None` axis, never a guessed value.
func _religion_axes_relabel(obs: Dictionary, base_key: String) -> void:
	var base_axes := {}
	for e in bridge.civ_religion_vocabulary():
		if String((e as Dictionary).get("key", "")) == base_key:
			base_axes = (e as Dictionary).get("axes", {})
	for k in obs:
		var ob := (obs[k] as Dictionary)["ob"] as OptionButton
		if ob == null or not is_instance_valid(ob):
			continue
		var raw := String(base_axes.get(k, ""))
		var parts := PackedStringArray()
		for part in raw.split("+", false):
			var lab := part
			for v in (obs[k] as Dictionary)["values"]:
				if String((v as Dictionary).get("key", "")) == part:
					lab = String((v as Dictionary).get("label", part))
			parts.append(lab)
		ob.set_item_text(0, "As base (%s)" % (" + ".join(parts) if not parts.is_empty() else "not classified"))


## One labelled LineEdit row of the editor (the currency rows' shape).
func _religion_line(parent: Control, label_text: String, node_name: String, value: String,
		placeholder: String) -> LineEdit:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	var l := DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL, 0)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.clip_text = true
	row.add_child(l)
	var le := LineEdit.new()
	le.name = node_name
	le.text = value
	le.placeholder_text = placeholder
	le.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	DccWidgets.well(le)
	row.add_child(le)
	parent.add_child(row)
	return le


## Opens (or, with `-1`, closes) an editor and rebuilds the Identity pane so
## the new layout is phone-fitted like any other build. FR-02: the focused
## field is committed first; the teardown runs under `_rebuilding`.
func _open_religion_editor(id: int) -> void:
	_commit_focused_field()
	_religion_edit_id = id
	_rebuild_inspector()


## Create (`id == 0`) or edit, then refresh. The engine validates name, base
## and colour; a refusal keeps the editor open with the engine's own reason
## and writes nothing. On success the caches go stale, the Identity pane is
## rebuilt (the picker's labels and the library both moved) and
## `roster_changed` fires AFTER the engine call, so the CIVIL dock's religion
## readouts re-read the new names (`MISTAKES.md`, "Emit a change signal").
func _save_religion(id: int, religion_name: String, base_key: String, colour: Color,
		notes: String, status: Label, axes: Dictionary = {}) -> void:
	var r: Dictionary
	var any_axis := false
	for k in axes:
		any_axis = any_axis or String(axes[k]) != ""
	if id == 0:
		r = bridge.civ_add_religion(religion_name, base_key, colour, notes)
		## Beliefs go in a second call (create takes none). A refusal there
		## leaves the religion created as its base, and says so.
		if bool(r.get("ok", false)) and any_axis:
			var r2: Dictionary = bridge.civ_edit_religion(int(r.get("id", 0)), {"axes": axes})
			if not bool(r2.get("ok", false)):
				_religion_edit_id = int(r.get("id", 0))
				_after_religion_library_change()
				app.set_status("hint", "Religion created as its base; its beliefs were refused: " + String(r2.get("error", "")), "accent")
				return
	else:
		var fields := {"name": religion_name, "base_key": base_key,
			"color_r": colour.r8, "color_g": colour.g8, "color_b": colour.b8, "notes": notes}
		if not axes.is_empty():
			fields["axes"] = axes
		r = bridge.civ_edit_religion(id, fields)
	if not bool(r.get("ok", false)):
		status.text = String(r.get("error", "Refused."))
		status.visible = true
		app.set_status("hint", status.text, "accent")
		return
	_religion_edit_id = -1
	_after_religion_library_change()
	app.set_status("hint", ("Religion created. " if id == 0 else "Religion saved. ") + RELIGION_R1_LIMIT, "text_ghost")


## Delete, refused by the engine while any faction holds it (the row's button
## is disabled then too, but the engine's answer is the authority).
func _delete_religion(id: int) -> void:
	var r := bridge.civ_delete_religion(id)
	if not bool(r.get("ok", false)):
		app.set_status("hint", String(r.get("error", "Refused.")), "accent")
		return
	if _religion_edit_id == id:
		_religion_edit_id = -1
	_after_religion_library_change()
	app.set_status("hint", "Religion deleted.", "text_ghost")


## The shared tail of every library mutation: caches stale (RF-03), the
## visible pane rebuilt, then the signal (after the engine call).
func _after_religion_library_change() -> void:
	_commit_focused_field()
	_mark_data_stale()
	_forget_town_layouts()
	_rebuild_inspector()
	roster_changed.emit()


## Drops the map's cached town layouts after a religion edit (FH-R2 S3,
## Ruling CY item 1): a town's place of worship is built in its ruling
## faction's religion's rite (`urban_bridge.rs::urban_layouts`, through
## `CivData::town_faith`), so a faction's religion pick or a custom religion's
## base change reshapes every town that faction holds. The map overlay caches
## laid-out towns by index (`map_overlay.gd::_urban_layouts`) and drops them
## only on a civ refresh or a rules/plan edit, so without this the map kept
## the old rite until the next regenerate. The City Viewer, place editor and
## dock thumbnail re-ask the engine on open. Every town is dropped, not just
## the faction's: they re-lay out lazily as they come on screen. Guarded
## because a probe may open this window with no app viewport.
func _forget_town_layouts() -> void:
	if app != null and app.get("viewport") != null and app.viewport.has_method("forget_all_urban_layouts"):
		app.viewport.forget_all_urban_layouts()


## Cultures come back as bare keys -- the reference's own `CIV_CULTURES`
## carries no display label, so capitalising the key is the honest render,
## not an invented label table.
func _culture_choice(parent: Control, current: String) -> void:
	var keys: Array = Array(bridge.civ_culture_vocabulary())
	if keys.is_empty():
		return
	var labels: Array = []
	for k in keys:
		labels.append(String(k).capitalize())
	## Ruling FZ: the user's imported name styles (`name_style_library.gd`) are naming cultures too, after the seven.
	for e in NameStyleLibrary.entries(bridge):
		keys.append(String(e["key"]))
		labels.append("%s (style)" % String(e["name"]))
	## A faction already on a style this device does not hold (a world's own copy) still shows it, never as the first row.
	if current.begins_with("style:") and not keys.has(current):
		keys.append(current)
		labels.append("a style not in this library")
	DccWidgets.choice(parent, "Culture", labels, maxi(0, Array(keys).find(current)),
		func(i: int): _set_field("culture", String(keys[i])),
		"Naming culture -- the pool _civSettleName draws this faction's settlement names from. Also what the Territory tab's fit verdict judges the land against.")


# -- Culture profile card (FH-2, `FACTION_HUB_DESIGN.md` §3.5 Identity) ------

## Most chips the Name-pool block draws. 8 is the retired Culture profiles
## window's own `mini(8, matches.size())` (last at commit `a61bdd8f`), carried over
## unchanged: a labelled judgement -- enough to read a pool's flavour, few enough
## that the card does not outgrow the Identity rows it sits among on a phone.
const NAME_POOL_MAX := 8

## The card's container, a child of the Identity section directly under the
## Culture picker. Held so a reroll can refill the card in place instead of
## rebuilding the whole inspector (which would tear down a focused field).
## Freed with its pane; `is_instance_valid()` guards every use.
var _culture_card_host: VBoxContainer


## Hangs the Culture profile card under the Culture picker. It folds the retired
## Culture profiles window's detail pane (profile), "Name pool -- real
## settlements" and "Assigned factions" into the Identity tab (owner decision 2,
## 2026-10-05): the faction's CURRENT culture is the one shown, so editing the
## picker above and reading what that culture means are one surface.
##
## Read-only except the reroll chips. **Never writes the culture itself** --
## that stays `_culture_choice()` -> `_set_field("culture")`, whose rebuild also
## refills this card (`_rebuild_inspector()`), so there is one write path.
func _build_culture_card(parent: Control, key: String) -> void:
	_culture_card_host = VBoxContainer.new()
	_culture_card_host.name = "CultureCard"
	_culture_card_host.add_theme_constant_override("separation", 2)
	_culture_card_host.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	parent.add_child(_culture_card_host)
	_fill_culture_card(key)


## The `get_cultures()` row whose `key` is `key`, or `{}` -- the seven rows exist
## before any world does (compile-time `CIV_CULTURES`), so `{}` means a key the
## engine does not know or a library older than the binding, never "no world".
func _culture_row(key: String) -> Dictionary:
	for c in bridge.get_cultures():
		if String((c as Dictionary).get("key", "")) == key:
			return c
	return {}


## Real settlements belonging to factions CURRENTLY assigned culture `key`, as
## `{"index": i, "data": settlement}` (`index` is into `bridge.settlements()`,
## which is what `civ_reroll_settlement_name` takes). Ported from the retired
## window's `_settlements_for_culture`; "currently assigned" is the point -- see
## `_fill_culture_card` for why the pool is real settlements.
func _settlements_for_culture(key: String) -> Array:
	var out: Array = []
	var faction_ids := {}
	for f in bridge.get_factions():
		var fd: Dictionary = f
		if String(fd.get("culture", "")) == key:
			faction_ids[int(fd.get("id", -1))] = true
	if faction_ids.is_empty():
		return out
	var all := bridge.settlements()
	for i in all.size():
		var s: Dictionary = all[i]
		if faction_ids.has(int(s.get("faction", -1))):
			out.append({"index": i, "data": s})
	return out


## (Re)fills `_culture_card_host` for culture `key`: the profile (terrain theme
## from `terrain_affinity`, `faction_count` and the culture's reach), the
## **Name pool** chips, and **Also used by**.
##
## ## The name pool is real settlements, not a fabricated roll
##
## There is no bound function that draws a free sample from a culture's
## syllable/suffix pool: `cartalith_civ::civ_settle_name` is not `#[func]`-exposed,
## and a hand-copied syllable table here would be exactly the second source of
## truth `get_cultures()`'s own doc comment refuses. So the chips are the REAL
## names of settlements belonging to factions currently assigned this culture
## (`bridge.settlements()` filtered through `bridge.get_factions()`'s `culture`),
## and pressing one rerolls it through `civ_reroll_settlement_name`, the call the
## Place editor's own dice button uses. That reroll draws from the faction's
## STORED culture (`cartalith_civ::civ_faction_culture` over the roster), the very
## field the picker above writes, so every chip rerolls from the pool on screen.
##
## Rebuilt under `_clear()`'s `_rebuilding` guard (FR-02), though nothing in the
## card holds a text field.
func _fill_culture_card(key: String) -> void:
	var host := _culture_card_host
	if host == null or not is_instance_valid(host):
		return
	_clear(host)
	var row := _culture_row(key)
	if row.is_empty() and key.begins_with("style:"):
		## Ruling FZ: an imported name style is a naming culture with no terrain theme.
		DccWidgets.note(host, "Naming style (Records ▸ Name styles…): it names this faction's settlements, re-rolls and continents. It has no terrain theme, so the Territory tab gives no culture-fit verdict for it.")
		return
	if row.is_empty():
		DccWidgets.note(host,
			"No profile for the culture \"%s\"." % key)
		return
	var cname := String(row.get("name", key.capitalize()))
	var affinity := String(row.get("terrain_affinity", ""))
	var fc := int(row.get("faction_count", 0))

	host.add_child(DccTheme.label("Culture profile — %s" % cname, "text_bright", DccTheme.FS_SMALL))
	## The terrain sentence is about the verdict on the Territory tab, which
	## judges this faction's own land against `terrain_affinity`; `common` and
	## `imperial` carry none by design and `civ_culture_terrain_fit` returns no
	## verdict for them rather than invent one.
	DccWidgets.note(host,
		("Terrain theme: %s. The Territory tab compares this faction's own land against it." % affinity.capitalize())
		if affinity != "" else
		"No terrain theme: Common and Imperial are identity-flavoured, and civ_culture_terrain_fit gives no verdict for either rather than fabricating one.")
	var reach := "%d faction%s use%s this culture" % [fc, "" if fc == 1 else "s", "s" if fc == 1 else ""]
	if fc > 0:
		reach += " · %d settlements · %s people" % [
			int(row.get("settlement_count", 0)), _thousands(int(row.get("population", 0)))]
	DccWidgets.note(host, reach)

	var pool := DccWidgets.group(host, "Name pool — real settlements")
	pool.name = "NamePool"
	var matches := _settlements_for_culture(key)
	if matches.is_empty():
		DccWidgets.note(pool,
			"No settlements currently use this culture. Give it to a faction that holds settlements to see the names it actually produces.")
	else:
		matches = DccWidgets.largest_first(matches, func(e): return int((e.data as Dictionary).get("population", 0)))
		var shown: Array = matches.slice(0, mini(NAME_POOL_MAX, matches.size()))
		var flow := HFlowContainer.new()
		flow.add_theme_constant_override("h_separation", 6)
		flow.add_theme_constant_override("v_separation", 6)
		pool.add_child(flow)
		for e in shown:
			var s: Dictionary = e.data
			var idx: int = e.index
			## Every row is a settlement of a faction assigned this culture, and
			## the reroll draws from that faction's assigned culture, so each one
			## rerolls from the pool on screen.
			var chip := DccWidgets.chip(flow, String(s.get("name", "?")),
				func(): _reroll_name(idx), false, 9, 4)
			chip.name = "Reroll_%d" % idx
			chip.tooltip_text = "%s — %s, faction %d. Click to reroll a fresh name from this pool." % [
				String(s.get("name", "?")), String(s.get("kind", "?")).capitalize(),
				int(s.get("faction", 0))]
		if matches.size() > shown.size():
			DccWidgets.note(pool, "+%d more, sorted by population." % (matches.size() - shown.size()))
		DccWidgets.note(pool,
			"Names are drawn from the faction's assigned culture -- by Auto-populate, by a Settlement drop left unnamed, and by a reroll. Changing a faction's culture changes the pool those draw from next, and its Territory-fit reading; it does not rename settlements already placed. A new world starts every faction on its default culture.")

	## Everyone on this culture but the faction being edited: "also" is relative
	## to the selection, and the selected faction is already the page's subject.
	var others: Array = []
	for f in bridge.get_factions():
		var fd: Dictionary = f
		if String(fd.get("culture", "")) == key and int(fd.get("id", -1)) != _selected:
			others.append(fd)
	var also := DccWidgets.group(host, "Also used by (%d)" % others.size())
	also.name = "AlsoUsedBy"
	if others.is_empty():
		DccWidgets.note(also, "No other faction uses this culture.")
	for fd in others:
		var frow := HBoxContainer.new()
		frow.add_theme_constant_override("separation", 8)
		var banner := FactionBanner.new()
		banner.configure(int(fd.get("id", 0)), _color_of(fd), 18)
		frow.add_child(banner)
		var lbl := DccTheme.label("%s — %d settlements, %s pop" % [
			String(fd.get("name", "?")), int(fd.get("settlement_count", 0)),
			_thousands(int(fd.get("population", 0)))], "text", DccTheme.FS_SMALL)
		lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		frow.add_child(lbl)
		also.add_child(frow)

	## Carried over from the retired window's "Not built" block. Verified
	## 2026-10-05 against `cartalith-urban/src/rules.rs`: it resolves exactly two
	## named profiles, "medieval" and "venus".
	DccWidgets.note(host,
		"Settlement Style is not part of culture: a settlement's built form (streets, parcels, walls) is a separate axis from naming, and is not assignable per faction. Cartalith has two named profiles, \"medieval\" and \"venus\", chosen each time a town is generated and stored on no faction or settlement.")


## Reroll settlement `idx`'s name from its faction's culture pool, then bring
## every surface that shows it into line: `roster_changed` (the map's pins and
## labels and the dock, via `civilization_workspace.gd::_on_roster_changed` ->
## `_on_civ_edited`), the hidden panes (the Settlements tab lists the names, so
## they are dropped to rebuild on their next show) and the card itself.
##
## **Emits after the engine call**, never before (MISTAKES: emit after). The
## retired window emitted nothing here, which left map labels on the old name
## until something else repainted them; this is the one behaviour change in the
## fold, made on purpose. Must never write the culture.
func _reroll_name(idx: int) -> void:
	var new_name := bridge.civ_reroll_settlement_name(idx)
	if new_name == "":
		app.set_status("hint", "Couldn't reroll that name: the engine returned none.", "accent")
		return
	app.set_status("hint", "Rerolled — %s" % new_name, "text_ghost")
	roster_changed.emit()
	_drop_panes(_tab)
	var d := _faction(_selected)
	if d.is_empty():
		return
	_fill_culture_card(String(d.get("culture", "common")))
	if _phone:
		app.phone_fit(self, 1.0)  # idempotent; tags only the new chips


## The Ag. technology dropdown, from `civ_ag_tech_vocabulary()`, with the selected
## entry's hint shown beneath. It writes `ag_tech` through `_set_field`, which drops
## the Military tab's cached answer because the farmers-per-urbanite ratio is one
## of that model's five inputs. Draws nothing for an empty vocabulary.
func _ag_tech_choice(parent: Control, current: String) -> void:
	var vocab := bridge.civ_ag_tech_vocabulary()
	if vocab.is_empty():
		return
	var keys: Array = []
	var labels: Array = []
	var hint := ""
	for e in vocab:
		var d: Dictionary = e
		keys.append(String(d.get("key", "")))
		labels.append(String(d.get("label", "?")))
		if String(d.get("key", "")) == current:
			hint = String(d.get("hint", ""))
	DccWidgets.choice(parent, "Ag. technology", labels, maxi(0, keys.find(current)),
		func(i: int): _set_field("ag_tech", keys[i]),
		"Live since 2026-08-25: farmersPerUrbanite is the agricultural labour ratio the manpower model runs on (the Military tab), so changing this moves this faction's standing army, field army, emergency levy and war duration. It is deliberately NOT the driver — it enters as one of five variables, and government, roads, water and the land itself move the answer as much.")
	if hint != "":
		DccWidgets.note(parent, hint)


# -- Default settlement type (FH-3, `FACTION_HUB_DESIGN.md` §3.5 Identity) ---

## The "Default settlement type" picker: which `SettlementTypeStore` type the
## settlement tool applies when a place is dropped in this faction's territory
## (`SettlementTypeStore.apply_default_to_settlement`, called from
## `civilization_workspace.gd::_settlement_click`). It moved here from the
## Settlement types window's per-faction column (FH-3); that window is now only
## the library and links back to this row.
##
## **"None" is entry 0 and means today's unmodified behaviour** -- the store's
## own `""` ("no default", `faction_default`'s contract), the same entry the old
## column offered. A faction whose default type was deleted already reads
## `""` (`SettlementTypeStore.delete_type` clears the id out of every default),
## and a stored id naming no type at all (a hand-edited project file) is shown as
## None too: `ids.find()` misses and `maxi(0, ...)` lands on entry 0. The store
## is not rewritten for that case, so no read of it can lose a document.
##
## **Persistence mirrors the old column exactly:** a pick calls
## `SettlementTypeStore.set_faction_default` and nothing else. The store is a
## static with no change signal and no dirty flag; `app.gd::_project_documents()`
## serialises `SettlementTypeStore.document()` at every save, so there is nothing
## to mark. Not touching the engine, it needs no `roster_changed` either -- no
## label, list row or other tab reads a default type.
##
## The faction id is captured at build time, not read from `_selected` in the
## callback: the pane is rebuilt on every faction switch, and a callback that
## re-read `_selected` could write one faction's pick into another's row (the
## FR-02 hazard in a new place). Like the other pickers it holds no focus, so
## `_commit_focused_field()` has no text field of its own to flush here.
##
## The option list is read from the store when the pane is built; the library is
## edited in another window, so `open()` (which rebuilds every pane) is what
## refreshes it. With no type authored the picker still shows "None", plus a note
## saying where types are made, rather than an inert-looking empty control.
func _default_type_choice(parent: Control) -> void:
	var fid := _selected
	var labels: Array = ["None"]
	var ids: Array = [""]
	for t in SettlementTypeStore.types():
		var td: Dictionary = t
		labels.append(String(td.get("name", "Type")))
		ids.append(String(td.get("id", "")))
	var ob := DccWidgets.choice(parent, "Default settlement type", labels,
		maxi(0, ids.find(SettlementTypeStore.faction_default(fid))),
		func(i: int): SettlementTypeStore.set_faction_default(fid, String(ids[i])),
		"The settlement tool applies this type's bundle (kind, specialisation, traits, walls, age policy) to a place dropped in this faction's territory. None behaves exactly as before. Types are authored in the Settlement types window.")
	ob.name = "DefaultType"
	if ids.size() == 1:
		DccWidgets.note(parent, "No settlement types yet -- create them with Settlement types… in the Civilization dock's Factions category.")


# -- Currency (Ruling R, kept by AR; Ruling AU) -----------------------------

## Held so a committed edit can refresh the example line without rebuilding
## the inspector under the field the user is typing in.
var _currency_example: Label

## The faction's own money -- Ruling AU: *"Each faction carries its own
## currency; the user types its rate in the faction roster and the engine only
## converts. No rate is derived from the economy."* Three free fields in the
## Identity rows' own shape (the `_colour_row` label column).
##
## **An unset member is shown as a placeholder, never as a value.** The field
## stays empty and its ghost text says what stands in -- "<faction> currency",
## "¤", "1 (at par, default)" -- so nothing reads as a choice nobody made.
## Clearing a field is how you get the default back.
##
## The rate is sent as typed text: `civ_set_faction_currency` parses it, so
## "abc" is refused rather than read as 0 by `to_float()`, and a refusal
## puts the stored value back.
func _build_currency(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Currency")
	var cur := bridge.civ_faction_currency(_selected)
	if cur.is_empty():
		DccWidgets.note(sec, "Unclaimed land issues no currency: trade into it reads in world price-index units.")
		return
	_currency_field(sec, "Name", "name", cur, "The currency's name, shown beside this faction's trade values.")
	_currency_field(sec, "Symbol", "symbol", cur, "Drawn beside every amount in this currency. Up to six characters.")
	_currency_field(sec, "Rate", "rate", cur,
		"Units of this currency per one unit of the world price index -- the scarcity price the trade match gives every good, 1 for a good whose world demand and supply balance. At 12, a balanced good costs 12 of this faction's money. You set it; the engine only converts, and no trade flow changes with it.")
	_currency_example = DccWidgets.note(sec, "")
	_refresh_currency_example()

## One text row of the currency card (`key` is a currency member such as `rate`).
## Shows the stored value, or blank with the default as placeholder. Commits on
## Enter and on focus loss -- the latter guarded by `_rebuilding`, so teardown
## cannot write a stale value (FR-02) -- through `_set_currency`.
func _currency_field(parent: Control, label_text: String, key: String, cur: Dictionary, tip: String) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = 24
	row.tooltip_text = tip
	var l := DccTheme.mono_label(label_text, "text_dim", DccTheme.FS_SMALL, 0)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.clip_text = true
	row.add_child(l)
	var le := LineEdit.new()
	le.name = "Currency_" + key
	le.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	le.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	le.tooltip_text = tip
	le.text = _currency_text(cur, key)
	le.placeholder_text = _currency_placeholder(cur, key)
	DccWidgets.well(le)
	le.text_submitted.connect(func(t: String): _set_currency(key, t, le))
	## Guarded against its own teardown -- see `_rebuilding` (FR-02).
	le.focus_exited.connect(func():
		if _rebuilding:
			return
		_set_currency(key, le.text, le))
	row.add_child(le)
	parent.add_child(row)

## The stored value, or "" when the member is unset (the placeholder shows the
## default then).
static func _currency_text(cur: Dictionary, key: String) -> String:
	if bool(cur.get(key + "_default", true)):
		return ""
	if key == "rate":
		return _rate_text(float(cur.get("rate", 0.0)))
	return String(cur.get(key, ""))

## Placeholder text for a currency field left at its default: "1 (at par, default)" for `rate`, else the default value with "(default)". Display only; `_currency_text` is what an edit is compared against.
static func _currency_placeholder(cur: Dictionary, key: String) -> String:
	if key == "rate":
		return "1 (at par, default)"
	return "%s (default)" % String(cur.get(key, ""))

## `%g`-style: 12.5 not 12.500000, and 0.001 not 0.0.
static func _rate_text(r: float) -> String:
	return String.num(r, 6)

## Writes one member, then says what happened. The engine call comes first
## and `roster_changed` after it, so a listener re-reading the currency sees
## the new value (`MISTAKES.md`, "Emit a change signal").
func _set_currency(key: String, value: String, le: LineEdit) -> void:
	var before := bridge.civ_faction_currency(_selected)
	if value.strip_edges() == _currency_text(before, key):
		return
	if not bridge.civ_set_faction_currency(_selected, key, value):
		var why := "a number above zero" if key == "rate" else "at most six characters"
		app.set_status("hint", "Rejected -- a currency %s must be %s. Kept %s." % [
			key, why, _currency_text(before, key) if _currency_text(before, key) != "" else "the default"], "accent")
		if is_instance_valid(le):
			le.text = _currency_text(before, key)
		return
	var cur := bridge.civ_faction_currency(_selected)
	if is_instance_valid(le):
		le.text = _currency_text(cur, key)
		le.placeholder_text = _currency_placeholder(cur, key)
	_refresh_currency_example()
	roster_changed.emit()

## Update the worked-example line ("a good at world price 1 costs ...") from the
## engine's price conversion for the selected faction, noting when the rate is the
## default par. Blank when the engine cannot answer; must not guess a currency.
func _refresh_currency_example() -> void:
	if _currency_example == null or not is_instance_valid(_currency_example):
		return
	var p := bridge.civ_price_in_currency(1.0, _selected)
	if p.is_empty():
		_currency_example.text = ""
		return
	_currency_example.text = "A good at world price 1 costs %s %s here%s. Trade values under Civilization ▸ Economy ▸ Trade flows are shown in the importer's currency." % [
		_rate_text(float(p.get("amount", 0.0))), String(p.get("symbol", "")),
		" (at par: no rate set)" if bool(p.get("rate_default", true)) else ""]


# -- Tariffs (Ruling AE) ------------------------------------------------------

## `OUTSTANDING_WORK.md`'s "Tariffs have no control": the rate THIS faction,
## as importer, levies on goods arriving from every other faction --
## `cartalith_civ::trade::Tariff` is directional and stored on the
## *importer's* row (`civ_roster_bridge.rs::FactionEntry::tariffs`), so the
## importer's own inspector pane is the natural home: one row per possible
## exporter, in the Currency block's own label-column shape, right below it
## -- both are a faction's own economic policy over the trade match.
##
## Unclaimed (`_selected == 0`) cannot levy one -- `FactionRoster::set_tariff`
## refuses it outright ("Unclaimed... has no government to levy with") -- so
## the section says that rather than drawing rows nobody could fill in.
##
## A rate is typed as a percentage (0-100) and stored as the engine's `0..=1`
## fraction. Blank is "no tariff", which is also the engine's own encoding --
## `set_tariff`'s own doc: "rate 0.0 removes the row, so 'no tariff' has
## exactly one encoding" -- so an empty field is the real absent state, never
## a fake zero standing in for one (`MISTAKES.md`).
func _build_tariffs(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Tariffs")
	if _selected <= 0:
		DccWidgets.note(sec, "Unclaimed levies no tariffs: it has no government to levy with.")
		return
	var others: Array = []
	for f in bridge.get_factions():
		var d: Dictionary = f
		if int(d.get("id", -1)) != _selected:
			others.append(d)
	if others.is_empty():
		DccWidgets.note(sec, "No other faction to tax yet -- add one first.")
		return
	for d in others:
		_tariff_row(sec, int(d.get("id", -1)), String(d.get("name", "?")))
	DccWidgets.note(sec,
		"The rate this faction charges on goods crossing in FROM the faction named, as importer -- "
		+ "the reverse direction is that faction's own row, not this one. Applied by the trade match "
		+ "(Civilization ▸ Economy ▸ Trade flows); the busiest-partners readout below re-matches "
		+ "itself on an edit when a match is already held, so its numbers move without a manual re-run.")

## One Tariffs row: the percentage this faction, as importer, levies on goods
## from `exporter_id`. Blank is no tariff and 100 an embargo (tooltip). Commits on
## Enter and on guarded focus loss through `_set_tariff`, whose engine call precedes
## the change signal.
func _tariff_row(parent: Control, exporter_id: int, exporter_name: String) -> void:
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	row.custom_minimum_size.y = 24
	row.tooltip_text = ("The fraction of every flow's volume this faction's customs removes when it "
		+ "arrives from %s. Blank or 0 is no tariff; 100 is an embargo -- the flow's volume reaches "
		+ "zero and it drops out of the match entirely.") % exporter_name
	var l := DccTheme.mono_label(exporter_name, "text_dim", DccTheme.FS_SMALL, 0)
	l.custom_minimum_size.x = DccWidgets.ROW_LABEL_W
	l.clip_text = true
	row.add_child(l)
	var le := LineEdit.new()
	le.name = "Tariff_%d" % exporter_id
	le.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	le.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	le.tooltip_text = row.tooltip_text
	le.placeholder_text = "0 (none)"
	le.text = _tariff_text(bridge.civ_trade_tariff(_selected, exporter_id))
	DccWidgets.well(le)
	le.text_submitted.connect(func(t: String): _set_tariff(exporter_id, t, le))
	## Guarded against its own teardown -- see `_rebuilding` (FR-02), the same
	## guard `_currency_field`'s `focus_exited` uses.
	le.focus_exited.connect(func():
		if _rebuilding:
			return
		_set_tariff(exporter_id, le.text, le))
	row.add_child(le)
	parent.add_child(row)

## `""` for no tariff (the engine's own zero, and the field's own blank
## state), else the percentage with no trailing zeros -- `12` not
## `12.000000`, `0.5` not `0.005`.
static func _tariff_text(rate: float) -> String:
	if rate <= 0.0:
		return ""
	return String.num(rate * 100.0, 4)

## Writes one tariff row, then says what happened. Percentage in, `0..=1`
## fraction out to the engine; a blank field means 0 (no tariff), the
## engine's own encoding for "unset" -- never a fake number standing in for
## it. The engine call comes first and `tariff_changed` after it, so a
## listener re-reading the tariff sees the new value (`MISTAKES.md`, "Emit a
## change signal").
func _set_tariff(exporter_id: int, value: String, le: LineEdit) -> void:
	var before := bridge.civ_trade_tariff(_selected, exporter_id)
	var text := value.strip_edges()
	if text == _tariff_text(before):
		return
	var pct := 0.0
	if text != "":
		if not text.is_valid_float():
			app.set_status("hint",
				"Rejected -- a tariff must be a number from 0 to 100. Kept %s." % _tariff_display(before),
				"accent")
			if is_instance_valid(le):
				le.text = _tariff_text(before)
			return
		pct = text.to_float()
	var rate := pct / 100.0
	if not bridge.civ_set_trade_tariff(_selected, exporter_id, rate):
		app.set_status("hint",
			"Rejected -- a tariff must be 0 to 100%%. Kept %s." % _tariff_display(before), "accent")
		if is_instance_valid(le):
			le.text = _tariff_text(before)
		return
	var after := bridge.civ_trade_tariff(_selected, exporter_id)
	if is_instance_valid(le):
		le.text = _tariff_text(after)
	## FH-6: the Relations tab MENTIONS this rate on each pair row, read live
	## when that tab is built. A built-but-hidden Relations pane would keep the
	## pre-edit number, so every other pane is dropped to rebuild on its next
	## show (the visible Economy pane keeps its focused field). Nothing cached
	## depends on a tariff -- `relations` and the economy rows do not read it --
	## so no cache is marked stale.
	_drop_panes(_tab)
	tariff_changed.emit()

## A tariff as shown in a rejection message: `_tariff_text(rate)` when positive, "0" otherwise.
static func _tariff_display(rate: float) -> String:
	return _tariff_text(rate) if rate > 0.0 else "0"


# -- Territory fit (`_civTerrainFitHtml`) -----------------------------------

## Territory tab, "Territory fit" section for the selected faction: its terrain mix (river, coast,
## arid, forest, hills) from the cached record (`_fit_for`) and, when the engine gave one, the verdict line
## against the world average. Shows a dash with `NO_CLAIM_GRID` when there is no claim grid, and a prompt
## to reopen the roster when no record was computed.
func _build_terrain_fit(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Territory fit")
	_ensure_fits()
	var fit := _fit_for(_selected)
	if fit.is_empty():
		DccWidgets.note(sec, "Reopen the roster to recompute terrain composition.")
		return
	if String(fit.get("absent", "")) == "no_claim_grid":
		## Composition is a share of the faction's claimed cells; with no claim
		## grid there is no mix, and an all-zero one would read "no river".
		DccWidgets.note(sec, "Composition: —   " + NO_CLAIM_GRID)
		return
	var mix: Dictionary = fit.get("mix", {})
	var parts: Array[String] = []
	for k in ["river", "coast", "arid", "forest", "hills"]:
		parts.append("%s %d%%" % [String(k).capitalize(), int(round(float(mix.get(k, 0.0)) * 100.0))])
	if bool(fit.get("has_verdict", false)):
		var verdict := String(fit.get("verdict", "typical"))
		var word := "a strong match" if verdict == "match" else ("a mismatch" if verdict == "mismatch" else "roughly typical")
		var line := DccTheme.label("%s territory: %d%% vs. world average %d%% — %s for a %s culture." % [
			String(fit.get("key", "?")).capitalize(),
			int(round(float(fit.get("value", 0.0)) * 100.0)),
			int(round(float(fit.get("world_mean", 0.0)) * 100.0)),
			word, String(fit.get("culture", "?")).capitalize()], "text", DccTheme.FS_SMALL)
		line.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		## `c("good")` since 2026-09-03, and this row is the reason that token
		## now exists. It was the literal `Color(0.48, 0.78, 0.49)` -- #7ac77d,
		## the same colour in both themes, which measures **1.96:1** against the
		## light `panel` #fbfaf7 and is unreadable there. It was also the one raw
		## chrome colour left in any of the nine windows, and therefore the one
		## thing in this file a theme flip could not repaint: `DccTheme.remap()`
		## matches a baked colour back to the token that produced it, and a
		## literal matches no token.
		##
		## The `mismatch` half stays `accent` deliberately. A mismatch is a
		## remark, not a failure -- for common/imperial the engine returns no
		## verdict at all rather than fabricating one, which is the `else` branch
		## below -- so `block`, which this shell spends on conflicts and
		## destructive actions, would overstate it.
		if verdict == "match":
			line.add_theme_color_override("font_color", DccTheme.c("good"))
		elif verdict == "mismatch":
			line.add_theme_color_override("font_color", DccTheme.c("accent"))
		sec.add_child(line)
	else:
		DccWidgets.note(sec,
			"%s culture has no terrain theme — composition shown for reference only. The engine "
			% String(fit.get("culture", "?")).capitalize()
			+ "returns no verdict for common/imperial rather than fabricating one, which is the "
			+ "reference's own discipline.")
	DccWidgets.note(sec, " · ".join(parts))


# -- Territory tab (FACTION_HUB_DESIGN §3.5, FH-4) ---------------------------

## The Territory tab: what the selected faction holds and how it holds it.
## Order is the design's: the claim figures first (they are what the verdict
## and the mix are fractions of), then the fit, the provinces, and last the
## on-demand influence reading. Builds only this tab; `_ensure_fits()` is the
## sole O(cells) call it makes unprompted, and `civ_territory_influence()` is
## never called here -- only by its button. Never offers to clear a faction's
## claims (the design's §3.5 leaves that to the Territories tool, deliberately).
func _build_tab_territory(parent: Control, d: Dictionary) -> void:
	_build_claims_block(parent, d)
	_build_terrain_fit(parent)
	_build_provinces_block(parent)
	_build_influence_block(parent)


## The claim figures and the two actions. The "Capital / Settlements / Settled
## population" line stays here, as it did in the Overview block this replaces,
## until the Settlements tab carries it (`_claimsabsent_probe` and
## `_factionhub_probe` still read "Capital:" on this tab).
##
## Absent data is honest: `civ_faction_territory_stats` answers `{}` when there
## is no claim grid, and every number then reads "—" with `NO_CLAIM_GRID`, never
## a zero (`MISTAKES.md`: never encode "no value" as a plausible value).
func _build_claims_block(parent: Control, d: Dictionary) -> void:
	var sec := DccWidgets.section(parent, "Claims")
	var stats := bridge.civ_faction_territory_stats(_selected)
	var cap := _capital_of(_selected)
	var cap_name: String = String(cap.get("name", "")) if not cap.is_empty() else "none"
	DccWidgets.note(sec, "Capital: %s   ·   Settlements: %d   ·   Settled population: %s" % [
		cap_name, int(d.get("settlement_count", 0)), _thousands(int(d.get("population", 0)))])
	## PC-7 follow-up (`PC_SHELL_PROPOSAL.md` 3.6, flow F3: "Capital: X is a link that selects it"): the
	## capital is a link, through the one selection path. The note above keeps its text (probes read it);
	## the link is the row beneath it, drawn only when the faction holds a settlement. It pans to the place
	## as every other roster row does, selects it, and closes the window only where the window is modal
	## (the tablet and phone): the desktop's context window stays open and follows the selection.
	var cap_idx := _capital_index(_selected)
	if cap_idx >= 0:
		var cap_link := DccWidgets.text_button(sec, "Capital: %s ›" % cap_name, func() -> void:
			var s: Dictionary = bridge.settlements()[cap_idx]
			app.viewport.move_view_to(float(int(s.get("x", 0))), float(int(s.get("y", 0))))
			app.select("settlement", cap_idx)
			if not ContextWindow.applies(app):
				hide())
		cap_link.name = "CapitalLink"
		cap_link.alignment = HORIZONTAL_ALIGNMENT_LEFT
		cap_link.add_theme_color_override("font_color", DccTheme.c("accent"))
		cap_link.tooltip_text = "Select %s, this faction's capital, and show it on the map." % cap_name
		cap_link.set_meta("ctx_target", {"kind": "settlement", "id": cap_idx})
	var line: Label
	if not stats.is_empty():
		line = DccWidgets.note(sec, "Territory: %s km² over %d claimed cells (%d contested)" % [
			_thousands(int(float(stats.get("area_km2", 0.0)))),
			int(stats.get("claimed_cells", 0)), int(stats.get("contested_cells", 0))])
	else:
		## With a faction on screen there is a world, so an empty answer has
		## one cause: `civ_faction_territory_stats`' "unknown" (its Rust doc).
		line = DccWidgets.note(sec, "Territory: —   " + NO_CLAIM_GRID)
	line.name = "TerritoryClaims"
	_build_stale_chip(sec)
	var claim := DccWidgets.action(sec, "Claim cells for this faction", func():
		## Hidden first so the map is reachable to paint on, the same as the
		## focus button below. The handler is the context card's own
		## `civ.faction_claim` action (`CivilizationWorkspace.claim_for_faction`):
		## it arms the Territory tool with this faction picked. Nothing is painted.
		var fid := _selected
		hide()
		app.claim_cells_for_faction(fid))
	claim.name = "ClaimCells"
	claim.tooltip_text = "Arms the Territory tool with this faction picked, as the map context card's 'Claim for …' row does. Nothing is painted until you brush."
	if not cap.is_empty():
		var focus := DccWidgets.action(sec, "Focus on capital", func():
			app.viewport.move_view_to(float(int(cap.get("x", 0))), float(int(cap.get("y", 0))))
			hide())
		focus.name = "FocusCapital"


## The stale-claims chip. Driven by the engine's own staleness graph:
## `bridge.stale_stages()` (cheap, recomputes nothing) carries a `civ` entry when
## the settlements were edited after the civilisation layer was last computed,
## which is exactly when the capital positions and the claim grid under these
## figures may disagree with the map. Hand-painted claims survive a recompute.
## Shown ONLY when the entry is present: `{}` also means "generating" or "an
## older binary", and neither is evidence of staleness, so absence draws nothing
## rather than a reassuring "up to date".
func _build_stale_chip(parent: Control) -> void:
	var stale: Dictionary = bridge.stale_stages()
	if not stale.has("civ"):
		return
	var e: Dictionary = stale["civ"] if stale["civ"] is Dictionary else {}
	var why := String(e.get("reason", ""))
	if why.is_empty():
		why = String(e.get("origin", "an earlier edit"))
	var chip := Label.new()
	chip.name = "StaleClaimsChip"
	chip.text = "Claims may be stale — %s. Civilization ▸ Settlements ▸ Recompute civilisation refreshes them; hand-painted claims survive." % why.replace("_", " ")
	chip.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	chip.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	chip.add_theme_font_size_override("font_size", DccTheme.FS_SMALL)
	chip.add_theme_color_override("font_color", DccTheme.c("stale"))
	var pc := PanelContainer.new()
	pc.name = "StaleClaimsPanel"
	pc.add_theme_stylebox_override("panel", DccWidgets.box("stale", "", 8, 4))
	pc.add_child(chip)
	parent.add_child(pc)


## The faction's provinces: name, capital and cell count. `bridge.provinces()`
## rows carry `{id, faction, name, capital_settlement_index}`; cells come from
## `bridge.province_cell_counts()`, fetched once per staleness. A province whose
## count is unknown (a project reopened without its province raster) shows no
## figure rather than a plausible 0. The capital is looked up in
## `bridge.settlements()` by index; an index outside it reads "—".
func _build_provinces_block(parent: Control) -> void:
	var rows: Array = []
	for p in bridge.provinces():
		if int((p as Dictionary).get("faction", -1)) == _selected:
			rows.append(p)
	var sec := DccWidgets.section(parent, "Provinces (%d)" % rows.size())
	sec.name = "ProvincesSection"
	if rows.is_empty():
		DccWidgets.note(sec, "This faction holds no province.")
		return
	var settlements := bridge.settlements()
	var cells := _province_cells()
	for p in rows:
		var pd: Dictionary = p
		var ci := int(pd.get("capital_settlement_index", -1))
		var cname := "—"
		if ci >= 0 and ci < settlements.size():
			cname = String((settlements[ci] as Dictionary).get("name", "—"))
		var line := "%s   ·   capital %s" % [String(pd.get("name", "?")), cname]
		var pid := int(pd.get("id", 0))
		if cells.has(pid):
			line += "   ·   %d cells" % int(cells[pid])
		var l := DccWidgets.note(sec, line)
		l.name = "Province_%d" % pid


## `province id -> cells`, fetched once per staleness (see `_province_cells_by_id`).
func _province_cells() -> Dictionary:
	if not _province_cells_ready:
		_province_cells_by_id = {}
		for r in bridge.province_cell_counts():
			_province_cells_by_id[int((r as Dictionary).get("id", 0))] = int((r as Dictionary).get("cells", 0))
		_province_cells_ready = true
	return _province_cells_by_id


## "Influence by neighbour": this faction's row and the borders it takes part
## in, from `civ_territory_influence()` -- the same call as
## `Territories ▸ Borders & influence ▸ By faction`, filtered to the selection.
## Behind a button and cached (see `_influence`): the field is rebuilt from the
## capitals by one Dijkstra each, and is NOT the painted claims, which the
## caption says so the two are never read as one.
func _build_influence_block(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Influence by neighbour")
	var run := DccWidgets.action(sec, "Analyse influence", func():
		_influence = bridge.civ_territory_influence()
		_influence_ready = true
		_fill_influence())
	run.name = "AnalyseInfluence"
	run.tooltip_text = "Rebuilds the cost-distance influence field from the capitals and reports this faction's reach and the borders it shares. Computed on demand and dropped; the same reading as Territories ▸ Borders & influence."
	_influence_body = VBoxContainer.new()
	_influence_body.name = "InfluenceBody"
	_influence_body.add_theme_constant_override("separation", 4)
	_influence_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	sec.add_child(_influence_body)
	_fill_influence()


## Fills `_influence_body` from the cache, or says it has not been run. Pure
## presentation over `_influence`; never calls the engine.
func _fill_influence() -> void:
	if _influence_body == null or not is_instance_valid(_influence_body):
		return
	_clear(_influence_body)
	if not _influence_ready:
		DccWidgets.note(_influence_body,
			"Not run yet. Reach is computed from capitals, not read from painted claims.")
		return
	if _influence.is_empty():
		## `{}` is the engine's "nothing to analyse": a world with no capital, or
		## one reopened from a save without its terrain rasters.
		DccWidgets.note(_influence_body,
			"—   No influence to report: this world has no capitals to project territory from, or it was opened from a save without its terrain rasters. Regenerate to use it.")
		return
	var mine: Dictionary = {}
	for r in (_influence.get("factions", []) as Array):
		if int((r as Dictionary).get("id", -1)) == _selected:
			mine = r
	if mine.is_empty():
		DccWidgets.note(_influence_body, "—   This faction has no capital reach on this map.")
	else:
		DccWidgets.note(_influence_body, "Reach: %s cells, %s on a frontier; mean reach %.1f, mean contest %.3f" % [
			_thousands(int(mine.get("cells", 0))), _thousands(int(mine.get("frontier_cells", 0))),
			float(mine.get("mean_influence", 0.0)), float(mine.get("mean_contested", 0.0))])
	var shown := 0
	for r in (_influence.get("borders", []) as Array):
		var b: Dictionary = r
		var a_is := int(b.get("a", -1)) == _selected
		if not a_is and int(b.get("b", -1)) != _selected:
			continue
		var other := String(b.get("b_name", "?")) if a_is else String(b.get("a_name", "?"))
		var l := DccWidgets.note(_influence_body, "%s -- %s frontier cells, mean contest %.3f" % [
			other, _thousands(int(b.get("cells", 0))), float(b.get("mean_contested", 0.0))])
		l.name = "InfluenceNeighbour_%d" % shown
		shown += 1
	if shown == 0:
		DccWidgets.note(_influence_body, "No neighbour meets this faction on a frontier.")
	DccWidgets.note(_influence_body, "Computed from capital reach, not from painted claims.")


# -- Military (`GUI_GAP_REGISTER.md` CV-25 / `MILITARY_MANPOWER_SCOPE.md`) --
#
# This is the block the roster's own "Not built" note used to disclaim. The
# reference's Power breakdown had no reader anywhere in this port until CV-25
# landed, and its manpower half had no model in either codebase until this
# pass built one.
#
# **The two numbers here answer different questions and are labelled as such.**
# `power.military` is the reference's own 0-100 heuristic -- a comparison
# against the other factions on THIS map, explicitly derived and never
# presented as simulated. The four headcounts are absolute and have no
# reference at all. Neither is a rescaling of the other, and presenting one as
# the other would be the easiest wrong thing to do here.

## The cached manpower row for `faction_id` from `_military["factions"]` (filled by
## `_ensure_military()`), or `{}` when that faction has none. Absence means "no row", not zeros.
func _military_row(faction_id: int) -> Dictionary:
	for r in (_military.get("factions", []) as Array):
		if int((r as Dictionary).get("faction", -1)) == faction_id:
			return r
	return {}

## The Military tab (FH-7): the faction's figures (`_build_military_figures`,
## unchanged since FH-0), then its garrisons (`_build_garrison_block`) and the
## conflicts it is a side of (`_build_conflicts_block`). The two new blocks are
## built even when the figures section is withheld (no `civ_military_summary()`
## row, or no claim grid): the conflicts list does not read the manpower model at
## all, and the garrison block says on screen why it has nothing to rank.
## Never builds anything O(cells) beyond `_ensure_military()`'s one cached call.
func _build_military_block(parent: Control) -> void:
	_ensure_military()
	_build_military_figures(parent)
	_build_garrison_block(parent)
	_build_conflicts_block(parent)


## The original Military section: power, fortification counts, the four
## headcounts, the era verdict and the "Full breakdown" navigation. Split out of
## `_build_military_block` so its early returns (no row; no claim grid) end only
## this section and cannot swallow the FH-7 blocks below it.
func _build_military_figures(parent: Control) -> void:
	var row := _military_row(_selected)
	if row.is_empty():
		return
	var sec := DccWidgets.section(parent, "Military")
	DccWidgets.note(sec, "Power: %d/100 relative to the other factions   ·   %d of %d settlements fortified (%d stone, %d palisade, %d ditch)" % [
		int(round(float(row.get("military", 0.0)))), int(row.get("fortified_count", 0)),
		int(row.get("settlement_count", 0)), int(row.get("walled_stone", 0)),
		int(row.get("walled_palisade", 0)), int(row.get("walled_ditch", 0))])

	var m: Dictionary = row.get("manpower", {})
	if String(row.get("absent", "")) == "no_claim_grid":
		## `civ_military_summary`'s own doc: the manpower model's land capacity
		## and road density are claimed-cell integrals, so it is withheld.
		DccWidgets.note(sec, "Standing army, field army and levy: —   " + NO_CLAIM_GRID)
		return
	if m.is_empty():
		return
	DccWidgets.note(sec, "Standing army %s (professional core %s)   ·   sustainable field army %s   ·   emergency levy %s" % [
		_thousands(int(round(float(m.get("standing_army", 0.0))))),
		_thousands(int(round(float(m.get("professional_core", 0.0))))),
		_thousands(int(round(float(m.get("field_army", 0.0))))),
		_thousands(int(round(float(m.get("emergency_mobilization", 0.0)))))])
	DccWidgets.note(sec, "Out of a total population of %s (%.0f%% in farming), of whom %s are of military age. A field army stays out %d days; a full levy %d." % [
		_thousands(int(round(float(m.get("total_population", 0.0))))),
		100.0 * float(m.get("agricultural_labour_ratio", 0.0)),
		_thousands(int(round(float(m.get("mobilization_pool", 0.0))))),
		int(round(float(m.get("field_duration_days", 0.0)))),
		int(round(float(m.get("emergency_duration_days", 0.0))))])
	## The era bands are shares of the CITIZEN / FREE population, not of the
	## total (owner ruling, 2026-08-25 -- the supplied specification's own
	## Republican Rome figure is quoted as "17-29 % of its citizen
	## population"). So that body is named on the line above the verdict
	## rather than being an invisible divisor: a reader has to be able to see
	## what the percentage is a percentage of, and how the government produced
	## it.
	var gov_key := String(m.get("government", ""))
	var gov_row := _government_row(gov_key)
	DccWidgets.note(sec, "Citizen / free population %s — %.0f%% of the total, the share a %s confers. This is what the era bands below are measured against, not the whole population." % [
		_thousands(int(round(float(m.get("citizen_population", 0.0))))),
		100.0 * float(m.get("citizen_fraction", 0.0)),
		String(gov_row.get("label", gov_key.replace("_", " ")))])
	## G1-3 (`GOVERNMENTS_SCOPE.md` §6, "The Military tab"): a form G1 appended
	## says what its citizen row is, an authored ordering anchored to a
	## reference row, so the band verdict below is not read as calibrated.
	if not gov_row.is_empty() and not bool(gov_row.get("reference", true)):
		var anchor_row := _government_row(String(gov_row.get("anchor", "")))
		DccWidgets.note(sec, "%s is one of the added forms: its citizen share is the share a %s confers, an authored ordering placed against that row, not a calibrated value." % [
			String(gov_row.get("label", gov_key)), String(anchor_row.get("label", gov_row.get("anchor", "?")))])
		if gov_key == "nomad_khanate":
			## G1-5 (`manpower::GOVERNMENT_LEVY_BONUS`, Ruling CZ Q5).
			DccWidgets.note(sec, "Its levy reaches further than its extraction alone gives: a bonus for its free horsemen, set so a median khanate's mobilisation lands at the centre of its era's band. Its standing army is unchanged by it.")
	DccWidgets.note(sec, "Reads as a %s (%s). Standing %.2f%% of citizens — %s that era's %.1f–%.1f%% band; mobilization %.1f%% — %s its %.0f–%.0f%%." % [
		String(m.get("era", "?")), String(m.get("era_constraint", "")),
		100.0 * float(m.get("standing_citizen_share", 0.0)),
		String(m.get("era_standing_verdict", "?")),
		100.0 * float(m.get("era_standing_lo", 0.0)), 100.0 * float(m.get("era_standing_hi", 0.0)),
		100.0 * float(m.get("emergency_citizen_share", 0.0)),
		String(m.get("era_mobilization_verdict", "?")),
		100.0 * float(m.get("era_mobilization_lo", 0.0)),
		100.0 * float(m.get("era_mobilization_hi", 0.0))])
	## Closes the modal on the way, the same shape `_build_settlement_sublist`
	## already uses -- leaving a roster window open over the category it just
	## navigated to would hide the thing it sent the reader to look at.
	var go := DccWidgets.action(sec, "Full breakdown → Civilization ▸ Military",
		func():
			hide()
			app.select_domain_category("civilization", "Military"))
	go.alignment = HORIZONTAL_ALIGNMENT_LEFT


## The most places the garrison list draws for one faction (FH-7). A labelled
## judgement, not a measurement: the list is one `Button` per place, and a faction
## on a large world can hold hundreds of settlements, which would build hundreds of
## nodes on a window that must stay light to open (`FACTION_HUB_DESIGN.md` §8).
## 40 is a labelled judgement of what a person scans in one sitting; it is NOT enough
## to show every place on this project's probe world, where the largest faction holds
## 81 settlements (measured, 2026-10-05), so the truncation line is the common case
## there, not a corner. When the faction has more, the block says so on screen and
## gives the true count; it never truncates silently.
const GARRISON_ROW_CAP := 40


## The cap in force. A member only so that `_factionhub_probe.gd` can lower it to
## exercise the truncation line with a small cap on any world;
## nothing in the shell writes it.
var _garrison_cap := GARRISON_ROW_CAP


## The sort key of a garrison row for `DccWidgets.largest_first`: the largest garrison
## first, a place with no garrison figure after every place that has one, ties by
## population, then by the row's own place in the array (FX-03).
## Must never treat an absent `garrison` as 0 (`MISTAKES.md`): absent sorts last
## and is drawn as a dash, so a place the engine could not give a figure for does
## not look like one that has a garrison of nothing.
static func _garrison_then_pop(p: Dictionary) -> Array:
	return [int(p.has("garrison")), int(p.get("garrison", 0)), int(p.get("pop", 0))]


## This faction's rows of `civ_military_summary()`'s `settlements` array, in the
## order `_garrison_then_pop` gives. Pure over its arguments (the probe calls it
## with a fixture) and never touches the engine.
static func _garrison_places(places: Array, fid: int) -> Array:
	var mine: Array = []
	for p in places:
		if int((p as Dictionary).get("faction", 0)) == fid:
			mine.append(p)
	return DccWidgets.largest_first(mine, _garrison_then_pop)


## "Garrison and fortification strength of this faction's places" (FH-7,
## `FACTION_HUB_DESIGN.md` §3.5): the per-faction cut of Civilization > Military >
## Garrisons (`civilization_workspace.gd::_fill_garrisons`) with each place's wall
## and defensibility (that category's Fortifications section) beside its garrison.
##
## **Same data path, no new call.** The rows come out of `_military` -- the one
## cached `civ_military_summary()` the figures above already fetched -- so this
## adds no engine pass and no per-settlement call. That summary is the LIVE
## reading ("the world as it stands"); the Military category reads the same split
## at the Timeline cursor's year, which differs only once a year is recorded. The
## block says which it is, rather than letting the two be mistaken for one another.
##
## Each row opens the Place editor for that settlement, the way the Settlements
## sublist's rows do (`_open_place`). At most `GARRISON_ROW_CAP` rows are drawn and
## the truncation is stated. With no claim grid the engine splits no army (every
## place lacks a `garrison`), so the rows show a dash and `NO_CLAIM_GRID` says why.
func _build_garrison_block(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Garrisons and fortifications")
	sec.name = "GarrisonBlock"
	var frow := _military_row(_selected)
	var mine := _garrison_places(_military.get("settlements", []) as Array, _selected)
	if mine.is_empty():
		DccWidgets.note(sec, "—   No settlements to garrison: this faction holds none, or no world has been generated.").name = "GarrisonNote"
		return
	var no_grid := String(frow.get("absent", "")) == "no_claim_grid"
	var head := "%d places." % mine.size()
	if frow.has("garrison_total"):
		head = "%d places, %s in garrison (its whole standing army, split across them)." % [
			mine.size(), _thousands(int(frow["garrison_total"]))]
	DccWidgets.note(sec, head + " Where the standing army is quartered when no campaign runs, by population, walls, capital and border exposure -- the world as it stands. Civilization ▸ Military shows the same split at the Timeline year.").name = "GarrisonNote"
	if no_grid:
		DccWidgets.note(sec, "Garrison: —   " + NO_CLAIM_GRID).name = "GarrisonAbsent"
	elif not frow.has("garrison_total"):
		DccWidgets.note(sec, "Garrison: —   This faction's standing army could not be split (no settlement with a population).").name = "GarrisonAbsent"
	var shown := mine.size() if mine.size() <= _garrison_cap else _garrison_cap
	for i in shown:
		var pd: Dictionary = mine[i]
		var idx := int(pd["index"]) if pd.has("index") else -1
		var gtxt := "—"
		if pd.has("garrison"):
			gtxt = "%s (%.0f%%)" % [_thousands(int(pd["garrison"])), 100.0 * float(pd.get("garrison_share", 0.0))]
		var b := DccWidgets.action(sec, "%s -- garrison %s · %s wall · defence %.2f" % [
			String(pd.get("name", "?")), gtxt, String(pd.get("wall_spec", "none")),
			float(pd.get("defensibility", 0.0))],
			_open_place.bind(idx))
		b.name = "Garrison_%d" % idx
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.disabled = idx < 0
		b.tooltip_text = ("Population %s · %s · border exposure %.2f · walls/capital multiplier ×%.2f. "
			+ "Centres the map on it and opens its editor.") % [
			_thousands(int(pd.get("pop", 0))), String(pd.get("kind", "?")).capitalize(),
			float(pd.get("border_exposure", 0.0)), float(pd.get("garrison_multiplier", 1.0))]
	if mine.size() > shown:
		DccWidgets.note(sec, "Showing the %d largest of %d places; the rest are on the Settlements tab." % [
			shown, mine.size()]).name = "GarrisonTruncated"


## Centres the map on settlement `idx` (an index into `bridge.settlements()`),
## closes this window and opens that settlement's Place editor -- exactly the
## Settlements sublist row's action. Does nothing for an index the roster no longer
## holds (a row can outlive an edit), rather than opening the editor on whatever
## settlement now sits at that index.
func _open_place(idx: int) -> void:
	var roster := bridge.settlements()
	if idx < 0 or idx >= roster.size():
		return
	var s: Dictionary = roster[idx]
	app.viewport.move_view_to(float(int(s.get("x", 0))), float(int(s.get("y", 0))))
	## PC-1: the row selects the place (the one selection), so the dock and CIVIL show it too.
	app.select("settlement", idx)
	hide()
	app.open_place_editor(idx)


## The rows of `conflict_list()` that name faction `fid` among their `sides`, in
## the engine's order. Pure over its arguments. `sides` is a `PackedInt32Array` of
## faction ids (Unclaimed is never a side); a conflict with no sides is a side of
## nobody and appears under no faction.
static func _conflicts_of(rows: Array, fid: int) -> Array:
	var out: Array = []
	for c in rows:
		if Array((c as Dictionary).get("sides", PackedInt32Array())).has(fid):
			out.append(c)
	return out


## "Conflicts this faction is a side of" (FH-7, `FACTION_HUB_DESIGN.md` §3.5):
## `conflict_list()` -- the one store behind Civilization > Military > Conflicts --
## filtered to the selected faction. Each row names the conflict, its kind, years
## and the other sides, and opens the right dock's Conflict context
## (`CivilizationWorkspace.select_conflict` through `app.open_conflict`) where
## the sides are edited.
##
## **No side-editing control lives here** (the design's explicit rule): the only
## buttons are the rows that open the dock. The list is not cached -- the call is a
## copy of a short vector and the dock edits the store live, so a cache would only
## be a way to show a stale side; `open()` and every rebuild re-read it.
func _build_conflicts_block(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Conflicts")
	sec.name = "ConflictsBlock"
	var all := bridge.conflict_list()
	var mine := _conflicts_of(all, _selected)
	if mine.is_empty():
		var why := "No conflicts are drawn yet." if all.is_empty() \
			else "None of the %d drawn conflicts names this faction as a side." % all.size()
		DccWidgets.note(sec, why + " Conflicts are drawn with the Conflict tool in %s, and their sides are set in the right dock's Conflict context." % DccWidgets.tools_home()).name = "ConflictsNote"
		return
	var year := bridge.get_civ_year()
	for c: Dictionary in mine:
		var id := int(c.get("id", 0))
		var nm := String(c.get("name", ""))
		var span := "%d–%s" % [int(c.get("start_year", 0)),
			str(int(c["end_year"])) if c.has("end_year") else "ongoing"]
		var others: PackedStringArray = []
		for f in Array(c.get("sides", PackedInt32Array())):
			if int(f) != _selected:
				var fd := _faction(int(f))
				others.append(String(fd.get("name", "Faction %d" % int(f))))
		var b := DccWidgets.action(sec, "%s%s · %s · %s · %s" % [
			"● " if c.get("active", false) else "○ ",
			nm if not nm.is_empty() else "(unnamed #%d)" % id,
			CivilizationWorkspace.CONFLICT_KIND_LABELS.get(String(c.get("kind", "")), "?"), span,
			("against " + ", ".join(others)) if not others.is_empty() else "no other side named"],
			_open_conflict.bind(id))
		b.name = "Conflict_%d" % id
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.tooltip_text = (("Active in %d" if c.get("active", false) else "Not active in %d")
			+ ". Closes this window and opens the right dock's Conflict context, where the sides are edited.") % year


## Closes this window and opens conflict `id` in the right dock via the shell
## (`app.open_conflict`), which finds the CIVIL workspace by capability the way
## `claim_cells_for_faction` does. The hub itself edits nothing about a conflict.
func _open_conflict(id: int) -> void:
	hide()
	app.open_conflict(id)


# -- Settlement sublist (`_civRenderFactionSettlementSublist`) --------------

## The selected faction's settlements as a collapsible group: every settlement whose `faction` is
## `_selected`, largest population first. Each row opens `place_editor_window` for that settlement and
## carries a Transfer button (FH-9). An empty world or empty faction shows a note instead of rows.
func _build_settlement_sublist(parent: Control) -> void:
	var all := bridge.settlements()
	var mine: Array = []
	for i in all.size():
		var s: Dictionary = all[i]
		if int(s.get("faction", 0)) == _selected:
			mine.append({"index": i, "data": s})
	var grp := DccWidgets.group(parent, "Settlements (%d)" % mine.size(), false)
	if mine.is_empty():
		DccWidgets.note(grp, "No settlements yet. Paint territory or drop one with the Settlement tool.")
		return
	mine = DccWidgets.largest_first(mine, func(e): return int(e.data.population))
	for e in mine:
		var s: Dictionary = e.data
		var idx: int = e.index
		## FH-9: one row = the open-editor action (fills the width) + a
		## "Transfer..." button. `row` is captured by the Transfer lambda and the
		## button re-found through it, because a GDScript lambda captures a
		## variable's value at creation and the button does not exist yet then.
		var row := HBoxContainer.new()
		row.name = "SettlementRow_%d" % idx
		row.add_theme_constant_override("separation", 4)
		row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		grp.add_child(row)
		var b := DccWidgets.action(row, "%s — %s, %s" % [
			String(s.get("name", "?")), String(s.get("kind", "?")).capitalize(),
			_thousands(int(s.get("population", 0)))],
			func():
				app.viewport.move_view_to(float(int(s.get("x", 0))), float(int(s.get("y", 0))))
				app.select("settlement", idx)  ## PC-1: the row selects the place
				hide()
				app.open_place_editor(idx))
		b.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		b.alignment = HORIZONTAL_ALIGNMENT_LEFT
		b.tooltip_text = "Centre the map on it and open its editor."
		var t := DccWidgets.action(row, "Transfer…",
			func(): _open_transfer_menu(row.get_node("Transfer_%d" % idx) as Control, idx))
		t.name = "Transfer_%d" % idx
		t.tooltip_text = "Move this settlement to another faction. Same move as the Place editor's Polity picker: the settlement's land goes with it (a Metropolis, Capital or City takes its whole connected province, a smaller place only its own cell), you are asked to confirm first, and it is not undoable -- repaint with the Territory tool."


## The factions a settlement currently held by `current` can be transferred to,
## as `[{"id": int, "name": String}]`, in roster order. The same list the Place
## editor's Polity picker offers (`get_factions()`), minus the owner -- a move to
## the faction it already belongs to would be the engine's "no change", so it is
## not offered rather than offered and refused. Unclaimed (0) is not a roster
## row and is not offered, exactly as in the picker. Public so the probe reads
## the same list the menu is built from.
func transfer_targets(current: int) -> Array:
	var out: Array = []
	for f in bridge.get_factions():
		var d: Dictionary = f
		var id := int(d.get("id", 0))
		if id != current:
			out.append({"id": id, "name": String(d.get("name", "Faction %d" % id))})
	return out


## FH-9's Transfer chooser: a styled popup under the row's button listing
## `transfer_targets`. Choosing one hands off to `_transfer`; nothing is applied
## here. FR-02: the focused field is committed first, as every selection change
## here does. The popup frees itself when it closes, so a row rebuilt under it
## (a transfer refreshes the whole tab) never leaves a stale menu behind.
func _open_transfer_menu(anchor: Control, idx: int) -> void:
	_commit_focused_field()
	var all := bridge.settlements()
	if idx < 0 or idx >= all.size():
		return
	var targets := transfer_targets(int((all[idx] as Dictionary).get("faction", 0)))
	if targets.is_empty():
		app.set_status("hint", "There is no other faction to transfer to -- add one first.", "accent")
		return
	var pm := PopupMenu.new()
	pm.name = "TransferMenu"
	DccWidgets.style_popup(pm)
	for i in targets.size():
		pm.add_item("%d · %s" % [int(targets[i]["id"]), String(targets[i]["name"])], i)
	pm.id_pressed.connect(func(i: int): _transfer(idx, int(targets[i]["id"])))
	pm.popup_hide.connect(pm.queue_free)
	add_child(pm)
	var r := anchor.get_global_rect()
	var w := anchor.get_window()
	if w != null and w.is_embedded():
		r.position += Vector2(w.position)
	DccWidgets.popup_anchored(pm, r, maxi(220, int(r.size.x)))


## Moves settlement `idx` to faction `to` through `app.transfer_settlement` --
## the Place editor's own Polity flow (engine preview, "Move polity?" confirm,
## refusals, no-claim-grid fallback), not a copy of it -- and refreshes this
## window when the flow ends with nothing pending. The Civilization workspace's
## `polity_moved` handler also refreshes a visible hub; the second refresh is
## idempotent and covers the paths that move nothing (a refusal, a label-only
## fallback, a cancel), which emit no `polity_moved`.
func _transfer(idx: int, to: int) -> void:
	app.transfer_settlement(idx, to, func():
		if visible:
			refresh_after_edit())


## The "Not built" block, now at the foot of the Economy tab because what it
## lists is economic: the Power breakdown's non-military axes, tax and trade
## income, craft share. (Its old second paragraph, on relations, moved to the
## Relations placeholder, where it belongs.)
##
## Corrected 2026-09-24 (audit B18): it listed food, exports/imports and
## strategic resources as unbuilt, but `civilization_workspace.gd::
## _fill_faction_economy` draws them (Economy ▸ By faction, off
## `civ_faction_economy`). Still undrawn anywhere: `FactionPower`'s four
## non-military axes, `tax_income`, trade income, `craft_share` -- all from
## `_civFactionAggregates`.
func _build_gaps(parent: Control) -> void:
	var sec := DccWidgets.section(parent, "Not built")
	DccWidgets.note(sec,
		"Not shown in this window: the Power breakdown's four remaining axes (economic, "
		+ "political, cultural, religious), tax income, trade income and craft share. The "
		+ "military axis and the manpower model are live, on the Military tab; a faction's food, "
		+ "surplus, exports, imports and strategic resources are on the Economy tab; its "
		+ "standing with each other faction is on the Relations tab.")


# -- Roster mutation --------------------------------------------------------

## The "+ Add faction" button: asks the engine for a new faction (`civ_add_faction`), selects it,
## marks derived data stale, tells the map (its colour table is one longer) and rebuilds. Shows a hint and changes nothing when the engine refuses (no world).
func _add_faction() -> void:
	var id := bridge.civ_add_faction()
	if id < 0:
		app.set_status("hint", "Generate a world before adding a faction.", "accent")
		return
	_selected = id
	_mark_data_stale()
	roster_changed.emit()
	_rebuild()
	app.set_status("hint",
		"Faction %d added — it owns nothing until you paint territory or reassign a settlement." % id,
		"text_ghost")


## The reference confirms first, and names the consequence in the prompt
## ("Any settlements/territory using it will revert to Unclaimed") -- both
## kept, because both are the point.
func _confirm_remove() -> void:
	var n: int = bridge.civ_faction_count()
	if n <= 0:
		app.set_status("hint", "No faction is left to remove.", "accent")
		return
	## Ruling GI (owner 2026-11-21): the last faction may go too, and its prompt says what the
	## world becomes -- in the same three lines as the ordinary prompt, because the card does
	## not grow for more (`_gi_probe`'s confirm_last frame showed a longer text under its buttons).
	var body := "Remove faction 1, the last one?\n\nIts settlements become loose, each keeping its own garrison."
	if n > 1:
		body = "Remove faction %d?\n\nAny settlements and territory using it will revert to Unclaimed." % n
	## `DccWidgets.confirm()` -- see `right_dock.gd::_confirm_revert` for what a
	## hand-built `ConfirmationDialog` measures as on a phone. `get_ok_button()
	## .text` and `ok_button_text` are the same property by two routes; the
	## helper takes the text and sets it before the window is presented, which
	## the button-object route cannot guarantee.
	DccWidgets.confirm(PopoutHost.dialog_host(app, self), "Remove the last faction?",
		body,
		"Remove",
		func():
			if bridge.civ_remove_faction():
				_selected = mini(_selected, bridge.civ_faction_count())
				_mark_data_stale()
				roster_changed.emit()
				_rebuild())


## Write faction field `key` for the selected faction; the engine's refusal is
## reported on the status bar. Then redraw exactly what the field can move:
## culture rebuilds the visible pane and marks caches stale, government, ag. tech
## and religion drop the hidden panes whose answers depend on them, and a name
## refreshes the list and overview. Anything else changes nothing visible here.
## Must commit a focused field first wherever it rebuilds the inspector (FR-02).
func _set_field(key: String, value: String) -> void:
	if not bridge.civ_set_faction_field(_selected, key, value):
		app.set_status("hint", "Rejected — %s is not a value the engine recognises." % value, "accent")
	if key == "culture":
		## The Territory verdict is a function of culture, and the manpower model
		## reads it too, so both caches go stale and every tab is rebuilt on its
		## next show. The visible pane is rebuilt now, as it always was.
		_mark_data_stale()
		## FR-02 (FH-2): the Culture card now sits in the same pane as the name
		## field, so a culture pick is the likeliest thing to tear down a
		## half-typed rename. Flush it against this faction first, or the
		## teardown guard drops it unwritten.
		_commit_focused_field()
		_rebuild_inspector()
	elif key == "government" or key == "ag_tech":
		## Neither is shown outside Identity, but the Military tab's whole answer
		## moves with both (they are two of the manpower model's five variables):
		## it used to keep showing the pre-edit numbers until the hub was reopened.
		## The visible Identity pane keeps its focused control; only the other,
		## hidden panes are dropped, to be rebuilt on their next show.
		_mark_data_stale()
		_drop_panes(_tab)
	elif key == "religion" or key == "religious_policy":
		## FH-6: the Relations tab's Faith group names the state religion and
		## the pair rows' faith term (`religion_term`) is a function of it, so a
		## hidden, already-built Relations pane would keep the pre-edit answer.
		## Same shape as the government branch above: caches stale, other panes
		## dropped, the visible Identity pane (and its focus) kept.
		_mark_data_stale()
		_drop_panes(_tab)
		if key == "religion":
			_forget_town_layouts()
	elif key == "name":
		_rebuild_list()
		_rebuild_overview()
		roster_changed.emit()


# -- Helpers ----------------------------------------------------------------

## The `bridge.get_factions()` row for faction id `fid`, or `{}` when no faction has that id.
func _faction(fid: int) -> Dictionary:
	for f in bridge.get_factions():
		if int((f as Dictionary).get("id", -1)) == fid:
			return f
	return {}


## The cached terrain-fit record (`civ_faction_terrain_fits`) for faction `fid` from `_fits`, or `{}` when
## none was computed.
func _fit_for(fid: int) -> Dictionary:
	for f in _fits:
		if int((f as Dictionary).get("faction", -1)) == fid:
			return f
	return {}


## The faction's seat, derived as the reference's `_civFactionCapital` does: the
## most populous capital or metropolis, else the most populous settlement of any
## kind. Returns `{}` for a faction with no settlements. There is no override
## field to read; the result is always computed from kind and population.
func _capital_of(fid: int) -> Dictionary:
	var i := _capital_index(fid)
	return (bridge.settlements()[i] as Dictionary) if i >= 0 else {}


## The index in `bridge.settlements()` of faction `fid`'s capital, or -1 when it holds no settlement (never 0 as
## a stand-in: PC-7 follow-up, `MISTAKES.md`, "no value as a plausible value"). `_civFactionCapital`: the
## highest-pop capital/metropolis, else the highest-pop settlement of any kind -- fully derived from kind/pop,
## no override field, exactly as the reference derives it. `_capital_of()` is this function's row.
func _capital_index(fid: int) -> int:
	var best := -1
	var best_pop := -1
	var best_seat := false
	var all := bridge.settlements()
	for i in all.size():
		var d: Dictionary = all[i]
		if int(d.get("faction", 0)) != fid:
			continue
		var kind := String(d.get("kind", ""))
		var seat := kind == "capital" or kind == "metropolis"
		var pop := int(d.get("population", 0))
		if (seat and not best_seat) or (seat == best_seat and pop > best_pop):
			best = i
			best_pop = pop
			best_seat = seat
	return best


## The faction's colour from the `color_r/g/b` bytes of `d`, defaulting to grey
## (150) per channel when absent -- a visible placeholder, not a real faction
## colour.
func _color_of(d: Dictionary) -> Color:
	return Color8(int(d.get("color_r", 150)), int(d.get("color_g", 150)), int(d.get("color_b", 150)))


## `DccUnits.thousands`, kept under this name because this window, its siblings and several probes call it here.
static func _thousands(n: int) -> String:
	return DccUnits.thousands(n)
