extends AcceptDialog
class_name LlmAssistantWindow

## **The Assistant panel** (`LLM_ASSISTANT_SCOPE.md` milestone LLM-3: prose and Vault assist,
## U1 / U3 / U6, streamed and cancellable; LLM-4: hosted OpenAI-compatible and Anthropic
## endpoints, the running token counter and its opt-in cap, the one automatic retry;
## Rulings DC, DD, DF, DI).
##
## Design: `design/llm-assistant-2026-10-25/index.html` (LLM-0, owner-approved): mode chips, a
## prompt box, Send / Stop, a token counter that says "no cap", a status line naming the
## endpoint, model-generated messages carrying the amber chip, and a disabled reason beside
## every disabled control. **One labelled deviation from the mock remains**: the mock's
## settings tab is a "Settings..." button that opens `LlmSettingsWindow`, and its "Proposed
## actions" list is the proposal CARD of LLM-6b (below), drawn in the message list.
##
## ## Where it lives: the Context panel's Ask tab (PC-6, `PC_SHELL_PROPOSAL.md` §3.5)
##
## * **Desktop and tablet: docked.** The mock's docked panel is the Context panel's Ask tab. This
##   node keeps every rule below and owns the content (`_host`, built ONCE by `_rebuild()`), and
##   `present_in()` re-parents that content into the tab (`RightDock.show_tab("ask")`). The dialog
##   itself is not shown there; `open()` routes to `DccApp.open_context_tab("ask")`, so every entry
##   point (Story's row, Ctrl+J, Ctrl+3, the quick bar's chip, the ring dock) opens the tab.
## * **"Open in a window"** (desktop only) moves the same content into this dialog, where Ruling
##   DK's Pop out still applies (PW-3); closing the window brings it back to the tab.
## * **Phone: the sheet**, as shipped (§3.11: "Ask opens the assistant's sheet").
## * **One conversation per session** (Ruling DY, PQ5; finding A1). Opening, closing, switching tabs
##   and selecting other things never rebuild the content, so the transcript, the typed draft, the
##   cards and their Apply state stay. Only **New** starts another (`_on_new()`).
## * **The context is read at Send** (finding A2): the selection (`DccApp.selection`, PC-1) and the
##   year (`DccShell.tl_year()`, PC-2's one year) go as the `shown` block when "Send: selection and
##   year" is ticked, each with a chip the user can switch off for the next messages
##   (`_shown_args()`); the line under each sent message says what went with it.
##
## ## Commands: generation-setting proposals (LLM-6a/6b, scope s.5b)
##
## * **The model proposes; it never acts.** The Commands chip sends the request through
##   `LlmRun.begin(..., "commands", ...)`. Rust runs the two-step flow (schema, then proposal)
##   and validates every number (V1-V13, reject and never clamp: Ruling DI P1). What arrives
##   here is the validated card data; NO handler writes a setting except `_apply_card`, which
##   only a click on the card's Apply button reaches.
## * **Ruling DS (owner): Apply then rebuilds the world, unless the user turned that off.** It
##   overrides DD/DI s.5b "Apply never regenerates". The settings are written and committed FIRST
##   as one undo step; only then does `_regenerate_after_apply` run the app's own user path (the
##   discard confirmation, busy overlay, progress, cancel and failure handling are that path's).
##   Undo restores settings only. The "no generate" sentences below describe the switch-off case.
## * **One Apply is one undo step** (s.5b.4). `_apply_card` opens an
##   `undo_group.gd` group, writes each change through `write_param` (which uses
##   `engine_bridge.gd::param_write`, the setter every dialog uses), and commits; a write the
##   engine refuses or clamps rolls the whole group back. No generate, refresh or recompute is
##   called; the card says which follow-up each change needs.
## * **Model text is drawn as data.** The card carries the MODEL PROPOSAL chip; the summary and
##   every reason are plain `Label`s in a muted, quoted style (a `Label` renders no markup and
##   makes no link). A refused change is listed under "Not applied" with its rule and reason;
##   the scope's struck-through text is a muted list here, because Godot's `Label` has no
##   strikethrough and a `RichTextLabel` would parse model text as markup (labelled deviation).
## * **Unavailability shows its reason** (V13): while a world generates or is finalized, Apply
##   is disabled with the reason beside it; a card with nothing valid has no Apply at all.
##
## ## What this window does and never does
##
## * **Everything goes through the gate.** Send calls `LlmRun.begin`, which calls
##   `LlmStream.prepare`, which runs the LLM-2 `authorize()`; a refusal comes back as words and
##   no thread, socket or `HTTPClient` is created. This window decides nothing about
##   permission and never builds a request itself.
## * **Writes to the Vault only from the Save button's handler.** Nothing else in this file
##   calls `vault_write_file`: not the stream's `finished`, not a timer, not `open()`. The
##   write goes through `vault_write_file(rel, text, expect_hash)` with the hash read when the
##   note was PICKED, so an edit made in between is refused and nothing is written. The text
##   is the picked note's own text with a model-generated block appended
##   (`LlmStream.compose_note`): the user's words are never edited.
## * **Sends only ticked sources, except the subject of a place entry.** A Story request sends the
##   place's events only when "Send: current entity" is on; a named note's text, and the Vault notes
##   that bear on a place, only when "Send: named Vault notes" is on. A source that is not allowed
##   is absent from the request, not empty. **A "Describe place" entry always carries the place's
##   generated data** (the place IS its subject: `LlmPlaceFacts`, LLM-11, owner 2026-10-26), listed
##   exactly in the "This will send" line, and hosted providers still need their per-origin consent.
## * **Marks model text.** Every assistant message carries a "model-generated" chip and is
##   drawn in a muted ink so it cannot read as an app sentence.
## * **The token counter is Rust's.** The totals come from `LlmStream.token_counts()` (one
##   process-wide counter fed by every reply's `usage`), never from a GDScript tally, and a
##   total no server has reported is shown as "not reported", never `0`. The cap, if the user
##   set one, is checked in Rust before every request; here it is only displayed.
## * **Holds no key.** The key is resolved inside `LlmStream.prepare` and never returned to
##   this window; the status line shows the endpoint, not a secret.
## * **No thread outlives the panel.** Closing the window form or the phone sheet cancels a running
##   reply and joins the worker, as before. Docked, switching tabs or hiding the Context panel does
##   not: the reply goes on streaming into the transcript and Stop ends it (PC-6, one conversation
##   per session); `DccApp._exit_tree()` and `LlmRun._exit_tree()` join every worker at exit.
##
## One script, three densities (pointer window, tablet touch floors, phone full-height sheet),
## like `LlmSettingsWindow`. `controls` maps a stable name to each control for the probes.

## Emitted after a note was written (the path), so the Vault window can refresh.
signal note_saved(rel: String)

## The owning `DccApp`.
var app
## The engine bridge.
var bridge: EngineBridge
## Stable name -> control, refilled by `_rebuild()`. For probes.
var controls: Dictionary = {}
## The reply coordinator (a child node).
var run: LlmRun
## The most recent consent card, for probes.
var last_consent: Dictionary = {}

var _phone := false
## MS-1 S4.5 (`S4_INVENTORY.md` section 18.11): the form the layout was last built for, `"phone"`, `"tablet"` or
## `"desktop"` (`_form_now()`); `""` until `setup()` has run. A class swap re-lays the content out only when this
## differs from the form the shell is in now (`represent_restore()`), so a tablet-to-tablet bar swap touches nothing.
var _form := ""
## True for the length of `represent_restore()`'s re-layout. The window's own hide handler (`setup()`) ends a running
## reply; a re-layout hides the sheet for a moment and must not (the same guard `PopoutHost.is_moving()` gives a move).
var _relaying := false
## MS-1 S4.5 edge: true when `represent_rehome()` took this window out from under a window the swap frees WHILE it was
## shown (the window form, or the phone's sheet over another sheet). `represent_restore()` shows it again, in its place, and
## clears this. A window that was hidden when it was moved never sets it.
var _rehomed_shown := false
## The phone form's header row (made by `DccWidgets.phone_head()`), or null off the phone: the host's first child.
var _head_wrap: Control
## The margin container around `_body`; its bottom margin is the phone's 60 px (the sheet's Close row) or 10.
## The phone-insets relay this window owns, connected once in `setup()` and never again (`_connect_insets_relay()`).
var _insets_relay: Callable
## PC-6: the content root (status, chips, transcript, input, Save), built once and moved between the
## Ask tab (`present_in()`) and this dialog (`open_window()`). Never freed while the app runs.
var _host: VBoxContainer
## PC-6: true once `_rebuild()` has built the content; `open()` and `present_in()` build it only then.
var _built := false
## PC-6: the context chips the user switched off ("selection", "year" -> true when left out). Kept for
## the session, like the conversation; the source itself is Preferences ▸ Assistant's "Send: selection
## and year" (`ctx_selection`), which these never override.
var _left_out := {"selection": false, "year": false}
## PC-6 (note chip, `PC_SHELL_PROPOSAL.md` 3.5): true while the NOTE chip routes the selection's linked note into the
## Note and Save paths. Session state, off by default (a note's text goes to the model only when this AND the
## "Send: named Vault notes" source are on, and never when the note is private, Ruling DP).
var _note_routed := false
## The vault path the chip routed, so turning it off clears `_note` only when it still holds that note and never
## a note the person picked by hand.
var _routed_rel := ""
## The Note-tab logic (`context_note.gd::resolve`), made on first use; it holds no frame.
var _ctx_note_logic = null
## `_subject_note()`'s display cache, keyed on the selection, cleared when the context moves or a note is
## picked, saved or reloaded. Display only: every action re-asks afresh (`_subject_note(true)`).
var _sn_cache := {}
var _sn_key := ""
## PC-6 task chips row, rebuilt by `_refresh_subject_tasks()` only when the selection's kind or id changes.
var _tasks_row: HFlowContainer
var _tasks_key := ""
## PC-6: the request text a task chip last put in the prompt box, so a chip press replaces its own text and
## never the person's.
var _canned_text := ""
## PC-6 (PQ5): the conversation's own turns, `{who, label, model, token}`, for `conversation_document()`.
var _conv: Array = []
## True once the first-use card was put in this transcript (it is shown once per New, never again once answered).
var _conv_card_shown := false
var _body: VBoxContainer
## The pinned action rows' box and its margin (see `_rebuild`'s foot comment); a sibling of `_form_scroll` in the host.
var _foot: VBoxContainer
var _foot_pad: MarginContainer
## Scroll around the form's body: on only in the window form (see `_sync_scroll_floor`), a pass-through elsewhere.
var _form_scroll: ScrollContainer
var _task := "prose"
var _note_action := "note_summarise"
## The current place `{index, tid, name}`, or `{}`.
var _place: Dictionary = {}
## The picked note `{rel, text, hash}` as read when it was picked, or `{}`.
var _note: Dictionary = {}
var _reply := ""
var _reply_label: Label
var _msgs: VBoxContainer
var _scroll: ScrollContainer
var _status_dot: Label
var _status_text: Label
var _sent_label: Label
var _reason_label: Label
var _tok_label: Label
var _tok_reset: Button
var _save_reason: Label
var _input: TextEdit
var _send: Button
var _stop: Button
var _save: Button
var _building := false
var _chips: Dictionary = {}
## The gathered place facts (LLM-11): `{key, tid, name, bundle: <LlmStream.place_bundle result>,
## gather_ms, vault: <LlmPlaceFacts.gather_vault result or {}>}`, or `{}`. Rebuilt when the place, the
## picked note or the Vault setting changes, and always at Send so the model sees the world as it is.
var _facts: Dictionary = {}
## The facts the CURRENT reply was written from (the bundle's grounding corpus lives here), and the
## last grounding check, for probes.
var _sent_facts: Dictionary = {}
var last_grounding: Dictionary = {}
## The reply the grounding check last ran on (so a repeat finish does not add a second card).
var _grounded_reply := ""
## Files listed in the Vault picker, index + 1 -> relative path.
var _note_paths: PackedStringArray = PackedStringArray()

## LLM-6d: the shell half of the view and layer actions (`llm_view.gd`: the facts the validator is
## built from, and the one place a validated view change is applied). No `class_name` on purpose.
## MS-1 S4.5: `restore_scroll()` for the transcript after a class swap.
const WindowRepresent := preload("res://shell/window_represent.gd")
const _VIEW := preload("res://shell/llm_view.gd")
## AC-1: the shell half of the action catalogue (`llm_actions.gd`: the runnable index rows, the world flag, the year track).
const _ACTIONS := preload("res://shell/llm_actions.gd")
## PC-6: the Note tab's resolver (`resolve(subject)` -> the subject's linked note), preloaded (no `class_name`).
const _CTXNOTE := preload("res://shell/context_note.gd")
## AC-7: the words of an action card, per kind (reads the app, builds nothing, runs nothing).
const _CARDS := preload("res://shell/llm_action_cards.gd")
## LLM-7: the edit card and its one writer (`llm_edit.gd`), and the region the user chose (`llm_region.gd`).
## Ruling DP (private notes are never sent): the shared private-note cache, asked of the one rule in
## `cartalith_vault::private`; this window decides nothing itself. See `_note_block()`.
const _PRIVACY := preload("res://shell/vault_privacy.gd")
const _EDIT := preload("res://shell/llm_edit.gd")
const _REGION := preload("res://shell/llm_region.gd")
## "Choose groups" (scope s.5b.1 fallback, LLM-6d): the setting groups the USER ticked, at most
## `MAX_CHOSEN_GROUPS`. When non-empty, Send hands them to `LlmStream.prepare` as `args.groups` and
## the app performs the model's step one itself. Cleared after each Send.
var _chosen_groups: Array = []
## True when the LAST Send carried chosen groups (the ticks are cleared at Send), so an answer without
## a proposal does not tell a user who DID choose groups to choose them.
var _groups_were_chosen := false
var _group_chips: Dictionary = {}
var _groups_flow: HFlowContainer
## Most groups one request may open: the catalogue's `MAX_SCHEMA_GROUPS`, restated because the
## chip row must stop a fourth tick before Rust would refuse it (a labelled copy; Rust re-checks).
const MAX_CHOSEN_GROUPS := 3
## The region facts as last read from the engine (`{world, region}` or `{withheld}`) with the key they
## were read for, so a keystroke does not re-rasterise the region. Send and Apply always re-read.
var _edit_facts: Dictionary = {}
var _edit_key := ""

const _TASKS := [
	["prose", "Describe place"],
	["story", "Story"],
	["note", "Note"],
]
const _NOTE_ACTIONS := [
	["note_summarise", "Summarise"],
	["note_links", "Suggest links"],
	["note_cleanup", "Clean up"],
]
## Most notes listed in the picker. Labelled judgement: a dropdown of thousands is unusable;
## the Vault window is the place to browse a large vault.
const MAX_NOTES := 400
## The least width a wrapped label may be given (px). Labelled judgement: wide enough that the
## first-layout measurement is a short paragraph, not a tower; narrow enough for a 393 dp phone.
const WRAP_MIN_W := 160
## Reply cap sent as `max_tokens`. Labelled judgement: about a page of prose.
const REPLY_MAX_TOKENS := 1024
## Reply cap for a grounded place entry (LLM-11). Labelled judgement: a 600-word entry with topics
## is about 900 tokens, and 1 024 cut two of eight stage-1 replies mid-sentence.
const PLACE_REPLY_MAX_TOKENS := 2048
## The proposal cards shown, oldest first, for probes: each `{info, box, apply, dismiss,
## reason, state}` where `state` is "new", "applied", "dismissed" or "failed".
var cards: Array = []
## The prompt box's hint, per kind of task.
const PLACEHOLDER_PROSE := "Ask for prose about the selected place, or for work on the chosen note…"
const PLACEHOLDER_COMMANDS := "Ask for a settings change (a drier climate), a view change (hide the roads) or a question about the world…"
const PLACEHOLDER_EDIT := "Ask for a terrain change inside your region (raise it into a ridge about 300 m high, smooth this coastline, lower the middle into a basin)…"


## One-time wiring after construction: stores the app and the engine bridge, sizes the dialog (560 x 800, at least 440 x
## 520; judgement, source not recorded), makes the phone form where needed, adds the pop-out button, creates the `LlmRun`
## child and connects every one of its signals to this window's handlers, and subscribes to profile switches and Session-
## mode changes. Call it once; a second call would connect every handler twice.
func setup(a, b: EngineBridge) -> void:
	app = a
	bridge = b
	title = "Assistant"
	size = Vector2i(560, 800)
	min_size = Vector2i(440, 520)
	get_ok_button().text = "Close"
	_phone = DccWidgets.phone_window(self, a)
	_form = _form_now()
	_connect_insets_relay()
	## PW-3 (`POPOUT_WINDOWS_SCOPE.md`, Ruling DK Q2): the "Pop out / Dock" button in the button row. Desktop
	## form only. A move re-shows THIS node and never calls `open()`, so the prompt, the reply, the cards
	## and a reply still streaming are the ones the user left (the close handler below ignores the hide a
	## move makes, `PopoutHost.is_moving()`).
	PopoutHost.add_toggle_button(self)
	run = LlmRun.new()
	add_child(run)
	run.token.connect(_on_token)
	run.usage.connect(_on_usage)
	run.finished.connect(_on_finished)
	run.failed.connect(_on_failed)
	run.cancelled.connect(_on_cancelled)
	run.retrying.connect(_on_retrying)
	run.idle.connect(_refresh)
	## A profile was applied (the switch above, the settings window or the chip's menu): the status line,
	## the "this will send" line and the reasons all read the live values it wrote.
	LlmProfiles.hub.switched.connect(func(): _refresh())
	run.params_step.connect(_on_params_step)
	run.proposal.connect(_on_proposal)
	run.answered.connect(_on_answered)
	run.view_proposal.connect(_on_view_proposal)
	run.edit_proposal.connect(_on_edit_proposal)
	run.action_proposal.connect(_on_action_proposal)
	run.sources_shown.connect(_on_sources)
	## AC-3: Session mode refuses an action card's settings and WORLD tools, so its Apply follows the mode.
	if a.has_signal("session_mode_changed"):
		a.session_mode_changed.connect(func(_on): _refresh_cards())
	## The view and layer facts are read from the live app every turn (LLM-6d).
	run.view_source = func() -> String: return _VIEW.facts_json(app, bridge)
	## The action catalogue's facts are read from the live app every turn too (AC-2).
	run.actions_source = func() -> String: return _ACTIONS.facts_json(app, bridge)
	## The next turn of an edit request reads the region as it is THEN (LLM-7).
	run.edit_source = func() -> String: return _REGION.facts_json(bridge)
	## A region painted on one world means nothing on the next: a generate or an open drops it.
	bridge.generation_finished.connect(func(_ok): _on_world_replaced())
	## A rebuild in flight disables every card's Apply and the Undo and regenerate offer (V13).
	bridge.generation_started.connect(func(): _refresh_cards())
	bridge.world_loaded.connect(func(): _on_world_replaced())
	## The next turn of a setting request reads the settings as they are THEN.
	run.params_source = func() -> Dictionary: return bridge.param_snapshot()
	## The model's read-only lookups (LLM-8) are answered from the engine's own getters, read by
	## `LlmFacts` and only when no generation is running.
	run.facts_source = func(needs: Dictionary) -> Dictionary: return LlmFacts.read(bridge, needs)
	## The model's knowledge lookups (RK-5) are executed against the in-memory index by `LlmKnowledge`,
	## under a plan Rust re-decides for EVERY turn (the checkboxes and the hosted opt-in may have changed).
	run.knowledge_source = func(needs: Dictionary) -> Dictionary: return LlmKnowledge.run(bridge, LlmKnowledge.plan(run.stream, "commands"), needs)
	## PC-6: the context is read at Send, but the chips and the "this will send" line show it before;
	## both follow the one selection and the one year as they move.
	if a.has_signal("selection_changed"):
		a.selection_changed.connect(func(_cur): _on_context_moved())
	if a.has_signal("timeline_changed"):
		a.timeline_changed.connect(_on_context_moved)
	var host := VBoxContainer.new()
	host.add_theme_constant_override("separation", 0)
	host.size_flags_vertical = Control.SIZE_EXPAND_FILL
	host.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_host = host
	add_child(host)
	if _phone:
		_head_wrap = _head_wrap_of(DccWidgets.phone_head(host, "Assistant", "optional · your model"), host)
	## A phone sheet draws its Close button over the bottom of the content (measured: it covered the
	## closing note), so the phone body ends 60 px early; the pointer dialog reserves the row itself.
	## The window form scrolls when its content is taller than the window (the tablet's 44 px controls make the form about
	## 870 px against an 800 px window, which left Send and Save under the Close row: `_llmpanel_probe`, 2026-11-22).
	## The scroll is only switched on for that form (`_sync_scroll_floor`); docked and on the phone it is a pass-through,
	## so those layouts, which already scroll or fit, are unchanged.
	_form_scroll = ScrollContainer.new()
	_form_scroll.name = "FormScroll"
	_form_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_form_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_form_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_form_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_form_scroll.add_theme_stylebox_override("panel", DccTheme.empty())
	host.add_child(_form_scroll)
	var pad := DccWidgets.pad(_form_scroll, 14, 10, 14, 0)
	pad.size_flags_vertical = Control.SIZE_EXPAND_FILL
	pad.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body = VBoxContainer.new()
	_body.add_theme_constant_override("separation", 8)
	_body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	pad.add_child(_body)
	## The FOOT: the reason, token line, Reset / Stop / Send and the Save row, outside the scroll so they stay in view
	## whatever the form's height (window form: above the dialog's Close row; docked and phone: the same order below the
	## body as before). The bottom margin the body used to carry (60 on the phone, which draws its Close button over the
	## content) lives here now.
	_foot_pad = DccWidgets.pad(host, 14, 8, 14, _pad_bottom())
	_foot = VBoxContainer.new()
	_foot.add_theme_constant_override("separation", 8)
	_foot_pad.add_child(_foot)
	## Closing cancels a running reply and joins the worker: no thread outlives the window.
	## **A move is not a close** (PW-3): `PopoutHost.toggle()` hides the window for the length of one
	## call to put it in, or take it out of, its own operating-system window, and that must not end a
	## reply that is streaming -- the whole point of a second monitor is to watch it run. `is_moving()` is
	## true only inside that call. Any other hide (Close, Escape, the title bar's X, a native window's X)
	## still cancels and joins exactly as before (the LLM-3 cancel bar, re-run with the window native).
	## PC-6: closing the window form ("Open in a window") hands the conversation back to the Ask tab,
	## which redraws on the next frame (deferred: the content is still this dialog's child here).
	visibility_changed.connect(func():
		if not visible and run != null and not PopoutHost.is_moving(self) and not _relaying:
			run.shutdown()
			if not _phone and app.get("right_dock_ctrl") != null:
				app.right_dock_ctrl.refresh_ask.call_deferred())


## PC-6. Every entry point's one door (Story's row, Ctrl+J, Ctrl+3, the quick bar's chip and its
## menu, the ring dock, the phone's quick bar). Desktop and tablet: the Context panel's Ask tab, with
## the cursor in the input (`DccApp.open_context_tab("ask")`, which calls `present_in()`). Phone: the
## sheet. **Never rebuilds**: the conversation is the session's (finding A1).
func open() -> void:
	if not _phone and app.has_method("open_context_tab") and app.context_tabs().has("ask"):
		app.open_context_tab("ask")
		return
	_ensure_built()
	_on_reopen()
	_show_dialog()


## PC-6. The desktop's "Open in a window": the same content in this dialog (Ruling DK's Pop out
## applies there, PW-3). Also the shipped window path for a build without the Ask tab. Closing the
## window cancels a running reply, as it always did, and the content goes back to the tab.
func open_window() -> void:
	_ensure_built()
	_foot_home()
	if _host.get_parent() != self:
		_host.get_parent().remove_child(_host)
		add_child(_host)
	_sync_scroll_floor()
	_on_reopen()
	_show_dialog()
	if app.get("right_dock_ctrl") != null:
		app.right_dock_ctrl.refresh_ask.call_deferred()


