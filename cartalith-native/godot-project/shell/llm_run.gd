extends Node
class_name LlmRun

## One assistant reply from request to last token, on the MAIN thread
## (`LLM_ASSISTANT_SCOPE.md` LLM-3). It joins the two halves of the hybrid transport:
## Rust's `LlmStream` (gate, request, parser) and `LlmWire` (a worker thread polling
## `HTTPClient`). The wire queues raw bytes; this node drains the queue every frame and
## feeds the parser, so each token reaches `token` within one frame of arriving.
##
## ## Rules this node keeps
##
## * **Gated by construction.** `begin` calls `LlmStream.prepare`, which runs the LLM-2
##   `authorize()` and returns connection data only when it passes. The wire is started
##   with that result and nothing else. A refusal returns the reason and starts nothing: no
##   thread, no `HTTPClient`, no socket (the probe asserts `LlmWire.connect_attempts`).
## * **Never writes anywhere.** It produces text and signals. Saving to a note is the panel's
##   click handler; this node has no Vault access.
## * **Cancel stops the stream and closes the socket.** `cancel()` silences the parser first
##   (no token after Stop, whatever the server still sends), then asks the wire to close;
##   `cancelled` fires once the thread has exited.
## * **No thread outlives the node.** `_exit_tree` and `shutdown()` join the worker.
##
## `error_text` and `failed` messages come from the Rust side already scrubbed of the key.
##
## ## Setting proposals (LLM-6a/6b)
##
## With capability `commands` one user request is SEVERAL HTTP requests: Rust replaces the
## reply's `done` with a step. `params_continue` / `params_retry` mean "the model was answered
## (a schema, or the errors of a refused proposal); ask it again": this node waits for the
## worker to be joined, then calls `LlmStream.prepare_continue`, which asks the WHOLE gate again
## and rebuilds the catalogue from the registry and a fresh settings snapshot (`params_source`),
## and starts the wire with that. `proposal` is the validated card data, emitted once, and
## nothing here acts on it: the panel's Apply button is the only writer. `params_answer` and
## `params_failed` end the request in words.
##
## ## Read-only lookups (LLM-8)
##
## A `params_continue` whose `queries` is not empty means the model called read-only tools. Rust holds
## them pending; the next turn asks `LlmStream.pending_needs()`, reads exactly that through
## `facts_source` (the engine's own getters, never while a generation runs) and passes it to
## `prepare_continue` as `args.facts`. This node reads no engine state itself and writes nothing.

## One text fragment, as it was decoded.
signal token(text: String)
## Token counts, with only the fields the server reported.
signal usage(info: Dictionary)
## The reply ended normally. `info` may carry `finish_reason`.
signal finished(info: Dictionary)
## The reply failed; `message` is plain words with no key in it.
signal failed(message: String)
## Cancel completed: the socket is closed and the thread joined.
signal cancelled()
## A transient failure before any text is being retried ONCE (LLM-4). `reason` is the
## failed attempt's message, already free of the key. `failed` is not emitted for it.
signal retrying(reason: String)
## The reply is over AND its worker thread is joined: `busy()` is now false. `finished` and
## `failed` fire the moment the last event is decoded, while the thread is still closing its
## socket, so a UI that enables "Save" must wait for this, not for `finished`.
signal idle()
## A setting request moved on (`info.type` is `params_continue` or `params_retry`; a retry
## carries the refused `verdict`). The next request is already on its way.
signal params_step(info: Dictionary)
## The validated proposal (Rust's `verdict_dict`). DATA: nothing is applied by this signal.
signal proposal(info: Dictionary)
## The validated VIEW proposal (LLM-6d, Rust's `view_verdict_dict`), when a reply carried only
## `propose_view_actions`. DATA: nothing is applied by this signal. A reply that carried both tools
## arrives as `proposal` with the view half under `info.view`.
signal view_proposal(info: Dictionary)
## The validated EDIT proposal (LLM-7, Rust's `edit_verdict_dict`) of an Edit request, whose only tool is
## `propose_edit_actions`. DATA: nothing is applied by this signal.
signal edit_proposal(info: Dictionary)
## The validated ACTION-CATALOGUE proposal (AC-2, Rust's `action_verdict_dict`), when a reply called
## `propose_actions`. DATA: nothing is applied by this signal, and until AC-3 nothing can be: the card is
## a preview of what the model chose.
signal action_proposal(info: Dictionary)
## The model answered a setting request in words, without proposing (`text`).
signal answered(text: String)
## The sources a knowledge-assisted reply drew on and the citations in it, checked by Rust against what
## the app actually retrieved (RK-6, K8): `info.sources` (`{id, source, label, kind, title, locator}`)
## and `info.citations` (`{id, verified, label?, title?}`). Emitted just BEFORE `finished` / `answered`.
signal sources_shown(info: Dictionary)
## A tool call the decoder accepted (`name`, `arguments` as JSON TEXT), for transcripts only
## (the stage-2 driver `_llmparams_cli.gd`). Nothing acts on it: the card comes from `proposal`.
signal tool_called(info: Dictionary)