## Shows this dialog: the phone's sheet, or a centred window (the pre-PC-6 `open()`, unchanged).
func _show_dialog() -> void:
	if _phone:
		app.phone_fit(self, 1.0)
	## Opened from the settings window (exclusive) it must be that window's child (`DccWidgets.reparent_over`).
	DccWidgets.reparent_over(self, app)
	if not DccWidgets.phone_present(self, app):
		## Idempotent (its own meta): a window built on the phone and re-laid out for the tablet gets the grip and the size
		## memory the first time it is shown as a window.
		DccWidgets._desktop_window_size(self)
		var vp := get_tree().root.get_visible_rect().size
		size = Vector2i(560, int(minf(800.0, vp.y - 60.0)))
		## PW-3: re-decides native versus docked for this open.
		PopoutHost.prepare(self)
		popup_centered()
		_refit.call_deferred()
	_relayout_phone.call_deferred()


## PC-6. Puts the content into `parent` (the Ask tab's body) and refreshes it from the live app; the
## cursor goes to the input (§3.5: "Ctrl+J opens Ask from anywhere and focuses the input"). Builds the
## content the first time only. While the window form is open the content stays there and this
## returns false; the tab then says so (`RightDock.refresh_ask()`).
##
## `foot_slot` (2026-11-22): the Ask tab's pinned footer. The reason, token and Reset / Stop / Send rows and the Save rows
## (`_foot_pad`) are drawn there, below the dock's own scroll, so Send stays in view when the conversation is taller than
## the dock (the 1000 px tablet: the form measured about 1 300 px and Send sat below the fold). Without a slot they
## stay in the host, as in the window form. `_foot_home()` puts them back whenever the content leaves the tab.
func present_in(parent: Control, foot_slot: Control = null) -> bool:
	if visible:
		return false
	_ensure_built()
	if _host.get_parent() != parent:
		_host.get_parent().remove_child(_host)
		parent.add_child(_host)
	if foot_slot != null:
		if _foot_pad.get_parent() != foot_slot:
			_foot_pad.get_parent().remove_child(_foot_pad)
			foot_slot.add_child(_foot_pad)
	else:
		_foot_home()
	_sync_scroll_floor()
	_on_reopen()
	if _input != null:
		_input.grab_focus.call_deferred()
	return true


## MS-1 S4.4 (`S4_INVENTORY.md` section 17): gives the content back to this window when the Ask tab that holds it is
## about to be freed by a class swap. The conversation is the session's (PC-6, finding A1): it lives in `_host`, which
## `present_in()` parented under the tab's body, and a freed body would free it. Parented here (hidden, as when the
## window form is closed) it survives, and the remounted tab's `present_in()` takes it back, so no turn, card or typed
## input is lost. A no-op when the content is not built or is not docked. Never rebuilds, never changes a message.
func release_dock() -> void:
	if _host == null or not is_instance_valid(_host):
		return
	_foot_home()
	var par := _host.get_parent()
	if par != null and par != self:
		par.remove_child(_host)
		add_child(_host)


## Returns the pinned action rows to the end of the host (their place in the window form and on the phone), from the Ask
## tab's footer slot. Never rebuilds anything; a no-op when they are already home.
func _foot_home() -> void:
	if _foot_pad != null and is_instance_valid(_foot_pad) and _foot_pad.get_parent() != _host:
		if _foot_pad.get_parent() != null:
			_foot_pad.get_parent().remove_child(_foot_pad)
		_host.add_child(_foot_pad)


## PC-6. True when the content is drawn somewhere the user can see: the window or sheet, or the Ask
## tab. For probes and the menus.
func is_open() -> bool:
	return visible or (_host != null and _host.get_parent() != self and _host.is_visible_in_tree())


## PC-6. True when the content is in the Ask tab rather than this dialog.
func is_docked() -> bool:
	return _host != null and _host.get_parent() != self


## PC-6. Builds the content once per session (`_rebuild()`); New builds it again.
func _ensure_built() -> void:
	if _built:
		return
	_rebuild()
	_built = true


## PC-6. What an open does now that it no longer rebuilds: read the selection again (the place the
## chips and the place entry name), relist the Vault's notes (a note created since keeps the picked
## one selected, `_fill_notes()`), and redraw. Nothing in the transcript, the input or the cards moves.
func _on_reopen() -> void:
	if not _built or not bridge.llm_api:
		return
	_place = _current_place()
	if controls.has("note"):
		_fill_notes()
	_refresh()


## PC-6. The selection or the year moved: the place, the chips and the "this will send" line follow.
## Never touches the transcript, the input or a card.
func _on_context_moved() -> void:
	if not _built or not bridge.llm_api:
		return
	_place = _current_place()
	_sn_key = ""
	_sn_cache = {}
	## A routed note follows the selection, and goes off (with the chip) when the new selection has none it may use.
	if _note_routed and not run.busy():
		if not _route_subject_note():
			_unroute_note()
	_refresh()


## PC-6. New: a fresh conversation, the only thing that clears one (Ruling DY, PQ5). Disabled while a
## reply runs. A card still waiting is dropped with a note saying nothing was applied (`_rebuild()`).
func _on_new() -> void:
	if run.busy():
		return
	_rebuild()
	_built = true
	if _input != null and _host.is_visible_in_tree():
		_input.grab_focus.call_deferred()


## **Re-fit one frame after opening the window form.** A dialog sizes its child from the content's minimum on the
## first layout, when wrapped labels have not yet been given a width, and a child rect set from that
## measurement (a tower several thousand px tall, measured 5 317) is not recomputed when the labels
## settle -- the input row and the Save row then sit below the window's edge. `LlmConsent.present`
## has the same fix and the same story. Skipped on a phone, whose sheet is full-screen.
func _refit() -> void:
	if _phone or not visible:
		return
	await get_tree().process_frame
	if not visible:
		return
	var want := size
	reset_size()
	size = want


# ---------------------------------------------------------------------------
# Small builders
# ---------------------------------------------------------------------------

func _field_h() -> int:
	if DccTheme.is_phone():
		return DccTheme.PHONE_TAP_MIN
	if DccTheme.is_tablet():
		return DccTheme.role_px("btn_min_h")
	return 26


## Removes and frees every child of `node`, used to rebuild a container (the picker rows, the chips) in place.
func _clear(node: Control) -> void:
	for c in node.get_children():
		node.remove_child(c)
		c.queue_free()


## Adds a small wrapping label to `parent`. It states a minimum width because a wrapped label is measured at width 0 on
## the first layout and would show a tower of one-letter lines.
func _note_label(parent: Control, text: String, token: String = "text_ghost") -> Label:
	var l := DccTheme.label(text, token, DccTheme.FS_MICRO)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## A stated minimum width: without one a wrapped label is measured at width 0 on the first
	## layout and reports a tower of one-letter lines (see `_refit`).
	l.custom_minimum_size.x = WRAP_MIN_W
	parent.add_child(l)
	return l


## Adds an action button to `parent` and raises its height to the field height of the current form, so a touch target is
## never below the form's floor.
func _button(parent: Control, text: String, on_press: Callable, primary: bool = false) -> Button:
	var b := DccWidgets.action(parent, text, on_press, primary)
	b.custom_minimum_size.y = maxi(int(b.custom_minimum_size.y), _field_h())
	return b


## Lets an OptionButton shrink below its longest item (trim with an ellipsis), so a long model or note name cannot widen
## the window past a phone screen.
func _shrinkable(ob: OptionButton) -> void:
	ob.fit_to_longest_item = false
	ob.clip_text = true
	ob.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS


## Colours the status dot with a theme token (never a literal colour). Colour only: the status line beside it carries
## the words.
func _dot(token: String) -> void:
	_status_dot.add_theme_color_override("font_color", DccTheme.c(token))


# ---------------------------------------------------------------------------
# Build
# ---------------------------------------------------------------------------

## `keep_transcript` is the class swap's (MS-1 S4.5, `S4_INVENTORY.md` section 18.11): the transcript (`_msgs`, with every card,
## the streaming reply label, the sources and the cleared note in it), `cards`, `source_cards`, `_reply` and `_reply_label`
## are NOT touched, and the draft, the task, the note action and the groups are put back into the new controls. Only the
## controls around the transcript are made again, for the form `_phone` now names. Never true from New.
func _rebuild(keep_transcript: bool = false) -> void:
	_building = true
	var kept_msgs: VBoxContainer = null
	var kept := {}
	if keep_transcript and _msgs != null and is_instance_valid(_msgs):
		kept_msgs = _msgs
		## Out of the scroll before `_clear(_body)` frees it: the transcript is the one subtree that must outlive that.
		_msgs.get_parent().remove_child(_msgs)
		kept = {"draft": _input.text if _input != null and is_instance_valid(_input) else "",
			"groups_open": _groups_flow != null and is_instance_valid(_groups_flow) and _groups_flow.visible,
			"scroll": _scroll.scroll_vertical if _scroll != null and is_instance_valid(_scroll) else 0,
			"cleared": controls.get("cleared_note")}
	## **Drop the cards with the widgets that held them.** `_clear(_body)` frees every card box
	## and its buttons; the array that indexes them must go in the same breath, or the next
	## `_refresh_cards` reads `card["apply"]` off a freed instance ("previously freed instance",
	## 132 to 437 times per arm log in the live comparison of 2026-10-26, REPORT.md Defects 2).
	## Since PC-6 this runs once per session and again only on **New** (Ruling DY, PQ5: an open no
	## longer rebuilds), so New is the one thing that empties the transcript; the cards go with it,
	## CLEARED, not re-created, and the note below says so for any card that was still waiting,
	## because a silently vanished proposal would look like a lost change. Nothing is applied or
	## undone by this.
	var dropped := 0
	for card in cards:
		if card["state"] == "new" and card["apply"] != null:
			dropped += 1
	if kept_msgs == null:
		cards.clear()
		source_cards.clear()
		_conv.clear()
		_conv_card_shown = false
	else:
		dropped = 0
	_clear(_body)
	_clear(_foot)
	controls.clear()
	_chips.clear()
	if not bridge.llm_api:
		_note_label(_body, "The assistant is not available in this version of Cartalith.", "block")
		_building = false
		return
	_place = _current_place()

	# -- status line + settings -------------------------------------------------
	## F4 (owner finding of 2026-11-21): a flow on every form. The phone's HBox of dot, status (160 px floor), Settings,
	## New and the saved note was wider than the 412 dp sheet, so Settings and the controls past it ran off the right
	## edge; a flow wraps the buttons to a second line instead (`_fgui4_probe.gd`, leg `assist`).
	var top := HFlowContainer.new()
	top.add_theme_constant_override("h_separation", 6)
	top.add_theme_constant_override("v_separation", 6)
	_body.add_child(top)
	_status_dot = DccTheme.label("●", "text_ghost", DccTheme.FS_SMALL)
	top.add_child(_status_dot)
	_status_text = DccTheme.label("", "text_secondary", DccTheme.FS_SMALL)
	_status_text.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_status_text.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_status_text.custom_minimum_size.x = WRAP_MIN_W
	top.add_child(_status_text)
	controls["status"] = _status_text
	## PC-6: New (the one way to clear the conversation) and, docked on the desktop, Open in a window.
	## On a second row in the docked panel with Settings…, because the 304 px dock cannot hold the status
	## line and a button (measured: that row alone was 287 px of minimum); on the phone New joins the
	## status row instead, so the sheet gains no row (its Send and Save rows were measured at the sheet's
	## edge, 2026-10-26).
	var top2: Container = top
	if not _phone:
		top2 = HFlowContainer.new()
		top2.add_theme_constant_override("h_separation", 6)
		top2.add_theme_constant_override("v_separation", 6)
		_body.add_child(top2)
		controls["top2"] = top2
	var settings_btn := _button(top2, "Settings…", _open_settings)
	controls["settings"] = settings_btn
	var new_btn := _button(top2, "New", _on_new)
	new_btn.tooltip_text = "Start a new conversation. The one you have stays until you press this: closing the panel, switching tabs and selecting other things keep it."
	controls["new"] = new_btn
	## PC-6 (PQ5): "The tab's header says saved with the world" while the preference is on.
	var saved_l := DccTheme.label("saved with the world", "accent", DccTheme.FS_MICRO)
	saved_l.name = "SavedWithWorld"
	saved_l.tooltip_text = "This conversation is stored inside the world file and travels with it when you share it. Turn it off in Preferences, Assistant."
	saved_l.visible = false
	top2.add_child(saved_l)
	controls["saved_with_world"] = saved_l
	if not _phone and not DccTheme.is_tablet():
		var win_btn := _button(top2, "Open in a window", open_window)
		win_btn.tooltip_text = "Show this conversation in its own window, which can pop out to a second screen. Closing the window brings it back to the Ask tab; a reply still running is stopped."
		controls["open_window"] = win_btn
	## Ruling DQ: the profile switch (Local / External / the user's own). Applies a whole profile at once;
	## disabled while a reply runs (a switch mid-stream would describe a different endpoint than the one
	## answering).
	var profile_switch := LlmProfileSwitch.new()
	_body.add_child(profile_switch)
	controls["profile_switch"] = profile_switch
	controls["profile"] = profile_switch.option

	# -- task chips ----------------------------------------------------------------
	var chips := HFlowContainer.new()
	chips.add_theme_constant_override("h_separation", 6)
	chips.add_theme_constant_override("v_separation", 6)
	_body.add_child(chips)
	for t in _TASKS:
		var id: String = t[0]
		var b := DccWidgets.segment(chips, t[1], func(): _pick_task(id))
		b.custom_minimum_size.y = maxi(int(b.custom_minimum_size.y), _field_h())
		_chips[id] = b
		controls["task_" + id] = b
	var cmd := DccWidgets.segment(chips, "Commands", func(): _pick_task("commands"))
	cmd.custom_minimum_size.y = maxi(int(cmd.custom_minimum_size.y), _field_h())
	cmd.tooltip_text = "Ask for generation-setting changes, or a question about the settings or the world. The model proposes; nothing changes until you press Apply on its card."
	_chips["commands"] = cmd
	controls["task_commands"] = cmd
	## LLM-7: the Edit task (raise, lower, smooth inside a region the user chose).
	var edit_chip := DccWidgets.segment(chips, "Edit", func(): _pick_task("edit"))
	edit_chip.custom_minimum_size.y = maxi(int(edit_chip.custom_minimum_size.y), _field_h())
	edit_chip.tooltip_text = "Ask for terrain changes inside an area you paint or box on the map. The model proposes; you see a preview and nothing changes until you press Apply."
	_chips["edit"] = edit_chip
	controls["task_edit"] = edit_chip
	var cmd_note := _note_label(_body, "Suggests setting and view changes and answers questions about your world. Nothing changes until you press Apply. It never generates, saves, exports or deletes.")
	controls["commands_note"] = cmd_note
	## LLM-7 (scope s.5c): what the Edit task is, and where its region comes from.
	var edit_note := _note_label(_body, "Edit proposes changes to an area you choose: heights, landscape features such as ridges and volcanoes, and colours. Paint the area on the map or use a box. You see a preview first; nothing changes until you press Apply, which is one undo step. It goes only to a model on this computer or your local network. Turn it on in Settings (Edit actions, and Send: the painted region).")
	controls["edit_note"] = edit_note
	var region_status := DccTheme.label("", "text_secondary", DccTheme.FS_SMALL)
	region_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	region_status.custom_minimum_size.x = WRAP_MIN_W
	_body.add_child(region_status)
	controls["region_status"] = region_status
	var region_row := HFlowContainer.new()
	region_row.add_theme_constant_override("h_separation", 6)
	region_row.add_theme_constant_override("v_separation", 6)
	_body.add_child(region_row)
	controls["region_row"] = region_row
	controls["region_paint"] = _button(region_row, "Paint region", _on_region_paint)
	controls["region_box"] = _button(region_row, "Use the box", _on_region_box)
	controls["region_clear"] = _button(region_row, "Clear region", _on_region_clear)
	controls["region_view"] = _button(region_row, "View what is sent", _on_view_region)
	## "Choose groups" (scope s.5b.1): the fallback for a small model that cannot pick setting groups.
	var grow := HFlowContainer.new()
	grow.add_theme_constant_override("h_separation", 6)
	grow.add_theme_constant_override("v_separation", 6)
	_body.add_child(grow)
	controls["groups_row"] = grow
	var gtoggle := DccWidgets.segment(grow, "Choose groups", func(): _toggle_groups())
	gtoggle.custom_minimum_size.y = maxi(int(gtoggle.custom_minimum_size.y), _field_h())
	gtoggle.tooltip_text = "Optional. Tick up to %d setting groups and Send: the app opens them for the model itself, so a small model that cannot pick groups can still propose changes." % MAX_CHOSEN_GROUPS
	controls["groups_toggle"] = gtoggle
	_groups_flow = HFlowContainer.new()
	_groups_flow.add_theme_constant_override("h_separation", 6)
	_groups_flow.add_theme_constant_override("v_separation", 6)
	_groups_flow.visible = false
	_body.add_child(_groups_flow)
	controls["groups_flow"] = _groups_flow
	_group_chips.clear()
	for gname in _group_names():
		var gn: String = gname
		var gb := DccWidgets.segment(_groups_flow, String(gn).replace("_", " "), func(): _tick_group(gn))
		gb.custom_minimum_size.y = maxi(int(gb.custom_minimum_size.y), _field_h())
		_group_chips[gn] = gb
		controls["group_" + gn] = gb

	# -- subject and note -----------------------------------------------------------
	var place_l := DccTheme.label("", "text_secondary", DccTheme.FS_SMALL)
	place_l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	place_l.custom_minimum_size.x = WRAP_MIN_W
	_body.add_child(place_l)
	controls["place"] = place_l
	## Grounded prose (LLM-11): the facts sent for the chosen place are viewable before and after
	## sending. Local only: this button shows the text, it sends nothing.
	## PC-6: in the docked panel (304 px) the status line takes its own line and the two buttons the
	## next; one row of a 160 px label and two buttons widened the dock to 490 px (measured 2026-11-08).
	## `facts_row` holds both lines there, so hiding it hides both. The phone keeps its one row.
	var facts_row: BoxContainer = HBoxContainer.new() if _phone else VBoxContainer.new()
	facts_row.add_theme_constant_override("separation", 6)
	_body.add_child(facts_row)
	controls["facts_row"] = facts_row
	var facts_l := DccTheme.label("", "text_dim", DccTheme.FS_SMALL)
	facts_l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	facts_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## The phone's one row is this label plus View facts plus Refresh (116 + 91 px at the 44 px floor): a 160 px floor made
	## the sheet's contents minimum 407 px against a 393 px window (`_llmundoregen_probe`, 2026-11-17). The label expands
	## into the rest of the row, so only its floor shrinks; docked it has its own line and keeps WRAP_MIN_W.
	facts_l.custom_minimum_size.x = 96.0 if _phone else WRAP_MIN_W
	facts_row.add_child(facts_l)
	controls["facts_status"] = facts_l
	var facts_btns: BoxContainer = facts_row
	if not _phone:
		facts_btns = HBoxContainer.new()
		facts_btns.add_theme_constant_override("separation", 6)
		facts_row.add_child(facts_btns)
	var facts_btn := _button(facts_btns, "View facts", _on_view_facts)
	facts_btn.tooltip_text = "Show the generated data and Vault notes that will be sent with a place entry. Nothing is sent by this."
	controls["facts_view"] = facts_btn
	var facts_re := _button(facts_btns, "Refresh", _on_refresh_facts)
	facts_re.tooltip_text = "Read the place's data and notes again (it is also read fresh at every Send)."
	controls["facts_refresh"] = facts_re

	## One row on every density (a phone's stacked label, picker and Reload cost 55 px the sheet
	## does not have: with them the body overflowed the sheet by 30 px, measured on 393x852).
	var note_row := HBoxContainer.new()
	note_row.add_theme_constant_override("separation", 6)
	_body.add_child(note_row)
	controls["note_row"] = note_row
	var nl := DccTheme.label("Note", "text_secondary", DccTheme.FS_SMALL)
	nl.custom_minimum_size.x = 40 if _phone else 56
	note_row.add_child(nl)
	var notes := OptionButton.new()
	notes.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	notes.custom_minimum_size.y = _field_h()
	_shrinkable(notes)
	note_row.add_child(notes)
	notes.item_selected.connect(_on_note_picked)
	controls["note"] = notes
	var reload := _button(note_row, "Reload", _reload_note)
	controls["note_reload"] = reload

	var act := OptionButton.new()
	act.custom_minimum_size.y = _field_h()
	_shrinkable(act)
	for a in _NOTE_ACTIONS:
		act.add_item(a[1])
	act.item_selected.connect(func(i: int): _note_action = _NOTE_ACTIONS[i][0]; _refresh())
	_body.add_child(act)
	controls["note_action"] = act

	## The "this will send" line itemises every section, count, cut and Vault note title (LLM-11), which
	## is long: it scrolls inside a bounded box so it never pushes the Send and Save rows off a phone
	## sheet (measured on 393x852: the unbounded line was 190 px and hid the Save row). Horizontal scroll is
	## disabled, so the label states a minimum width (a disabled axis folds its child's minimum into the
	## container's: `_note_label` sets one).
	var sent_scroll := ScrollContainer.new()
	sent_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	## PC-6: docked, 48 px (it scrolls); the 80 of the 800 px window put Send below a 1000 px desktop's dock
	## together with the transcript's 160 (measured in `_llmparams_probe`, 2026-11-08: Send at y 958 under a
	## dock ending at 950). The phone keeps its 64.
	sent_scroll.custom_minimum_size.y = 64 if _phone else 48
	sent_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_body.add_child(sent_scroll)
	_sent_label = _note_label(sent_scroll, "", "text_secondary")
	controls["sent"] = _sent_label
	controls["sent_scroll"] = sent_scroll

	# -- messages -----------------------------------------------------------------------
	_scroll = ScrollContainer.new()
	_scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	_scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	## PC-6: docked, the transcript's floor is DOCKED_REPLY_MIN (200 px; F4) (it expands into every free pixel, see above).
	_scroll.custom_minimum_size.y = 100 if (_phone or not is_docked()) else DOCKED_REPLY_MIN
	_body.add_child(_scroll)
	if kept_msgs != null:
		_msgs = kept_msgs
	else:
		_msgs = VBoxContainer.new()
		_msgs.add_theme_constant_override("separation", 6)
		_msgs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_scroll.add_child(_msgs)
	controls["messages"] = _msgs
	if kept_msgs != null:
		## The note a New left is a child of the transcript, so it is still alive if it was ever made.
		if kept["cleared"] != null and is_instance_valid(kept["cleared"]):
			controls["cleared_note"] = kept["cleared"]
	if dropped > 0:
		var gone := _note_label(_msgs, "%d proposal%s from before New %s cleared. Nothing was applied; ask again to get a new one." % [dropped, "" if dropped == 1 else "s", "was" if dropped == 1 else "were"], "text_dim")
		controls["cleared_note"] = gone
	if kept_msgs == null:
		_reply = ""
		_reply_label = null
		_add_msg("", "Choose what to do, type a request, and press Send. The reply is shown here; nothing is saved until you press Save to note.", "text_ghost")

	# -- context chips (PC-6, §3.5) ----------------------------------------------------------
	## What goes with the next message: the selection and the year, each a chip the user can switch off.
	## Desktop and tablet only; the phone sheet has no row to spare (measured 2026-10-26), and there the
	## "this will send" line names them instead. Text and state are `_refresh_chips()`'s.
	## Two lines: the caption and the year, then the selection across the full width, cut with an
	## ellipsis (a long place name in a flow row widened the 304 px dock; the full name is the tooltip's
	## first line). The selection chip has no sibling on its line, so its ellipsis cannot collapse it
	## (`MISTAKES.md`, "Add clip_text / ellipsis to a Label").
	if not _phone:
		var crow := VBoxContainer.new()
		crow.add_theme_constant_override("separation", 4)
		_body.add_child(crow)
		controls["chips_row"] = crow
		var line1 := HBoxContainer.new()
		line1.add_theme_constant_override("separation", 6)
		crow.add_child(line1)
		var clab := DccTheme.label("WITH YOUR NEXT MESSAGE", "text_dim", DccTheme.FS_MICRO)
		clab.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		clab.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		line1.add_child(clab)
		var cy := DccWidgets.segment(line1, "", func(): _toggle_chip("year"))
		cy.custom_minimum_size.y = maxi(int(cy.custom_minimum_size.y), _field_h())
		controls["chip_year"] = cy
		var cs := DccWidgets.segment(crow, "", func(): _toggle_chip("selection"))
		cs.custom_minimum_size.y = maxi(int(cs.custom_minimum_size.y), _field_h())
		cs.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		cs.clip_text = true
		cs.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		controls["chip_selection"] = cs
		## PC-6: the subject's note, the third chip (`_toggle_note_chip()`). Same shape as the selection chip: its
		## own line, cut with an ellipsis, with no sibling to collapse beside.
		var cn := DccWidgets.segment(crow, "", func(): _toggle_note_chip())
		cn.custom_minimum_size.y = maxi(int(cn.custom_minimum_size.y), _field_h())
		cn.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		cn.clip_text = true
		cn.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		cn.name = "ChipNote"
		controls["chip_note"] = cn

	# -- the selection's own tasks (PC-6, 3.5 "the prompt row above the input") -------------------
	## Desktop and tablet; the phone sheet has no row to spare (measured 2026-10-26). Filled by
	## `_refresh_subject_tasks()`; hidden when the selection offers none.
	_tasks_row = null
	_tasks_key = ""
	if not _phone:
		_tasks_row = HFlowContainer.new()
		_tasks_row.name = "SubjectTasks"
		_tasks_row.add_theme_constant_override("h_separation", 6)
		_tasks_row.add_theme_constant_override("v_separation", 6)
		_body.add_child(_tasks_row)
		controls["subject_tasks"] = _tasks_row

	# -- input ------------------------------------------------------------------------------
	_input = TextEdit.new()
	_input.placeholder_text = PLACEHOLDER_PROSE
	_input.wrap_mode = TextEdit.LINE_WRAPPING_BOUNDARY
	_input.custom_minimum_size.y = 64
	_input.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_input.text_changed.connect(_refresh)
	_body.add_child(_input)
	controls["input"] = _input

	_reason_label = _note_label(_foot, "", "warn")
	controls["reason"] = _reason_label

	## PC-6: docked, the token line is its own line and the buttons flow (Send reads "Turn on Assistant
	## enabled" while the switch is off, wider than the dock beside Reset); the phone keeps its one row.
	## Made once for the form: the first version built an HBox and replaced it with a flow off the phone, leaving one parentless
	## node per build (found by `_ms1swap_probe.gd --leg assistant`, whose rebuilds count orphans).
	## F4: a flow on the phone too (Reset, Stop and "Turn on Assistant enabled" beside a 160 px token line ran past
	## the sheet's right edge); the buttons wrap under the token line instead.
	var ctl: Container = HFlowContainer.new()
	ctl.add_theme_constant_override("h_separation", 8)
	ctl.add_theme_constant_override("v_separation", 6)
	if not _phone:
		ctl.alignment = FlowContainer.ALIGNMENT_END
	_tok_label = DccTheme.label("", "text_dim", DccTheme.FS_SMALL)
	_tok_label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_tok_label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_tok_label.custom_minimum_size.x = WRAP_MIN_W
	_tok_label.tooltip_text = "No spend limit is enforced unless you set a cap in Settings. Counts are what servers reported."
	if _phone:
		_foot.add_child(ctl)
		ctl.add_child(_tok_label)
	else:
		_foot.add_child(_tok_label)
		_foot.add_child(ctl)
	controls["tokens"] = _tok_label
	_tok_reset = _button(ctl, "Reset", _on_reset_counter)
	_tok_reset.tooltip_text = "Zero the counter for this session. It does not change any cap setting."
	controls["tokens_reset"] = _tok_reset
	_stop = _button(ctl, "Stop", _on_stop)
	controls["stop"] = _stop
	_send = _button(ctl, "Send", _on_send, true)
	controls["send"] = _send

	## PC-6: docked, Save and its reason flow (one row of both measured 287 px against the 304 px dock).
	var save_row: Container = HFlowContainer.new()
	save_row.add_theme_constant_override("h_separation", 8)
	_foot.add_child(save_row)
	_save = _button(save_row, "Save to note", _on_save)
	controls["save"] = _save
	_save_reason = _note_label(save_row, "", "text_ghost")
	controls["save_reason"] = _save_reason
	controls["save_note"] = _note_label(_foot, "Saved text is appended to the note, marked model-generated. Your own text is never changed.")

	_fill_notes()
	if kept_msgs != null:
		_restore_kept_controls(kept)
	_building = false
	_refresh()


## Puts back what the user had set in the controls a class swap made again: the draft, the note action's choice, the
## "Choose groups" row's visibility (the chosen groups themselves are `_chosen_groups`, a field the swap never touches) and
## the transcript's scroll. `_task` is a field too and `_refresh()` lights its chip. The scroll is written once the new
## layout has a size (`_restore_scroll()`), because the engine clamps an earlier write to the old maximum.
func _restore_kept_controls(kept: Dictionary) -> void:
	_input.text = String(kept["draft"])
	_input.set_caret_line(_input.get_line_count() - 1)
	_input.set_caret_column(_input.get_line(_input.get_line_count() - 1).length())
	for k in _NOTE_ACTIONS.size():
		if _NOTE_ACTIONS[k][0] == _note_action:
			(controls["note_action"] as OptionButton).select(k)
	_groups_flow.visible = bool(kept["groups_open"])
	_restore_scroll.call_deferred(int(kept["scroll"]))


## The transcript's scroll after a re-layout: retried for a few frames, as `window_represent.gd`'s `restore_scroll()` does.
func _restore_scroll(value: int) -> void:
	await WindowRepresent.restore_scroll(_msgs, value)


## The current settlement `{index, tid, name}`, or `{}` (no world, generating, none selected).
func _current_place() -> Dictionary:
	if bridge.generating or not bridge.has_world:
		return {}
	## PC-1 (`PC_SHELL_PROPOSAL.md` §2, finding A2): the place is the one selection's, not the right
	## dock's copy, so the dock, CIVIL and this context cannot name different places.
	var sel = app.get("selection")
	if typeof(sel) != TYPE_DICTIONARY or String((sel as Dictionary).get("kind", "")) != "settlement":
		return {}
	var idx := int((sel as Dictionary)["id"])
	var all: Array = bridge.settlements()
	if idx < 0 or idx >= all.size():
		return {}
	var s: Dictionary = all[idx]
	return {"index": idx, "tid": int(s.get("tid", idx)), "name": String(s.get("name", "(unnamed)"))}


## Lists the Vault's notes in the picker; the first row is "No note chosen".
func _fill_notes() -> void:
	var ob := controls["note"] as OptionButton
	ob.clear()
	ob.add_item("No note chosen")
	_note_paths = PackedStringArray()
	var info: Dictionary = bridge.vault_info()
	if not bool(info.get("bound", false)):
		ob.set_item_text(0, "No Vault connected")
		ob.disabled = true
		(controls["note_reload"] as Button).disabled = true
		return
	ob.disabled = false
	var files: PackedStringArray = bridge.vault_list_files(MAX_NOTES)
	## Ruling DP, "Never send private" (owner, 2026-11-14): a private note is LISTED but greyed, with the badge
	## and the reason beside it, and cannot be picked. A note whose answer is not final yet (past the read
	## budget) is listed plainly and decided at the pick (`_note_block()`), never assumed public.
	var privacy := _privacy()
	privacy.clear()
	privacy.decide(Array(files))
	for f in files:
		ob.add_item(f + privacy.suffix(f))
		_note_paths.append(f)
		if privacy.is_private(f):
			var at := ob.item_count - 1
			ob.set_item_disabled(at, true)
			ob.set_item_tooltip(at, "Never sent to the assistant: %s." % privacy.reason(f))
	if not _note.is_empty():
		var i := _note_paths.find(String(_note["rel"]))
		ob.select(i + 1 if i >= 0 else 0)


# ---------------------------------------------------------------------------
# Context
# ---------------------------------------------------------------------------

## The entity's recorded fields as `key: value` lines, from the Vault's own export values.
func _entity_fields() -> String:
	if _place.is_empty():
		return ""
	var vals: Dictionary = bridge.vault_entity_values("settlement", int(_place["tid"]))
	var lines: PackedStringArray = PackedStringArray()
	var keys: Array = vals.keys()
	keys.sort()
	for k in keys:
		var v = vals[k]
		if typeof(v) in [TYPE_STRING, TYPE_INT, TYPE_FLOAT, TYPE_BOOL]:
			var s := String(v).strip_edges()
			if s != "":
				lines.append("%s: %s" % [k, s])
	return "\n".join(lines)


## Timeline events for the place: its recorded ownership periods (the Timeline's own data)
## then the dated events its attached notes record. One per line; empty when there are none.
func _entity_events() -> String:
	if _place.is_empty():
		return ""
	var lines: PackedStringArray = PackedStringArray()
	var names := {}
	for f in bridge.get_factions():
		var fd: Dictionary = f
		names[int(fd.get("id", 0))] = String(fd.get("name", "Faction %d" % int(fd.get("id", 0))))
	for p in bridge.civ_settlement_ownership_periods(int(_place["tid"])):
		var pd: Dictionary = p
		var who: String = names.get(int(pd.get("faction_id", 0)), "a faction")
		var end_text := "present" if bool(pd.get("current", false)) else str(int(pd.get("end_year", 0)))
		lines.append("%d to %s: held by %s" % [int(pd.get("start_year", 0)), end_text, who])
	var ch: Dictionary = bridge.vault_entity_chronos("settlement", int(_place["tid"]))
	if bool(ch.get("ok", false)):
		for e in ch.get("events", []):
			var ed: Dictionary = e
			var line := "%d" % int(ed.get("start", 0))
			if ed.has("end"):
				line += " to %d" % int(ed["end"])
			line += ": " + String(ed.get("name", ""))
			if ed.has("description"):
				line += " - " + String(ed["description"])
			lines.append(line)
	return "\n".join(lines)


## The private-note cache (`vault_privacy.gd`), made on first use over the bridge.
var _privacy_cache: RefCounted = null

## The shared Never-send-private rule object (Ruling DP), created on first use over the bridge. One instance, so every
## check asks the same rule.
func _privacy() -> RefCounted:
	if _privacy_cache == null:
		_privacy_cache = _PRIVACY.new(bridge)
	return _privacy_cache


## **Ruling DP, "Never send private"** (owner choice, 2026-11-14): why note `rel` may not go to the model, or `""`
## when it may. Asks the one rule afresh every time (`forget` then `decide`: it reads the file as it is NOW, so a
## marker added since the note was picked still holds it back) and fails CLOSED: a note whose answer cannot be had
## (no engine, past the read budget, unreadable) is refused too, because "not looked at" is not "not private".
## Whatever "Send: named Vault notes" says, a private note is never sent; that switch only chooses whether public
## notes are. Read-only; never touches the note.
func _note_block(rel: String) -> String:
	var privacy := _privacy()
	privacy.forget(rel)
	privacy.decide([rel])
	if privacy.is_private(rel):
		return "%s is private (%s) and is never sent to the assistant, whatever Send: named Vault notes says." % [rel, privacy.reason(rel)]
	if not privacy.is_decided(rel):
		return "Could not check whether %s is private, so it is not sent." % rel
	return ""


## The request arguments for the current task and the ticked sources. A source that is not
## allowed or not available is ABSENT (not empty), so it is neither sent nor mentioned.
func _args(request: String) -> Dictionary:
	var a := {"task": _task_id(), "request": request, "max_tokens": _reply_cap(REPLY_MAX_TOKENS), "include_usage": true}
	if _task == "prose" and not _place.is_empty():
		## Grounded prose (LLM-11): the place's generated data (and, when allowed, its Vault notes)
		## is the SUBJECT of the entry, so it is attached whatever the "current entity" switch says;
		## that switch still governs the Story task. Hosted providers still need their consent (the
		## gate), and the key rule is unchanged.
		a["entity_label"] = String(_place["name"])
		a["max_tokens"] = _reply_cap(PLACE_REPLY_MAX_TOKENS)
		if not _facts.is_empty() and bool(_facts.get("bundle", {}).get("ok", false)):
			a["place_bundle"] = String(_facts["bundle"]["bundle"])
	elif _task == "story":
		if bool(DccSettings.llm_value("ctx_entity")) and not _place.is_empty():
			a["entity_label"] = String(_place["name"])
			a["events"] = _entity_events()
	elif _task == "note":
		## The last gate before the wire (Ruling DP): even if a private note got into `_note` some other way (a
		## marker added after the pick, a probe), its text is ABSENT from the request, not blanked.
		if bool(DccSettings.llm_value("ctx_notes")) and not _note.is_empty() and _note_block(String(_note["rel"])) == "":
			a["note_path"] = String(_note["rel"])
			a["note_text"] = String(_note["text"])
	a.merge(_shown_args())
	return a


# ---------------------------------------------------------------------------
# PC-6: the selection and the year (the `shown` context)
# ---------------------------------------------------------------------------

## The selection as its chip names it, kind first ("settlement Veldmark", "faction Vael"), or "" when
## nothing is selected, the world is being replaced, or the selected index no longer names anything.
## The name is the Context panel's own (`RightDock.subject_name()`), so the chip, the panel's header
## and the model read the same words. Never a stand-in such as "none".
func _shown_selection_text() -> String:
	if bridge.generating or not bridge.has_world:
		return ""
	var sel = app.get("selection")
	if typeof(sel) != TYPE_DICTIONARY or (sel as Dictionary).is_empty():
		return ""
	var dock = app.get("right_dock_ctrl")
	if dock == null or not dock.has_method("subject_name"):
		return ""
	var nm: String = dock.subject_name(sel)
	return "" if nm == "" else "%s %s" % [String((sel as Dictionary).get("kind", "")), nm]


## Whether the year can be stated: a world with a timeline is open and not being replaced. With no
## world `tl_year()` reads 0, which is the engine's init value, not a year (`dcc_shell.gd::tl_year`).
func _year_known() -> bool:
	return not bridge.generating and app.has_method("tl_available") and bool(app.tl_available())


## The two `shown_*` request keys for this Send, each present only when its source is ticked
## (Preferences ▸ Assistant, "Send: selection and year", `ctx_selection`), its chip is on and its value
## exists. Absent is absent: no key at all, never an empty name or a year of 0 (`MISTAKES.md`). Rust
## re-checks the source (`llm_stream.rs::shown_from`). Not for an Edit request, whose context is the
## region alone (LLM-7).
func _shown_args() -> Dictionary:
	var out := {}
	if _task == "edit" or not bool(DccSettings.llm_value("ctx_selection")):
		return out
	var sel := _shown_selection_text()
	if sel != "" and not bool(_left_out["selection"]):
		out["shown_selection"] = sel
	if _year_known() and not bool(_left_out["year"]):
		out["shown_year"] = int(app.tl_year())
	return out


## The chips' line under a sent message: what went with it, in the chips' words; "" when nothing did.
func _shown_sent_with(args: Dictionary) -> String:
	var parts := PackedStringArray()
	if args.has("shown_selection"):
		parts.append(String(args["shown_selection"]))
	if args.has("shown_year"):
		parts.append("year %d" % int(args["shown_year"]))
	if args.has("note_path"):
		parts.append("note %s" % String(args["note_path"]))
	return "" if parts.is_empty() else "Sent with: " + " · ".join(parts)


## The "this will send" line's words for the `shown` block this Send would carry, from the same keys.
func _shown_words() -> String:
	var a := _shown_args()
	var parts := PackedStringArray()
	if a.has("shown_selection"):
		parts.append("what is selected (%s)" % String(a["shown_selection"]))
	if a.has("shown_year"):
		parts.append("the year the timeline shows (%d)" % int(a["shown_year"]))
	return " and ".join(parts)


## A chip press: leaves that half out of the next messages, or puts it back. Session state only.
func _toggle_chip(key: String) -> void:
	_left_out[key] = not bool(_left_out[key])
	_refresh()


## The chips' text, state and reason, from the live selection, year and source. A chip is pressed in
## ("on") when its half will be sent; disabled, with the reason as its tooltip, when the source is off
## or the value does not exist.
func _refresh_chips(busy: bool) -> void:
	if not controls.has("chip_selection"):
		return
	var src := bool(DccSettings.llm_value("ctx_selection"))
	var sel := _shown_selection_text()
	var year_ok := _year_known()
	var cs := controls["chip_selection"] as Button
	var cy := controls["chip_year"] as Button
	cs.text = "Selection: %s" % (sel if sel != "" else "nothing selected")
	cy.text = "Year: %s" % (str(int(app.tl_year())) if year_ok else "no world open")
	var off_tip := "Off: tick \"Send: selection and year\" in Settings to send it with your messages."
	for pair in [[cs, "selection", sel != ""], [cy, "year", year_ok]]:
		var b: Button = pair[0]
		var key: String = pair[1]
		var have: bool = pair[2]
		var on: bool = src and have and not bool(_left_out[key])
		DccWidgets.set_segment_on(b, on)
		b.disabled = busy or not src or not have
		if not src:
			b.tooltip_text = off_tip
		elif not have:
			b.tooltip_text = "Nothing to send: select something on the map." if key == "selection" else "Nothing to send: open or generate a world first."
		elif on:
			b.tooltip_text = "Sent with your next message. Press to leave it out."
		else:
			b.tooltip_text = "Left out of your messages. Press to send it again."
		## The selection chip may be cut with an ellipsis: its tooltip leads with the whole text.
		if key == "selection" and have:
			b.tooltip_text = "%s\n%s" % [sel, b.tooltip_text]
	## The note chip (PC-6). Its own states: a linked public note, none, or private.
	var sn := _subject_note()
	var cn := controls["chip_note"] as Button
	var st := String(sn["state"])
	var routed: bool = _note_routed and not _note.is_empty() and st == "note" and String(_note["rel"]) == String(sn["rel"])
	match st:
		"note":
			cn.text = "Note: %s" % String(sn["rel"]).get_file()
		"private":
			cn.text = "Note: private, never sent"
		_:
			cn.text = "Note: none linked"
	DccWidgets.set_segment_on(cn, routed)
	cn.disabled = busy or st != "note"
	if st != "note":
		cn.tooltip_text = String(sn["why"])
	elif routed:
		cn.tooltip_text = "%s\nThe selection's note is the one the Note task reads and Save to note writes. Press to let it go." % String(sn["rel"])
	else:
		cn.tooltip_text = "%s\nPress to use the selection's note for the Note task and for Save to note." % String(sn["rel"])
	if st == "note" and not bool(DccSettings.llm_value("ctx_notes")):
		cn.tooltip_text += "\nSend: named Vault notes is off, so its text is NOT sent; it is only the Save target."


## **The subject's linked note, for the NOTE chip and Save's preselection** (PC-6, `PC_SHELL_PROPOSAL.md` 3.5: "a note
## card goes to the subject's linked note, preselected"). `{state, rel?, why}`: `note` (a linked note this window may
## use), `private` (it has one and Ruling DP holds it back: never offered, so never routed, saved into by default or
## sent), or `none` (nothing selected, no vault, a kind with no note binding, or no linked note) with the reason in
## `why`. One implementation of "which note": the Note tab's (`ContextNote.resolve`), so the chip, the tab and the card
## cannot name different notes. `fresh` re-asks, skipping the display cache; every ACTION passes it (the privacy
## check reads the file as it is now). Writes nothing.
func _subject_note(fresh := false) -> Dictionary:
	var sel = app.get("selection")
	var key := ""
	if typeof(sel) == TYPE_DICTIONARY and not (sel as Dictionary).is_empty():
		key = "%s:%d" % [String((sel as Dictionary).get("kind", "")), int((sel as Dictionary).get("id", -1))]
	if not fresh and _sn_key == key and not _sn_cache.is_empty():
		return _sn_cache
	var out := {"state": "none", "why": "Nothing is selected."}
	if bridge.generating or not bridge.has_world:
		out = {"state": "none", "why": "Open or generate a world first."}
	elif key != "":
		if _ctx_note_logic == null:
			_ctx_note_logic = _CTXNOTE.new(app)
		var r: Dictionary = _ctx_note_logic.resolve(sel)
		match String(r.get("state", "none")):
			"note":
				var blk := _note_block(String(r["rel"]))
				if blk != "":
					out = {"state": "private", "rel": String(r["rel"]), "why": blk}
				else:
					out = {"state": "note", "rel": String(r["rel"]), "why": ""}
			"no_note":
				out = {"state": "none", "why": "%s has no linked note. Make one in the Note tab." % String(r.get("name", "The selection"))}
			"novault":
				out = {"state": "none", "why": "No Vault is connected."}
			"unsupported":
				out = {"state": "none", "why": String(r.get("why", "This kind of selection has no note."))}
	_sn_key = key
	_sn_cache = out
	return out


## The NOTE chip: routes the selection's linked note (reads it, remembers its hash, selects it in the picker) or lets it
## go. Refused with the reason in the transcript when the note is private or unreadable, and the chip stays off.
func _toggle_note_chip() -> void:
	if run.busy():
		return
	if _note_routed:
		_unroute_note()
	else:
		_note_routed = true
		if not _route_subject_note():
			_note_routed = false
	_refresh()


## Reads the selection's linked note into `_note` and the picker. False (and `_note` untouched by a refusal's own
## clearing in `_read_note`) when there is none or it may not be used.
func _route_subject_note() -> bool:
	var sn := _subject_note(true)
	if String(sn["state"]) != "note":
		return false
	var rel := String(sn["rel"])
	if not _read_note(rel):
		return false
	_routed_rel = rel
	var i := _note_paths.find(rel)
	if controls.has("note") and i >= 0:
		(controls["note"] as OptionButton).select(i + 1)
	return true


## Lets the routed note go: `_note` is cleared only while it still holds the note the chip routed.
func _unroute_note() -> void:
	_note_routed = false
	if not _note.is_empty() and String(_note["rel"]) == _routed_rel:
		_note = {}
		if controls.has("note"):
			(controls["note"] as OptionButton).select(0)
	_routed_rel = ""


## **The selection's own tasks** (PC-6, `PC_SHELL_PROPOSAL.md` 3.5: "It offers the subject's own tasks, so a place offers
## Describe, History, Suggest links and Draft a chronos entry"). Per selection kind, `[id, label, task, note_action,
## request]`: pressing one sets the task (and the Note action), puts its canned request in the prompt box when the box is
## empty or still holds a canned one, and routes the selection's note when the task needs one. It NEVER sends: the person
## reads the request, edits it and presses Send, so no chip can put a sentence in front of a model unseen.
## A kind not listed (a culture, a conflict, a river...) has no chips: no canned task is invented for it.
const _SUBJECT_TASKS := {
	"settlement": [
		["describe", "Describe", "prose", "", "Describe this place."],
		["history", "History", "story", "", "Summarise the history of this place from its recorded periods and events."],
		["links", "Suggest links", "note", "note_links", "Suggest notes and places this note should link to."],
		["chronos", "Draft a chronos entry", "story", "", "Draft one dated chronos entry for this place from its recorded history, as a single line I can paste into its note."],
	],
	"faction": [
		["summarise", "Summarise", "story", "", "Summarise this faction: who it is and what it holds."],
		["relations", "Relations", "story", "", "Describe this faction's relations with its neighbours."],
	],
	"landmark": [
		["describe", "Describe", "story", "", "Describe this landmark and why it matters."],
	],
}

## Rebuilds the chip row when the selection's kind or id changed (the key), and keeps every chip disabled while a
## reply runs. Hidden when the selection offers no task.
func _refresh_subject_tasks(busy: bool) -> void:
	if _tasks_row == null or not is_instance_valid(_tasks_row):
		return
	var sel = app.get("selection")
	var kind := ""
	var key := ""
	if typeof(sel) == TYPE_DICTIONARY and not (sel as Dictionary).is_empty() and not bridge.generating and bridge.has_world:
		kind = String((sel as Dictionary).get("kind", ""))
		key = "%s:%d" % [kind, int((sel as Dictionary).get("id", -1))]
	if key != _tasks_key:
		_tasks_key = key
		for c in _tasks_row.get_children():
			_tasks_row.remove_child(c)
			c.queue_free()
		for t in _SUBJECT_TASKS.get(kind, []):
			var spec: Array = t
			var b := DccWidgets.segment(_tasks_row, String(spec[1]), func(): _pick_subject_task(spec))
			b.custom_minimum_size.y = maxi(int(b.custom_minimum_size.y), _field_h())
			b.name = "SubjectTask_" + String(spec[0])
			b.tooltip_text = "Sets up \"%s\" in the prompt box. Nothing is sent until you press Send." % String(spec[4])
	_tasks_row.visible = _tasks_row.get_child_count() > 0
	for c in _tasks_row.get_children():
		(c as Button).disabled = busy