## The `LlmStream` Rust object (null on a build without it).
var stream: Object
## The worker wrapper.
var wire := LlmWire.new()
## Everything streamed so far.
var text_so_far := ""
## Milliseconds from `begin` to the first token; -1 until one arrives. (An internal
## sentinel for the probe, never displayed as a number when -1.)
var first_token_ms := -1
## True when the most recent wire error was a CONNECT-phase failure (never reached a server). The window reads it
## to decide whether `LlmNetHint` applies; an HTTP status error or a mid-reply fault leaves it false.
var last_failure_connect := false
## Token counts as last reported (keys present only when the server sent them).
var last_usage: Dictionary = {}
## The model name the request used, for the note marker.
var model := ""

## The arguments of the user-initiated request, kept so the one automatic retry can run
## `prepare` again (and so pass the whole gate a second time).
var _last: Dictionary = {}
## Set when an error carried `will_retry`; consumed once the worker is joined.
var _retry_pending := false
var _retry_reason := ""
## Set when Rust answered a setting request's turn and wants the next one; consumed once the
## worker is joined (`_continue_after_join`).
var _continue_pending := false
## Returns the CURRENT settings snapshot (`get_params()`) for the next turn's catalogue; when
## invalid, the snapshot passed to `begin` is reused.
var params_source: Callable
## Returns the CURRENT view facts as JSON text (`LlmView.facts_json`) for the next turn's view
## catalogue (LLM-6d); when invalid the first turn's facts are reused. Read from the live app each
## turn, like `params_source`, so a layer switched between turns is what the validator compares to.
var view_source: Callable
## Returns the CURRENT action-catalogue facts as JSON text (`llm_actions.gd::facts_json`) for the next turn
## (AC-2); when invalid the first turn's are reused. Read fresh each turn, so availability is the state NOW.
var actions_source: Callable
## Returns the CURRENT region facts as JSON text (`LlmRegion.facts_json`) for the next turn of an Edit
## request (LLM-7); when invalid the first turn's facts are reused. Read fresh each turn, like the others.
var edit_source: Callable
## Reads the world for the model's waiting read-only lookups (LLM-8). Called with
## `LlmStream.pending_needs()`; returns the Dictionary Rust reads as `args.facts` (`LlmFacts.read`).
## When invalid nothing is read and every world lookup answers "not available".
var facts_source: Callable
## Executes the model's waiting knowledge lookups (RK-5). Called with `LlmStream.pending_needs()`;
## returns `{tool-call id: raw JSON text}` (`LlmKnowledge.run`), which Rust rebuilds before the model
## sees it. When invalid nothing is searched and every lookup answers "not available".
var knowledge_source: Callable

## Pause before the one automatic retry. Labelled judgement: long enough for a
## momentary 529 or 429 to clear, short enough to feel like part of the same request.
## The server's `Retry-After` header is not honoured (the wire passes the status only).
const RETRY_DELAY_S := 1.0

var _t0 := 0
var _active := false
var _cancelling := false
var _terminal_sent := false
## TR (`TOOLING_PLAN.md` M1): the opt-in trace's two assistant records per request. First byte = the first response head
## after `begin()`; done = the terminal event. Only an operation name, milliseconds and a size are ever passed to
## `Trace.event` (it accepts no text): never a prompt, a reply, a note, a key or an address.
var _first_byte_logged := false