## A task chip press: the task (and note action), the canned request, and the note when the task is a Note one.
func _pick_subject_task(spec: Array) -> void:
	if run.busy():
		return
	_task = String(spec[2])
	if String(spec[3]) != "":
		_note_action = String(spec[3])
		var act := controls["note_action"] as OptionButton
		for i in _NOTE_ACTIONS.size():
			if _NOTE_ACTIONS[i][0] == _note_action:
				act.select(i)
	var cur := _input.text.strip_edges()
	if cur == "" or cur == _canned_text:
		_input.text = String(spec[4])
		_canned_text = String(spec[4])
	if _task == "note" and _note.is_empty():
		_note_routed = true
		if not _route_subject_note():
			_note_routed = false
	_refresh()
	_relayout_phone.call_deferred()


## The id of the task being run: the note action (`_note_action`) when the task is a note task, otherwise the task
## itself.
func _task_id() -> String:
	return _note_action if _task == "note" else _task


# ---------------------------------------------------------------------------
# State
# ---------------------------------------------------------------------------

## The capability the current task needs: `commands` for setting proposals, else `prose`.
func _capability() -> String:
	if _task == "edit":
		return "edit"
	return "commands" if _task == "commands" else "prose"


## The gate's refusal code now, or "" when the request may go.
func _gate_code_now() -> String:
	var g := _gate()
	return "" if bool(g.get("ok", false)) else String(g.get("code", "x"))


## The gate's answer for this capability: `{ok, ...}` or `{ok: false, code, reason}`.
func _gate() -> Dictionary:
	return bridge.llm_authorize(DccSettings.llm_gate_dict(), _capability(), DccSettings.llm_consented_origins())


## The arguments of a setting request: the user's words and the CURRENT settings (the engine's
## own getter; the snapshot while a generate runs). Rust builds the catalogue from these.
func _params_args(request: String) -> Dictionary:
	var a := {"request": request, "current": bridge.param_snapshot(), "max_tokens": _reply_cap(REPLY_MAX_TOKENS), "include_usage": true}
	## AC-4: the window the guard checks against, when one was set (0 = the 12 288 design window).
	if int(DccSettings.llm_value("context_tokens")) > 0:
		a["context_tokens"] = int(DccSettings.llm_value("context_tokens"))
	## PC-6: the selection and the year ride with a Commands request too (questions about the world).
	a.merge(_shown_args())
	return a


## The reply cap for a request: the active profile's pinned reply cap when it has one (Ruling DQ;
## 0 = not pinned), else the task's own default. The pin applies to every task, so a profile that
## wants short replies gets them for a place entry too; Rust clamps it to its 16..8192 range anyway.
func _reply_cap(task_default: int) -> int:
	var pin := int(DccSettings.llm_value("max_tokens"))
	return pin if pin > 0 else task_default


## Recomputes every label and enabled state from stored settings and the current inputs.
func _refresh() -> void:
	if _building or _send == null:
		return
	var busy := run.busy()
	if controls.has("profile") and is_instance_valid(controls["profile"]):
		(controls["profile"] as OptionButton).disabled = busy or not LlmProfiles.available()
	var g := _gate()
	var gate_ok := bool(g.get("ok", false))
	if gate_ok:
		## A hosted endpoint is named as such, because it is the one place text leaves the
		## machine for a third party; a local one is not alarming.
		_status_text.text = "%s (%s) · model %s · key is read from the %s" % [
			String(g["origin"]), "hosted, over the internet" if not bool(g.get("local", true)) else "this computer or network",
			String(DccSettings.llm_value("model")),
			"OS credential store" if String(DccSettings.llm_value("key_source")) == "store" else "environment variable"]
		_dot("good")
	else:
		_status_text.text = String(g.get("reason", "Unavailable."))
		_dot("block" if String(g.get("code", "")) != "feature_off" else "text_ghost")
	for id in _chips:
		DccWidgets.set_segment_on(_chips[id], id == _task)
		(_chips[id] as Button).disabled = busy
	(controls["note_action"] as OptionButton).visible = _task == "note"
	(controls["note"] as OptionButton).disabled = busy or not bool(bridge.vault_info().get("bound", false))
	(controls["place"] as Label).text = _place_text()
	## A setting proposal uses neither a place nor a note.
	(controls["place"] as Label).visible = _task != "commands" and _task != "edit"
	## The Commands explainer is about Commands only; hiding it elsewhere gives the place entry's longer
	## "this will send" line room on a tablet or phone sheet (measured: with it, the Save row was clipped).
	(controls["commands_note"] as Control).visible = _task == "commands"
	(controls["note_row"] as Control).visible = _task != "commands" and _task != "edit"
	## LLM-7: the Edit task's explainer and region row.
	## The long explainer is for the desktop window; on a tablet or phone the vertical space is the scarcer
	## thing (measured 2026-10-26: with the explainer and a typed request the tablet's Send row fell under
	## the dialog's Close row), and the region line below already says what to do first.
	(controls["edit_note"] as Control).visible = _task == "edit" and not (_phone or DccTheme.is_tablet())
	_refresh_region(busy)
	## "Choose groups" opens SETTING groups, which a questions-only request (the parameter source unticked, a
	## knowledge box ticked) does not have; hiding it also gives the phone sheet its row back.
	var groups_ok: bool = _task == "commands" and bool(DccSettings.llm_value("ctx_params"))
	(controls["groups_row"] as Control).visible = groups_ok
	_groups_flow.visible = groups_ok and _groups_flow.visible
	for gn in _group_chips:
		var gbtn: Button = _group_chips[gn]
		var on: bool = _chosen_groups.has(gn)
		DccWidgets.set_segment_on(gbtn, on)
		gbtn.disabled = busy or (not on and _chosen_groups.size() >= MAX_CHOSEN_GROUPS)
		gbtn.tooltip_text = "At most %d groups; untick one first." % MAX_CHOSEN_GROUPS if gbtn.disabled and not busy else "Lets the model change the %s settings." % String(gn).replace("_", " ")
	(controls["groups_toggle"] as Button).disabled = busy
	DccWidgets.set_segment_on(controls["groups_toggle"], _groups_flow.visible or not _chosen_groups.is_empty())
	_input.placeholder_text = PLACEHOLDER_EDIT if _task == "edit" else (PLACEHOLDER_COMMANDS if _task == "commands" else PLACEHOLDER_PROSE)
	(controls["note_reload"] as Button).disabled = busy or _note.is_empty()
	_stop.visible = busy
	_send.visible = true
	## PC-6: New waits for a running reply (Stop first), and the chips follow the live context.
	(controls["new"] as Button).disabled = busy
	(controls["new"] as Button).tooltip_text = "Wait for the reply to finish, or press Stop." if busy else "Start a new conversation. The one you have stays until you press this: closing the panel, switching tabs and selecting other things keep it."
	_refresh_chips(busy)
	_refresh_subject_tasks(busy)
	(controls["saved_with_world"] as Control).visible = bool(DccSettings.llm_value("conv_save"))

	## Grounded prose: make sure the facts for the chosen place are gathered (cached by place,
	## picked note and Vault setting; Send always regathers).
	if _task == "prose" and not _place.is_empty() and not busy:
		_ensure_facts(false)
	(controls["facts_row"] as Control).visible = _task == "prose"
	(controls["facts_status"] as Label).text = _facts_status_text()
	(controls["facts_status"] as Label).tooltip_text = _facts_status_detail()
	(controls["facts_view"] as Button).disabled = busy or _facts.is_empty()
	(controls["facts_refresh"] as Button).disabled = busy or _place.is_empty()

	# What would be sent, and why Send is unavailable.
	var request := _input.text.strip_edges()
	var reason := ""
	var sent_text := ""
	var cap_check: Dictionary = run.stream.cap_check(int(DccSettings.llm_value("token_cap"))) if run.available() else {"ok": true}
	if not gate_ok:
		reason = String(g.get("reason", "Unavailable."))
	elif not bool(cap_check.get("ok", true)):
		reason = String(cap_check.get("reason", "The token cap is reached."))
	elif _task == "commands" and not bool(DccSettings.llm_value("ctx_params")) and not _knowledge_ticked():
		reason = "In Settings, tick \"Send: generation parameters and summary statistics\" to use this, or tick a search source (Vault notes or world data) to ask about your notes and world."
	elif _task == "edit" and not bool(DccSettings.llm_value("ctx_region")):
		reason = "Tick \"Send: the painted region and its heights\" in Settings first: an edit request shows the model the region's shape and its measured heights, as numbers."
	elif _task == "edit" and not bool(DccSettings.llm_value("edit")):
		reason = "Turn on \"Edit actions\" in Settings first."
	elif _task == "edit" and _edit_region_reason() != "":
		reason = _edit_region_reason()
	elif _task == "note" and bool(DccSettings.llm_value("ctx_notes")) and not _note.is_empty() and _note_block(String(_note["rel"])) != "":
		reason = _note_block(String(_note["rel"]))
	elif request == "":
		reason = "Type a request first."
	elif _task == "edit":
		var ep: Dictionary = run.stream.edit_preview({"request": request, "edit": _edit_facts_json()}) if run.available() else {"ok": false, "reason": "The assistant is not available in this version of Cartalith."}
		if bool(ep.get("ok", false)):
			sent_text = "This will send: your request (%d characters) and the region you chose, as numbers only: its bounding box, %d cells and area, %d rows of x ranges, and its lowest, mean and highest height, land share and slope (%d characters; \"View what is sent\" shows the exact text). The model may propose raising, lowering or smoothing inside that region; nothing changes until you press Apply. No picture of the map is sent, and only a model on this computer or your local network receives it." % [int(ep["request_chars"]), int(ep["cells"]), int(ep["rows"]), int(ep["region_chars"])]
		else:
			reason = String(ep.get("reason", "Unavailable."))
	elif _task == "commands":
		var pp: Dictionary = run.stream.params_preview(_params_args(request)) if run.available() else {"ok": false, "reason": "The assistant is not available in this version of Cartalith."}
		if bool(pp.get("ok", false)) and not bool(DccSettings.llm_value("ctx_params")):
			## Questions about the notes and the world only: no setting, figure or view is sent.
			sent_text = "This will send: your request (%d characters)." % int(pp["request_chars"])
		elif bool(pp.get("ok", false)):
			sent_text = "This will send: your request (%d characters); then, for the setting groups the model asks for (at most 3 of %d), each setting's name, range, description and current value. %s If you ask a question, it can also read any setting's value, whole-world figures (sea level, land fraction, elevation percentiles, mean rainfall and temperature, productivity) and up to 8 single map cells. Reading changes nothing." % [int(pp["request_chars"]), int(pp["groups"]), _view_sent_text()]
			if not _chosen_groups.is_empty():
				sent_text += " You chose the %s group%s, so those settings are sent with the first request." % [", ".join(PackedStringArray(_chosen_groups)), "" if _chosen_groups.size() == 1 else "s"]
		if bool(pp.get("ok", false)) and pp.has("shown_chars"):
			## PC-6: Rust's count of the selection-and-year block, which the shell passed above.
			sent_text += " With it: %s (%d characters)." % [_shown_words(), int(pp["shown_chars"])]
		elif not bool(pp.get("ok", false)):
			reason = String(pp.get("reason", "Unavailable."))
	else:
		var pv: Dictionary = run.stream.preview(_args(request)) if run.available() else {"ok": false, "reason": "The assistant is not available in this version of Cartalith."}
		if bool(pv.get("ok", false)):
			sent_text = _sent_text(pv["sent"])
		else:
			reason = String(pv.get("reason", "Unavailable."))
	if reason == "" and sent_text != "":
		sent_text += _knowledge_sent_text()
	if reason == "" and sent_text == "":
		sent_text = "This will send: nothing yet."
	_sent_label.text = sent_text
	## An empty line takes no room: the box only exists while there is something to itemise.
	(controls["sent_scroll"] as Control).visible = sent_text != ""
	_reason_label.text = reason
	_reason_label.visible = reason != ""
	_send.disabled = busy or (reason != "" and String(g.get("code", "")) != "consent_needed")
	## Send never turns into a "review" button: with no consent it opens the card and carries on after
	## Allow; with the master switch off it turns the switch on (nothing is sent while it is off).
	var gcode := String(g.get("code", ""))
	_send.text = "Turn on Assistant enabled" if gcode == "feature_off" else "Send"
	if gcode == "feature_off":
		_reason_label.text = "Turn on Assistant enabled first. Nothing is sent while it is off."
		_reason_label.visible = true
		_send.disabled = busy
	_send.tooltip_text = reason
	_input.editable = not busy
	_tok_label.visible = bool(DccSettings.llm_value("token_counter"))
	_tok_reset.visible = _tok_label.visible
	_tok_reset.disabled = busy
	_tok_label.text = _token_text()

	# Save: only with a finished reply and a picked note.
	var why := ""
	if busy:
		why = "Wait for the reply to finish."
	elif _reply.strip_edges() == "":
		why = "No reply to save yet."
	elif _note.is_empty() and String(_subject_note()["state"]) != "note":
		why = "Pick a note to save into, or select something with a linked note."
	_save.disabled = why != ""
	_save.tooltip_text = why
	_save_reason.text = why
	_save_reason.visible = why != ""
	(_save.get_parent() as Control).visible = _task != "commands" and _task != "edit"
	(controls["save_note"] as Control).visible = _task != "commands" and _task != "edit"
	_refresh_cards()


## The status line for the place entry: the name of the picked place, or the reason there is none (a generation running,
## no world open, or none selected). A reason, never a blank, so the user is told why a place entry cannot start.
func _place_text() -> String:
	if _place.is_empty():
		if bridge.generating:
			return "Place: unavailable while a generation runs."
		if not bridge.has_world:
			return "Place: no world is open."
		return "Place: none selected. Click a settlement on the map."
	return "Place: %s" % String(_place["name"])


## The "This will send" line: the request, then each ticked source with its size.
func _sent_text(s: Dictionary) -> String:
	var parts: PackedStringArray = PackedStringArray(["your request (%d characters)" % int(s["request_chars"])])
	if bool(s.get("place", false)):
		parts.append(_place_sent_text(s))
	if bool(s["entity"]):
		parts.append("the place's recorded fields (%d characters)" % int(s["entity_chars"]))
	if bool(s["events"]):
		parts.append("the place's timeline events (%d characters)" % int(s["events_chars"]))
	if bool(s["note"]):
		parts.append("the note's text (%d characters)" % int(s["note_chars"]))
	if bool(s.get("shown", false)):
		parts.append("%s (%d characters)" % [_shown_words(), int(s["shown_chars"])])
	var t := "This will send: " + ", ".join(parts) + "."
	if bool(s["truncated"]):
		t += " A source is long and will be cut."
	return t


## What the grounded place facts amount to, in the user's words: the sections with their line
## counts, how many neighbours, what is stated as not available, and EXACTLY which Vault notes
## (by title) go too. Every figure is Rust's (`LlmStream.preview`'s `sent`), none is recomputed here.
func _place_sent_text(s: Dictionary) -> String:
	var secs: PackedStringArray = PackedStringArray()
	for sec in s.get("place_sections", []):
		secs.append("%s (%d)" % [String(sec[0]), int(sec[1])])
	var t := "the generated world data for %s (%d characters: %s; %d of %d settlements within 25 km listed" % [
		String(_place.get("name", "this place")), int(s.get("place_chars", 0)), ", ".join(secs),
		int(s.get("place_neighbours_listed", 0)), int(s.get("place_neighbours_within", 0))]
	if int(s.get("place_not_available", 0)) > 0:
		t += "; %d items stated as not available" % int(s["place_not_available"])
	t += ")"
	var titles: PackedStringArray = PackedStringArray(s.get("vault_titles", PackedStringArray()))
	if not titles.is_empty():
		var q := PackedStringArray()
		for ti in titles:
			q.append("\"%s\"" % ti)
		t += ", and %d Vault note%s (%d characters): %s" % [titles.size(), "" if titles.size() == 1 else "s", int(s.get("vault_chars", 0)), ", ".join(q)]
	elif not bool(s.get("vault_allowed", false)):
		t += ", and no Vault notes (tick \"Send: named Vault notes\" in Settings to add the notes that bear on this place)"
	else:
		t += ", and no Vault notes (none relevant were found)"
	if int(s.get("vault_withheld", 0)) > 0:
		t += "; %d note%s withheld by a private mark" % [int(s["vault_withheld"]), "" if int(s["vault_withheld"]) == 1 else "s"]
	var cuts: Array = s.get("place_truncated", [])
	if not cuts.is_empty():
		t += ". Cut or left out: %s" % "; ".join(PackedStringArray(cuts))
	return t


## The counter line. Totals are Rust's (`LlmStream.token_counts`); an absent total reads "not
## reported", never 0, and when some replies reported nothing the line says how many did, so a
## total is never presented as complete when it is not.
func _token_text() -> String:
	var c: Dictionary = run.stream.token_counts() if run.available() else {}
	var cap := int(DccSettings.llm_value("token_cap"))
	var cap_text := "no cap" if cap <= 0 else "cap %d" % cap
	if not c.has("prompt") and not c.has("completion"):
		return "Tokens: not reported yet · %s" % cap_text
	var t := "Tokens %s in / %s out" % [
		str(int(c["prompt"])) if c.has("prompt") else "not reported",
		str(int(c["completion"])) if c.has("completion") else "not reported"]
	if int(c.get("calls_reported", 0)) < int(c.get("calls", 0)):
		t += " · %d of %d replies reported usage" % [int(c.get("calls_reported", 0)), int(c.get("calls", 0))]
	return t + " · " + cap_text


# ---------------------------------------------------------------------------
# Grounded place facts (LLM-11)
# ---------------------------------------------------------------------------

## Gathers the facts for the current place now (engine getters and, when allowed, Vault notes), and
## stores `_facts`. `force` skips the cache. Read-only; opens no socket.
func _ensure_facts(force: bool) -> bool:
	if _place.is_empty() or not run.available():
		_facts = {}
		return false
	var allow_notes := bool(DccSettings.llm_value("ctx_notes"))
	var key := "%d|%s|%s|%s" % [int(_place["tid"]), allow_notes, String(_note.get("rel", "")), String(_note.get("hash", ""))]
	if not force and not _facts.is_empty() and String(_facts.get("key", "")) == key:
		return true
	var g: Dictionary = LlmPlaceFacts.gather(bridge, run.stream, int(_place["index"]))
	if not bool(g.get("ok", false)):
		## An empty key, so a failure is retried (a generation may have just finished), never cached.
		_facts = {"key": "", "tid": int(_place["tid"]), "bundle": {"ok": false, "reason": String(g.get("reason", ""))}}
		return false
	var vault := {}
	var read: Array = []
	var own_text := ""
	if allow_notes:
		vault = LlmPlaceFacts.gather_vault(bridge, run.stream, g, _note)
		if bool(vault.get("ok", false)):
			read = vault["read"]
			own_text = String(vault.get("own_note_text", ""))
	elif not _note.is_empty():
		## Not sent, but the place's note is still the grounding corpus: a name the user wrote counts.
		own_text = String(_note.get("text", ""))
	var b: Dictionary = run.stream.place_bundle(JSON.stringify(g["raw"]), JSON.stringify(read), own_text, allow_notes)
	_facts = {"key": key, "tid": int(_place["tid"]), "name": String(_place["name"]), "bundle": b, "gather_ms": int(g.get("ms", 0)), "vault": vault}
	return bool(b.get("ok", false))


## One short line: the long caveats (an unbuilt Vault index, why Vault notes are unavailable) are in the
## tooltip (`_facts_status_detail`) so the line does not grow the window.
func _facts_status_text() -> String:
	if _place.is_empty():
		return ""
	if _facts.is_empty():
		return "Place facts: not read yet."
	var b: Dictionary = _facts.get("bundle", {})
	if not bool(b.get("ok", false)):
		return "Place facts: not available. %s" % String(b.get("reason", ""))
	var t := "Place facts: %d sections, %d characters (%d ms)." % [(b.get("sections", []) as Array).size(), int(b.get("chars", 0)), int(_facts.get("gather_ms", 0))]
	var vault: Dictionary = _facts.get("vault", {})
	if bool(DccSettings.llm_value("ctx_notes")) and (not bool(vault.get("ok", true)) or not (vault.get("notes", []) as Array).is_empty()):
		t += " Vault: see the tooltip."
	return t


## What the short facts line leaves out: why the Vault half is unavailable, and the Vault's own caveats.
func _facts_status_detail() -> String:
	var vault: Dictionary = _facts.get("vault", {})
	var parts := PackedStringArray()
	if bool(DccSettings.llm_value("ctx_notes")) and not bool(vault.get("ok", true)):
		parts.append("Vault notes: %s" % String(vault.get("reason", "not available")))
	for n in vault.get("notes", []):
		parts.append(String(n))
	return "\n".join(parts)


## Shows the user the exact facts bundle that a place entry would send (world data and the vault text, labelled as such)
## as a transcript message. Nothing is sent by this, only shown; it does nothing when there is no valid bundle.
func _on_view_facts() -> void:
	if _facts.is_empty() or not bool(_facts.get("bundle", {}).get("ok", false)):
		return
	var b: Dictionary = _facts["bundle"]
	var bundle: Dictionary = JSON.parse_string(String(b["bundle"]))
	var text := "WORLD DATA (generated, authoritative for figures)\n" + String(b["text"])
	if String(bundle.get("vault_text", "")) != "":
		text += "\nVAULT NOTES (your writing, authoritative for names and story)\n" + String(bundle["vault_text"])
	_add_msg("Facts for %s (shown to you; sent only when you press Send)" % String(_facts.get("name", "")), text, "text_secondary")
	controls["facts_shown"] = true


## Re-reads the current place and rebuilds its facts bundle, then refreshes the panel. The bundle is otherwise cached, so
## this is how a user picks up a change made since.
func _on_refresh_facts() -> void:
	_place = _current_place()
	_ensure_facts(true)
	_refresh()


## The grounding check, shown on a card after a place entry finishes. It never blocks and never
## edits the reply: it lists which numbers and names came from the data (facts used) and which
## the data does not support (unverified claims), plus anything the model marked as flavour.
func _show_grounding() -> void:
	if _task != "prose" or _sent_facts.is_empty() or _reply.strip_edges() == "" or _reply == _grounded_reply:
		return
	_grounded_reply = _reply
	var g: Dictionary = run.stream.grounding_check(_reply, String(_sent_facts["bundle"].get("corpus", "")))
	last_grounding = g
	var used := PackedStringArray()
	for n in g.get("numbers_matched", []):
		used.append(String(n))
	for pair in g.get("numbers_approx", []):
		used.append("%s (about %s)" % [String(pair[0]), String(pair[1])])
	for n in g.get("names_matched", []):
		used.append(String(n))
	var bad := PackedStringArray()
	for n in g.get("numbers_unverified", []):
		bad.append("%s (number)" % String(n))
	for n in g.get("names_unverified", []):
		bad.append("%s (name)" % String(n))
	var t := "Facts used (%d): %s" % [used.size(), ", ".join(used) if not used.is_empty() else "none found in the reply"]
	t += "\nUnverified claims (%d): %s" % [bad.size(), ", ".join(bad) if not bad.is_empty() else "none"]
	var fl: Array = g.get("flavour", [])
	if not fl.is_empty():
		t += "\nMarked as invented flavour (%d): %s" % [fl.size(), " | ".join(PackedStringArray(fl))]
	t += "\nThis only compares numbers and names with the data; it cannot judge whether a sentence contradicts it. Nothing is blocked."
	var lab := _add_msg("Grounding check", t, "warn" if bad.size() > 0 else "good")
	controls["grounding"] = lab


# ---------------------------------------------------------------------------
# Actions
# ---------------------------------------------------------------------------

func _open_settings() -> void:
	app.open_assistant_settings()


## Switches the task chip. Ignored while a reply is running, so the controls a running turn depends on cannot change
## under it; refreshes, and on a phone re-lays the sheet out next frame.
func _pick_task(id: String) -> void:
	if run.busy():
		return
	_task = id
	_refresh()
	_relayout_phone.call_deferred()


## **Phone only: re-lay the sheet's content out after a task change.** The sheet's child (`wrap_controls` is off)
## keeps the size it got at the LAST window layout, and the first layout happens in the default Prose task, whose
## minimum height can exceed the sheet (measured 2026-10-26: 887 px in a 832 px window once the knowledge line was
## in the prose "This will send" text). Switching to Commands then left the content 55 px taller than the sheet and
## Send under the dialog's Close row, where a tap never reaches it. Nudging the window size makes the dialog
## recompute its child's rect from the window and the new, smaller minimum. A no-op off a phone.
func _relayout_phone() -> void:
	if not _phone or not visible:
		return
	await get_tree().process_frame
	if not is_instance_valid(self) or not visible:
		return
	var s := size
	size = s + Vector2i(0, 1)
	size = s
	## The re-layout above resets the dialog's button minimums, which left Close at the stock 29 dp
	## (`OUTSTANDING_WORK.md`, "Phone Close button is 29 px"); put the 44 dp floor back.
	DccWidgets.reseat_dialog_bar(self)


## The note picker changed. A hand pick stops the selection chip routing the note. Index 0 is "No note chosen"; a pick
## the read refuses (a private or unreadable note) puts the picker back to 0, so it never shows a note the window is not
## holding.
func _on_note_picked(index: int) -> void:
	if _building:
		return
	## A hand pick is the person's choice: the chip stops routing (it would otherwise swap the note back on the
	## next selection).
	_note_routed = false
	_routed_rel = ""
	if index <= 0 or index - 1 >= _note_paths.size():
		_note = {}
	elif not _read_note(_note_paths[index - 1]):
		## Refused (a private note, Ruling DP, or unreadable): the picker goes back to "No note chosen", so
		## it never shows a note the window is not holding.
		(controls["note"] as OptionButton).select(0)
	_refresh()


## Reads the note and remembers the hash it was read at: the guard for the later write.
func _read_note(rel: String) -> bool:
	## Ruling DP: a private note is never picked (`_note_block()`); the picker greys it, and this is the check
	## for a pick that did not come from the list (a reload after a marker was added, a probe).
	var block := _note_block(rel)
	if block != "":
		_note = {}
		_add_msg("", block, "block")
		return false
	var r: Dictionary = bridge.vault_read_file_for_edit(rel)
	if not bool(r.get("ok", false)):
		_note = {}
		_add_msg("", "Could not read that note: %s" % String(r.get("error", "unknown error")), "block")
		return false
	_note = {"rel": rel, "text": String(r["text"]), "hash": String(r["hash"])}
	return true


## Re-reads the held note and its hash (the guard for the later write) so a save is checked against the file as it is
## now. If the note can no longer be read it resets the picker to none. It says so in the transcript either way.
func _reload_note() -> void:
	if _note.is_empty():
		return
	var rel := String(_note["rel"])
	if _read_note(rel):
		_add_msg("", "Reloaded %s. Saving now guards against edits made after this moment." % rel, "text_ghost")
	else:
		(controls["note"] as OptionButton).select(0)
	_refresh()


## True when either knowledge box (Vault notes, world data) is ticked.
func _knowledge_ticked() -> bool:
	return bool(DccSettings.llm_value("ctx_rag_vault")) or bool(DccSettings.llm_value("ctx_rag_world"))


## The sentence the "This will send" line adds for the knowledge base ("" when no box is ticked),
## quoting the caps from Rust (`knowledge_limits`) so the line equals what the code enforces.
func _knowledge_sent_text() -> String:
	if not _knowledge_ticked() or not run.available():
		return ""
	var p: Dictionary = LlmKnowledge.plan(run.stream, _capability())
	if not bool(p.get("ok", false)):
		return ""
	if not LlmKnowledge.any(p):
		var why := String(p.get("note", ""))
		return " Knowledge search is not used for this request." + ("" if why == "" else " " + why)
	var lim: Dictionary = run.stream.knowledge_limits()
	var what := PackedStringArray()
	if bool(p.get("vault", false)):
		what.append("Vault notes")
	if bool(p.get("world", false)):
		what.append("world data")
	var parts := PackedStringArray()
	if bool(p.get("pre", false)):
		parts.append("the best %d excerpts (up to %d characters) go first" % [int(lim["pack_hits"]), int(lim["pack_chars"])])
	if bool(p.get("tools", false)) and _task == "commands":
		parts.append("the model may look up to %d times (each result at most %d bytes)" % [int(lim["calls_per_request"]), int(lim["result_bytes"])])
	## Kept short: on a phone every extra line pushes Send off the sheet (measured 2026-10-26). The consent card
	## carries the full statement.
	return " Search in %s: %s. Never private notes; world data has no private marker." % [
		" and ".join(what), "; ".join(parts) if not parts.is_empty() else "off for this kind of request"]


## True once the last reply drew a sources card (so the empty-proposal note is not shown for a plain answer).
var _sources_seen := false
## The sources cards drawn, for probes: each `{info, box}`.
var source_cards: Array = []


## Draws the sources a reply drew on and the citations in it (RK-6, K8): a WORLD DATA / VAULT NOTE chip per
## source sent, then each citation, and a citation to something the app never retrieved as UNVERIFIED (never a
## link). Widgets only: nothing here acts, and nothing is written.
func _on_sources(info: Dictionary) -> void:
	_sources_seen = true
	var box := PanelContainer.new()
	box.add_theme_stylebox_override("panel", DccWidgets.box("border", "sunken", 8, 6))
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 3)
	box.add_child(col)
	var srcs: Array = info.get("sources", [])
	var cits: Array = info.get("citations", [])
	col.add_child(DccTheme.label("SOURCES SENT TO THE MODEL (%d)" % srcs.size(), "text_dim", DccTheme.FS_MICRO))
	if srcs.is_empty():
		_card_text(col, "No source matched this request, so none was sent. If the answer states facts, they did not come from your notes or world.", "text_ghost")
	for s in srcs:
		var sd: Dictionary = s
		## The chip keeps its own width and the text takes the rest of the row (an HFlow gave the wrapped
		## text only its minimum width, a column of three-word lines, seen in the desktop shot of 2026-10-26).
		var row := HBoxContainer.new()
		row.add_theme_constant_override("separation", 8)
		var chip := DccTheme.label(String(sd.get("label", "SOURCE")), "accent" if String(sd.get("source", "")) == "world" else "warn", DccTheme.FS_MICRO)
		chip.custom_minimum_size.x = 76
		chip.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
		chip.tooltip_text = "Id: %s" % String(sd.get("id", ""))
		row.add_child(chip)
		var t := DccTheme.label("%s  ·  %s" % [String(sd.get("title", "")), String(sd.get("locator", ""))], "text_secondary", DccTheme.FS_SMALL)
		t.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		t.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		t.custom_minimum_size.x = WRAP_MIN_W - 76
		t.tooltip_text = "Id: %s" % String(sd.get("id", ""))
		row.add_child(t)
		col.add_child(row)
	if not cits.is_empty():
		col.add_child(DccTheme.label("CITATIONS IN THE ANSWER", "text_dim", DccTheme.FS_MICRO))
	var vault_cited := false
	for c in cits:
		var cd: Dictionary = c
		if bool(cd.get("verified", false)):
			var ctext := "[%s]  %s" % [String(cd.get("label", "")), String(cd.get("title", cd.get("id", "")))]
			## F15 (owner 2026-11-21): a Vault citation is shown in Obsidian's own link form, `[[Folder/Note#Heading]]`
			## ("drive V" was the model's `V:` prefix read as a path). The reply's own `[V:...]` text is rewritten
			## to match (display only; `_reply` keeps the id Rust verified).
			if String(cd.get("id", "")).begins_with("V:"):
				vault_cited = true
				ctext = vault_link_form(String(cd["id"]))
				if _reply_label != null and is_instance_valid(_reply_label):
					_reply_label.text = _reply_label.text.replace("[%s]" % String(cd["id"]), ctext)
			var target := _citation_target(String(cd.get("id", "")))
			if target.is_empty():
				_card_text(col, ctext, "text")
			else:
				## PC-6 (§3.5, finding A3): a verified world citation selects what it names, through the
				## one selection path, so the map, the Context panel and these chips follow. Only VERIFIED
				## ids (retrieved by the app this request) become links; the rest stay text, as before.
				var link := DccWidgets.text_button(col, ctext, func(): _follow_citation(target))
				link.add_theme_color_override("font_color", DccTheme.c("accent"))
				link.alignment = HORIZONTAL_ALIGNMENT_LEFT
				link.tooltip_text = ("Open the note %s, at its heading." if String(target["kind"]) == "note" else "Select %s on the map.") % String(cd.get("title", cd.get("id", "")))
				link.set_meta("cite_target", target)
				link.custom_minimum_size.y = maxi(int(link.custom_minimum_size.y), _field_h())
		elif bool(cd.get("mentioned", false)):
			## Not retrieved itself, but a source that WAS sent names it and the app knows it exists.
			_card_text(col, "NAMED, NOT READ  %s  (a source that was sent names it; its own text was not sent, so this is not verified)" % String(cd.get("id", "")), "text_secondary")
		else:
			_card_text(col, "UNVERIFIED CITATION  %s  (the app never retrieved this id; do not rely on it)" % String(cd.get("id", "")), "warn")
	if vault_cited:
		_card_text(col, "Vault links are written in Obsidian's form, [[Folder/Note#Heading]]: press one to open that note in the Vault (never a drive or a file path).", "text_ghost")
	_msgs.add_child(box)
	source_cards.append({"info": info, "box": box})
	_scroll_to_end()


## F15. Obsidian's link form for a Vault citation id (`V:<path>` or `V:<path>#<H1 > H2>`): the path without `.md`,
## then `#` and the last heading, wrapped in `[[ ]]`.
static func vault_link_form(id: String) -> String:
	var rest := id.substr(2) if id.begins_with("V:") else id
	var hash_at := rest.find("#")
	var rel := rest if hash_at < 0 else rest.substr(0, hash_at)
	if rel.to_lower().ends_with(".md"):
		rel = rel.substr(0, rel.length() - 3)
	if hash_at < 0:
		return "[[%s]]" % rel
	return "[[%s#%s]]" % [rel, rest.substr(hash_at + 1).split(" > ")[-1].strip_edges()]


## PC-6. The selection a world citation id names (`cartalith_knowledge::model`: `W:<kind>:<key>`), or `{}`.
## A settlement's key is its `tid` (`knowledge_bridge.rs`), so it is looked up in the live list for the
## index `select()` takes; a faction's key is its id and a landmark's its index. Any other kind (a trade
## flow, a river, a province, a culture, a Vault note) is not a selection this build can show, so `{}`.
func _citation_target(id: String) -> Dictionary:
	## PC-6 (A3: "a note citation opens the note ... at the heading"): `V:<path>` or `V:<path>#<H1 > H2>`
	## (`cartalith_knowledge::model`). Only a VERIFIED id reaches here (the caller checks), so the note is one the app
	## retrieved this request, never a path the model made up.
	if id.begins_with("V:") and id.length() > 2:
		var rest := id.substr(2)
		var hash_at := rest.find("#")
		var rel := rest if hash_at < 0 else rest.substr(0, hash_at)
		var heading := "" if hash_at < 0 else rest.substr(hash_at + 1).split(" > ")[-1].strip_edges()
		return {"kind": "note", "rel": rel, "heading": heading}
	var parts := id.split(":")
	if parts.size() != 3 or parts[0] != "W" or not parts[2].is_valid_int():
		return {}
	var key := int(parts[2])
	match parts[1]:
		"settlement":
			var all: Array = bridge.settlements()
			for i in all.size():
				if int((all[i] as Dictionary).get("tid", -1)) == key:
					return {"kind": "settlement", "id": i}
		"faction":
			return {"kind": "faction", "id": key}
		"landmark":
			if key >= 0 and key < (bridge.landmarks() as Array).size():
				return {"kind": "landmark", "id": key}
	return {}


## PC-6. A citation link. A world citation selects what it names; a note citation shows the note, at its heading.
func _follow_citation(target: Dictionary) -> void:
	if String(target["kind"]) == "note":
		_open_cited_note(String(target["rel"]), String(target.get("heading", "")))
	else:
		app.select(String(target["kind"]), int(target["id"]))


## PC-6. Shows the cited note. When it is the selection's own linked note, the Note tab (it IS the Note tab's subject);
## otherwise the vault window's one editor (`VaultWindow.open_note`), the same door Find notes uses. The heading is
## jumped to one frame later, when the editor exists. Never writes the note.
func _open_cited_note(rel: String, heading: String) -> void:
	var sn := _subject_note(true)
	if String(sn["state"]) == "note" and String(sn["rel"]) == rel and app.open_context_tab("note"):
		return
	app.vault_window.open_note(rel)
	if heading != "":
		(func() -> void:
			if app.vault_window.has_method("_jump_to_heading"):
				app.vault_window._jump_to_heading(heading)).call_deferred()


## Send: the gate, then the stream. A `consent_needed` gate turns the button into the consent card.
func _on_send() -> void:
	_end_reading()
	var g := _gate()
	var code := String(g.get("code", ""))
	if code == "feature_off" or code == "consent_needed":
		var ep: Dictionary = bridge.llm_endpoint_info(String(DccSettings.llm_value("preset_id")), String(DccSettings.llm_value("base_url")))
		var preset := {}
		for p in bridge.llm_presets():
			if String(p["id"]) == String(DccSettings.llm_value("preset_id")):
				preset = p
		var enabling := code == "feature_off"
		## After Allow, the request the user started goes on (once: the origin is now recorded, so the
		## gate cannot ask again). Not now, Esc and the close box record nothing and send nothing.
		var go := func() -> void:
			if enabling:
				DccSettings.set_llm_value("enabled", true)
			_refresh()
			## Turning the switch on is all that press does; the user presses Send again to send.
			if not enabling and _gate_code_now() == "" and _input.text.strip_edges() != "" and not run.busy():
				_on_send()
		if bool(ep.get("ok", false)) and not DccSettings.llm_consented_origins().has(String(ep.get("origin", ""))):
			last_consent = LlmConsent.present(PopoutHost.dialog_host(app, self), ep, preset, go, func(): _refresh())
		elif enabling:
			go.call()
		return
	var request := _input.text.strip_edges()
	## Ruling DP: a Note task whose picked note is private (or cannot be checked) sends nothing at all, rather
	## than a request with the note quietly left out (`_args()` also leaves it out, as the last gate).
	if _task == "note" and bool(DccSettings.llm_value("ctx_notes")) and not _note.is_empty():
		var blocked := _note_block(String(_note["rel"]))
		if blocked != "":
			_add_msg("", "Nothing was sent. " + blocked, "block")
			_refresh()
			return
	if _task == "prose" and not _place.is_empty():
		## Fresh at every Send: the model is given the world as it is NOW, not as the cache last saw it.
		_place = _current_place()
		if _place.is_empty() or not _ensure_facts(true):
			_add_msg("", "The place's data could not be read, so no entry was requested. %s" % String(_facts.get("bundle", {}).get("reason", "")), "block")
			_refresh()
			return
	var args: Dictionary = _edit_args(request) if _task == "edit" else (_params_args(request) if _task == "commands" else _args(request))
	var you := _add_msg("You", request, "text")
	## PC-6 (§3.5): "Each sent message records the chips it went with."
	var with_text := _shown_sent_with(args)
	if with_text != "":
		controls["last_sent_with"] = _note_label(you.get_parent(), with_text, "text_dim")
	else:
		controls.erase("last_sent_with")
	_reply = ""
	_reply_label = _add_msg("Assistant", "", "text_secondary", true)
	_sources_seen = false
	## RK-6: the pre-retrieval search, run HERE (the shell holds the engine) only when Rust's plan for
	## this endpoint and these settings asks for it. For a place the place's name is added to the
	## words, so the place's own document is found (the place-facts context draws on the same base).
	var kplan: Dictionary = LlmKnowledge.plan(run.stream, _capability()) if run.available() and _task != "edit" else {}
	var kquery := request
	if _task == "prose" and not _place.is_empty():
		kquery = "%s %s" % [String(_place["name"]), request]
	var kraw := LlmKnowledge.search_pack(bridge, kplan, kquery) if run.available() else ""
	if kraw != "":
		args["knowledge_pack"] = kraw
	if _task == "commands":
		## LLM-6d: the live view facts (JSON text) and the groups the user ticked, if any.
		args["view"] = _VIEW.facts_json(app, bridge)
		args["actions"] = _ACTIONS.facts_json(app, bridge)
		## AC-4: the Commands button's action pack (Rust's `PACKS` key). Describe place, Story and Note send
		## no catalogue tools and Edit has its own single tool, so they preload none.
		args["action_pack"] = "commands"
		if not _chosen_groups.is_empty():
			args["groups"] = PackedStringArray(_chosen_groups)
	var r := run.begin(DccSettings.llm_gate_dict(), _capability(), DccSettings.llm_consented_origins(), args)
	if not bool(r.get("ok", false)):
		_reply_label.get_parent().get_parent().queue_free()
		_reply_label = null
		_add_msg("", String(r.get("reason", "The request could not be started.")), "block")
	else:
		## K8: say what the app sent ahead of the model, in plain words.
		if r.has("pack_hits"):
			if String(r.get("pack_note", "")) != "":
				_add_msg("", "Searching your sources first: %s" % String(r["pack_note"]), "text_ghost")
			else:
				_add_msg("", "Searched your sources first and sent %d excerpt%s (about %d tokens). Sources are listed under the answer." % [int(r["pack_hits"]), "" if int(r["pack_hits"]) == 1 else "s", int(r["pack_tokens"])], "text_ghost")
		## AC-4: say what the app put in front of the model, in plain words (the K8 habit).
		if r.has("action_pack_ids"):
			var n := (r["action_pack_ids"] as PackedStringArray).size()
			if bool(r.get("action_pack_dropped", false)):
				_add_msg("", "The preloaded action list was left out because it would not fit the model's window. The assistant can still browse and search.", "text_ghost")
			elif int(r.get("action_pack_searched", 0)) > 0:
				_add_msg("", "Looked up %d matching action%s first (about %d tokens)." % [n, "" if n == 1 else "s", int(r["action_pack_tokens"])], "text_ghost")
		if String(r.get("knowledge_note", "")) != "":
			_add_msg("", String(r["knowledge_note"]), "warn")
		_input.text = ""
		_canned_text = ""
		_maybe_ask_save_card()
		_groups_were_chosen = not _chosen_groups.is_empty()
		_chosen_groups.clear()
		_sent_facts = _facts.duplicate(true) if args.has("place_bundle") else {}
		_grounded_reply = ""
	_refresh()


## Stop pressed: asks the run to cancel and disables the button with a "Stopping" tooltip until the cancel lands, so a
## second press cannot cancel twice.
func _on_stop() -> void:
	run.cancel()
	_stop.disabled = true
	_stop.tooltip_text = "Stopping…"


## Appends a streamed token to the reply, shows it and scrolls to the end. Runs on the main thread from the run's signal;
## it only displays, and the counter is Rust's.
func _on_token(t: String) -> void:
	_reply += t
	if _reply_label != null:
		_reply_label.text = _reply
		_scroll_to_end()
	_refresh()


## The counter is Rust's and has already recorded this reply; only the line needs redrawing.
func _on_usage(_info: Dictionary) -> void:
	_refresh()


## Resets the running token counts in the Rust stream, then refreshes the line. Does nothing when no run object is
## available.
func _on_reset_counter() -> void:
	if run.available():
		run.stream.reset_token_counts()
	_refresh()


## The one automatic retry has started. `failed` is NOT emitted for the first attempt, so say it here.
func _on_retrying(reason: String) -> void:
	_add_msg("", "%s. Trying once more; this is the only automatic retry." % reason.rstrip("."), "warn")
	_refresh()


## A reply ended normally: says so when it was cut at the length limit, then adds the entity mentions and the grounding
## check, and refreshes. Never edits the reply.
func _on_finished(info: Dictionary) -> void:
	if info.get("finish_reason", "") == "length":
		_add_msg("", "The reply was cut at the length limit.", "warn")
	_add_mentions()
	_show_grounding()
	_refresh()


## A request failed: shows the message with a network hint (a transport failure on Android also gets the hint button), as
## a blocking-class message. It never retries; the one automatic retry is the run's.
func _on_failed(message: String) -> void:
	var transport: bool = run.last_failure_connect
	_add_msg("", LlmNetHint.with_hint(message, transport), "block")
	if transport and LlmNetHint.is_android():
		LlmNetHint.make_button(_msgs, DccTheme.PHONE_TAP_MIN if _phone else 0.0)
	_refresh()


## The cancel landed: says "Stopped." and re-enables the Stop button for the next run.
func _on_cancelled() -> void:
	_add_msg("", "Stopped.", "text_ghost")
	_stop.disabled = false
	_refresh()


## PC-6: puts the selection chip back on (`DccApp.ask_about`). Session state only.
func include_selection() -> void:
	_left_out["selection"] = false
	if _built:
		_refresh()


## The file slot the saved conversation lives in: registered in `cartalith_io::DOCUMENT_SLOTS` (2026-11-16), caller-owned,
## and documented in `SAVEFILE_COMPAT.md` under `assistant/conversation.json`.
const CONVERSATION_SLOT := "assistant/conversation.json"
const CONVERSATION_VERSION := 1
## The transcript's minimum height (px) while the first-use card is shown: the card's sentence and both buttons.
## Labelled judgement: measured as the card's height at the dock's 304 px width (about 150).
const CARD_SCROLL_MIN := 160.0
## The most turns one saved conversation keeps. Labelled judgement: a long session is trimmed to its newest 200.
const CONVERSATION_MAX := 200

## **The conversation as a world-file document** (PC-6, PQ5, Ruling DY), or `""` when nothing is to be written: the
## preference "Save the assistant conversation with the world" is OFF (nothing is saved while it is), or there is no
## turn. Only the person's and the assistant's own turns, as text: never the key, a request's context, a card, a
## source, or a system line (a private note's name can appear in those). Pure read.
func conversation_document() -> String:
	if not bool(DccSettings.llm_value("conv_save")):
		return ""
	var turns: Array = []
	for e in _conv:
		var ed: Dictionary = e
		if not is_instance_valid(ed["label"]):
			continue
		var t := String((ed["label"] as Label).text)
		if t.strip_edges() == "":
			continue
		turns.append({"who": ed["who"], "text": t, "model": bool(ed["model"])})
	if turns.is_empty():
		return ""
	if turns.size() > CONVERSATION_MAX:
		turns = turns.slice(turns.size() - CONVERSATION_MAX)
	return JSON.stringify({"version": CONVERSATION_VERSION, "messages": turns}, "", true)


## Replaces the transcript with the saved one (`text` is the slot's content). Returns `""` or one sentence for the
## open's notes when it could not be used (not JSON, a newer version, nothing readable); a bad entry is dropped, never
## repaired into a plausible turn. Does nothing while a reply runs. Opening a world WITHOUT the slot leaves the
## session's conversation alone (one conversation per session, PQ5).
func restore_conversation_document(text: String) -> String:
	if text.strip_edges() == "" or not bridge.llm_api:
		return ""
	var parsed = JSON.parse_string(text)
	if typeof(parsed) != TYPE_DICTIONARY:
		return "the saved assistant conversation is not valid JSON"
	if int((parsed as Dictionary).get("version", 0)) != CONVERSATION_VERSION:
		return "the saved assistant conversation is from a newer version"
	var good: Array = []
	for m in (parsed as Dictionary).get("messages", []):
		if typeof(m) == TYPE_DICTIONARY and ["You", "Assistant"].has(String((m as Dictionary).get("who", ""))) \
				and typeof((m as Dictionary).get("text", null)) == TYPE_STRING and String(m["text"]).strip_edges() != "":
			good.append(m)
	if good.is_empty():
		return "the saved assistant conversation held no readable turn"
	if run != null and run.busy():
		return "a reply was running, so the saved assistant conversation was not restored"
	_ensure_built()
	_rebuild()
	_built = true
	for m in good.slice(maxi(0, good.size() - CONVERSATION_MAX)):
		var md: Dictionary = m
		_add_msg(String(md["who"]), String(md["text"]), "text" if String(md["who"]) == "You" else "text_secondary",
			bool(md.get("model", false)))
	_add_msg("", "Restored the conversation saved with this world.", "text_ghost")
	return ""