## Creates the Rust stream object when this build has it, and turns per-frame processing off until a run starts. Without
## the Rust half `stream` stays null, and `available()` says so.
func _init() -> void:
	set_process(false)
	if ClassDB.class_exists("LlmStream"):
		stream = ClassDB.instantiate("LlmStream")


## True when this build has the Rust half.
func available() -> bool:
	return stream != null


## True from a successful `begin` until the worker is joined.
func busy() -> bool:
	return _active


## Starts a reply. Returns `LlmStream.prepare`'s dictionary: on `ok == false` nothing was
## started and `reason` says why. `settings`, `capability`, `consented` and `args` are as
## `LlmStream.prepare` documents.
func begin(settings: Dictionary, capability: String, consented: PackedStringArray, args: Dictionary) -> Dictionary:
	if stream == null:
		return {"ok": false, "code": "no_binding", "reason": "The assistant is not available in this version of Cartalith."}
	if _active:
		return {"ok": false, "code": "busy", "reason": "A reply is already running. Stop it first."}
	_last = {"settings": settings, "capability": capability, "consented": consented, "args": args}
	_retry_pending = false
	_continue_pending = false
	var prep: Dictionary = stream.prepare(settings, capability, consented, args)
	if not bool(prep.get("ok", false)):
		return prep
	text_so_far = ""
	first_token_ms = -1
	last_usage = {}
	model = String(prep.get("model", ""))
	_cancelling = false
	_terminal_sent = false
	last_failure_connect = false
	if not wire.start(prep):
		stream.reset()
		return {"ok": false, "code": "wire", "reason": "The connection could not be started."}
	_active = true
	_t0 = Time.get_ticks_msec()
	_first_byte_logged = false
	set_process(true)
	# The headers carry the credential; the caller gets a copy without them.
	var out := prep.duplicate()
	out.erase("headers")
	out.erase("body")
	return out


## Stops the reply. No token is delivered after this returns; `cancelled` fires when the
## socket is closed and the thread is gone. A no-op when idle.
func cancel() -> void:
	if not _active or _cancelling:
		return
	_cancelling = true
	_retry_pending = false
	_continue_pending = false
	stream.cancel()
	wire.cancel()


## Cancels and blocks until the worker is joined. For close paths.
func shutdown() -> void:
	_retry_pending = false
	_continue_pending = false
	if stream != null:
		stream.cancel()
	wire.shutdown()
	_active = false
	set_process(false)


## Stops any running request when the node leaves the tree, so no worker thread outlives the window that started it.
func _exit_tree() -> void:
	shutdown()


## Drains the wire each frame while a run is active.
func _process(_delta: float) -> void:
	pump()


## Drains the wire once. Public so a headless probe can drive it without a frame loop.
func pump() -> void:
	if not _active:
		return
	for item in wire.drain():
		match String(item.get("kind", "")):
			"head":
				if not _first_byte_logged:
					_first_byte_logged = true
					Trace.event("llm.first_byte", float(Time.get_ticks_msec() - _t0), int(item["status"]))
				stream.on_head(int(item["status"]))
			"chunk":
				_dispatch(stream.on_chunk(item["bytes"]))
			"end":
				_dispatch(stream.on_end())
			"error":
				## A connect-phase failure never reached a server, so it is never retried.
				last_failure_connect = bool(item.get("connect", false))
				if bool(item.get("connect", false)):
					_dispatch(stream.on_connect_error(String(item["text"])))
				else:
					_dispatch(stream.on_transport_error(String(item["text"])))
			"cancelled":
				pass
	if not wire.is_started():
		if _continue_pending and not _cancelling:
			_continue_pending = false
			_continue_after_join()
			return
		if _retry_pending and not _cancelling:
			_retry_pending = false
			set_process(false)
			_retry_after_pause()
			return
		_active = false
		set_process(false)
		if _cancelling:
			cancelled.emit()
		idle.emit()