## The first-use card (PQ5): the first Send while the preference is unanswered puts this in the transcript, once. It
## does not hold the Send. Its two buttons set the preference and say so; neither sends anything.
func _maybe_ask_save_card() -> void:
	if _conv_card_shown or bool(DccSettings.llm_value("conv_save")) or bool(DccSettings.llm_value("conv_save_asked")):
		return
	_conv_card_shown = true
	var box := PanelContainer.new()
	box.name = "ConvSaveCard"
	box.add_theme_stylebox_override("panel", DccWidgets.box("border", "sunken", 8, 6))
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 6)
	box.add_child(col)
	var l := DccTheme.label("Save this conversation with the world? It is stored inside the world file and travels with it when you share it.", "text", DccTheme.FS_SMALL)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.custom_minimum_size.x = WRAP_MIN_W
	col.add_child(l)
	var row := HFlowContainer.new()
	row.add_theme_constant_override("h_separation", 6)
	row.add_theme_constant_override("v_separation", 6)
	col.add_child(row)
	var yes := _button(row, "Save with the world", func() -> void:
		_answer_save_card(box, true), true)
	yes.name = "ConvSaveYes"
	var no := _button(row, "Not now", func() -> void:
		_answer_save_card(box, false))
	no.name = "ConvSaveNo"
	_msgs.add_child(box)
	controls["conv_save_card"] = box
	## The docked transcript's floor is 80 px, which showed the buttons and scrolled the question out of sight
	## (seen in `_pcl_conv_probe`'s frame, 2026-11-16): the floor rises while the card waits and returns on the answer.
	if _phone or is_docked():  ## the window form's transcript expands; a raised floor overflows it (`_sync_scroll_floor`)
		_scroll.custom_minimum_size.y = maxf(_scroll.custom_minimum_size.y, CARD_SCROLL_MIN)
	_scroll_to_end()


## The card's answer: sets the preference and marks it answered, so the card is never shown again.
func _answer_save_card(box: Control, on: bool) -> void:
	DccSettings.set_llm_value("conv_save", on)
	DccSettings.set_llm_value("conv_save_asked", true)
	if is_instance_valid(box):
		box.queue_free()
	controls.erase("conv_save_card")
	_sync_scroll_floor()
	_add_msg("", "This conversation will be saved with the world." if on else "Not saved with the world. Preferences, Assistant, has the switch if you change your mind.", "text_ghost")
	_refresh()


## Most names and years a reply's MENTIONED row links. Labelled judgement: a row, not a list; the rest stay text.
const MENTION_NAMES_MAX := 8
const MENTION_YEARS_MAX := 6

## **Names and years in an answer as links** (PC-6, A3: "a name selects that thing; a year moves the timeline"). The reply
## is plain text in a Label, so the links are a row under it, never inline markup the model could forge: only a settlement
## or faction name THIS world holds (whole word, case-sensitive, at least 3 characters) and a year written as `year N`,
## `N AD/CE` or `N BC/BCE` become a button. A name the model invented has no button; a settlement is found by its place in
## the live list, the index `select()` takes. Never sends or writes anything; the buttons call `select()` and the one
## year writer. Desktop and tablet (the phone's sheet has no row to spare).
func _mentions_in(text: String) -> Array:
	var out: Array = []
	if bridge.generating or not bridge.has_world:
		return out
	var seen := {}
	var all: Array = bridge.settlements()
	for i in all.size():
		var nm := String((all[i] as Dictionary).get("name", ""))
		if nm.length() < 3 or seen.has("s:" + nm) or not _has_word(text, nm):
			continue
		seen["s:" + nm] = true
		out.append({"kind": "settlement", "id": i, "text": nm})
		if out.size() >= MENTION_NAMES_MAX:
			break
	if out.size() < MENTION_NAMES_MAX:
		for f in bridge.get_factions():
			var fd: Dictionary = f
			var fn := String(fd.get("name", ""))
			if fn.length() < 3 or seen.has("f:" + fn) or not _has_word(text, fn):
				continue
			seen["f:" + fn] = true
			out.append({"kind": "faction", "id": int(fd.get("id", 0)), "text": fn})
			if out.size() >= MENTION_NAMES_MAX:
				break
	var years := {}
	var re1 := RegEx.create_from_string("(?i)\\byear\\s+(-?\\d{1,4})\\b")
	var re2 := RegEx.create_from_string("(?i)\\b(\\d{1,4})\\s*(AD|CE|BCE|BC)\\b")
	for m in re1.search_all(text):
		years[int(m.get_string(1))] = m.get_string(0)
	for m in re2.search_all(text):
		var y := int(m.get_string(1))
		if m.get_string(2).to_upper().begins_with("B"):
			y = -y
		years[y] = m.get_string(0)
	var n := 0
	for y in years:
		if n >= MENTION_YEARS_MAX:
			break
		n += 1
		out.append({"year": int(y), "text": String(years[y])})
	return out


## Whole-word, case-sensitive containment: `word` bounded by non-letters, non-digits, non-underscore on both sides.
func _has_word(text: String, word: String) -> bool:
	var wc := RegEx.create_from_string("[\\p{L}\\p{N}_]")
	var from := 0
	while true:
		var at := text.find(word, from)
		if at < 0:
			return false
		var before_ok := at == 0 or wc.search(text.substr(at - 1, 1)) == null
		var end := at + word.length()
		var after_ok := end >= text.length() or wc.search(text.substr(end, 1)) == null
		if before_ok and after_ok:
			return true
		from = at + 1
	return false


## Adds the MENTIONED row under the finished reply (see `_mentions_in`). A reply that mentions nothing gets no row.
func _add_mentions() -> void:
	if _phone or _reply_label == null or not is_instance_valid(_reply_label) or _reply.strip_edges() == "":
		return
	var found := _mentions_in(_reply)
	if found.is_empty():
		return
	var row := HFlowContainer.new()
	row.name = "Mentions"
	row.add_theme_constant_override("h_separation", 6)
	row.add_theme_constant_override("v_separation", 4)
	row.add_child(DccTheme.label("MENTIONED", "text_dim", DccTheme.FS_MICRO))
	for m in found:
		var md: Dictionary = m
		var b: Button
		if md.has("year"):
			var yy := int(md["year"])
			b = DccWidgets.text_button(row, String(md["text"]), func(): app.tl_set_year(yy, true))
			b.tooltip_text = "Move the timeline to year %d." % yy
			b.set_meta("mention_year", yy)
		else:
			var kind := String(md["kind"])
			var id := int(md["id"])
			b = DccWidgets.text_button(row, String(md["text"]), func(): app.select(kind, id))
			b.tooltip_text = "Select %s." % String(md["text"])
			b.set_meta("mention_target", {"kind": kind, "id": id})
		b.add_theme_color_override("font_color", DccTheme.c("accent"))
		b.custom_minimum_size.y = maxi(int(b.custom_minimum_size.y), _field_h())
	_reply_label.get_parent().add_child(row)
	_scroll_to_end()


## Appends a message card; returns its body label. An assistant card carries the amber
## "model-generated" chip.
func _add_msg(who: String, text: String, token: String, model_marked: bool = false) -> Label:
	var box := PanelContainer.new()
	box.add_theme_stylebox_override("panel", DccWidgets.box("border", "sunken", 8, 6))
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 2)
	box.add_child(col)
	if who != "":
		var head := HBoxContainer.new()
		head.add_theme_constant_override("separation", 6)
		var who_l := DccTheme.label(who, "text_dim", DccTheme.FS_MICRO)
		## PC-6: docked, a long heading ("Facts for X (shown to you; ...)", 290 px) wraps instead of
		## widening the 304 px panel; the phone's sheet keeps its one-line heading.
		if not _phone:
			who_l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			who_l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			who_l.custom_minimum_size.x = WRAP_MIN_W - 60
		head.add_child(who_l)
		if model_marked:
			var chip := DccTheme.label("MODEL-GENERATED", "warn", DccTheme.FS_MICRO)
			chip.tooltip_text = "Written by a language model. Check it before you rely on it."
			head.add_child(chip)
		col.add_child(head)
	var l := DccTheme.label(text, token, DccTheme.FS_SMALL)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.custom_minimum_size.x = WRAP_MIN_W
	col.add_child(l)
	_msgs.add_child(box)
	## PC-6 (PQ5): the person's and the assistant's own turns are the conversation that can be saved with the world;
	## system lines (who == "") are not, so a note's path in a "never sent" line cannot reach the file.
	if who == "You" or who == "Assistant":
		_conv.append({"who": who, "label": l, "model": model_marked, "token": token})
	_scroll_to_end()
	return l


## Scrolls the transcript to its end after one frame, when the scroll bar has its new maximum. The wait matters:
## scrolling at once uses the old maximum and stops one message short. It checks the scroller is still alive after the
## wait.
func _scroll_to_end() -> void:
	if _scroll == null:
		return
	await get_tree().process_frame
	if is_instance_valid(_scroll):
		_scroll.scroll_vertical = int(_scroll.get_v_scroll_bar().max_value)


# ---------------------------------------------------------------------------
# Setting proposals (LLM-6b)
# ---------------------------------------------------------------------------

## A setting request moved on: say so in plain words (the model's own text, if any, is already
## in its bubble). A retry names why the first proposal could not be used.
func _on_params_step(info: Dictionary) -> void:
	if String(info.get("type", "")) == "params_retry":
		var v: Dictionary = info.get("verdict", {})
		var why := _verdict_reasons(v) if info.has("verdict") else (_edit_reasons(info.get("edit_verdict", {})) if info.has("edit_verdict") else _view_reasons(info.get("view_verdict", {})))
		_add_msg("", "The suggestion could not be used (%s). Asking the assistant to try again." % why, "warn")
	else:
		var gs: PackedStringArray = info.get("groups", PackedStringArray())
		var qs: PackedStringArray = info.get("queries", PackedStringArray())
		if not qs.is_empty():
			## Read-only lookups (LLM-8): name them, so the user can see what the model read. The
			## answers themselves go to the model, not to this list.
			_add_msg("", "The model looked up: %s. Nothing was changed." % ", ".join(qs), "text_ghost")
		elif gs.is_empty():
			_add_msg("", "The assistant asked for settings that do not exist; asking again.", "text_ghost")
		else:
			_add_msg("", "The model is reading the %s settings…" % ", ".join(gs), "text_ghost")
	_refresh()


## The model answered in words without proposing (an impossible request, a question).
func _on_answered(_text: String) -> void:
	_drop_empty_reply()
	if _sources_seen:
		## A knowledge answer: the text above is the answer and the sources card follows it.
		_refresh()
		return
	var hint := "" if (_groups_were_chosen or _task == "edit") else " If it could not find the right settings, press Choose groups, tick up to %d and send again." % MAX_CHOSEN_GROUPS
	_add_msg("", "Nothing was proposed.%s" % hint, "text_ghost")
	_refresh()


## The refused changes or the structural failure, in one line.
func _verdict_reasons(v: Dictionary) -> String:
	if v.has("structural"):
		return "%s: %s" % [String(v.get("structural_rule", "")), String(v["structural"])]
	var parts: PackedStringArray = PackedStringArray()
	for r in v.get("rejected", []):
		var rd: Dictionary = r
		parts.append("%s %s: %s" % [String(rd.get("rule", "")), String(rd.get("key", "(no key)")), String(rd.get("why", ""))])
	return "; ".join(parts) if not parts.is_empty() else "nothing could be applied"


## A value with its unit for the card ("4000 m", "1.00 x", "on").
func _fmt_value(v, unit: String) -> String:
	var t := ""
	match typeof(v):
		TYPE_BOOL:
			t = "on" if bool(v) else "off"
		TYPE_INT:
			t = str(int(v))
		TYPE_FLOAT:
			## Two decimals below 100 (the scope's "1.00 x -> 0.70 x"), whole numbers above
			## (metres, years); the card shows the value, the model's number is never rounded
			## in what is applied (`_apply_card` writes `new` as received).
			var f := float(v)
			t = "%.2f" % f if absf(f) < 100.0 else "%d" % int(round(f))
		_:
			t = str(v)
	return t if unit == "" or typeof(v) == TYPE_BOOL else "%s %s" % [t, unit]


## Removes the assistant bubble of a setting request when the model streamed no words into
## it (a pure tool call), so the card is not preceded by an empty model-generated box.
func _drop_empty_reply() -> void:
	if _reply_label != null and _reply.strip_edges() == "" and is_instance_valid(_reply_label):
		_reply_label.get_parent().get_parent().queue_free()
		_reply_label = null


## Draws the proposal card (scope s.5b.3's text layout, in the DCC vocabulary). Builds
## widgets only: nothing is written here.
func _on_proposal(info: Dictionary) -> void:
	_drop_empty_reply()
	var box := PanelContainer.new()
	box.add_theme_stylebox_override("panel", DccWidgets.box("warn", "sunken", 8, 6))
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 4)
	box.add_child(col)
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 6)
	var chip := DccTheme.label("MODEL PROPOSAL", "warn", DccTheme.FS_MICRO)
	chip.tooltip_text = "Proposed by a language model. Nothing has changed; review it and press Apply or Dismiss."
	head.add_child(chip)
	col.add_child(head)
	if info.has("summary"):
		_card_text(col, "\u201c%s\u201d" % String(info["summary"]), "text_secondary")
	var valid: Array = info.get("valid", [])
	for c in valid:
		var cd: Dictionary = c
		var unit := String(cd.get("unit", ""))
		var line := "%s  (%s)   %s  ->  %s" % [String(cd["label"]), String(cd["key"]),
			_fmt_value(cd["old"], unit) if cd.has("old") else "not readable", _fmt_value(cd["new"], unit)]
		if cd.has("pct"):
			line += "   %+d%%" % int(round(float(cd["pct"])))
		if cd.has("default") and cd.has("old") and str(cd["default"]) != str(cd["old"]):
			line += "   (default %s)" % _fmt_value(cd["default"], unit)
		var row_l := _card_text(col, line, "text")
		if bool(cd.get("advanced", false)):
			row_l.text += "   ADVANCED: ruled behaviour"
		if cd.has("reason"):
			_card_text(col, "    \u201c%s\u201d  (model's words)" % String(cd["reason"]), "text_dim")
		if cd.has("inert"):
			_card_text(col, "    " + String(cd["inert"]), "warn")
	var rejected: Array = info.get("rejected", [])
	if info.has("structural") or not rejected.is_empty():
		_card_text(col, "Not applied:", "text_dim")
		if info.has("structural"):
			_card_text(col, "    %s: %s" % [String(info.get("structural_rule", "")), String(info["structural"])], "text_ghost")
		for r in rejected:
			var rd: Dictionary = r
			_card_text(col, "    %s  %s: %s" % [String(rd.get("key", "(no key)")), String(rd["rule"]), String(rd["why"])], "text_ghost")
	var noop: PackedStringArray = info.get("noop", PackedStringArray())
	if not noop.is_empty():
		_card_text(col, "No change (already at that value): %s" % ", ".join(noop), "text_ghost")
	var apply_b: Button = null
	var reason_l: Label = null
	if valid.is_empty():
		_card_text(col, "Nothing could be applied.", "warn")
	else:
		for line in info.get("cost", PackedStringArray()):
			_card_text(col, String(line), "text_secondary")
		_card_text(col, _apply_effect_text(info), "text_secondary")
	## The reason sits on its OWN line above the buttons: beside them its wrap minimum plus the
	## two buttons was wider than a 393 px phone sheet, and a horizontally-disabled scroller
	## folds that width into every ancestor (measured: Send pushed off screen on the phone).
	reason_l = _note_label(col, "", "warn")
	reason_l.visible = false
	var row := card_row(col)
	var card := {"info": info, "box": box, "apply": null, "dismiss": null, "reason": reason_l, "state": "new", "kind": "params", "group_id": 0,
		"col": col, "undo_regen": null, "rebuilt": false}
	var dismiss_b := _button(row, "Dismiss", func(): _dismiss_card(card))
	card["dismiss"] = dismiss_b
	if not valid.is_empty():
		apply_b = _button(row, _apply_button_text(info), func(): _apply_card(card), true)
		card["apply"] = apply_b
	_msgs.add_child(box)
	cards.append(card)
	_watch_undo()
	if info.has("view"):
		## A reply that carried both tools: the second card is the view half.
		_draw_view_card(info["view"])
	_refresh_cards()
	_scroll_to_end()


## One wrapped line of card text.
## PC-6. A card's button row (Dismiss, Apply), right-aligned, added to `col`. Docked it is a flow, so a
## two-button row wraps instead of widening the 304 px Context panel (measured: Dismiss and "Apply 1 view
## change" side by side were 261 px against 245 px inside the docked transcript, and the dock grew to
## 362 px); in the phone's sheet it stays the row it was. Called by every card builder here and by
## `llm_edit.gd::draw_card`.
func card_row(col: Control) -> Container:
	var row: Container
	if _phone:
		var hb := HBoxContainer.new()
		hb.add_theme_constant_override("separation", 8)
		hb.alignment = BoxContainer.ALIGNMENT_END
		row = hb
	else:
		var fl := HFlowContainer.new()
		fl.add_theme_constant_override("h_separation", 8)
		fl.add_theme_constant_override("v_separation", 6)
		fl.alignment = FlowContainer.ALIGNMENT_END
		row = fl
	col.add_child(row)
	return row


## Adds a wrapping label of card text to `parent`, with a stated minimum width for the same reason as `_note_label`.
func _card_text(parent: Control, text: String, token: String) -> Label:
	var l := DccTheme.label(text, token, DccTheme.FS_SMALL)
	l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	l.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	l.custom_minimum_size.x = WRAP_MIN_W
	parent.add_child(l)
	return l


## V13 for every open card: Apply is disabled with the reason beside it while a world
## generates or is finalized (`LlmStream.apply_availability`, the Rust wording).
func _refresh_cards() -> void:
	## A card whose widgets were freed (a rebuild that missed the array) is dropped, never read:
	## belt and braces over `_rebuild`'s clear, so a stale entry cannot raise again.
	## A card is kept only while its box AND its Apply button (when it has one) are alive. The button is read
	## untyped and tested, because `var b: Button = card["apply"]` on a freed instance is the "previously
	## freed instance" error (the 2026-10-26 live comparison counted 132 to 437 of them per run): `open()`
	## rebuilds the body, which frees the widgets a card holds, and a refresh that ran before the card list was
	## cleared read them. Re-checked 2026-11-07 (AC-3): `_rebuild` clears `cards` first, so the path is shut
	## there; this filter is the second wall.
	cards = cards.filter(func(c): return is_instance_valid(c["box"]) and (c["apply"] == null or is_instance_valid(c["apply"])) 			and (c.get("undo_regen") == null or is_instance_valid(c["undo_regen"])))
	for card in cards:
		var b = card["apply"]
		var rl: Label = card["reason"]
		_refresh_undo_regen(card)
		if card["state"] != "new":
			continue
		var kind := String(card.get("kind", "params"))
		var why := _view_blocked(card["info"]) if kind == "view" else (_EDIT.blocked(bridge, card) if kind == "edit" else (_actions_blocked(card) if kind == "actions" else _apply_blocked()))
		if kind == "edit" and why == "" and bool(card.get("revising", false)) and run.busy():
			why = "Waiting for the model's revision of this proposal."
		if b != null:
			b.disabled = why != ""
			b.tooltip_text = why
		rl.text = why
		rl.visible = why != ""
	_sync_scroll_floor()


## The transcript's floor (px) in the docked Ask tab while a proposal card waits for Apply or Dismiss, and (2026-11-17) while the
## most recently applied card is being read, applied or undone (`_card_being_read`). The 80 px floor of an
## idle transcript showed the card through a slot about as tall as one of its own buttons (STATUS.md, 2026-11-17: "a card's
## buttons are seen through a small scroller"). The labelled judgement: a setting card with five changes, its refusal
## lines and the Apply row measures about 280 px at the dock's 304 px width, and a terrain-edit card with its preview
## figures about 560, so 380 shows the end of any card, its Apply row, with the transcript scrolled to the end (a longer
## card scrolls inside, from its top). The floor only ever raises the minimum: the Ask tab's own scroller takes the extra
## height, and 380 is below the 577 px that scroller measures on the 1700x1000 tablet.
const PENDING_CARD_SCROLL_MIN := 380.0
## F4 (owner finding of 2026-11-21): the docked transcript's idle floor. It was 80 px, so the reply and its sources card
## showed through a slot barely taller than the Send button; 200 px shows a few lines and the dock's own scroll takes
## the rest (`_fgui4_probe.gd`, leg `assist`: the reply area measured at least 160 px).
const DOCKED_REPLY_MIN := 200.0


## Sets the transcript's floor from what it holds now: 100 on the phone and DOCKED_REPLY_MIN (200) docked when idle (the values `_rebuild` and the
## save card's answer used to write), `CARD_SCROLL_MIN` while the first-use save question is shown, and
## `PENDING_CARD_SCROLL_MIN` while a card is waiting or the newest one has just been applied or undone, docked only (the phone's and the window form's transcript already
## expands into the free space, and a raised floor there would push Send off the sheet's edge). Called after every change
## of a card or of the save question, and when the content is mounted. Pure layout: never touches a message.
func _sync_scroll_floor() -> void:
	if _form_scroll != null and is_instance_valid(_form_scroll):
		_form_scroll.vertical_scroll_mode = ScrollContainer.SCROLL_MODE_AUTO if (not _phone and not is_docked()) else ScrollContainer.SCROLL_MODE_DISABLED
	if _scroll == null or not is_instance_valid(_scroll):
		return
	## Window form (neither the phone sheet nor docked): the transcript EXPANDS into the free height, so every raised
	## floor below only makes the form taller than the window -- at 1600x900 the 200 px reply floor plus the save
	## card's 160 left the Save and Send rows under the Close row (`_llmpanel_probe`, 2026-11-22). It keeps the 100 px
	## floor the phone has.
	var window_form := not _phone and not is_docked()
	var want := 100.0 if (_phone or window_form) else DOCKED_REPLY_MIN
	if not window_form and controls.has("conv_save_card") and is_instance_valid(controls["conv_save_card"]):
		want = maxf(want, CARD_SCROLL_MIN)
	if is_docked():
		for c in cards:
			if String(c.get("state", "")) == "new" and is_instance_valid(c["box"]):
				want = maxf(want, PENDING_CARD_SCROLL_MIN)
		## After Apply the card is still what the person reads: the result line, "Undone ..." and, on a settings card,
		## the Undo-and-regenerate offer. The floor used to fall back to 80 the moment the card closed (2026-11-17, the
		## OUTSTANDING_WORK GUI line), squeezing exactly that into a slot as tall as one of its buttons. It therefore
		## holds for the card being read (`_card_being_read`: the most recently applied one, applied or undone) until a message is
		## sent; a dismissal or a refusal (one short line) never holds it.
		if _newest_card_being_read():
			want = maxf(want, PENDING_CARD_SCROLL_MIN)
	if absf(_scroll.custom_minimum_size.y - want) < 0.5:
		return
	var raised := want > _scroll.custom_minimum_size.y
	_scroll.custom_minimum_size.y = want
	if raised:
		_reveal_transcript.call_deferred()


## Brings a just-closed card's result line (and, below it, the Undo-and-regenerate offer) on screen in the docked Ask tab:
## the transcript scrolls so the line is at ITS top (the offer follows within the 380 px floor), then the Ask tab's scroller
## shows the whole transcript. Only for the card being read (`_card_being_read`; a reveal for an older one would fight it), two frames
## after the close so the floor and the revealed text are laid out, and a frame between the two scrolls because a scroll
## moves its children at the next sort (measured 2026-11-17: ensuring both in one frame left the line 99 px above the
## window). Never touches a message.
func _reveal_card_result(card: Dictionary) -> void:
	await get_tree().process_frame
	await get_tree().process_frame
	if _card_being_read() != card or _scroll == null or not is_instance_valid(_scroll):
		return
	var rl = card.get("reason")
	if rl == null or not is_instance_valid(rl) or not (rl as Control).is_visible_in_tree():
		return
	_scroll.scroll_vertical += int((rl as Control).get_global_rect().position.y - _scroll.get_global_rect().position.y)
	await get_tree().process_frame
	if not is_instance_valid(_scroll):
		return
	var n := _scroll.get_parent()
	while n != null and not (n is ScrollContainer):
		n = n.get_parent()
	if n != null:
		(n as ScrollContainer).ensure_control_visible(_scroll)


## The card whose result the person is reading: the applied or undone card with the highest undo-group id (the most
## recently applied), while no message has been sent since (`_read_done_gid`, set by `_on_send`). {} counts as none. The
## list is not in creation order (a restored transcript puts older cards after the newest; measured in
## `_llmundoregen_probe`), so recency is the group id, which only ever rises. `_sync_scroll_floor` keeps the transcript
## tall for it and `_reveal_card_result` shows it.
func _card_being_read() -> Dictionary:
	var best := {}
	var best_gid := _read_done_gid
	for c in cards:
		var st := String(c.get("state", ""))
		var gid := int(c.get("group_id", 0))
		if (st == "applied" or st == "undone") and gid > best_gid and is_instance_valid(c["box"]):
			best = c
			best_gid = gid
	return best


## Highest undo-group id among the cards when the last message was sent; a card at or below it is no longer "being read".
var _read_done_gid := 0


## Saying something ends the reading of the last result: every card up to the highest undo-group id so far stops being
## "read" and the docked transcript's floor lets go (`_card_being_read`, `_sync_scroll_floor`). Called first thing by
## `_on_send`, before any gate, because a refused send is still a message the person made.
func _end_reading() -> void:
	for c0 in cards:
		_read_done_gid = maxi(_read_done_gid, int(c0.get("group_id", 0)))
	_sync_scroll_floor()


## True while the card being read (`_card_being_read`) offers "Undo and regenerate" and that press would still run: applied,
## still the step Edit ▸ Undo takes, and no message sent since. The shell then leaves the Ask tab in view (`app.gd`'s
## `_look_at_waiting`). Reads only.
func offer_standing() -> bool:
	var c := _card_being_read()
	return not c.is_empty() and c.get("undo_regen") != null and _undo_regen_blocked(c) == ""


## True while a card is being read (`_card_being_read`).
func _newest_card_being_read() -> bool:
	return not _card_being_read().is_empty()


## Scrolls the Ask tab's own scroller (the one above the transcript, not the transcript's) so the transcript is on screen,
## after its floor rose: the card the user is about to press must not be below the fold of the dock.
func _reveal_transcript() -> void:
	if _scroll == null or not is_instance_valid(_scroll) or not _scroll.is_inside_tree():
		return
	await get_tree().process_frame
	var n := _scroll.get_parent()
	while n != null and not (n is ScrollContainer):
		n = n.get_parent()
	if n != null and is_instance_valid(_scroll):
		(n as ScrollContainer).ensure_control_visible(_scroll)
	## The transcript's own end, where the card's Apply row is, once the new floor has been laid out.
	await get_tree().process_frame
	if is_instance_valid(_scroll):
		_scroll.scroll_vertical = int(_scroll.get_v_scroll_bar().max_value)


## Why Apply cannot run now, or "".
func _apply_blocked() -> String:
	if not run.available():
		return "The assistant is not available in this version of Cartalith."
	return String(run.stream.apply_availability(bridge.generating, bridge.is_finalized()))


## Ends a card in `state` (applied, dismissed, undone): its buttons are disabled and the reason line shows `text` in
## `token`. In the docked tab it also brings the result line into view next frame, since it can start above the
## scroller's top after Apply.
func _close_card(card: Dictionary, state: String, text: String, token: String) -> void:
	card["state"] = state
	_sync_scroll_floor()
	## The result line and the Undo-and-regenerate offer are what is read next: bring them on screen in the docked Ask tab
	## (tablet probe 2026-11-17: the result line began 28 px above the Ask scroller's top after Apply, the offer below it).
	if is_docked() and (state == "applied" or state == "undone"):
		_reveal_card_result.call_deferred(card)
	for k in ["apply", "dismiss", "undo_regen", "revise"]:
		var b = card.get(k)
		if b != null and is_instance_valid(b):
			b.disabled = true
	var rl: Label = card["reason"]
	rl.text = text
	rl.visible = true
	rl.add_theme_color_override("font_color", DccTheme.c(token))


## Dismisses a card that is still new, with "Nothing was changed". A card already applied or dismissed is left alone, and
## nothing is written to the world.
func _dismiss_card(card: Dictionary) -> void:
	if card["state"] != "new":
		return
	_close_card(card, "dismissed", "Dismissed. Nothing was changed.", "text_ghost")


## **The only writer of settings in this file**, reached only from the card's Apply button.
## One undo group: every change through `write_param` (`param_write`, the dialogs' setter); a
## refused or clamped write rolls the group back (`undo_group.gd`). Never regenerates.
func _apply_card(card: Dictionary) -> void:
	if card["state"] != "new":
		return
	var why := _apply_blocked()
	if why != "":
		_refresh_cards()
		return
	var info: Dictionary = card["info"]
	var ug = app.undo_groups
	var label := "Assistant: %s" % String(info.get("summary", "setting changes")).left(60)
	var refused: String = ug.begin(label)
	if refused != "":
		_close_card(card, "failed", "Not applied: %s." % refused, "block")
		return
	for c in info.get("valid", []):
		var cd: Dictionary = c
		if not ug.write_param(String(cd["key"]), cd["new"]):
			## `write_param` already rolled the whole group back.
			_close_card(card, "failed", "Not applied: %s. Nothing was changed." % String(ug.last_reason), "block")
			return
	var r: Dictionary = ug.commit()
	if not bool(r.get("ok", false)):
		_close_card(card, "failed", "Not applied: %s. Nothing was changed." % String(r.get("reason", "")), "block")
		return
	card["group_id"] = int(r.get("id", 0))
	var plan := _regen_plan(info)
	var rebuild: bool = plan != "none" and _regen_on_apply()
	card["applied_text"] = ("Applied as one undo step (Edit ▸ Undo restores the settings only, it does not rebuild the world). Rebuilding now."
		if rebuild else "Applied as one undo step (Edit ▸ Undo restores the settings only). Press Generate to see the effect.")
	_close_card(card, "applied", String(card["applied_text"]), "good")
	if rebuild:
		_offer_undo_regen(card)
	var n := int(r.get("members", 0))
	if app.has_method("set_status"):
		app.set_status("hint", "Assistant: %d setting%s changed.%s" % [n, "" if n == 1 else "s",
			" Rebuilding the world with them." if rebuild else " The world was not rebuilt."])
	if rebuild:
		_regen_is_undo = false
		_regenerate_after_apply(plan)


## Ruling DS follow-up (`LLM_ASSISTANT_SCOPE.md` s.5b.4 item 6): after an "Apply and regenerate" that
## rebuilt something, the card offers **Undo and regenerate**: ONE press takes the card's own undo group
## (the same `app._group_step(true)` as Edit > Undo, so no second stack and the same refusals) and then
## rebuilds with the restored settings through the same guarded path as Apply. The settings come back
## exactly; the world comes back because generation is deterministic in its settings and seed, NOT from a
## stored copy, so changes to the ground that the Apply's question named are not restored (the card says so).
func _offer_undo_regen(card: Dictionary) -> void:
	card["rebuilt"] = true
	if card.get("undo_regen") != null:
		return
	## Its OWN row under Dismiss and Apply: three buttons in one row do not fit a 393 px phone sheet.
	var b := _button(card_row(card["col"]), "Undo and regenerate", func(): _undo_regen_card(card))
	card["undo_regen"] = b
	_refresh_undo_regen(card)


## Why Undo and regenerate cannot run now, or "": the card must still be applied AND be the step Edit >
## Undo would take, nothing may be generating, and the same availability gate as Apply holds.
func _undo_regen_blocked(card: Dictionary) -> String:
	if not bool(card.get("rebuilt", false)) or String(card["state"]) != "applied":
		return "This change is not applied (or was not rebuilt)."
	var ug = app.undo_groups
	if ug.undo_top_id() != int(card.get("group_id", 0)):
		return "A newer change is on top of the undo stack. Undo that first."
	return _apply_blocked()


## Enables or disables the card's offer from `_undo_regen_blocked`, with the reason as its tooltip.
func _refresh_undo_regen(card: Dictionary) -> void:
	var b = card.get("undo_regen")
	if b == null or not is_instance_valid(b):
		return
	var why := _undo_regen_blocked(card)
	b.disabled = why != ""
	b.tooltip_text = why if why != "" else "Restores the previous settings in one undo step, then rebuilds the world with them."


## Undoes an applied proposal and offers the rebuild: re-checks it can still be undone, steps the undo group back and,
## only if the group really is undone, closes the card and starts the regeneration with the old settings. A refused step
## changes nothing and says why in the status bar.
func _undo_regen_card(card: Dictionary) -> void:
	if _undo_regen_blocked(card) != "":
		_refresh_cards()
		return
	var gid := int(card["group_id"])
	app._group_step(true)
	if String(app.undo_groups.state_of(gid)) != "undone":
		## Refused: `_group_step` already said why in the status bar; nothing changed, nothing rebuilds.
		_refresh_cards()
		return
	_close_card(card, "undone", "Undone: the previous settings are back. Rebuilding the world with them now (you are asked first if something of yours cannot be kept; declining leaves the world on screen as it is). Changes to the ground that the earlier rebuild could not make again are not restored. Edit ▸ Redo re-applies the settings only.", "text_dim")
	_regen_is_undo = true
	_regenerate_after_apply(_regen_plan(card["info"]))


## Ruling DS: the user's global switch "Regenerate when I apply a proposal" (default ON).
func _regen_on_apply() -> bool:
	return bool(DccSettings.llm_value("regen_on_apply"))


## What the valid changes need, from the engine's own cost class per key (`params::invalidates`,
## carried as the verdict's `regen`): "generate" when any change needs a full Generate, else
## "climate" when any needs the cheap refresh (climate or settlements), else "none" (all take
## effect at once). A missing or unknown class counts as "generate": the complete rebuild is
## the safe answer, never a plausible "nothing needed".
func _regen_plan(info: Dictionary) -> String:
	var plan := "none"
	for c in info.get("valid", []):
		match String((c as Dictionary).get("regen", "generate")):
			"live":
				pass
			"climate", "settlements":
				plan = "climate"
			_:
				return "generate"
	return plan


## The card's one effect line, in plain words, from the plan and the switch.
func _apply_effect_text(info: Dictionary) -> String:
	var plan := _regen_plan(info)
	if plan == "none":
		return "Applying changes the settings only; they take effect at once."
	if not _regen_on_apply():
		return "Applying changes the settings only. Press Generate afterwards to rebuild the world."
	if _regen_locked(info):
		return "Applying changes the settings only: Generate is locked because this world holds sculpting, which a rebuild would undo. Unlock it under WORLD ▸ Generate world to rebuild."
	if plan == "climate":
		return "Applying changes the settings, then refreshes the climate. The world itself is not replaced."
	return "Applying changes the settings, then rebuilds the whole world with them. Your own work is kept; you are asked first if something cannot be."


## "Apply and regenerate" whenever Apply will rebuild something, else the old count button.
func _apply_button_text(info: Dictionary) -> String:
	if _regen_on_apply() and _regen_plan(info) != "none" and not _regen_locked(info):
		return "Apply and regenerate"
	var n: int = (info.get("valid", []) as Array).size()
	return "Apply %d change%s" % [n, "" if n == 1 else "s"]


## Ruling JR: true when this card's changes need a full Generate and the world's Generate is locked (a sculpted world
## not unlocked, `EngineBridge.generate_locked()`): the card then reads as a settings-only Apply.
func _regen_locked(info: Dictionary) -> bool:
	return bridge != null and _regen_plan(info) == "generate" and bridge.generate_locked()


## Starts the rebuild through the app's own user paths, AFTER the settings are written and
## committed (a declined confirmation or a failed run leaves them applied and undoable): a full
## Generate through WORLD > Generate's guard (`world_workspace.gd::_regenerate_live`: discard
## question, phone memory question, busy overlay, cancel, failure), the cheap refresh through the
## status bar's Recompute (`app.gd::_recompute_stale`). Calls generate at most once.
func _regenerate_after_apply(plan: String) -> void:
	if plan == "climate":
		app._recompute_stale()
		return
	## Ruling JR: a sculpted, still-locked world keeps the applied settings and rebuilds nothing; the hint says why.
	if bridge != null and bridge.generate_locked():
		app.set_status("hint", "Settings applied. " + EngineBridge.GENERATE_LOCK_TIP)
		return
	var ww = app._world_workspace()
	if ww == null:
		app.set_status("hint", "Settings applied. The world screen is not available; press Generate to rebuild.")
		return
	if not bridge.generation_finished.is_connected(_on_regen_finished):
		bridge.generation_finished.connect(_on_regen_finished, CONNECT_ONE_SHOT)
	ww._regenerate_live()


## True while the rebuild in flight was started by Undo and regenerate (the settings on screen are the OLD ones),
## false when Apply started it (they are the NEW ones). Read only by `_on_regen_finished`.
var _regen_is_undo := false


## A failed rebuild leaves the settings it was started with applied and says which they are.
func _on_regen_finished(ok: bool) -> void:
	if ok or not app.has_method("set_status"):
		return
	if _regen_is_undo:
		app.set_status("hint", "The world could not be rebuilt. The previous settings are back; press Generate to try again.")
	else:
		app.set_status("hint", "The world could not be rebuilt. The new settings are still applied; press Generate to try again, or Edit ▸ Undo to restore the old settings.")


# ---------------------------------------------------------------------------
# View and layer actions (LLM-6d)
# ---------------------------------------------------------------------------

## The view proposal of a reply that carried only `propose_view_actions`.
func _on_view_proposal(info: Dictionary) -> void:
	_drop_empty_reply()
	_draw_view_card(info.get("view", {}))
	_watch_undo()
	_refresh_cards()
	_scroll_to_end()


## AC-2/AC-3: the card for a `propose_actions` reply. It shows what the model chose, each action's effect and
## old value, and the refused ones with their rule, and (AC-3) an Apply that runs every action through the
## click path of its kind, in ONE undo group (`llm_actions.gd::run_card`). Nothing runs before Apply
## (scope bar 7). Builds widgets; applies nothing.
func _on_action_proposal(info: Dictionary) -> void:
	_drop_empty_reply()
	var v: Dictionary = info.get("actions", {})
	var box := PanelContainer.new()
	box.add_theme_stylebox_override("panel", DccWidgets.box("warn", "sunken", 8, 6))
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 4)
	box.add_child(col)
	var valid: Array = v.get("valid", [])
	## AC-7: one section per KIND (setting, edit, view, select, window), worded by `llm_action_cards.gd`, which
	## builds no widgets and runs nothing. Apply below is unchanged: `_apply_actions_card` -> `run_card`.
	var secs: Array = _CARDS.sections(valid, app, bridge)
	var chip := DccTheme.label(_CARDS.chip_text(secs), "warn", DccTheme.FS_MICRO)
	chip.tooltip_text = "Proposed by a language model. Nothing has changed; review it and press Apply or Dismiss."
	col.add_child(chip)
	if v.has("summary"):
		_card_text(col, "“%s”" % String(v["summary"]), "text_secondary")
	var n_undo := 0
	for sec in secs:
		var sd: Dictionary = sec
		n_undo += int(sd["undoable"])
		if secs.size() > 1:
			col.add_child(DccTheme.label(String(sd["label"]), "text_dim", DccTheme.FS_MICRO))
		for rw in sd["rows"]:
			var rd0: Dictionary = rw
			_card_text(col, String(rd0["text"]), "text")
			if rd0.has("reason"):
				_card_text(col, "    “%s”  (model's words)" % String(rd0["reason"]), "text_dim")
		if String(sd["note"]) != "":
			_card_text(col, String(sd["note"]), "text_ghost")
	var rejected: Array = v.get("rejected", [])
	if v.has("structural") or not rejected.is_empty():
		_card_text(col, "Not proposed:", "text_dim")
		if v.has("structural"):
			_card_text(col, "    %s: %s" % [String(v.get("structural_rule", "")), String(v["structural"])], "text_ghost")
		for r in rejected:
			var rd: Dictionary = r
			_card_text(col, "    %s  %s: %s" % [String(rd.get("id", "(no id)")), String(rd["rule"]), String(rd["why"])], "text_ghost")
	if valid.is_empty():
		_card_text(col, "Nothing could be proposed.", "warn")
	else:
		_card_text(col, _actions_effect_text(valid.size(), n_undo), "text_secondary")
	var reason_l := _note_label(col, "", "warn")
	reason_l.visible = false
	var row := card_row(col)
	var card := {"info": v, "box": box, "apply": null, "dismiss": null, "reason": reason_l, "state": "new", "kind": "actions", "group_id": 0, "stale": false}
	card["dismiss"] = _button(row, "Dismiss", func(): _dismiss_card(card))
	if not valid.is_empty():
		card["apply"] = _button(row, "Apply %d action%s" % [valid.size(), "" if valid.size() == 1 else "s"], func(): _apply_actions_card(card), true)
	_msgs.add_child(box)
	cards.append(card)
	_refresh_cards()
	_scroll_to_end()


## The card's one effect line: what Apply does, and what Undo covers (the proposal's s.3.5).
func _actions_effect_text(n: int, n_undo: int) -> String:
	var t := "Apply runs all %d action%s together, the way a click would." % [n, "" if n == 1 else "s"]
	if n_undo > 0:
		t += " Edit ▸ Undo reverts the settings and the style in one step"
		t += ("; the rest is session state (layers, the view, windows, the selection, the year, tools) and is not on the undo stack." if n_undo < n else ".")
	else:
		t += " None of it is on the undo stack: it is session state (layers, the view, windows, the selection, the year, tools)."
	return t + " It does not rebuild the world."


## Why an action card cannot be applied now, or "". Order: the card went stale (the world was replaced, or
## preflight failed at the last click); the assistant is unavailable; then Rust's `check_card` (one copy of
## the rules: the five-action cap, a running generation, Session mode, no click path, a finalized world),
## its reasons joined with duplicates removed. Cheap: it reads flags, never builds the command index.
func _actions_blocked(card: Dictionary) -> String:
	if bool(card.get("stale", false)):
		return String(card.get("stale_why", "The app changed since this was proposed. Ask again."))
	if not run.available():
		return "The assistant is not available in this version of Cartalith."
	var session: bool = app.has_method("is_session_mode") and bool(app.is_session_mode())
	## The engine takes a TYPED array: a plain `Array` is refused at the boundary ("expected array of type Untyped").
	var items: Array[Dictionary] = []
	items.assign(card["info"].get("valid", []))
	var refusals: Array = run.stream.action_exec_check(items, session, bool(bridge.generating), bool(bridge.is_finalized()))
	var lines: PackedStringArray = PackedStringArray()
	for r in refusals:
		var rd: Dictionary = r
		var line := String(rd.get("why", ""))
		if rd.has("id") and String(rd["id"]) != "":
			line = "%s: %s" % [String(rd["id"]), line]
		if not lines.has(line):
			lines.append(line)
	return " ".join(lines)


## **The only runner of catalogue actions in this file**, reached only from an action card's Apply button.
## Asks the rules first (`_actions_blocked`), then `llm_actions.gd::run_card`, which preflights against the
## live app and runs every action through its kind's own click path inside ONE undo group. A preflight
## refusal marks the card stale (Apply stays off) and changes nothing; a failure rolls the group back whole.
func _apply_actions_card(card: Dictionary) -> void:
	if card["state"] != "new":
		return
	var why := _actions_blocked(card)
	if why != "":
		_refresh_cards()
		return
	var info: Dictionary = card["info"]
	var label := "Assistant: %s" % String(info.get("summary", "actions")).left(60)
	var r: Dictionary = _ACTIONS.run_card(app, bridge, app.undo_groups, info.get("valid", []), label)
	if not bool(r.get("ok", false)):
		if bool(r.get("stale", false)):
			card["stale"] = true
			card["stale_why"] = String(r.get("reason", "The app changed since this was proposed."))
			_refresh_cards()
		else:
			_close_card(card, "failed", String(r.get("reason", "Not applied.")), "block")
		return
	card["group_id"] = int(r.get("group_id", 0))
	_watch_undo()
	var n := int(r.get("applied", 0))
	var text := "Applied %d action%s." % [n, "" if n == 1 else "s"]
	if int(card["group_id"]) > 0:
		text += " Edit ▸ Undo reverts the settings and the style in one step."
	if int(r.get("session", 0)) > 0:
		text += " The rest is session state and is not on the undo stack."
	var failed: Array = r.get("failed", [])
	if not failed.is_empty():
		text += " Not applied: %s." % "; ".join(PackedStringArray(failed))
	card["applied_text"] = text
	_close_card(card, "applied", text, "warn" if not failed.is_empty() else "good")
	if app.has_method("set_status"):
		app.set_status("hint", "Assistant: %d action%s applied." % [n, "" if n == 1 else "s"])


## The refused actions or the structural failure, in one line.
func _view_reasons(v: Dictionary) -> String:
	if v.has("structural"):
		return "%s: %s" % [String(v.get("structural_rule", "")), String(v["structural"])]
	var parts: PackedStringArray = PackedStringArray()
	for r in v.get("rejected", []):
		var rd: Dictionary = r
		parts.append("%s %s: %s" % [String(rd.get("rule", "")), String(rd.get("action", "(no action)")), String(rd.get("why", ""))])
	return "; ".join(parts) if not parts.is_empty() else "nothing could be applied"


## What the view facts disclose, for the "This will send" line: states and names the user can
## already see on screen, no world data.
func _view_sent_text() -> String:
	return "It also receives what the map shows (the layers and whether each is on, the style preset names, the landmark types this world has, the grid size and zoom range, and the names of windows it may open) so it can propose view changes."


## Draws the view card (the parameter card's vocabulary): each valid action as `label  was -> will
## be`, the model's reason as its own words, the refused actions with their rule, the undo
## statement Rust wrote, and Apply / Dismiss. Builds widgets only: nothing is applied here.
func _draw_view_card(v: Dictionary) -> void:
	var box := PanelContainer.new()
	box.add_theme_stylebox_override("panel", DccWidgets.box("warn", "sunken", 8, 6))
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 4)
	box.add_child(col)
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 6)
	var chip := DccTheme.label("MODEL PROPOSAL · VIEW", "warn", DccTheme.FS_MICRO)
	chip.tooltip_text = "Proposed by a language model. Nothing has changed; review it and press Apply or Dismiss."
	head.add_child(chip)
	col.add_child(head)
	if v.has("summary"):
		_card_text(col, "\u201c%s\u201d" % String(v["summary"]), "text_secondary")
	var valid: Array = v.get("valid", [])
	for c in valid:
		var cd: Dictionary = c
		## A window has no "before" to show: it reads "<name>   will be opened". Anything else with no
		## readable old value says so (never a blank or a default).
		var line := "%s   will be opened" % String(cd["label"]) if String(cd.get("action", "")) == "open_window" else "%s   %s  ->  %s" % [String(cd["label"]), String(cd["from"]) if cd.has("from") else "not readable", String(cd["to"])]
		if bool(cd.get("undoable", false)):
			line += "   (one undo step)"
		_card_text(col, line, "text")
		if cd.has("reason"):
			_card_text(col, "    \u201c%s\u201d  (model's words)" % String(cd["reason"]), "text_dim")
		if cd.has("note"):
			_card_text(col, "    " + String(cd["note"]), "warn")
	var rejected: Array = v.get("rejected", [])
	if v.has("structural") or not rejected.is_empty():
		_card_text(col, "Not applied:", "text_dim")
		if v.has("structural"):
			_card_text(col, "    %s: %s" % [String(v.get("structural_rule", "")), String(v["structural"])], "text_ghost")
		for r in rejected:
			var rd: Dictionary = r
			_card_text(col, "    %s  %s: %s" % [String(rd.get("action", "(no action)")), String(rd["rule"]), String(rd["why"])], "text_ghost")
	var noop: PackedStringArray = v.get("noop", PackedStringArray())
	if not noop.is_empty():
		_card_text(col, "No change: %s" % "; ".join(noop), "text_ghost")
	if valid.is_empty():
		_card_text(col, "Nothing could be applied.", "warn")
	else:
		for line in v.get("undo", PackedStringArray()):
			_card_text(col, String(line), "text_secondary")
		_card_text(col, "Applying changes how the map is shown. It does not change the world or its settings.", "text_secondary")
	var reason_l := _note_label(col, "", "warn")
	reason_l.visible = false
	var row := card_row(col)
	var card := {"info": v, "box": box, "apply": null, "dismiss": null, "reason": reason_l, "state": "new", "kind": "view", "group_id": 0}
	card["dismiss"] = _button(row, "Dismiss", func(): _dismiss_card(card))
	if not valid.is_empty():
		card["apply"] = _button(row, "Apply %d view change%s" % [valid.size(), "" if valid.size() == 1 else "s"], func(): _apply_view_card(card), true)
	_msgs.add_child(box)
	cards.append(card)