## Turns the wire's events into signals: text tokens (recording the time of the first), usage, tool calls, the model's
## proposals, answers and failures, and the end of the reply. A terminal event is announced once and then the socket is
## closed. The one automatic retry is taken only when Rust granted it, nothing was shown yet and the profile's retry
## limit is above 0. An unknown event type is ignored, not an error.
func _dispatch(events: Array) -> void:
	for ev in events:
		match String(ev.get("type", "")):
			"text":
				if first_token_ms < 0:
					first_token_ms = Time.get_ticks_msec() - _t0
				text_so_far += String(ev["text"])
				token.emit(String(ev["text"]))
			"usage":
				last_usage = ev.duplicate()
				last_usage.erase("type")
				usage.emit(last_usage)
			"done":
				if ev.has("sources"):
					sources_shown.emit(ev.duplicate())
				_terminal(func(): finished.emit(_without_type(ev)))
			"tool_call":
				tool_called.emit(_without_type(ev))
			"params_continue", "params_retry":
				## Rust answered the model's tool call(s); the next turn starts once this
				## socket is closed and the worker joined.
				if not _cancelling:
					_continue_pending = true
					wire.cancel()
					params_step.emit(ev.duplicate())
			"proposal":
				var info: Dictionary = ev.duplicate()
				_terminal(func(): proposal.emit(info); finished.emit({}))
			"view_proposal":
				var vinfo: Dictionary = ev.duplicate()
				_terminal(func(): view_proposal.emit(vinfo); finished.emit({}))
			"edit_proposal":
				var einfo: Dictionary = ev.duplicate()
				_terminal(func(): edit_proposal.emit(einfo); finished.emit({}))
			"action_proposal":
				var ainfo: Dictionary = ev.duplicate()
				_terminal(func(): action_proposal.emit(ainfo); finished.emit({}))
			"params_answer":
				var said := String(ev.get("text", ""))
				if ev.has("sources"):
					sources_shown.emit(ev.duplicate())
				_terminal(func(): answered.emit(said); finished.emit({}))
			"params_failed":
				_terminal(func(): failed.emit(String(ev.get("reason", "The setting request failed."))))
			"error":
				## Ruling DQ: the active profile's retry limit can be 0, which turns the one automatic retry
				## off (it can never be more than one: Rust grants at most one).
				if bool(ev.get("will_retry", false)) and not _cancelling and int(DccSettings.llm_value("retry_limit")) > 0:
					## Rust granted the one retry (transient, nothing shown yet): hold the
					## failure, close this socket, and let `pump` start the second attempt
					## once the worker is joined.
					_retry_pending = true
					_retry_reason = String(ev.get("message", "The reply failed."))
					wire.cancel()
				else:
					_terminal(func(): failed.emit(String(ev.get("message", "The reply failed."))))
			_:
				pass


## A copy of an event with its `type` key removed, so the signal carries the payload only.
func _without_type(ev: Dictionary) -> Dictionary:
	var d := ev.duplicate()
	d.erase("type")
	return d


## A terminal event: tell the UI once, then ask the wire to close the socket (the server may
## keep the connection open after its last event).
func _terminal(notify: Callable) -> void:
	if _terminal_sent:
		return
	_terminal_sent = true
	## Request time (send to the terminal event) and the reply's size in characters, not its content.
	Trace.event("llm.done", float(Time.get_ticks_msec() - _t0), text_so_far.length())
	wire.cancel()
	notify.call()


## F12 fix 8: the ONE revise turn of a finished Edit request. `preview_json` is the app's own preview as JSON text (see
## `llm_edit.gd::preview_json`), or "" when the proposal had nothing valid. Rust refuses a second revise, a revise
## with no finished edit proposal and one past the turn cap (`ok: false`, `reason`); on success the conversation continues
## exactly like a setting turn, through `prepare_continue`, and the next proposal arrives as `edit_proposal` again.
func revise_edit(preview_json: String) -> Dictionary:
	if stream == null:
		return {"ok": false, "code": "no_binding", "reason": "The assistant is not available in this version of Cartalith."}
	if _active:
		return {"ok": false, "code": "busy", "reason": "A reply is already running. Stop it first."}
	var g: Dictionary = stream.edit_revise(preview_json)
	if not bool(g.get("ok", false)):
		return g
	_retry_pending = false
	_continue_pending = false
	text_so_far = ""
	first_token_ms = -1
	last_usage = {}
	_cancelling = false
	last_failure_connect = false
	_active = true
	set_process(true)
	_continue_after_join()
	return {"ok": true}


## The next turn of a setting request (LLM-6a/6b), once the previous socket is closed: the
## gate is asked again (`prepare_continue`), with a fresh settings snapshot.
func _continue_after_join() -> void:
	var args := {"current": params_source.call() if params_source.is_valid() else Dictionary(_last["args"]).get("current", {})}
	## The request's own limits ride every turn, not only the first: `prepare_params` reads the reply cap, the usage flag and
	## the context window from `args`, and a turn that omitted them fell back to the 1 024-token default, no usage chunk and
	## the design window, 12 288 since Ruling FX (found 2026-11-17 in `_llmparams_probe`: with a 16 384 window set, the second request was
	## still refused "more than the 8192-token window"; a pinned reply cap was also dropped from the second turn on).
	for k in ["max_tokens", "include_usage", "context_tokens"]:
		if Dictionary(_last["args"]).has(k):
			args[k] = Dictionary(_last["args"])[k]
	## The model's waiting lookups (LLM-8) are answered from what is read NOW, not from when its
	## reply ended: a generation may have started since, and `LlmFacts.read` then reads nothing.
	if view_source.is_valid():
		args["view"] = view_source.call()
	elif Dictionary(_last["args"]).has("view"):
		args["view"] = Dictionary(_last["args"])["view"]
	if actions_source.is_valid():
		args["actions"] = actions_source.call()
	elif Dictionary(_last["args"]).has("actions"):
		args["actions"] = Dictionary(_last["args"])["actions"]
	## An Edit request (LLM-7) re-reads the region for every turn the same way.
	if String(_last["capability"]) == "edit":
		if edit_source.is_valid():
			args["edit"] = edit_source.call()
		elif Dictionary(_last["args"]).has("edit"):
			args["edit"] = Dictionary(_last["args"])["edit"]
	var needs: Dictionary = stream.pending_needs()
	if facts_source.is_valid():
		args["facts"] = facts_source.call(needs)
	if knowledge_source.is_valid():
		args["knowledge"] = knowledge_source.call(needs)
	var prep: Dictionary = stream.prepare_continue(_last["settings"], _last["consented"], args)
	if not bool(prep.get("ok", false)):
		_active = false
		set_process(false)
		failed.emit(String(prep.get("reason", "The setting request could not continue.")))
		idle.emit()
		return
	_terminal_sent = false
	if not wire.start(prep):
		stream.reset()
		_active = false
		set_process(false)
		failed.emit("The connection could not be restarted.")
		idle.emit()
		return
	_t0 = Time.get_ticks_msec()
	_first_byte_logged = false


## The one automatic retry (LLM-4; scope s.4 rule 7). Runs only after Rust marked the error
## `will_retry`: a transient provider or transport failure, before any text was shown, within
## the budget `cartalith_llm::retry` owns. It waits `RETRY_DELAY_S`, then calls `prepare`
## AGAIN, so the whole gate (switches, https, key, consent, the opt-in cap) is asked a second
## time: nothing here goes round it. Stop during the wait ends the reply as cancelled.
func _retry_after_pause() -> void:
	retrying.emit(_retry_reason)
	await get_tree().create_timer(RETRY_DELAY_S).timeout
	if not _active:
		return ## `shutdown()` ran during the wait.
	if _cancelling:
		_active = false
		cancelled.emit()
		idle.emit()
		return
	var prep: Dictionary = stream.prepare(_last["settings"], _last["capability"], _last["consented"], _last["args"])
	if not bool(prep.get("ok", false)):
		_active = false
		failed.emit(String(prep.get("reason", _retry_reason)))
		idle.emit()
		return
	_terminal_sent = false
	if not wire.start(prep):
		stream.reset()
		_active = false
		failed.emit("The connection could not be restarted.")
		idle.emit()
		return
	_t0 = Time.get_ticks_msec()
	_first_byte_logged = false
	set_process(true)