## Why a view card cannot be applied now, or "". Only the style preset is blocked by a running
## generation (it writes the engine's look); layers, landmark filters, the camera and windows
## are session state and do not depend on it.
func _view_blocked(info: Dictionary) -> String:
	if not run.available():
		return "The assistant is not available in this version of Cartalith."
	for c in info.get("valid", []):
		if bool((c as Dictionary).get("undoable", false)) and bridge.generating:
			return "A world is generating; the style cannot change until it finishes."
	return ""


## **The only writer of view state in this file**, reached only from a view card's Apply. The
## style preset goes through the grouped undo (one step); everything else is instant session state
## (`llm_view.gd::apply` has the order and the re-check). Never regenerates.
func _apply_view_card(card: Dictionary) -> void:
	if card["state"] != "new":
		return
	var why := _view_blocked(card["info"])
	if why != "":
		_refresh_cards()
		return
	var valid: Array = card["info"].get("valid", [])
	var r: Dictionary = _VIEW.apply(app, bridge, app.undo_groups, valid)
	if not bool(r.get("ok", false)):
		_close_card(card, "failed", String(r.get("reason", "Not applied.")), "block")
		return
	card["group_id"] = int(r.get("group_id", 0))
	var n := int(r.get("applied", 0))
	var text := "Applied %d view change%s." % [n, "" if n == 1 else "s"]
	if int(card["group_id"]) > 0:
		text += " Edit ▸ Undo reverts the style preset in one step; the other changes are session state and are not on the undo stack."
	elif n > 0:
		text += " They are session state, not on the undo stack."
	var failed: Array = r.get("failed", [])
	if not failed.is_empty():
		text += " Not applied: %s." % "; ".join(PackedStringArray(failed))
	card["applied_text"] = text
	_close_card(card, "applied", text, "warn" if not failed.is_empty() else "good")
	if app.has_method("set_status"):
		app.set_status("hint", "Assistant: %d view change%s applied." % [n, "" if n == 1 else "s"])


## Connects `app.undo_groups.changed` once, so a card learns when Edit ▸ Undo or Redo moved its group.
func _watch_undo() -> void:
	var ug = app.get("undo_groups")
	if ug != null and not ug.changed.is_connected(_sync_card_undo):
		ug.changed.connect(_sync_card_undo)


## The "(undone)" state (LLM-6d): a card that was applied inside an undo group follows that group.
## `applied` -> `undone` when Edit ▸ Undo took the group, back to `applied` on Redo, and a group that
## left the stack for good (a newer edit, a different world) is said to be gone, never shown as
## still revertible. Only cards that own a group (`group_id` > 0) are touched.
func _sync_card_undo() -> void:
	cards = cards.filter(func(c): return is_instance_valid(c["box"]))
	var ug = app.get("undo_groups")
	if ug == null:
		return
	for card in cards:
		var gid := int(card.get("group_id", 0))
		var st := String(card["state"])
		if gid <= 0 or (st != "applied" and st != "undone"):
			continue
		var is_view := String(card.get("kind", "params")) == "view"
		var is_edit := String(card.get("kind", "params")) == "edit"
		var is_actions := String(card.get("kind", "params")) == "actions"
		match String(ug.state_of(gid)):
			"applied":
				if st == "undone":
					_close_card(card, "applied", String(card.get("applied_text", "Applied.")), "good")
			"undone":
				if st == "applied":
					_close_card(card, "undone", ("Undone with Edit ▸ Undo: the terrain is back as it was before this card (rivers and climate were re-run for the area when it was applied and are not re-run by the undo, like a sculpt undo). Edit ▸ Redo re-applies it." if is_edit else "Undone with Edit ▸ Undo: the settings and the style are back as they were before this card. The world was not rebuilt. Layers, windows, the selection, the year and tools were session state and stay as they were applied. Edit ▸ Redo re-applies the settings and the style." if is_actions else "Undone with Edit ▸ Undo: the style is back as it was, and the map was redrawn, which re-fits the view. Layer, landmark and window changes were session state and stay as they were applied. Edit ▸ Redo re-applies the style." if is_view
						else "Undone with Edit ▸ Undo: the settings are back to what they were before this card. The world was not rebuilt; press Generate to rebuild it. Edit ▸ Redo re-applies the settings."), "text_dim")
			_:
				if st == "undone":
					_close_card(card, "undone", "Undone. A newer change replaced it, so it can no longer be redone.", "text_ghost")
				elif not bool(card.get("gone", false)):
					card["gone"] = true
					_close_card(card, "applied", String(card.get("applied_text", "Applied.")) + " It is no longer on the undo stack (a newer edit or a different world replaced it).", "text_dim")
		_refresh_undo_regen(card)


# ---------------------------------------------------------------------------
# Edit actions (LLM-7)
# ---------------------------------------------------------------------------

## A world was generated or opened: the painted region belongs to the old one. Cleared, and the
## cached facts with it.
func _on_world_replaced() -> void:
	## AC-3: an action card proposed for the old world is STALE (a settlement number, a year, a layer fact
	## named that world), so its Apply goes off with the reason; a model has to be asked again.
	for card in cards:
		if is_instance_valid(card["box"]) and card["state"] == "new" and String(card.get("kind", "")) == "actions":
			card["stale"] = true
			card["stale_why"] = "The world was replaced since this was proposed. Ask again."
	_refresh_cards()
	_REGION.on_world_changed(app)
	_edit_key = ""
	if visible and _task == "edit":
		_refresh()


## The region facts, read from the engine only when the region (or the generating flag) changed since
## the last read; `{world, region}` or `{withheld}`. Send passes `force` through `_edit_key = ""`.
func _edit_facts_dict() -> Dictionary:
	var key := "%s|%s|%s" % [JSON.stringify(_REGION.spec()), str(bridge.generating), str(bridge.has_world)]
	if key != _edit_key:
		_edit_key = key
		_edit_facts = _REGION.facts(bridge)
	return _edit_facts


## The region facts of the edit task as JSON text for the run to send.
func _edit_facts_json() -> String:
	return JSON.stringify(_edit_facts_dict())


## Why the region cannot be sent now (none, too large, outside the world, a generation running), or "".
func _edit_region_reason() -> String:
	var f := _edit_facts_dict()
	return String(f["withheld"]) if f.has("withheld") else ""


## The arguments of an edit request: the user's words and the region as the engine just read it.
func _edit_args(request: String) -> Dictionary:
	_edit_key = ""
	return {"request": request, "edit": _edit_facts_json(), "max_tokens": _reply_cap(REPLY_MAX_TOKENS), "include_usage": true}


## The one-line region status and the row's buttons, each with the reason it is off.
func _refresh_region(busy: bool) -> void:
	var is_edit := _task == "edit"
	(controls["region_status"] as Control).visible = is_edit
	(controls["region_row"] as Control).visible = is_edit
	if not is_edit:
		return
	var t := ""
	if _REGION.is_empty():
		t = "Region: none. Paint an area on the map, or draw a box with Region select (R) and press Use the box."
	else:
		var f := _edit_facts_dict()
		if f.has("withheld"):
			t = "Region: %s" % String(f["withheld"])
		else:
			var r: Dictionary = f["region"]
			var bb: Array = r["bbox"]
			t = "Region: %s, %d cells, x %d to %d, y %d to %d" % ["a box" if String(r.get("shape", "")) == "box" else "painted", int(r["cells"]), int(bb[0]), int(bb[0]) + int(bb[2]) - 1, int(bb[1]), int(bb[1]) + int(bb[3]) - 1]
			if r.has("ground"):
				var g: Dictionary = r["ground"]
				t += "; heights %d to %d m above sea (mean %d)" % [int(roundf(float(g["min_m"]))), int(roundf(float(g["max_m"]))), int(roundf(float(g["mean_m"])))]
			if bool(r.get("clipped", false)):
				t += "; part of your shape lay outside the world and was cut off"
	(controls["region_status"] as Label).text = t
	var can := bridge.has_world and not bridge.generating and not busy
	var paint := controls["region_paint"] as Button
	paint.disabled = not can
	## Touch painting (LLM-7 remainder): the brush is a drawing tool, so on a touch form ONE finger paints and
	## two fingers move the map (`llm_region.gd`); the phone no longer needs "use a box".
	paint.tooltip_text = ("Hide this window and paint on the map%s; press Done to come back." if visible else "Paint the region on the map%s; press Done in the tool bar when it is right.") % (" with one finger" if DccTheme.is_touch() else "") if can else "Open a world first (and wait for a generation to finish)."
	var use_box := controls["region_box"] as Button
	use_box.disabled = not can
	use_box.tooltip_text = "Use the box you drew with Region select (R) as the region." if can else "Open a world first."
	(controls["region_clear"] as Button).disabled = busy or _REGION.is_empty()
	(controls["region_view"] as Button).disabled = busy or _REGION.is_empty() or _edit_region_reason() != ""


## Paint: the brush is armed (the window form hides so the map is reachable; docked, the map already is),
## and the bar's Done brings the panel back on the Edit task. The prompt stays as the user left it,
## because nothing rebuilds the content any more (PC-6).
func _on_region_paint() -> void:
	if run.busy():
		return
	_REGION.begin_paint(app, func(): _after_paint())
	if visible:
		hide()


## The region painting ended: sets the edit task, clears the cached region key and reopens the window that was hidden to
## paint.
func _after_paint() -> void:
	_task = "edit"
	_edit_key = ""
	open()


## Uses the current box selection as the region; a refusal reason is shown as a warning. The region key is cleared so the
## facts are rebuilt.
func _on_region_box() -> void:
	var why: String = _REGION.use_box(app, bridge)
	if why != "":
		_add_msg("", why, "warn")
	_edit_key = ""
	_refresh()


## Clears the chosen region and the cached key, then refreshes.
func _on_region_clear() -> void:
	_REGION.clear(app)
	_edit_key = ""
	_refresh()


## Shows the exact region text the model would read, in the transcript (nothing is sent by this).
func _on_view_region() -> void:
	var f := _edit_facts_dict()
	if f.has("withheld"):
		return
	var ep: Dictionary = run.stream.edit_preview({"request": "x", "edit": _edit_facts_json()}) if run.available() else {}
	if not bool(ep.get("ok", false)):
		return
	_add_msg("Region facts (shown to you; sent only when you press Send)", String(ep["region_text"]), "text_secondary")
	controls["region_shown"] = true


## The edit proposal of a reply (an Edit request's only tool).
func _on_edit_proposal(info: Dictionary) -> void:
	_drop_empty_reply()
	## F12 fix 8: a revised proposal replaces the card it revised.
	for c in cards:
		if String(c.get("kind", "")) == "edit" and String(c["state"]) == "new" and bool(c.get("revising", false)):
			_close_card(c, "revised", "Replaced by the model's revised proposal below.", "text_secondary")
	_EDIT.draw_card(self, info.get("edit", {}))
	_watch_undo()
	_refresh_cards()


## F12 fix 8: sends the card's preview (or, with nothing valid, the validator's refusal) back to the model once. **The card
## stays open** (live run 2026-11-22: a model that answers in words, "it is ready, press Apply", left the user with a closed
## card and nothing to apply): its Apply waits while the revision is in flight (`_refresh_cards`), and it is closed as
## "revised" only when a replacement proposal arrives (`_on_edit_proposal`). A refusal from Rust (a second revise, no
## conversation) is shown on the card and nothing else changes.
func _revise_edit_card(card: Dictionary) -> void:
	if card["state"] != "new" or run.busy():
		return
	var valid: Array = (card["info"] as Dictionary).get("valid", [])
	var r: Dictionary = run.revise_edit(_EDIT.preview_json(card.get("preview", {})) if not valid.is_empty() else "")
	if not bool(r.get("ok", false)):
		var rl: Label = card["reason"]
		rl.text = String(r.get("reason", "The model could not be asked again."))
		rl.visible = true
		return
	card["revising"] = true
	(card["revise"] as Button).disabled = true
	_reply = ""
	_reply_label = _add_msg("Assistant", "", "text_secondary", true)
	_refresh()


## The refused edits or the structural failure, in one line.
func _edit_reasons(v: Dictionary) -> String:
	if v.has("structural"):
		return "%s: %s" % [String(v.get("structural_rule", "")), String(v["structural"])]
	var parts: PackedStringArray = PackedStringArray()
	for r in v.get("rejected", []):
		var rd: Dictionary = r
		parts.append("%s %s: %s" % [String(rd.get("rule", "")), String(rd.get("operation", "(no operation)")), String(rd.get("why", ""))])
	return "; ".join(parts) if not parts.is_empty() else "nothing could be applied"


## **The only writer of terrain in the Assistant**, reached only from an edit card's Apply. One undo
## group through `llm_edit.gd::apply` (the engine call records one height step the group collects); a
## refusal rolls the group back and nothing changes. Never regenerates, erodes or touches settings.
func _apply_edit_card(card: Dictionary) -> void:
	if card["state"] != "new":
		return
	var why := _EDIT.blocked(bridge, card)
	if why != "":
		_refresh_cards()
		return
	var info: Dictionary = card["info"]
	var r: Dictionary = _EDIT.apply(app, bridge, app.undo_groups, info, info.get("valid", []))
	if not bool(r.get("ok", false)):
		_close_card(card, "failed", "Not applied: %s Nothing was changed." % String(r.get("reason", "")), "block")
		return
	card["group_id"] = int(r.get("group_id", 0))
	if bool(r.get("painted", false)) and int(r.get("changed", 0)) == 0:
		card["applied_text"] = "Applied: the region was coloured (%d piece%s), as one undo step (Edit \u25b8 Undo reverts it). The ground was not changed; nothing was regenerated." % [int(r.get("paint_pieces", 0)), "" if int(r.get("paint_pieces", 0)) == 1 else "s"]
	else:
		card["applied_text"] = "Applied: %d cells changed%s, as one undo step (Edit \u25b8 Undo reverts all of it). Rivers and climate were re-run for the area; nothing else was regenerated." % [int(r.get("changed", 0)), " and the region coloured" if bool(r.get("painted", false)) else ""]
	_close_card(card, "applied", String(card["applied_text"]), "good")
	_edit_key = ""
	if app.has_method("set_status"):
		app.set_status("hint", "Assistant: terrain edited (%d cells). One undo step." % int(r.get("changed", 0)))
	_refresh()


## The setting groups, in the registry's order (read from the engine's own parameter table, not typed here).
func _group_names() -> Array:
	var seen: Array = []
	for k in bridge.param_keys():
		var g := String(bridge.param_info(String(k)).get("group", ""))
		if g != "" and not seen.has(g):
			seen.append(g)
	return seen


## Opens or closes the row of setting-group chips, then refreshes.
func _toggle_groups() -> void:
	_groups_flow.visible = not _groups_flow.visible
	_refresh()


## Ticks or unticks a setting group for the next Send. A fourth tick is refused (the chip is
## disabled with the reason); Rust re-validates the list anyway.
func _tick_group(name: String) -> void:
	if run.busy():
		return
	if _chosen_groups.has(name):
		_chosen_groups.erase(name)
	elif _chosen_groups.size() < MAX_CHOSEN_GROUPS:
		_chosen_groups.append(name)
	_refresh()


## **The only caller of `vault_write_file` in this file.** Writes the picked note's text as it
## was read, plus the model-generated block, guarded by the hash from the same read. A note
## edited since is refused by the Vault and nothing is written.
func _on_save() -> void:
	if run.busy() or _reply.strip_edges() == "":
		return
	## PC-6 (3.5, "Each Apply goes to the linked note, preselected, instead of a pick from a flat list"): with no
	## note picked, Save goes to the selection's linked note, which is read now (its hash guards the write) and
	## shown in the picker. "Another note..." is the picker, which still works and wins when used.
	var routed_here := false
	if _note.is_empty():
		if not _route_subject_note():
			return
		routed_here = true
	_sn_key = ""
	var date := Time.get_date_string_from_system()
	var c: Dictionary = run.stream.compose_note(String(_note["text"]), run.model, date, _reply)
	if not bool(c.get("ok", false)):
		_add_msg("", String(c.get("reason", "Nothing to save.")), "block")
		return
	var w: Dictionary = bridge.vault_write_file(String(_note["rel"]), String(c["text"]), String(_note["hash"]))
	if bool(w.get("ok", false)):
		_note["text"] = String(c["text"])
		_note["hash"] = String(w["hash"])
		_add_msg("", "Saved to %s%s, marked model-generated." % [String(_note["rel"]),
			" (the selection's linked note)" if routed_here else ""], "good")
		note_saved.emit(String(_note["rel"]))
	else:
		var err := String(w.get("error", ""))
		if err.contains("changed since"):
			_add_msg("", "That note changed after you picked it, so nothing was written. Press Reload, check the note, then Save again.", "warn")
		else:
			_add_msg("", "The note was not written: %s" % err, "block")
	_refresh()

# ---------------------------------------------------------------------------
# MS-1 S4.5: the class swap (`S4_INVENTORY.md` section 18.11)
# ---------------------------------------------------------------------------
#
# **This window is KEPT across a swap, not rebuilt** (the other windows are: `window_represent.gd`). Its content is built
# once and every control in it is connected to a method of this instance, and so are `run` (a child, with a worker thread
# that may be streaming) and its signals; a rebuilt window could not adopt them. So `DccApp` asks this node for the same two
# methods (`represent_capture()` before the unmount, `represent_restore()` after the mount) and does not free it
# (`DccApp.KEPT_WINDOWS`). What survives, by construction: `run` and a request in flight, `_msgs` (every message, every
# card with its Apply state, the streaming `_reply_label`, the sources), `cards`, `source_cards`, `_reply`, the draft, the
# task, the note action, the chosen groups and the picked note. What is made again: the controls around the transcript, for
# the form the shell is in now. A reply in flight no longer holds a swap, because nothing here touches it.

## The form the shell is in now: `"phone"`, `"tablet"` or `"desktop"`. The same three-way split `_field_h()` and the
## docked panel read.
func _form_now() -> String:
	if app != null and app.has_method("is_phone") and app.is_phone():
		return "phone"
	return "tablet" if DccTheme.is_tablet() else "desktop"


## The bottom margin of the content: a phone sheet draws its Close button over the bottom of the content (measured: it
## covered the closing note), so the phone body ends 60 px early; the pointer dialog reserves the row itself.
func _pad_bottom() -> int:
	return 60 if _phone else 10


## The row `DccWidgets.phone_head()` added to `host`: the label it returns sits three containers inside it.
func _head_wrap_of(label: Control, host: Control) -> Control:
	var n: Node = label
	while n != null and n.get_parent() != host:
		n = n.get_parent()
	return n as Control


## Connects the one phone-insets relay this window owns, once. `DccWidgets.phone_window()` connects its own static lambda
## for a window BUILT on the phone and has no inverse, so running it again on a swap would stack relays; this one is
## connected for every form (it does nothing off the phone) and `phone_present()` is idempotent, so a window built on the
## phone, which has both, only re-fits twice.
func _connect_insets_relay() -> void:
	if _insets_relay.is_valid() or app == null or not app.has_signal("phone_insets_changed"):
		return
	_insets_relay = func():
		if _phone and visible:
			DccWidgets.phone_present(self, app)
	app.phone_insets_changed.connect(_insets_relay)


## The dialog's own chrome for `_phone`: what `phone_window()` and `phone_present()` set for the phone and what a window
## that never saw them has (the defaults `setup()` leaves). Nothing here shows or hides the window.
func _apply_dialog_form() -> void:
	if _phone:
		borderless = true
		min_size = Vector2i.ZERO
		max_size = Vector2i.ZERO
	else:
		borderless = false
		content_scale_mode = Window.CONTENT_SCALE_MODE_DISABLED
		content_scale_aspect = Window.CONTENT_SCALE_ASPECT_KEEP
		content_scale_factor = 1.0
		## `DccWidgets.oversample()` stored the phone scale for `size_changed` to re-apply; the tablet form has none.
		if has_meta("_dcc_oversample"):
			remove_meta("_dcc_oversample")
		oversampling_override = 0.0
		min_size = Vector2i(440, 520)
		max_size = Vector2i.ZERO
		size = Vector2i(560, 800)
	## The resize grip `DccWidgets._desktop_window_size()` adds to the button row exists only on a window that was
	## shown in a pointer form; it has no place on the phone sheet.
	for c in get_ok_button().get_parent().get_children():
		if c is Control and (c as Control).mouse_default_cursor_shape == Control.CURSOR_FDIAGSIZE:
			(c as Control).visible = not _phone


## Re-lays the content out for `form` in place. The window is hidden for the length of the call without ending a reply
## (`_relaying`), the dialog chrome and the host's own parts (the phone header and the bottom margin) are made for the form,
## and `_rebuild(true)` makes the controls again around the untouched transcript. Not built yet: only the chrome and
## `_phone` change, so the first open builds for the form then current.
func _relayout(form: String) -> void:
	_relaying = true
	if visible:
		hide()
	_phone = form == "phone"
	_apply_dialog_form()
	if _built and bridge.llm_api:
		if _phone and _head_wrap == null:
			var head := DccWidgets.phone_head(_host, "Assistant", "optional · your model")
			_head_wrap = _head_wrap_of(head, _host)
			_host.move_child(_head_wrap, 0)
		elif not _phone and _head_wrap != null:
			_host.remove_child(_head_wrap)
			_head_wrap.queue_free()
			_head_wrap = null
		_foot_pad.add_theme_constant_override("margin_bottom", _pad_bottom())
		_rebuild(true)
	_form = form
	_relaying = false


## `DccApp._represent_windows()` calls this on a kept window BEFORE it frees the represented ones: `DccWidgets.reparent_over()`
## parents a dialog opened over an exclusive window under that window, and freeing the window would free this one with it
## (the instance, the transcript and a running request lost; `app.assistant_window` left dangling). So a window that is not a
## direct child of the app is taken out and put back under it. A SHOWN window is hidden for the move without ending a reply
## (`_relaying`, the same guard `_relayout()` uses) and shown again by `represent_restore()`. Never frees, never changes the
## content; a window already under the app is left alone.
func represent_rehome() -> void:
	if app == null or get_parent() == app:
		return
	var was_shown := visible
	_relaying = true
	if was_shown:
		hide()
	if get_parent() != null:
		get_parent().remove_child(self)
	app.add_child(self)
	_relaying = false
	_rehomed_shown = was_shown


## What the swap reads BEFORE anything is unmounted (`window_represent.gd`'s contract, kept-window form). `open` is true for
## the phone's sheet and for the Ask tab on the screen: either is "the assistant is open", and it opens again in the
## new form's own place. Never holds a node, never changes anything.
func represent_capture() -> Dictionary:
	return {"open": is_open(), "form": _form}


## After the swap's mount (`DccApp._restore_windows()`): re-lays the content out when the form changed, then opens it again
## in the new form's place (the sheet on the phone, the Ask tab on the tablet) if it was open. A swap that kept the form
## (a tablet's bar change) does nothing: the right dock's own restore puts the Ask tab back and a sheet never closed.
func represent_restore(bag: Dictionary) -> void:
	var now := _form_now()
	var was_shown := _rehomed_shown
	_rehomed_shown = false
	if now == _form:
		## The form is unchanged, but `represent_rehome()` hid a window that was shown: show it again where it was.
		if was_shown:
			_show_dialog()
		return
	_relayout(now)
	if bool(bag.get("open", false)):
		open()
