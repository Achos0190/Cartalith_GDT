//! One streamed assistant reply, for the Godot shell (`LLM_ASSISTANT_SCOPE.md`
//! milestones LLM-3 and LLM-4; Ruling DD Q4, the hybrid transport).
//!
//! **The split.** Rust decides and decodes; Godot moves bytes. This class does the
//! two Rust halves of one reply:
//!
//! 1. [`LlmStream::prepare`] runs `cartalith_llm::prepare_authorized_chat` -- the
//!    LLM-2 gate (`authorize`), the opt-in token cap, then the request build for the
//!    wire the gate named (OpenAI-compatible or Anthropic Messages, local or hosted;
//!    LLM-4 removed LLM-3's local-only and OpenAI-only refusals) -- and returns
//!    *where to connect and what to send*. Nothing is
//!    opened here, and a refused gate returns a reason and **no connection data**, so
//!    the GDScript wire (`llm_wire.gd`) has nothing to connect to.
//! 2. [`LlmStream::on_head`] / [`on_chunk`](LlmStream::on_chunk) /
//!    [`on_end`](LlmStream::on_end) feed the bytes the wire read to
//!    `cartalith_llm::StreamSession` and return the decoded events as dictionaries.
//!
//! **Why the wire thread never calls this class.** gdext in this crate is built
//! without `experimental-threads`, so a `Dictionary`, `Array` or `GString` operation
//! on a worker thread panics (the rule `landmark_run` and `region_new_world` already
//! document). The wire thread therefore only polls `HTTPClient` and queues raw
//! `PackedByteArray` chunks; the *main thread* drains that queue and calls
//! `on_chunk` here. The parser still sees every chunk the moment it is drained
//! (once per frame), which is what "first token visible" needs.
//!
//! **Cancel.** [`LlmStream::cancel`] stops the decoder from emitting anything more
//! and flips a flag the wire thread reads (`is_cancelled`), whereupon it closes the
//! socket. This class owns no thread and no socket.
//!
//! **The key.** `prepare` returns the request headers, which include
//! `Authorization: Bearer <key>` when a key is set. They are handed to the wire's
//! `Thread` arguments and nowhere else: not stored on a node, not printed, not put in
//! a signal. Every error text that leaves this class has passed the session's
//! `Redactor`.
//!
//! **ABSENT MEANS ABSENT.** Token counts and `finish_reason` are omitted from an event
//! dictionary when the server did not send them; never `0` or `""`.
//!
//! **The counter and the retry (LLM-4).** One process-wide `TokenCounter` (a static,
//! so every panel instance shows the same running total) is fed by every `usage`
//! event and by every prepared call; [`LlmStream::token_counts`] reads it, omitting a
//! total no server has reported. A failed reply that is transient, before any text
//! was shown, and within the one-retry budget (`cartalith_llm::retry`) carries
//! `will_retry: true`; the shell then calls `prepare` again, which goes through the
//! whole gate a second time. The budget lives here, in Rust, not in the shell, so a
//! shell bug cannot make the retry unbounded: a `prepare` that did not follow a
//! `will_retry` error always starts a fresh budget.
//!
//! **Generation parameters (LLM-6a/6b, `LLM_ASSISTANT_SCOPE.md` s.5b).** With the
//! `commands` capability, `prepare` starts a
//! `cartalith_llm::params_flow::ParamsConversation` over a catalogue built from the
//! REAL registry (`param_catalogue::build`: `params::PARAMS`, `DESCS` and the
//! world's current values the shell passes in) and offers only `get_param_schema`.
//! The decoder's tool calls and text are collected here; at the reply's end the
//! conversation decides, and the `done` event is REPLACED by one of:
//! `params_continue` (a schema was shown: the shell calls [`LlmStream::prepare_continue`],
//! which rebuilds the catalogue from the registry and runs the WHOLE gate again),
//! `params_retry` (the proposal was refused and its errors went back once),
//! `proposal` (the validated card data), `params_answer` (the model answered in
//! words) or `params_failed`. **Nothing here writes a parameter**: the proposal is
//! data, and only the panel's Apply handler writes, through the undo group and
//! `engine_bridge.gd::param_write`. The flow also needs the "Send: generation
//! parameters" context source ticked (Ruling DI P3: its own checkbox, off until
//! ticked), because the schema carries the world's current values.
//!
//! **Read-only questions (LLM-8, scope s.5b.5).** With "Send: generation parameters and summary
//! statistics" ticked (Ruling DI P3) the same conversation also offers the six query tools of
//! `cartalith_llm::query`. A query call is NOT answered when the reply ends: the conversation keeps
//! it pending, and the `params_continue` event names the tools called. The shell then asks
//! [`LlmStream::pending_needs`] what to read, reads exactly that from the ENGINE'S OWN GETTERS
//! (`ecology_summary`, `sample_cell`, `world_summary`; `shell/llm_facts.gd`) and only when no
//! generation is running, and hands the result to [`LlmStream::prepare_continue`] as
//! `args.facts`, where it becomes a `DictFacts`. **This class never borrows `WorldGen`**
//! (`llm_bridge.rs` explains why: a `bind()` fails while a generation holds the engine on its
//! worker thread). A fact the shell did not supply is "not available", never a guess.
//!
//! **View and layer actions (LLM-6d, scope s.5b.10).** `args.view` (JSON text, read from the live app
//! by `shell/llm_view.gd` at every turn) becomes a `cartalith_llm::view_actions::ViewCatalogue`; when it
//! offers at least one action the request carries `propose_view_actions`, whose verdict reaches the
//! shell as a `view_proposal` event (or as `info.view` beside a parameter `proposal` when one reply
//! carried both tools). `args.groups` (a `PackedStringArray`) is the "Choose groups" fallback: the
//! user's groups are opened by the app before the first request. Like everything here this class
//! writes nothing: the verdict is DATA and only the panel's Apply acts on it.
//!
//! **Edit actions (LLM-7, scope s.5c).** The Assistant's Edit task starts a conversation with
//! capability `edit` ([`LlmStream::prepare`] with `"edit"`): `args.edit` (JSON text, the user's
//! region read by `WorldGen::region_describe` and passed on by `shell/llm_region.gd`) becomes a
//! `cartalith_llm::edit_actions::EditCatalogue`, and the conversation is `edit_only`:
//! `propose_edit_actions` is the only tool. Four gates, all in Rust: the master switch and the Edit
//! switch (`authorize`), the "Send: the painted region and its heights" source (`ctx_region`), the
//! LOCAL endpoint rule (owner question E3's default: heights of the user's world are sent, so a
//! hosted endpoint is refused for this feature), and a valid region. The verdict reaches the shell
//! as an `edit_proposal` event; this class writes nothing and the panel's Apply is the only writer.
//!
//! **NO PANIC.** Every method answers with a dictionary; a poisoned lock is recovered
//! rather than unwrapped (`cartalith-rust-conventions`).

use std::sync::{Mutex, MutexGuard};

use cartalith_llm::keystore::resolve_key;
use cartalith_llm::note::{NoteError, append_block, model_generated_block};
use cartalith_llm::counter::{Snapshot, TokenCounter};
use cartalith_llm::openai::ChatRequest;
use cartalith_llm::prepare::{PrepareError, prepare_authorized_chat};
use cartalith_llm::presets::request_hints;
use cartalith_llm::retry::{MAX_AUTOMATIC_RETRIES, RetryBudget};
use cartalith_llm::prompt::{Context, PlaceContext, PromptError, Shown, Task, build_messages};
use cartalith_llm::knowledge_tools::{self as kt, KnowledgeSources, Retrieved, build_pack, extract_citations};
use cartalith_llm::settings::{Authorized, Capability};
use cartalith_llm::catalogue::{Catalogue, Kind, PValue, Regen, Verdict, apply_blocked};
use cartalith_llm::params_flow::{IncomingCall, ParamsConversation, Step};
use cartalith_llm::view_actions::{ViewCatalogue, ViewVerdict};
use cartalith_llm::action_tools::{ActionVerdict, DESIGN_WINDOW_TOKENS, check_budget};
use cartalith_llm::action_run::{ExecContext, ExecItem, check_card};
use cartalith_llm::actions::{ActionCatalogue, ShellFacts};
use cartalith_llm::edit_actions::{EditCatalogue, EditVerdict};
use cartalith_llm::query::{EcologyFacts, Fact, NoWorld, SUMMARY_PERCENTILES, SampleFacts, SummaryFacts, WorldFacts};
use cartalith_llm::{Event, LlmError, StreamSession};
use godot::classes::{IRefCounted, RefCounted};
use godot::prelude::*;

use crate::llm_bridge::{account_for, flag, settings_from, text};
use crate::llm_keystore::OsKeyStore;

/// Default output cap when the shell names none. Labelled judgement: about a page
/// of prose; `max_tokens` is the only limit on one runaway reply now that no spend
/// cap is enforced (Ruling DD item 3).
const DEFAULT_MAX_TOKENS: i64 = 1024;
/// Smallest and largest `max_tokens` the shell may ask for. Labelled judgement:
/// below 16 nothing useful comes back; above 8 192 exceeds the context window a
/// small local model is usually run with.
const MAX_TOKENS_RANGE: (i64, i64) = (16, 8192);

/// An optional string field: `Some` only when the key is present AND a string.
/// A source that is `None` is not sent (scope s.4 rule 5), so an absent key must not
/// become `""`.
fn opt_text(d: &VarDictionary, key: &str) -> Option<String> {
    d.get(key).and_then(|v| v.try_to::<GString>().ok()).map(|g| g.to_string())
}

/// `{ok: false, code, reason}`: the one refusal shape every method here uses, so a caller reads
/// `reason` whatever refused.
fn refuse(code: &str, reason: &str) -> VarDictionary {
    vdict! { "ok" => false, "code" => code, "reason" => reason }
}

/// The state behind the lock: the reply currently being decoded.
struct Inner {
    /// `None` until `prepare` succeeds; replaced by the next `prepare`.
    session: Option<StreamSession>,
    /// The one-retry budget of the current user-initiated request.
    budget: RetryBudget,
    /// Set when an error was granted a retry; consumed by the next `prepare`, which
    /// then keeps the budget instead of starting a fresh one.
    retry_pending: bool,
    /// The parameter conversation of the current request (LLM-6a/6b); `None` for prose.
    params: Option<ParamsState>,
    /// RK-6: a prose request that carried a pre-retrieval pack: the units it carried and the text
    /// streamed so far, so the end of the reply can be checked for citations.
    prose: Option<ProseKnowledge>,
}

/// A prose reply that carried a pre-retrieval pack (RK-6).
struct ProseKnowledge {
    ledger: Vec<Retrieved>,
    mentioned: Vec<String>,
    text: String,
}

/// How the knowledge base is used for ONE request (RK-5/RK-6, Ruling DN K1/K2/K6): decided in Rust
/// from the settings and the endpoint, so the shell cannot ask for more than the settings allow.
struct KnowledgeMode {
    /// The sources that may be searched this request; both off when nothing is ticked, when the
    /// endpoint is hosted and not opted in (K2), or when both modes are switched off.
    sources: KnowledgeSources,
    /// Run the app-side search before the model call (K6: default on for a local endpoint).
    pre: bool,
    /// Offer the three tools to the model.
    tools: bool,
    /// Why a ticked source is not in use (the hosted rule), for the panel; empty otherwise.
    blocked: String,
    /// RK-10: whether the embeddings step may send text to an embeddings endpoint. Reads the
    /// `rag_embeddings` setting, which no shell control writes yet (the checkbox waits on RK-9's live
    /// verdict), so it is `false` for every shipped setting; an absent key is off, never on.
    embeddings: bool,
}

/// The mode for `settings` against the authorised endpoint. Keys: `ctx_rag_world`, `ctx_rag_vault`
/// (the two checkboxes, off by default), `rag_pre` (`auto`/`on`/`off`; `auto` = on for a local
/// endpoint), `rag_tools` (bool) and `rag_hosted_origins` (the endpoints the user opted in).
fn knowledge_mode(settings: &VarDictionary, auth: &Authorized) -> KnowledgeMode {
    let ticked = KnowledgeSources { world: flag(settings, "ctx_rag_world"), vault: flag(settings, "ctx_rag_vault") };
    let off = |blocked: &str| KnowledgeMode { sources: KnowledgeSources::default(), pre: false, tools: false, blocked: blocked.to_owned(), embeddings: false };
    if !ticked.any() {
        return off("");
    }
    let opted = settings
        .get("rag_hosted_origins")
        .and_then(|v| v.try_to::<PackedStringArray>().ok())
        .is_some_and(|l| l.as_slice().iter().any(|o| o.to_string() == auth.origin));
    if !auth.local && !opted {
        return off("Knowledge search is not used with a hosted endpoint until you allow it for that endpoint in Assistant settings.");
    }
    let pre = match text(settings, "rag_pre").as_str() {
        "on" => true,
        "off" => false,
        _ => auth.local,
    };
    let tools = flag(settings, "rag_tools");
    if !pre && !tools {
        return off("Both ways of using the knowledge base are switched off.");
    }
    let embeddings = cartalith_knowledge::embed::embeddings_enabled(flag(settings, "rag_embeddings"), ticked.any(), auth.local, opted);
    KnowledgeMode { sources: ticked, pre, tools, blocked: String::new(), embeddings }
}

/// The units a pack or a reply drew on, as dictionaries (`id`, `label`, `kind`, `title`, `locator`):
/// the panel's sources list (K8: on every answer).
fn sources_array(ledger: &[Retrieved]) -> Array<VarDictionary> {
    ledger
        .iter()
        .map(|r| vdict! { "id" => r.id.as_str(), "source" => r.source, "label" => r.label, "kind" => r.kind.as_str(), "title" => r.title.as_str(), "locator" => r.locator.as_str() })
        .collect()
}

/// The citations in `text` checked against `ledger`, as dictionaries (`id`, `verified`, and for a
/// verified one its `label` and `title`).
fn citations_array(text: &str, ledger: &[Retrieved], mentioned: &[String]) -> Array<VarDictionary> {
    extract_citations(text, ledger, mentioned)
        .iter()
        .map(|c| {
            let mut d = vdict! { "id" => c.id.as_str(), "verified" => c.verified, "mentioned" => c.mentioned };
            if let Some(r) = ledger.iter().find(|r| r.answers(&c.id)) {
                d.set("label", r.label);
                d.set("title", r.title.as_str());
            }
            d
        })
        .collect()
}

/// One parameter request in flight: the conversation, the catalogue the current
/// turn was built from, and what the current reply has delivered so far.
struct ParamsState {
    conv: ParamsConversation,
    cat: Catalogue,
    text: String,
    calls: Vec<IncomingCall>,
    max_tokens: u32,
    include_usage: bool,
}

/// The catalogue from the shell's `get_params()` snapshot (`current`). A key the
/// snapshot lacks, or holds with a type the registry does not store, is sent with
/// no current value (omitted, never 0).
fn catalogue_from(current: &VarDictionary) -> Catalogue {
    crate::param_catalogue::build(&|k| {
        let v = current.get(k)?;
        match v.get_type() {
            VariantType::BOOL => Some(PValue::Bool(v.to::<bool>())),
            VariantType::INT => Some(PValue::Num(v.to::<i64>() as f64)),
            VariantType::FLOAT => Some(PValue::Num(v.to::<f64>())),
            _ => None,
        }
    })
}

/// A number out of a Variant, whether Godot stored it as `int` or `float`; `None` for anything else
/// (a string is never read as a number).
fn vnum(v: &Variant) -> Option<f64> {
    match v.get_type() {
        VariantType::FLOAT => Some(v.to::<f64>()),
        VariantType::INT => Some(v.to::<i64>() as f64),
        _ => None,
    }
}

/// `d[key]` as a number, `None` when the key is absent or not a number.
fn dnum(d: &VarDictionary, key: &str) -> Option<f64> {
    d.get(key).and_then(|v| vnum(&v))
}

/// `d[key]` as an integer-valued number.
fn dint(d: &VarDictionary, key: &str) -> Option<i64> {
    d.get(key).and_then(|v| match v.get_type() {
        VariantType::INT => Some(v.to::<i64>()),
        VariantType::FLOAT => Some(v.to::<f64>()).filter(|f| f.fract() == 0.0).map(|f| f as i64),
        _ => None,
    })
}

/// The world's readings the shell took from the engine's own getters for this turn's lookups
/// (`shell/llm_facts.gd`), as the read side `cartalith_llm::query` answers from. Holds only what
/// the shell passed in `args.facts`; it can read nothing else. Keys: `reason` (String; the world
/// cannot be read, so every world tool answers "not available" with it), `generating` (bool),
/// `grid_width`/`grid_height` (ints, for the out-of-grid message), `ecology` (the
/// `ecology_summary` Dictionary), `summary` (the `world_summary` Dictionary) and `samples`
/// (a Dictionary keyed `"x,y"` of `sample_cell` results; an empty one means outside the grid).
struct DictFacts {
    facts: VarDictionary,
}

impl DictFacts {
    /// Why the world cannot be read at all, if the shell said so.
    fn reason(&self) -> Option<String> {
        self.facts.get("reason").and_then(|v| v.try_to::<GString>().ok()).map(|g| g.to_string()).filter(|r| !r.trim().is_empty())
    }

    /// A sub-dictionary by key.
    fn dict(&self, key: &str) -> Option<VarDictionary> {
        self.facts.get(key).and_then(|v| v.try_to::<VarDictionary>().ok())
    }
}

impl WorldFacts for DictFacts {
    /// The ecology readings the shell captured for this turn, or `Unavailable` with the reason (the world cannot be read, the app did not read it, or the engine has none). It reads nothing else: no engine call is made from here.
    fn ecology(&self) -> Fact<EcologyFacts> {
        if let Some(r) = self.reason() {
            return Fact::Unavailable(r);
        }
        let Some(d) = self.dict("ecology") else {
            return Fact::Unavailable("The app did not read the ecology for this lookup.".into());
        };
        if d.is_empty() {
            return Fact::Unavailable("The app has no ecology figures for this world.".into());
        }
        let land = dint(&d, "land_cells");
        // `ecology_summary` writes `npp_mean: 0.0` when there is no land to average; that is "no
        // value", not a zero productivity, so it is withheld here (MISTAKES.md: never encode "no
        // value" as a plausible value).
        let has_land = land.is_none_or(|n| n > 0);
        Fact::Value(EcologyFacts {
            npp_mean: dnum(&d, "npp_mean").filter(|_| has_land),
            npp_max: dnum(&d, "npp_max").filter(|_| has_land),
            land_cells: land,
        })
    }

    /// The captured reading of map cell (x, y). Three different "not available" answers are kept apart on purpose: the app did not read any cell, did not read this one, or the cell is outside the map (an empty dictionary), the last with the grid size in the message. A figure the engine did not supply stays absent, never 0.
    fn sample(&self, x: i64, y: i64) -> Fact<SampleFacts> {
        if let Some(r) = self.reason() {
            return Fact::Unavailable(r);
        }
        let grid = match (self.facts.get("grid_width").and_then(|v| vnum(&v)), self.facts.get("grid_height").and_then(|v| vnum(&v))) {
            (Some(w), Some(h)) => format!(" (columns 0 to {}, rows 0 to {})", w as i64 - 1, h as i64 - 1),
            _ => String::new(),
        };
        let Some(samples) = self.dict("samples") else {
            return Fact::Unavailable("The app did not read any map cell for this lookup.".into());
        };
        let Some(cell) = samples.get(format!("{x},{y}").as_str()).and_then(|v| v.try_to::<VarDictionary>().ok()) else {
            return Fact::Unavailable(format!("The app did not read the cell at {x},{y}{grid}."));
        };
        if cell.is_empty() {
            return Fact::Unavailable(format!("The cell at {x},{y} is outside the map{grid}."));
        }
        let word = |k: &str| cell.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|g| g.to_string());
        Fact::Value(SampleFacts {
            x,
            y,
            elevation_m: dnum(&cell, "elevation_m"),
            slope_deg: dnum(&cell, "slope_deg"),
            temperature_c: dnum(&cell, "temperature_c"),
            precipitation: dnum(&cell, "precipitation"),
            water: word("water"),
            biome: word("biome"),
            river_order: dint(&cell, "river_order"),
        })
    }

    /// The captured world summary (grid size, sea level, land fraction, land cells), or `Unavailable`; all five figures are required, so a partial summary is refused rather than shown with blanks.
    fn summary(&self) -> Fact<SummaryFacts> {
        if let Some(r) = self.reason() {
            return Fact::Unavailable(r);
        }
        let Some(d) = self.dict("summary") else {
            return Fact::Unavailable("The app did not read the world summary for this lookup.".into());
        };
        let (Some(gw), Some(gh), Some(sea), Some(frac), Some(land)) =
            (dint(&d, "grid_width"), dint(&d, "grid_height"), dnum(&d, "sea_level"), dnum(&d, "land_fraction"), dint(&d, "land_cells"))
        else {
            return Fact::Unavailable("The app has no summary for this world.".into());
        };
        let elev = d.get("land_elevation_m").and_then(|v| v.try_to::<VarDictionary>().ok());
        let percentiles = elev.as_ref().map(|e| {
            SUMMARY_PERCENTILES.iter().filter_map(|&p| dnum(e, &format!("p{p:02}")).map(|m| (p, m))).collect::<Vec<_>>()
        });
        Fact::Value(SummaryFacts {
            grid_width: gw,
            grid_height: gh,
            sea_level: sea,
            land_fraction: frac,
            land_cells: land,
            elevation_m: percentiles.filter(|p| !p.is_empty()),
            elevation_max_m: elev.as_ref().and_then(|e| dnum(e, "max")),
            land_rainfall_mean: dnum(&d, "land_rainfall_mean"),
            land_temperature_mean_c: dnum(&d, "land_temperature_mean_c"),
        })
    }

    /// A sentence for the model when a world is generating, because the settings it then reads are those at the start of the run; `None` otherwise.
    fn parameters_note(&self) -> Option<String> {
        self.facts
            .get("generating")
            .and_then(|v| v.try_to::<bool>().ok())
            .filter(|g| *g)
            .map(|_| "A world is generating: these are the settings as they were when it started.".to_owned())
    }
}

/// A value as the Variant the setter takes: ints as `int`, so `set_params` stores
/// them without a rounding step.
fn value_variant(v: PValue, kind: Kind) -> Variant {
    match (v, kind) {
        (PValue::Bool(b), _) => b.to_variant(),
        (PValue::Num(n), Kind::Int) => (n as i64).to_variant(),
        (PValue::Num(n), _) => n.to_variant(),
    }
}

/// The wire name of a regeneration level (`live`, `climate`, `settlements`, `generate`), written under `regen` in the catalogue dictionary handed to the shell.
fn regen_id(r: Regen) -> &'static str {
    match r {
        Regen::Live => "live",
        Regen::RefreshClimate => "climate",
        Regen::RefreshSettlements => "settlements",
        Regen::FullGenerate => "generate",
    }
}

/// A verdict as the card reads it. Every value in `valid` passed V1-V12: in range,
/// the registry's type, not equal to the current value. An absent old value or
/// default is OMITTED (never 0).
fn verdict_dict(v: &Verdict, groups: &[String]) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some((rule, why)) = &v.structural {
        d.set("structural_rule", rule.id());
        d.set("structural", why.as_str());
    }
    if let Some(s) = &v.summary {
        d.set("summary", s.as_str());
    }
    let mut valid: Array<VarDictionary> = Array::new();
    for c in &v.valid {
        let mut e = vdict! {
            "key" => c.key.as_str(), "label" => c.label.as_str(), "unit" => c.unit.as_str(),
            "type" => c.kind.as_str(), "advanced" => c.advanced, "regen" => regen_id(c.regen),
        };
        e.set("new", &value_variant(c.new, c.kind));
        if let Some(o) = c.old {
            e.set("old", &value_variant(o, c.kind));
        }
        if let Some(df) = c.default {
            e.set("default", &value_variant(df, c.kind));
        }
        if let Some(p) = c.pct {
            e.set("pct", p);
        }
        if let Some(r) = &c.reason {
            e.set("reason", r.as_str());
        }
        if let Some(i) = &c.inert {
            e.set("inert", i.as_str());
        }
        valid.push(&e);
    }
    d.set("valid", &valid);
    let mut rejected: Array<VarDictionary> = Array::new();
    for r in &v.rejected {
        let mut e = vdict! { "rule" => r.rule.id(), "why" => r.why.as_str() };
        if let Some(k) = &r.key {
            e.set("key", k.as_str());
        }
        rejected.push(&e);
    }
    d.set("rejected", &rejected);
    let noop: PackedStringArray = v.noop.iter().map(|k| GString::from(k.as_str())).collect();
    d.set("noop", &noop);
    let cost: PackedStringArray = v.cost_note().iter().map(|k| GString::from(k.as_str())).collect();
    d.set("cost", &cost);
    let g: PackedStringArray = groups.iter().map(|k| GString::from(k.as_str())).collect();
    d.set("groups", &g);
    d
}

/// A validated JSON argument as the Variant the shell applies: booleans stay booleans and
/// numbers become floats (the only numeric arguments are `zoom_to`'s), text stays text.
/// Nothing else can be in a validated change's `args`.
fn arg_variant(v: &serde_json::Value) -> Variant {
    match v {
        serde_json::Value::Bool(b) => b.to_variant(),
        // A validated number is finite, so `as_f64` cannot fail; if it ever did, no value (nil) is
        // returned, never a plausible `0.0` (the shell would read it as "no argument").
        serde_json::Value::Number(n) => n.as_f64().map_or_else(Variant::nil, |x| x.to_variant()),
        serde_json::Value::String(t) => GString::from(t.as_str()).to_variant(),
        _ => Variant::nil(),
    }
}

/// An action-catalogue verdict as the card reads it (AC-2). Every `valid` row passed B1-B9: its id was
/// returned in this request, it is available and reviewed, and its `args` are inside the schema
/// `describe_action` showed. An absent old value is OMITTED (never a default). Nothing here runs: AC-3
/// applies a card through each kind's existing click path.
fn action_verdict_dict(v: &ActionVerdict) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some((rule, why)) = &v.structural {
        d.set("structural_rule", rule.id());
        d.set("structural", why.as_str());
    }
    if let Some(s) = &v.summary {
        d.set("summary", s.as_str());
    }
    let mut valid: Array<VarDictionary> = Array::new();
    for c in &v.valid {
        let mut args = VarDictionary::new();
        for (k, val) in &c.args {
            args.set(k.as_str(), &arg_variant(val));
        }
        let mut e = vdict! { "id" => c.id.as_str(), "title" => c.title.as_str(), "kind" => c.kind.as_str(), "effect" => c.effect.as_str(),
            "route" => c.route.as_str(), "session_gated" => c.session_gated, "path" => c.path.as_str() };
        e.set("args", &args);
        if let Some(f) = &c.from {
            e.set("from", f.as_str());
        }
        if let Some(r) = &c.reason {
            e.set("reason", r.as_str());
        }
        valid.push(&e);
    }
    d.set("valid", &valid);
    let mut rejected: Array<VarDictionary> = Array::new();
    for r in &v.rejected {
        let mut e = vdict! { "rule" => r.rule.id(), "why" => r.why.as_str() };
        if let Some(i) = &r.id {
            e.set("id", i.as_str());
        }
        rejected.push(&e);
    }
    d.set("rejected", &rejected);
    d
}

/// A view verdict as the view card reads it (LLM-6d). Every `valid` row passed A1-A9: it names
/// an offered action and offered values. An absent old value is OMITTED (never a default), and
/// `args` holds exactly the validated arguments the shell applies, so the shell never parses
/// the model's text.
fn view_verdict_dict(v: &ViewVerdict) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some((rule, why)) = &v.structural {
        d.set("structural_rule", rule.id());
        d.set("structural", why.as_str());
    }
    if let Some(s) = &v.summary {
        d.set("summary", s.as_str());
    }
    let mut valid: Array<VarDictionary> = Array::new();
    for c in &v.valid {
        let mut args = VarDictionary::new();
        for (k, val) in &c.args {
            args.set(k.as_str(), &arg_variant(val));
        }
        let mut e = vdict! { "action" => c.action, "label" => c.label.as_str(), "to" => c.to.as_str(), "undoable" => c.undoable };
        e.set("args", &args);
        if let Some(f) = &c.from {
            e.set("from", f.as_str());
        }
        if let Some(n) = &c.note {
            e.set("note", n.as_str());
        }
        if let Some(r) = &c.reason {
            e.set("reason", r.as_str());
        }
        valid.push(&e);
    }
    d.set("valid", &valid);
    let mut rejected: Array<VarDictionary> = Array::new();
    for r in &v.rejected {
        let mut e = vdict! { "rule" => r.rule.id(), "why" => r.why.as_str() };
        if let Some(a) = &r.action {
            e.set("action", a.as_str());
        }
        rejected.push(&e);
    }
    d.set("rejected", &rejected);
    let noop: PackedStringArray = v.noop.iter().map(|k| GString::from(k.as_str())).collect();
    d.set("noop", &noop);
    let undo: PackedStringArray = v.undo_note().iter().map(|k| GString::from(k.as_str())).collect();
    d.set("undo", &undo);
    d
}

/// An edit verdict as the edit card reads it (LLM-7). Every `valid` row passed R1-R10: its
/// operation, numbers and falloff are the validated ones, and the shell hands exactly these to the
/// engine's preview and apply, so the shell never parses the model's text. An absent number is
/// OMITTED (a raise has no `strength`), never `0`.
fn edit_verdict_dict(v: &EditVerdict) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some((rule, why)) = &v.structural {
        d.set("structural_rule", rule.id());
        d.set("structural", why.as_str());
    }
    if let Some(s) = &v.summary {
        d.set("summary", s.as_str());
    }
    if let Some(r) = &v.region_id {
        d.set("region_id", r.as_str());
    }
    let mut valid: Array<VarDictionary> = Array::new();
    for c in &v.valid {
        let mut e = vdict! { "operation" => c.operation, "falloff" => c.falloff, "softness" => c.softness, "defaulted" => c.defaulted, "text" => c.text.as_str() };
        if let Some(a) = c.amount_m {
            e.set("amount_m", a);
        }
        if let Some(s) = c.strength {
            e.set("strength", s);
        }
        if let Some(p) = c.passes {
            e.set("passes", p as i64);
        }
        // Ruling FW item 2: a paint operation's own fields, omitted for every other operation.
        if let Some(n) = c.colour {
            e.set("colour", n);
        }
        if let Some(b) = c.blend {
            e.set("blend", b);
        }
        if let Some(o) = c.opacity {
            e.set("opacity", o);
        }
        if let Some(r) = &c.reason {
            e.set("reason", r.as_str());
        }
        valid.push(&e);
    }
    d.set("valid", &valid);
    let mut rejected: Array<VarDictionary> = Array::new();
    for r in &v.rejected {
        let mut e = vdict! { "rule" => r.rule.id(), "why" => r.why.as_str() };
        if let Some(a) = &r.operation {
            e.set("operation", a.as_str());
        }
        rejected.push(&e);
    }
    d.set("rejected", &rejected);
    d
}

/// Feed the finished reply to the conversation and turn its step into the one
/// event the shell acts on. Clears the reply buffers.
fn params_step(p: &mut ParamsState) -> VarDictionary {
    let text = std::mem::take(&mut p.text);
    let calls = std::mem::take(&mut p.calls);
    let step = p.conv.on_reply(&p.cat, &text, calls);
    let groups: PackedStringArray = p.conv.shown_groups().iter().map(|g| GString::from(g.as_str())).collect();
    let turns = p.conv.turns() as i64;
    match step {
        Step::Continue => {
            let mut d = vdict! { "type" => "params_continue", "turns" => turns };
            d.set("groups", &groups);
            // The read-only tools the model called this turn (LLM-8): the panel lists them so the
            // user can see what was looked up. Names only; the answers go to the model.
            let queries: PackedStringArray = p.conv.pending_query_names().iter().map(|n| GString::from(n.as_str())).collect();
            d.set("queries", &queries);
            d
        }
        Step::Retry(v) => {
            let mut d = vdict! { "type" => "params_retry", "turns" => turns };
            d.set("verdict", &verdict_dict(&v, p.conv.shown_groups()));
            if let Some(vv) = p.conv.take_view_verdict() {
                d.set("view_verdict", &view_verdict_dict(&vv));
            }
            d
        }
        Step::Proposal(v) => {
            let mut d = verdict_dict(&v, p.conv.shown_groups());
            d.set("type", "proposal");
            d.set("turns", turns);
            // LLM-6d: a reply that carried both tools rides one event; the shell draws two cards.
            if let Some(vv) = p.conv.take_view_verdict() {
                d.set("view", &view_verdict_dict(&vv));
            }
            d
        }
        Step::ViewRetry(v) => {
            let mut d = vdict! { "type" => "params_retry", "turns" => turns };
            d.set("view_verdict", &view_verdict_dict(&v));
            d
        }
        Step::ViewProposal(v) => {
            let mut d = vdict! { "type" => "view_proposal", "turns" => turns };
            d.set("view", &view_verdict_dict(&v));
            d
        }
        Step::ActionRetry(v) => {
            let mut d = vdict! { "type" => "params_retry", "turns" => turns };
            d.set("action_verdict", &action_verdict_dict(&v));
            d
        }
        Step::ActionProposal(v) => {
            let mut d = vdict! { "type" => "action_proposal", "turns" => turns };
            d.set("actions", &action_verdict_dict(&v));
            d
        }
        Step::EditRetry(v) => {
            let mut d = vdict! { "type" => "params_retry", "turns" => turns };
            d.set("edit_verdict", &edit_verdict_dict(&v));
            d
        }
        Step::EditProposal(v) => {
            let mut d = vdict! { "type" => "edit_proposal", "turns" => turns };
            d.set("edit", &edit_verdict_dict(&v));
            d
        }
        Step::Answer(t) => {
            let mut d = vdict! { "type" => "params_answer", "text" => t.as_str(), "turns" => turns };
            // K8 and RK-6: the sources list on every answer, and every citation checked against the
            // ledger of what the app actually retrieved (an unretrieved id is "unverified").
            let ledger = p.conv.retrieved();
            if p.conv.knowledge_sources().any() {
                d.set("sources", &sources_array(ledger));
                d.set("citations", &citations_array(&t, ledger, p.conv.mentioned()));
            }
            d
        }
        Step::Failed(r) => vdict! { "type" => "params_failed", "reason" => r.as_str(), "turns" => turns },
    }
}

/// The session's token counter. A static so every panel instance shares one total;
/// process-lifetime only, never persisted (`cartalith_llm::counter`).
static COUNTER: Mutex<TokenCounter> = Mutex::new(TokenCounter::new());

/// Lock the counter, recovering from a poisoned mutex.
fn counter() -> MutexGuard<'static, TokenCounter> {
    COUNTER.lock().unwrap_or_else(|p| p.into_inner())
}

/// The Godot class the shell calls for one reply at a time. All methods take
/// `&self` and lock `inner`, so the shell may hold one instance for the life of the
/// panel; a second `prepare` abandons the first reply.
#[derive(GodotClass)]
#[class(base=RefCounted)]
struct LlmStream {
    base: Base<RefCounted>,
    inner: Mutex<Inner>,
}

#[godot_api]
impl IRefCounted for LlmStream {
    /// Constructs an idle stream with no reply.
    fn init(base: Base<RefCounted>) -> Self {
        Self { base, inner: Mutex::new(Inner { session: None, budget: RetryBudget::new(), retry_pending: false, params: None, prose: None }) }
    }
}

/// Default output cap of one parameter-flow turn. Labelled judgement: a schema call
/// is a few dozen tokens and a twelve-change proposal with reasons about 600; the
/// stage-1 run's longest valid proposal was well under this with thinking off.
const PARAMS_MAX_TOKENS: i64 = 1024;

/// The reason shown when the region source is off (LLM-7: heights of the user's world are sent).
const EDIT_CONTEXT_OFF: &str = "Tick \"Send: the painted region and its heights\" in Assistant settings first: an edit request shows the model the region's shape and its measured heights (numbers only, never a picture).";

/// The reason shown when the endpoint is not on this computer or its network (owner question E3's
/// default, `LLM_ASSISTANT_SCOPE.md` s.5c: heights of the user's world are sent, so for now this
/// feature goes only to a local model).
const EDIT_LOCAL_ONLY: &str = "Edit actions send the region's heights, so for now they go only to a model on this computer or your local network, not to a hosted endpoint.";

/// The reason shown when the parameter context source is off (Ruling DI P3).
const PARAMS_CONTEXT_OFF: &str = "Tick \"Send: generation parameters and summary statistics\" in Assistant settings first (a setting proposal or a question shows the model the world's current generation settings and figures), or tick \"Send: Vault notes found by search\" or \"Send: world data found by search\" to ask questions about the world's own data.";

impl LlmStream {
    /// Lock, recovering from a poisoned mutex (a panic elsewhere must not become a
    /// second panic across the boundary).
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// One turn of an EDIT request (LLM-7, scope s.5c): the gate with capability `edit`, the
    /// `ctx_region` source, the local-endpoint rule (E3), the region, then the one-tool conversation
    /// built for the gate's wire. `resume` keeps the conversation (the one automatic retry or an
    /// unknown-tool turn). Answers like [`LlmStream::prepare_params`]. Nothing is opened here.
    fn prepare_edit(&self, settings: &VarDictionary, consented: &[String], args: &VarDictionary, resume: bool) -> VarDictionary {
        let s = settings_from(settings);
        let (key_state, key) =
            resolve_key(s.key_source, &s.env_var, &account_for(settings, &s.preset_id), &|n| std::env::var(n).ok(), &OsKeyStore);
        let auth = match cartalith_llm::settings::authorize(&s, Some(Capability::Edit), &key_state, consented) {
            Ok(a) => a,
            Err(r) => {
                let mut d = vdict! { "ok" => false, "code" => r.code(), "reason" => r.reason().as_str() };
                if let cartalith_llm::Refusal::ConsentNeeded(o) = &r {
                    d.set("origin", o.as_str());
                }
                return d;
            }
        };
        if !flag(settings, "ctx_region") {
            return refuse("region_context_off", EDIT_CONTEXT_OFF);
        }
        if !auth.local {
            return refuse("edit_local_only", EDIT_LOCAL_ONLY);
        }
        let edit = match opt_text(args, "edit").map(|t| EditCatalogue::from_json_text(&t)) {
            Some(Ok(e)) => e,
            _ => return refuse("no_region", "No region was read for this request. Paint or box an area on the map first."),
        };
        if let Some(why) = edit.refusal() {
            return refuse("no_region", why);
        }
        let cat = catalogue_from(&VarDictionary::new());
        let hints = request_hints(&s.preset_id);
        let mut inner = self.lock();
        let (mut conv, max_tokens, include_usage) = if resume {
            match inner.params.take() {
                Some(p) if p.conv.is_edit() && !p.conv.is_done() => (p.conv, p.max_tokens, p.include_usage),
                _ => return refuse("no_conversation", "There is no edit request to continue."),
            }
        } else {
            let conv = match ParamsConversation::new(&cat, &text(args, "request")) {
                Ok(c) => c.with_edit(&cat, edit.clone()),
                Err(why) => return refuse("empty_request", why),
            };
            let max_tokens = args
                .get("max_tokens")
                .and_then(|v| v.try_to::<i64>().ok())
                .unwrap_or(PARAMS_MAX_TOKENS)
                .clamp(MAX_TOKENS_RANGE.0, MAX_TOKENS_RANGE.1) as u32;
            let include_usage = args.get("include_usage").and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
            (conv, max_tokens, include_usage)
        };
        conv.set_edit(Some(edit));
        let req = conv.request(&cat, &s.model, max_tokens, hints.max_tokens_field, include_usage && hints.include_usage, hints.no_thinking);
        let counted = counter().clone();
        let prepared = match prepare_authorized_chat(&s, Capability::Edit, &key_state, consented, &counted, key.as_ref(), &req) {
            Ok(p) => p,
            Err(e) => {
                let mut d = vdict! { "ok" => false, "code" => e.code(), "reason" => e.reason().as_str() };
                if let PrepareError::Refused(cartalith_llm::Refusal::ConsentNeeded(o)) = &e {
                    d.set("origin", o.as_str());
                }
                return d;
            }
        };
        counter().begin_call();
        if !resume {
            inner.budget = RetryBudget::new();
        }
        let tools: PackedStringArray = req.tools.iter().map(|t| GString::from(t.name.as_str())).collect();
        inner.session = Some(StreamSession::for_style(prepared.authorized.style, &req.tools, key.as_ref()).with_max_tokens(req.max_tokens));
        let turns = conv.turns() as i64;
        inner.params = Some(ParamsState { conv, cat, text: String::new(), calls: Vec::new(), max_tokens, include_usage });
        drop(inner);
        let headers: PackedStringArray = prepared.http.header_lines().iter().map(|l| GString::from(l.as_str())).collect();
        let mut d = vdict! {
            "ok" => true,
            "origin" => prepared.authorized.origin.as_str(),
            "tls" => prepared.target.tls,
            "host" => prepared.target.host.as_str(),
            "port" => prepared.target.port as i64,
            "path" => prepared.target.path.as_str(),
            "model" => s.model.as_str(),
            "hosted" => !prepared.authorized.local,
            "style" => if prepared.authorized.style == cartalith_llm::ApiStyle::OpenAiCompatible { "openai" } else { "anthropic" },
            "turns" => turns,
        };
        d.set("tools", &tools);
        d.set("headers", &headers);
        d.set("body", &PackedByteArray::from(prepared.http.body.as_slice()));
        d
    }

    /// One turn of a parameter request (LLM-6a/6b): the gate, then the context-source
    /// check, then a catalogue rebuilt from the registry and the shell's `current`
    /// snapshot, then the conversation's next request built for the gate's wire.
    /// `resume` keeps the conversation (a continue after a schema, or the one
    /// automatic transient retry, which re-sends the same turn); otherwise a new one
    /// starts from `args.request`. Answers like `prepare`.
    fn prepare_params(&self, settings: &VarDictionary, consented: &[String], args: &VarDictionary, resume: bool) -> VarDictionary {
        let s = settings_from(settings);
        let (key_state, key) =
            resolve_key(s.key_source, &s.env_var, &account_for(settings, &s.preset_id), &|n| std::env::var(n).ok(), &OsKeyStore);
        // The gate's reason first, as on the prose path (a switched-off feature says so).
        let auth = match cartalith_llm::settings::authorize(&s, Some(Capability::Commands), &key_state, consented) {
            Ok(a) => a,
            Err(r) => {
                let mut d = vdict! { "ok" => false, "code" => r.code(), "reason" => r.reason().as_str() };
                if let cartalith_llm::Refusal::ConsentNeeded(o) = &r {
                    d.set("origin", o.as_str());
                }
                return d;
            }
        };
        let km = knowledge_mode(settings, &auth);
        // RK-5: with the parameter source off a knowledge source alone is enough: the conversation
        // is then questions-only (no setting, query or view tool exists in it).
        let params_on = flag(settings, "ctx_params");
        if !params_on && !km.sources.any() {
            return refuse("params_context_off", &if km.blocked.is_empty() { PARAMS_CONTEXT_OFF.to_owned() } else { format!("{PARAMS_CONTEXT_OFF} {}", km.blocked) });
        }
        let current = args.get("current").and_then(|v| v.try_to::<VarDictionary>().ok());
        let Some(current) = current.or_else(|| (!params_on).then(VarDictionary::new)) else {
            return refuse("no_params", "No generation settings were readable, so there is nothing to propose changes to.");
        };
        let cat = catalogue_from(&current);
        if let Some(p) = cat.problems().first() {
            return refuse("catalogue", &format!("The settings catalogue is incomplete ({p}); nothing was sent."));
        }
        let hints = request_hints(&s.preset_id);
        // LLM-6d: the view and layer facts the shell read from the live app THIS turn (JSON text).
        // Absent, unreadable or with nothing offered, the tool is simply not in the request.
        let view = opt_text(args, "view").and_then(|t| ViewCatalogue::from_json_text(&t).ok()).filter(ViewCatalogue::is_offered);
        // AC-2: the action catalogue (`list_actions`, `search_actions`, `describe_action`, `propose_actions`),
        // built from the registry rows of this request, the view facts and the shell's facts (JSON text
        // from `shell/llm_actions.gd`). Offered behind the same Commands switch as the other tools: only
        // with the parameter source on, and absent (no tools, no prompt text) when the shell sent no
        // `actions` facts, so a caller that does not know about them gets the request it always got.
        let actions: Option<ActionCatalogue> = if params_on {
            opt_text(args, "actions")
                .and_then(|t| ShellFacts::from_json_text(&t).ok())
                .map(|sf| ActionCatalogue::build(Some(&cat), view.as_ref(), &sf))
                .filter(|a| !a.is_empty())
        } else {
            None
        };
        let mut pack_info: Option<(i64, i64, String)> = None;
        // AC-4: what the preloaded action block carried, for the panel (`action_pack_*` keys below).
        let mut action_pack_info: Option<(Vec<String>, usize, usize, bool)> = None;
        let mut inner = self.lock();
        let (mut conv, max_tokens, include_usage) = if resume {
            match inner.params.take() {
                Some(p) if !p.conv.is_done() => {
                    let mut conv = p.conv;
                    // Answer the model's waiting lookups from what the shell read this turn. No
                    // `facts` at all means the shell read nothing, which every world tool reports
                    // as "not available" (never a guess).
                    if conv.has_pending() {
                        // RK-5: the knowledge results the shell executed, `{tool-call id: raw JSON text}`.
                        let mut know = std::collections::BTreeMap::new();
                        if let Some(d) = args.get("knowledge").and_then(|v| v.try_to::<VarDictionary>().ok()) {
                            for (k, v) in d.iter_shared() {
                                if let (Ok(k), Ok(v)) = (k.try_to::<GString>(), v.try_to::<GString>()) {
                                    know.insert(k.to_string(), v.to_string());
                                }
                            }
                        }
                        match args.get("facts").and_then(|v| v.try_to::<VarDictionary>().ok()) {
                            Some(facts) => conv.answer_pending_with(&cat, &DictFacts { facts }, &know),
                            None => conv.answer_pending_with(&cat, &NoWorld("The app did not read the world for this lookup.".into()), &know),
                        }
                    }
                    (conv, p.max_tokens, p.include_usage)
                }
                _ => return refuse("no_conversation", "There is no setting request to continue."),
            }
        } else {
            // The query tools follow the "generation parameters and summary statistics" source
            // (Ruling DI P3). This function already refused when it is off, so today this is
            // always true; reading the flag here (not writing `true`) keeps the tools tied to the
            // checkbox if the refusal above is ever relaxed for settings-only proposals.
            let conv = match ParamsConversation::new(&cat, &text(args, "request")) {
                // PC-6: the selection and the year, gated by its own source like every context.
                Ok(c) => c
                    .with_queries(&cat, params_on)
                    .with_view(&cat, if params_on { view.clone() } else { None })
                    .with_actions(&cat, actions.clone())
                    .with_shown(&cat, shown_from(args, flag(settings, "ctx_selection")).as_ref()),
                Err(why) => return refuse("empty_request", why),
            };
            let mut conv = conv.with_knowledge(&cat, km.sources, km.tools, !params_on);
            // RK-6: the pre-retrieval pack the shell searched for (raw JSON, rebuilt here; ignored
            // unless the mode says the app-side search is on).
            if km.pre {
                if let Some(raw) = opt_text(args, "knowledge_pack") {
                    match build_pack(&raw, km.sources) {
                        Ok(Some(pack)) => {
                            pack_info = Some((pack.retrieved.len() as i64, pack.approx_tokens as i64, String::new()));
                            conv = conv.with_pack(&cat, &pack);
                        }
                        Ok(None) => {}
                        Err(why) => pack_info = Some((0, 0, why)),
                    }
                }
            }
            // AC-4: the preloaded action block. The scope pack is the scoped button's (`args.action_pack`, a
            // `PACKS` key; an unknown name adds nothing); pre-retrieval is the app-side search over the
            // user's words and runs only when the `actions_pre` setting is on (default ON since 2026-11-08: the
            // live run of AC-0's tasks showed a gain, `ASSISTANT_ACTIONS_PROPOSAL.md`'s AC-4 notes). Both are catalogue text only: the request is used to rank and is never
            // copied into the block. Attached after the knowledge calls so a questions-only request (which
            // drops the catalogue tools) never carries a block it cannot use.
            if conv.actions_offered() {
                let scope = opt_text(args, "action_pack");
                let request_words = flag(settings, "actions_pre").then(|| text(args, "request"));
                if let Some(pack) = actions.as_ref().and_then(|a| a.build_pack(scope.as_deref(), request_words.as_deref())) {
                    action_pack_info = Some((pack.ids.clone(), pack.approx_tokens, pack.from_search, false));
                    conv = conv.with_action_pack(&cat, pack);
                }
            }
            // "Choose groups" (scope s.5b.1 fallback): the USER ticked groups, so the app does
            // step one itself. The same validation as a model's call; a bad list is refused
            // with the reason and nothing is sent.
            if let Some(g) = args.get("groups").and_then(|v| v.try_to::<PackedStringArray>().ok()) {
                let groups: Vec<String> = g.as_slice().iter().map(GString::to_string).collect();
                if !groups.is_empty() {
                    if let Err(why) = conv.open_groups(&cat, &groups) {
                        return refuse("bad_groups", &why);
                    }
                }
            }
            let max_tokens = args
                .get("max_tokens")
                .and_then(|v| v.try_to::<i64>().ok())
                .unwrap_or(PARAMS_MAX_TOKENS)
                .clamp(MAX_TOKENS_RANGE.0, MAX_TOKENS_RANGE.1) as u32;
            let include_usage = args.get("include_usage").and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false);
            (conv, max_tokens, include_usage)
        };
        conv.set_view(view);
        conv.set_actions(actions);
        let mut req = conv.request(&cat, &s.model, max_tokens, hints.max_tokens_field, include_usage && hints.include_usage, hints.no_thinking);
        // AC-2's request-size guard: with the catalogue tools in the request, refuse (with the numbers,
        // before anything is sent, never truncating) a request that would not fit a LOCAL model's window.
        // A hosted model's window is far larger and its own server refuses an overlong one, so the guard
        // is for the owner's local setups (Ruling FX: designed for 12 288). `context_tokens` comes from the shell
        // when it knows the server's context; absent, the design window is assumed, not "unlimited".
        if conv.actions_offered() && auth.local {
            let window = args.get("context_tokens").and_then(|v| v.try_to::<i64>().ok()).filter(|w| *w > 0).map_or(DESIGN_WINDOW_TOKENS, |w| w.min(u32::MAX as i64) as u32);
            if let Err(first) = check_budget(&req, window) {
                // AC-4 (proposal s.3.6): "drops the pack first, and says so". The preloaded block is the one
                // part that is a convenience, so it goes before the request is refused; the panel is told
                // (`action_pack_dropped`). Nothing is ever truncated.
                if !conv.action_pack().is_some() {
                    return refuse("request_too_large", &first);
                }
                conv.drop_action_pack(&cat);
                if let Some(info) = action_pack_info.as_mut() {
                    info.3 = true;
                }
                req = conv.request(&cat, &s.model, max_tokens, hints.max_tokens_field, include_usage && hints.include_usage, hints.no_thinking);
                if let Err(why) = check_budget(&req, window) {
                    return refuse("request_too_large", &why);
                }
            }
        }
        let counted = counter().clone();
        let prepared =
            match prepare_authorized_chat(&s, Capability::Commands, &key_state, consented, &counted, key.as_ref(), &req) {
                Ok(p) => p,
                Err(e) => {
                    let mut d = vdict! { "ok" => false, "code" => e.code(), "reason" => e.reason().as_str() };
                    if let PrepareError::Refused(cartalith_llm::Refusal::ConsentNeeded(o)) = &e {
                        d.set("origin", o.as_str());
                    }
                    return d;
                }
            };
        counter().begin_call();
        if !resume {
            inner.budget = RetryBudget::new();
        }
        let tools: PackedStringArray = req.tools.iter().map(|t| GString::from(t.name.as_str())).collect();
        inner.session = Some(StreamSession::for_style(prepared.authorized.style, &req.tools, key.as_ref()).with_max_tokens(req.max_tokens));
        let turns = conv.turns() as i64;
        inner.params = Some(ParamsState { conv, cat, text: String::new(), calls: Vec::new(), max_tokens, include_usage });
        drop(inner);
        let headers: PackedStringArray = prepared.http.header_lines().iter().map(|l| GString::from(l.as_str())).collect();
        let mut d = vdict! {
            "ok" => true,
            "origin" => prepared.authorized.origin.as_str(),
            "tls" => prepared.target.tls,
            "host" => prepared.target.host.as_str(),
            "port" => prepared.target.port as i64,
            "path" => prepared.target.path.as_str(),
            "model" => s.model.as_str(),
            "hosted" => !prepared.authorized.local,
            "style" => if prepared.authorized.style == cartalith_llm::ApiStyle::OpenAiCompatible { "openai" } else { "anthropic" },
            "turns" => turns,
        };
        d.set("tools", &tools);
        d.set("headers", &headers);
        d.set("body", &PackedByteArray::from(prepared.http.body.as_slice()));
        // RK-6: what the pre-retrieval pack added (hits, an estimate of tokens) or why it could not.
        if let Some((hits, tokens, why)) = pack_info {
            d.set("pack_hits", hits);
            d.set("pack_tokens", tokens);
            if !why.is_empty() {
                d.set("pack_note", why.as_str());
            }
        }
        // AC-4: the preloaded action block: its ids, its size, how many came from the search over the
        // request, and whether the guard took it out again. Absent when no block was built.
        if let Some((ids, tokens, searched, dropped)) = action_pack_info {
            let ids: PackedStringArray = ids.iter().map(|i| GString::from(i.as_str())).collect();
            d.set("action_pack_ids", &ids);
            d.set("action_pack_tokens", tokens as i64);
            d.set("action_pack_searched", searched as i64);
            d.set("action_pack_dropped", dropped);
        }
        if !km.blocked.is_empty() {
            d.set("knowledge_note", km.blocked.as_str());
        }
        d.set("knowledge_world", km.sources.world);
        d.set("knowledge_vault", km.sources.vault);
        d
    }
}

/// One decoded event as a dictionary. See the module docs for absent fields.
fn event_dict(e: &Event) -> VarDictionary {
    match e {
        Event::TextDelta(t) => vdict! { "type" => "text", "text" => t.as_str() },
        Event::Usage(u) => {
            let mut d = vdict! { "type" => "usage" };
            if let Some(n) = u.prompt_tokens {
                d.set("prompt", n as i64);
            }
            if let Some(n) = u.completion_tokens {
                d.set("completion", n as i64);
            }
            if let Some(n) = u.total_tokens {
                d.set("total", n as i64);
            }
            d
        }
        // No tools are ever offered in LLM-3, so the decoder cannot produce one;
        // reported rather than dropped so a future change cannot lose one silently.
        // The arguments travel as JSON TEXT for transcripts (the stage-2 driver);
        // nothing in the shell parses or acts on them -- the card's data comes from
        // the Rust validator (`proposal` events), never from here.
        Event::ToolCall { name, arguments, .. } => {
            vdict! { "type" => "tool_call", "name" => name.as_str(), "arguments" => arguments.to_string().as_str() }
        }
        Event::Done { finish_reason } => {
            let mut d = vdict! { "type" => "done" };
            if let Some(r) = finish_reason {
                d.set("finish_reason", r.as_str());
            }
            d
        }
        Event::Error(err) => {
            let mut d = vdict! { "type" => "error", "message" => err.to_string().as_str() };
            if let LlmError::Provider { status: Some(s), .. } = err {
                d.set("status", *s as i64);
            }
            d
        }
    }
}

/// The "this will send" summary as a dictionary. Counts are characters; a source that
/// is not sent has `false` and a count of 0 (a flag plus a count, so "not sent" is
/// never confused with "sent and empty").
fn sent_dict(s: &cartalith_llm::prompt::SentSummary) -> VarDictionary {
    vdict! {
        "request_chars" => s.request_chars as i64,
        "entity" => s.entity,
        "entity_chars" => s.entity_chars as i64,
        "events" => s.events,
        "events_chars" => s.events_chars as i64,
        "note" => s.note,
        "note_chars" => s.note_chars as i64,
        "knowledge" => s.knowledge,
        "knowledge_chars" => s.knowledge_chars as i64,
        "knowledge_hits" => s.knowledge_hits as i64,
        "truncated" => s.truncated,
        // LLM-11: the grounded place facts and Vault notes, itemised so the panel's "this will
        // send" line can name exactly what leaves the machine.
        "place" => s.place,
        "place_chars" => s.place_chars as i64,
        "place_sections" => &place_sections_array(&s.place_sections),
        "place_neighbours_listed" => s.place_neighbours.0 as i64,
        "place_neighbours_within" => s.place_neighbours.1 as i64,
        "place_not_available" => s.place_not_available as i64,
        "place_truncated" => &string_array(&s.place_truncated),
        "vault_titles" => &string_array(&s.vault_titles),
        "vault_chars" => s.vault_chars as i64,
        "vault_withheld" => s.vault_withheld as i64,
        "vault_allowed" => s.vault_allowed,
        // PC-6: the selection and the year (the `shown` block), so the line names them when sent.
        "shown" => s.shown,
        "shown_chars" => s.shown_chars as i64,
    }
}

/// `[[label, count], ...]` for the "this will send" line.
fn place_sections_array(v: &[(String, usize)]) -> Array<VarArray> {
    v.iter()
        .map(|(l, n)| {
            let mut a = VarArray::new();
            a.push(&Variant::from(l.as_str()));
            a.push(&Variant::from(*n as i64));
            a
        })
        .collect()
}

/// A `PackedStringArray` of `v`.
fn string_array(v: &[String]) -> PackedStringArray {
    v.iter().map(|s| GString::from(s.as_str())).collect()
}

/// Parse the optional `place_bundle` argument (the JSON `LlmStream.place_bundle` returned). A
/// bundle that is present but malformed is an error the caller turns into a refusal: it is never
/// ignored, because silently dropping the facts would send ungrounded prose.
/// PC-6 (`PC_SHELL_PROPOSAL.md` §3.5): the selection and the year the shell read at Send, from
/// `args.shown_selection` (the chip's text, kind first) and `args.shown_year` (an int). Each is
/// absent when the shell left it out (its chip off, nothing selected, no world with a timeline), and
/// absent is never filled in. `allowed` is the user's "Send: selection and year" source
/// (`ctx_selection`, off by default, scope s.4 rule 5); false sends nothing whatever `args` carry,
/// so a shell that forgot to drop the keys still sends nothing (the shell drops them too).
fn shown_from(args: &VarDictionary, allowed: bool) -> Option<Shown> {
    if !allowed {
        return None;
    }
    let s = Shown { selection: opt_text(args, "shown_selection"), year: args.get("shown_year").and_then(|v| v.try_to::<i64>().ok()) };
    (!s.is_empty()).then_some(s)
}

/// Reads the optional `place_bundle` the shell sent: absent is `Ok(None)`; present but unreadable is a refusal the panel shows, never silently dropped (the model must not answer from a place it was not given).
fn place_context(args: &VarDictionary) -> Result<Option<PlaceContext>, VarDictionary> {
    match opt_text(args, "place_bundle") {
        None => Ok(None),
        Some(j) => PlaceContext::from_json(&j)
            .map(Some)
            .ok_or_else(|| refuse("bad_place_bundle", "The place facts could not be read. Close and reopen the panel.")),
    }
}

/// Decode-side bookkeeping shared by every `on_*` entry: feed each `usage` event to
/// the counter, and mark a terminal error `will_retry` when the retry rule grants
/// the one retry. Returns the array the shell iterates.
fn process(inner: &mut Inner, events: Vec<Event>, allow_retry: bool) -> Array<VarDictionary> {
    let delivered = inner.session.as_ref().is_some_and(StreamSession::delivered_any);
    let mut out = Array::new();
    for e in &events {
        let mut d = event_dict(e);
        match e {
            Event::Usage(u) => counter().record(u),
            Event::Error(err) if allow_retry && inner.budget.try_take(err, delivered) => {
                inner.retry_pending = true;
                d.set("will_retry", true);
            }
            Event::TextDelta(t) => {
                if let Some(p) = inner.params.as_mut() {
                    p.text.push_str(t);
                }
                if let Some(k) = inner.prose.as_mut() {
                    k.text.push_str(t);
                }
            }
            Event::ToolCall { id, name, arguments } => {
                if let Some(p) = inner.params.as_mut() {
                    p.calls.push(IncomingCall { id: id.clone(), name: name.clone(), arguments: arguments.clone() });
                }
            }
            // A parameter request's reply has ended: the conversation decides, and its
            // step REPLACES `done` (module docs).
            Event::Done { .. } => {
                if let Some(p) = inner.params.as_mut() {
                    d = params_step(p);
                }
                // RK-6/K8: a prose reply that carried a pack ends with its sources and its checked citations.
                if let Some(k) = inner.prose.as_ref() {
                    d.set("sources", &sources_array(&k.ledger));
                    d.set("citations", &citations_array(&k.text, &k.ledger, &k.mentioned));
                }
            }
            _ => {}
        }
        out.push(&d);
    }
    out
}

#[godot_api]
impl LlmStream {
    /// Gate and build one request. `settings`, `capability` (only `"prose"` is built
    /// in LLM-3) and `consented` are as `LlmBridge.llm_authorize` takes them. `args`:
    ///
    /// * `task` (`prose`, `story`, `note_summarise`, `note_links`, `note_cleanup`) and
    ///   `request` (the user's words), required;
    /// * the opted-in sources, each **omitted when not allowed**: `entity_label`,
    ///   `entity_fields`, `events`, `note_path`, `note_text` (a source is sent only if
    ///   its key is present);
    /// * `max_tokens` (int; default 1024, clamped to 16..=8192) and `include_usage`
    ///   (bool, default false).
    ///
    /// Answers `{ok: true, origin, tls, host, port, path, headers, body, model, sent}`
    /// -- `headers` is a `PackedStringArray` of `Name: value` lines **including the
    /// credential**, `body` a `PackedByteArray`, `sent` the "this will send" summary --
    /// or `{ok: false, code, reason}` with no connection data. A refusal opens nothing.
    #[func]
    fn prepare(
        &self,
        settings: VarDictionary,
        capability: GString,
        consented: PackedStringArray,
        args: VarDictionary,
    ) -> VarDictionary {
        let cap = match capability.to_string().as_str() {
            "prose" => Capability::Prose,
            "commands" => Capability::Commands,
            "edit" => Capability::Edit,
            _ => return refuse("unsupported_capability", "This version of the app can write texts, help with notes, and propose settings and changes to an area, but not this."),
        };
        let s = settings_from(&settings);
        let consented: Vec<String> = consented.as_slice().iter().map(GString::to_string).collect();
        // Read and clear in every path, so a refused retry cannot leave the flag set for a
        // later, unrelated request.
        let is_retry = std::mem::take(&mut self.lock().retry_pending);
        if cap == Capability::Commands {
            return self.prepare_params(&settings, &consented, &args, is_retry);
        }
        if cap == Capability::Edit {
            return self.prepare_edit(&settings, &consented, &args, is_retry);
        }
        let Some(task) = Task::from_id(&text(&args, "task")) else {
            return refuse("unknown_task", "Unknown assistant task.");
        };
        let entity_label = opt_text(&args, "entity_label");
        let entity_fields = opt_text(&args, "entity_fields");
        let events = opt_text(&args, "events");
        let note_path = opt_text(&args, "note_path");
        let note_text = opt_text(&args, "note_text");
        let place = match place_context(&args) {
            Ok(p) => p,
            Err(r) => return r,
        };
        // The gate is asked FIRST, for its reason only: a request that is refused for being
        // switched off must say so, not complain that a source is missing (a forced Send with
        // the feature off showed "Prose needs the current place's fields" before this). The
        // answer is not used to build anything; `prepare_authorized_chat` below runs the gate
        // again and is the only door a request leaves through.
        let (key_state, key) = resolve_key(
            s.key_source,
            &s.env_var,
            &account_for(&settings, &s.preset_id),
            &|n| std::env::var(n).ok(),
            &OsKeyStore,
        );
        let auth = match cartalith_llm::settings::authorize(&s, Some(cap), &key_state, &consented) {
            Ok(a) => a,
            Err(r) => {
                let mut d = vdict! { "ok" => false, "code" => r.code(), "reason" => r.reason().as_str() };
                if let cartalith_llm::Refusal::ConsentNeeded(o) = &r {
                    d.set("origin", o.as_str());
                }
                return d;
            }
        };
        // RK-6: the pre-retrieval pack, only when the mode says the app-side search is on. It is
        // rebuilt from the raw search result here (hardened, fenced, cut), never forwarded.
        let km = knowledge_mode(&settings, &auth);
        let mut pack_info: Option<(i64, i64, String)> = None;
        let pack = if km.pre {
            opt_text(&args, "knowledge_pack").and_then(|raw| match build_pack(&raw, km.sources) {
                Ok(p) => p,
                Err(why) => {
                    pack_info = Some((0, 0, why));
                    None
                }
            })
        } else {
            None
        };
        if let Some(p) = &pack {
            pack_info = Some((p.retrieved.len() as i64, p.approx_tokens as i64, String::new()));
        }
        let shown = shown_from(&args, flag(&settings, "ctx_selection"));
        let ctx = Context {
            entity_label: entity_label.as_deref(),
            entity_fields: entity_fields.as_deref(),
            events: events.as_deref(),
            note_path: note_path.as_deref(),
            note_text: note_text.as_deref(),
            place: place.as_ref(),
            knowledge: pack.as_ref(),
            shown: shown.as_ref(),
        };
        let prompt = match build_messages(task, &text(&args, "request"), &ctx) {
            Ok(p) => p,
            Err(e) => {
                let code = match e {
                    PromptError::EmptyRequest => "empty_request",
                    PromptError::RequestTooLong => "request_too_long",
                    PromptError::MissingSource(_) => "missing_source",
                };
                return vdict! { "ok" => false, "code" => code, "reason" => e.reason().as_str() };
            }
        };
        let max_tokens = args
            .get("max_tokens")
            .and_then(|v| v.try_to::<i64>().ok())
            .unwrap_or(DEFAULT_MAX_TOKENS)
            .clamp(MAX_TOKENS_RANGE.0, MAX_TOKENS_RANGE.1) as u32;
        // What the shell asks for AND what the provider takes: the hints can only turn
        // `stream_options` off (a router that rejects the field fails the whole call), never on.
        let hints = request_hints(&s.preset_id);
        let include_usage = args.get("include_usage").and_then(|v| v.try_to::<bool>().ok()).unwrap_or(false)
            && hints.include_usage;
        let req = ChatRequest {
            model: s.model.clone(),
            messages: prompt.messages,
            tools: Vec::new(),
            max_tokens,
            max_tokens_field: hints.max_tokens_field,
            include_usage,
            // Grounded place prose (LLM-11) is a data-to-prose transform: a reasoning model that
            // thinks first spends the reply cap on hidden tokens and answers minutes later, so the
            // preset's known "no thinking" field is sent (LM Studio and Ollama
            // `reasoning_effort: "none"`, llama.cpp and vLLM the template switch). Other prose
            // tasks send it only when the active profile's thinking mode is "none" (below), and
            // every preset without a verified switch sends nothing, as before.
            // Ruling DQ: a profile whose thinking mode is "none" asks for it on EVERY request, the
            // preset's known field only (a preset without one sends nothing, as before).
            thinking: if (place.is_some() && task == Task::Prose) || text(&settings, "thinking") == "none" {
                hints.no_thinking
            } else {
                cartalith_llm::Thinking::Default
            },
        };
        let counted = counter().clone();
        let prepared = match prepare_authorized_chat(&s, cap, &key_state, &consented, &counted, key.as_ref(), &req) {
            Ok(p) => p,
            Err(e) => {
                let mut d = vdict! { "ok" => false, "code" => e.code(), "reason" => e.reason().as_str() };
                if let PrepareError::Refused(cartalith_llm::Refusal::ConsentNeeded(o)) = &e {
                    d.set("origin", o.as_str());
                }
                return d;
            }
        };
        counter().begin_call();
        {
            let mut inner = self.lock();
            if !is_retry {
                inner.budget = RetryBudget::new();
            }
            inner.session = Some(StreamSession::for_style(prepared.authorized.style, &[], key.as_ref()));
            inner.params = None;
            inner.prose = pack.as_ref().map(|p| ProseKnowledge { ledger: p.retrieved.clone(), mentioned: p.mentioned.clone(), text: String::new() });
        }
        let headers: PackedStringArray = prepared.http.header_lines().iter().map(|l| GString::from(l.as_str())).collect();
        let sent = &prompt.sent;
        let mut d = vdict! {
            "ok" => true,
            "origin" => prepared.authorized.origin.as_str(),
            "tls" => prepared.target.tls,
            "host" => prepared.target.host.as_str(),
            "port" => prepared.target.port as i64,
            "path" => prepared.target.path.as_str(),
            "model" => s.model.as_str(),
            "hosted" => !prepared.authorized.local,
            "style" => if prepared.authorized.style == cartalith_llm::ApiStyle::OpenAiCompatible { "openai" } else { "anthropic" },
        };
        d.set("headers", &headers);
        d.set("body", &PackedByteArray::from(prepared.http.body.as_slice()));
        d.set("sent", &sent_dict(sent));
        if let Some((hits, tokens, why)) = pack_info {
            d.set("pack_hits", hits);
            d.set("pack_tokens", tokens);
            if !why.is_empty() {
                d.set("pack_note", why.as_str());
            }
        }
        if !km.blocked.is_empty() {
            d.set("knowledge_note", km.blocked.as_str());
        }
        d
    }

    /// What `prepare` would send, without gating, building a request or touching
    /// the network: `{ok, sent}` or `{ok: false, code, reason}`. For the panel's
    /// "this will send" line, so the user sees the sources before pressing Send.
    #[func]
    fn preview(&self, args: VarDictionary) -> VarDictionary {
        let Some(task) = Task::from_id(&text(&args, "task")) else {
            return refuse("unknown_task", "Unknown assistant task.");
        };
        let entity_label = opt_text(&args, "entity_label");
        let entity_fields = opt_text(&args, "entity_fields");
        let events = opt_text(&args, "events");
        let note_path = opt_text(&args, "note_path");
        let note_text = opt_text(&args, "note_text");
        let place = match place_context(&args) {
            Ok(p) => p,
            Err(r) => return r,
        };
        // PC-6: preview has no settings; the shell passes the two `shown_*` keys only while the
        // "Send: selection and year" source is on, as it does for `prepare`.
        let shown = shown_from(&args, true);
        let ctx = Context {
            entity_label: entity_label.as_deref(),
            entity_fields: entity_fields.as_deref(),
            events: events.as_deref(),
            note_path: note_path.as_deref(),
            note_text: note_text.as_deref(),
            place: place.as_ref(),
            knowledge: None,
            shown: shown.as_ref(),
        };
        match build_messages(task, &text(&args, "request"), &ctx) {
            Ok(p) => {
                let mut d = vdict! { "ok" => true };
                d.set("sent", &sent_dict(&p.sent));
                d
            }
            Err(e) => vdict! { "ok" => false, "reason" => e.reason().as_str() },
        }
    }

    /// The next turn of the current parameter request, after a `params_continue` or
    /// `params_retry` event: the gate is asked AGAIN and the catalogue is rebuilt from
    /// the registry and `args.current` (the shell's fresh `get_params()`), so a setting
    /// moved in between is what the model sees. Answers like `prepare`; refused with
    /// `no_conversation` when no parameter request is open.
    #[func]
    fn prepare_continue(&self, settings: VarDictionary, consented: PackedStringArray, args: VarDictionary) -> VarDictionary {
        let consented: Vec<String> = consented.as_slice().iter().map(GString::to_string).collect();
        self.lock().retry_pending = false;
        let editing = self.lock().params.as_ref().is_some_and(|p| p.conv.is_edit());
        if editing {
            return self.prepare_edit(&settings, &consented, &args, true);
        }
        self.prepare_params(&settings, &consented, &args, true)
    }

    /// What a parameter request would send, without the gate, a request or the
    /// network: `{ok, request_chars, offered, groups}` (the keys a model may be shown
    /// and the groups they fall in) or `{ok: false, reason}`. For the panel's "This
    /// will send" line.
    /// What the model's waiting read-only lookups need read from the WORLD before the next turn
    /// (LLM-8): `{ecology: bool, summary: bool, samples: Array of {x, y}}`. Empty (all false and no
    /// samples) when nothing is waiting. The shell reads exactly these from the engine's own
    /// getters, and only when no generation is running (`shell/llm_facts.gd`), then passes the
    /// result to [`LlmStream::prepare_continue`] as `args.facts`. `samples` is already inside the
    /// request's remaining `sample_point` allowance, so a model cannot make the shell read more.
    #[func]
    fn pending_needs(&self) -> VarDictionary {
        let inner = self.lock();
        let n = inner.params.as_ref().map(|p| p.conv.pending_needs()).unwrap_or_default();
        let mut samples: Array<VarDictionary> = Array::new();
        for (x, y) in &n.samples {
            samples.push(&vdict! { "x" => *x, "y" => *y });
        }
        let mut d = vdict! { "ecology" => n.ecology, "summary" => n.summary };
        d.set("samples", &samples);
        // RK-5: the knowledge calls to execute, `{id, call}` with `call` the validated call as JSON
        // text. The shell runs each against the index and returns the raw text under the same id.
        let mut know: Array<VarDictionary> = Array::new();
        for k in &n.knowledge {
            know.push(&vdict! { "id" => k.id.as_str(), "call" => k.call.to_json().to_string().as_str() });
        }
        d.set("knowledge", &know);
        d
    }

    /// How the knowledge base is used for the next request, decided from the settings and the
    /// endpoint (Ruling DN K1, K2, K6): `{ok, world, vault, pre, tools, note}`; `ok` is false (with
    /// `code` and `reason`) when the gate refuses. Neither source is reported on when it is not
    /// ticked, when the endpoint is hosted and not opted in, or when both ways of using the
    /// knowledge base are switched off. The shell asks this BEFORE it searches, so it never reads a
    /// note or the world for a request that will not send them.
    #[func]
    fn knowledge_plan(&self, settings: VarDictionary, capability: GString, consented: PackedStringArray) -> VarDictionary {
        let cap = match capability.to_string().as_str() {
            "commands" => Capability::Commands,
            _ => Capability::Prose,
        };
        let s = settings_from(&settings);
        let consented: Vec<String> = consented.as_slice().iter().map(GString::to_string).collect();
        let (key_state, _) = resolve_key(s.key_source, &s.env_var, &account_for(&settings, &s.preset_id), &|n| std::env::var(n).ok(), &OsKeyStore);
        match cartalith_llm::settings::authorize(&s, Some(cap), &key_state, &consented) {
            Err(r) => vdict! { "ok" => false, "code" => r.code(), "reason" => r.reason().as_str(), "world" => false, "vault" => false, "pre" => false, "tools" => false },
            Ok(a) => {
                let km = knowledge_mode(&settings, &a);
                vdict! { "ok" => true, "world" => km.sources.world, "vault" => km.sources.vault, "pre" => km.pre, "tools" => km.tools, "note" => km.blocked.as_str(), "hosted" => !a.local, "embeddings" => km.embeddings }
            }
        }
    }

    /// The knowledge caps, from the Rust constants, so the consent text and the panel quote what the
    /// code enforces (`{pack_hits, pack_chars, search_limit, result_bytes, calls_per_request,
    /// excerpt_chars}`).
    #[func]
    fn knowledge_limits(&self) -> VarDictionary {
        vdict! {
            "pack_hits" => kt::PACK_MAX_HITS as i64,
            "pack_chars" => kt::PACK_MAX_CHARS as i64,
            "search_limit" => kt::MAX_LIMIT as i64,
            "result_bytes" => kt::MAX_RESULT_BYTES as i64,
            "calls_per_request" => cartalith_llm::query::MAX_QUERY_CALLS_PER_REQUEST as i64,
            "excerpt_chars" => kt::MAX_EXCERPT_CHARS as i64,
        }
    }

    /// What an EDIT request would send, without the gate, a request or the network:
    /// `{ok, request_chars, region_chars, region_text, rows, cells}` or `{ok: false, code, reason}`.
    /// `region_text` is EXACTLY the region block the model reads (numbers only), so the panel can
    /// show the user what leaves the machine. For the "This will send" line.
    #[func]
    fn edit_preview(&self, args: VarDictionary) -> VarDictionary {
        let edit = match opt_text(&args, "edit").map(|t| EditCatalogue::from_json_text(&t)) {
            Some(Ok(e)) => e,
            _ => return refuse("no_region", "No region was read for this request."),
        };
        if let Some(why) = edit.refusal() {
            return refuse("no_region", why);
        }
        let request = text(&args, "request");
        let cat = catalogue_from(&VarDictionary::new());
        match ParamsConversation::new(&cat, &request) {
            Ok(_) => {
                let t = edit.region_text();
                let rows = edit.region().map_or(0, |r| r.rows.len());
                let cells = edit.region().map_or(0, |r| r.cells);
                vdict! {
                    "ok" => true,
                    "request_chars" => request.trim().chars().count() as i64,
                    "region_chars" => t.chars().count() as i64,
                    "region_text" => t.as_str(),
                    "rows" => rows as i64,
                    "cells" => cells as i64,
                }
            }
            Err(why) => refuse("empty_request", why),
        }
    }

    /// F12 fix 8: grant the ONE revise turn of a finished edit request. `preview_json` is the app's own preview
    /// (`region_edit_preview`'s answer without the picture arrays) as JSON text, or empty when none could be made or
    /// the proposal had nothing valid. Rust whitelists it to numbers ([`cartalith_llm::edit_actions::preview_feedback`]),
    /// puts it back as the tool result and re-opens the conversation; the shell then continues through
    /// `prepare_continue`. Answers `{ok: true}` or `{ok: false, code, reason}`. Applies nothing.
    #[func]
    fn edit_revise(&self, preview_json: GString) -> VarDictionary {
        let text = preview_json.to_string();
        let preview: Option<serde_json::Value> = if text.trim().is_empty() { None } else { serde_json::from_str(&text).ok() };
        let mut inner = self.lock();
        let Some(p) = inner.params.as_mut().filter(|p| p.conv.is_edit()) else {
            return refuse("no_conversation", "There is no edit request to revise.");
        };
        match p.conv.revise_after_edit(preview.as_ref()) {
            Ok(()) => vdict! { "ok" => true },
            Err(why) => refuse("cannot_revise", why),
        }
    }

    /// Checks the settings catalogue is complete and the request is not empty, and returns the sizes the panel's "this will send" line shows (`request_chars`, rows offered, groups, and the `shown` block's size when the shell passed one), or a refusal dictionary with a code and a reason. It sends nothing and changes nothing.
    #[func]
    fn params_preview(&self, args: VarDictionary) -> VarDictionary {
        let Some(current) = args.get("current").and_then(|v| v.try_to::<VarDictionary>().ok()) else {
            return refuse("no_params", "No generation settings are readable.");
        };
        let cat = catalogue_from(&current);
        if let Some(p) = cat.problems().first() {
            return refuse("catalogue", &format!("The settings catalogue is incomplete ({p})."));
        }
        let request = text(&args, "request");
        match ParamsConversation::new(&cat, &request) {
            Ok(_) => {
                let mut d = vdict! {
                    "ok" => true,
                    "request_chars" => request.trim().chars().count() as i64,
                    "offered" => cat.rows.len() as i64,
                    "groups" => cat.groups.len() as i64,
                };
                // PC-6: the `shown` block's size, present only when the shell passed it (its source on).
                if let Some(b) = shown_from(&args, true).as_ref().and_then(cartalith_llm::prompt::shown_block) {
                    d.set("shown_chars", b.chars().count() as i64);
                }
                d
            }
            Err(why) => refuse("empty_request", why),
        }
    }

    /// V13 (scope s.5b.2): why Apply may not run now, or `""` when it may. The card
    /// is shown either way; Apply is disabled with this text beside it.
    #[func]
    fn apply_availability(&self, generating: bool, finalized: bool) -> GString {
        GString::from(apply_blocked(generating, finalized).unwrap_or(""))
    }

    /// AC-3: why Apply may not run a `propose_actions` card now, as an array of `{id?, rule, why}`; EMPTY means it
    /// may. `valid` is the card's `valid` array (`action_verdict_dict`), read back by `cartalith_llm::action_run`,
    /// the one copy of the rules. The shell passes a TYPED `Array[Dictionary]` (a plain `Array` is refused by the
    /// engine at the boundary). A missing `route` counts as no route, a missing `session_gated` as gated, a
    /// missing `id` as an empty one: an absent field is never read as permission. Decides only; runs nothing.
    #[func]
    fn action_exec_check(&self, valid: Array<VarDictionary>, session_mode: bool, generating: bool, finalized: bool) -> VarArray {
        let items: Vec<ExecItem> = valid
            .iter_shared()
            .map(|d| {
                let st = |k: &str| d.get(k).and_then(|x| x.try_to::<GString>().ok()).map(|g| g.to_string());
                ExecItem::from_wire(st("id").as_deref(), st("route").as_deref(), d.get("session_gated").and_then(|x| x.try_to::<bool>().ok()))
            })
            .collect();
        let mut out = VarArray::new();
        for r in check_card(&items, &ExecContext { session_mode, generating, finalized }) {
            let mut e = vdict! { "rule" => r.rule.id(), "why" => r.why.as_str() };
            if let Some(i) = &r.id {
                e.set("id", i.as_str());
            }
            out.push(&e.to_variant());
        }
        out
    }

    /// The response head arrived with `status`. A no-op with no prepared reply.
    #[func]
    fn on_head(&self, status: i64) {
        let status = u16::try_from(status).unwrap_or(0);
        if let Some(s) = self.lock().session.as_mut() {
            s.on_head(status);
        }
    }

    /// A body chunk read by the wire; returns the events it completed. Empty with
    /// no prepared reply, after a terminal event, and after `cancel`.
    #[func]
    fn on_chunk(&self, chunk: PackedByteArray) -> Array<VarDictionary> {
        let mut inner = self.lock();
        let events = match inner.session.as_mut() {
            Some(s) => s.on_chunk(chunk.as_slice()),
            None => return Array::new(),
        };
        process(&mut inner, events, true)
    }

    /// The body ended; returns the final events (a clean `done`, or an error for a
    /// stream cut before its end marker).
    #[func]
    fn on_end(&self) -> Array<VarDictionary> {
        let mut inner = self.lock();
        let events = match inner.session.as_mut() {
            Some(s) => s.on_end(),
            None => return Array::new(),
        };
        process(&mut inner, events, true)
    }

    /// The wire failed (refused, reset). `text` is scrubbed of the key here.
    #[func]
    fn on_transport_error(&self, text: GString) -> Array<VarDictionary> {
        let mut inner = self.lock();
        let events = match inner.session.as_mut() {
            Some(s) => s.on_transport_error(&text.to_string()),
            None => return Array::new(),
        };
        process(&mut inner, events, true)
    }

    /// The wire could not CONNECT (refused, unreachable, timed out): like
    /// `on_transport_error` but **never** marked `will_retry`. No server was reached, so
    /// nothing was sent or billed, and a retry would only repeat the wait.
    #[func]
    fn on_connect_error(&self, text: GString) -> Array<VarDictionary> {
        let mut inner = self.lock();
        let events = match inner.session.as_mut() {
            Some(s) => s.on_transport_error(&text.to_string()),
            None => return Array::new(),
        };
        process(&mut inner, events, false)
    }

    /// Stop the reply: no event is returned after this, and `is_cancelled` is true so
    /// the wire thread closes its socket. Idempotent; a no-op with no reply.
    #[func]
    fn cancel(&self) {
        let mut inner = self.lock();
        // A Stop between a retryable error and its retry cancels the retry too.
        inner.retry_pending = false;
        if let Some(s) = inner.session.as_mut() {
            s.cancel();
        }
    }

    /// True once `cancel` was called on the current reply.
    #[func]
    fn is_cancelled(&self) -> bool {
        self.lock().session.as_ref().is_some_and(StreamSession::is_cancelled)
    }

    /// True once the reply produced a terminal event or was cancelled.
    #[func]
    fn is_finished(&self) -> bool {
        self.lock().session.as_ref().is_none_or(StreamSession::is_finished)
    }

    /// Forget the current reply (the next `prepare` does this too).
    #[func]
    fn reset(&self) {
        let mut inner = self.lock();
        inner.session = None;
        inner.retry_pending = false;
        inner.params = None;
        inner.prose = None;
    }

    /// The running token counter: `{calls, calls_reported}` always, `prompt` and
    /// `completion` **only once a server has reported them** (an absent total is
    /// omitted, never `0`), and `max_retries` (the automatic-retry bound, a Rust
    /// constant the shell displays rather than restates).
    #[func]
    fn token_counts(&self) -> VarDictionary {
        let Snapshot { prompt, completion, calls, calls_reported } = counter().snapshot();
        let mut d = vdict! {
            "calls" => calls as i64,
            "calls_reported" => calls_reported as i64,
            "max_retries" => MAX_AUTOMATIC_RETRIES as i64,
        };
        if let Some(p) = prompt {
            d.set("prompt", p as i64);
        }
        if let Some(c) = completion {
            d.set("completion", c as i64);
        }
        d
    }

    /// Whether the opt-in cap (`token_cap`, 0 or negative = off) is reached, for the
    /// panel to explain a disabled Send BEFORE the click: `{ok: true}` or
    /// `{ok: false, code, reason}`. The same check `prepare` makes; with no cap it is
    /// `{ok: true}` whatever the counter holds.
    #[func]
    fn cap_check(&self, token_cap: i64) -> VarDictionary {
        let mut s = cartalith_llm::LlmSettings::off();
        s.token_cap = u64::try_from(token_cap).ok().filter(|n| *n > 0);
        match cartalith_llm::settings::authorize_spend(&s, &counter()) {
            Ok(()) => vdict! { "ok" => true },
            Err(r) => vdict! { "ok" => false, "code" => r.code(), "reason" => r.reason().as_str() },
        }
    }

    /// Zero the counter (the panel's "Reset counter"). Does not touch a reply in flight.
    #[func]
    fn reset_token_counts(&self) {
        counter().reset();
    }

    /// Record `prompt` and `completion` tokens as if a reply had reported them, for
    /// the probes only (a probe cannot make a real server report). A negative number
    /// is ignored, never recorded as 0. Not used by the shell proper.
    #[func]
    fn debug_record_usage(&self, prompt: i64, completion: i64) {
        counter().record(&cartalith_llm::Usage {
            prompt_tokens: u64::try_from(prompt).ok(),
            completion_tokens: u64::try_from(completion).ok(),
            total_tokens: None,
        });
    }

    // ------------------------------------------------------------------
    // Grounded place prose (LLM-11). Every function below is PURE: it reads only what the shell
    // passes in, borrows no `WorldGen`, writes nothing and opens no socket. The shell
    // (`llm_place_facts.gd`) is the only code that reads the engine and the Vault.
    // ------------------------------------------------------------------

    /// The 25 km radius, the neighbour cap and the lattice spacing the facts use, so the shell
    /// and the probes never hard-code a second copy: `{radius_km, max_neighbours, lattice_km,
    /// max_notes, max_note_chars, max_reads}`.
    #[func]
    fn place_limits(&self) -> VarDictionary {
        vdict! {
            "radius_km" => cartalith_llm::place_facts::RADIUS_KM,
            "max_neighbours" => cartalith_llm::place_facts::MAX_NEIGHBOURS as i64,
            "lattice_km" => cartalith_llm::place_facts::LATTICE_STEP_KM,
            "max_notes" => cartalith_llm::place_vault::MAX_NOTES as i64,
            "max_note_chars" => cartalith_llm::place_vault::MAX_NOTE_CHARS as i64,
            "max_reads" => cartalith_llm::place_vault::MAX_READS as i64,
        }
    }

    /// The neighbours the facts will list, from a minimal raw object
    /// (`{world, place_index, settlements}` as JSON text): `{ok, within, indices, omitted,
    /// unavailable?}`. `indices` are the kept settlements' list indices, nearest first, so the shell
    /// reads their details and nothing else.
    #[func]
    fn place_neighbours(&self, raw_json: GString) -> VarDictionary {
        let Ok(raw) = serde_json::from_str::<serde_json::Value>(&raw_json.to_string()) else {
            return vdict! { "ok" => false, "reason" => "The place data could not be read." };
        };
        let sel = cartalith_llm::place_facts::select_neighbours(&raw);
        let mut idx = PackedInt32Array::new();
        for n in &sel.kept {
            idx.push(n.index as i32);
        }
        let omitted: PackedStringArray = sel.omitted.iter().map(|n| GString::from(n.name.as_str())).collect();
        let mut d = vdict! { "ok" => sel.unavailable.is_none(), "within" => sel.within as i64 };
        d.set("indices", &idx);
        d.set("omitted", &omitted);
        if let Some(u) = &sel.unavailable {
            d.set("unavailable", u.as_str());
        }
        d
    }

    /// The lattice of cells to read with `sample_cell`, flat `[x0, y0, x1, y1, ...]` (empty when
    /// the cell size is unknown). Anchored on `(cx, cy)`; see `place_facts::sample_points`.
    #[func]
    fn place_sample_points(&self, cx: i64, cy: i64, cell_km: f64, gw: i64, gh: i64, wrap_x: bool) -> PackedInt32Array {
        let mut out = PackedInt32Array::new();
        for (x, y) in cartalith_llm::place_facts::sample_points(cx, cy, cell_km, gw, gh, wrap_x) {
            out.push(x as i32);
            out.push(y as i32);
        }
        out
    }

    /// Rank the Vault notes worth reading, from a JSON plan input (see `place_vault::plan`):
    /// `{ok, candidates: [{rel, why, detail}]}` best first, at most `max_reads`.
    #[func]
    fn place_vault_plan(&self, input_json: GString) -> VarDictionary {
        let Ok(input) = serde_json::from_str::<serde_json::Value>(&input_json.to_string()) else {
            return vdict! { "ok" => false, "reason" => "The Vault plan could not be read." };
        };
        let cands = cartalith_llm::place_vault::plan(&input);
        let mut arr: Array<VarDictionary> = Array::new();
        for c in &cands {
            arr.push(&vdict! { "rel" => c.rel.as_str(), "why" => c.why.label(), "detail" => c.detail.as_str() });
        }
        let mut d = vdict! { "ok" => true };
        d.set("candidates", &arr);
        d
    }

    /// Build the facts and the bundle `prepare` takes as `place_bundle`. `raw_json` is the shell's
    /// gathered object (see `place_facts` module docs); `vault_read_json` is `[{rel, why, detail,
    /// text}]` for the notes the shell read (`[]` when none or not allowed); `own_note_text` is the
    /// place's existing note; `vault_allowed` is the user's "named Vault notes" setting.
    /// Returns `{ok, bundle, facts_json, text, sections, chars, truncated, not_available,
    /// neighbours_listed, neighbours_within, vault_titles, vault_withheld, corpus}`.
    #[func]
    fn place_bundle(&self, raw_json: GString, vault_read_json: GString, own_note_text: GString, vault_allowed: bool) -> VarDictionary {
        let Ok(raw) = serde_json::from_str::<serde_json::Value>(&raw_json.to_string()) else {
            return vdict! { "ok" => false, "reason" => "The place data could not be read." };
        };
        let read = serde_json::from_str::<serde_json::Value>(&vault_read_json.to_string()).unwrap_or(serde_json::Value::Null);
        let facts = cartalith_llm::place_facts::build(&raw);
        // Notes are selected only when the user's setting allows them; otherwise none is touched.
        let notes = if vault_allowed { cartalith_llm::place_vault::select(&read) } else { Default::default() };
        let b = cartalith_llm::place_facts::bundle(&facts, &notes, &own_note_text.to_string(), vault_allowed);
        let mut d = vdict! {
            "ok" => true,
            "bundle" => b.to_string().as_str(),
            "facts_json" => facts.json.to_string().as_str(),
            "text" => facts.text.as_str(),
            "chars" => facts.summary.chars as i64,
            "neighbours_listed" => facts.summary.neighbours_listed as i64,
            "neighbours_within" => facts.summary.neighbours_within as i64,
            "vault_withheld" => notes.withheld as i64,
            "corpus" => b["corpus"].as_str().unwrap_or(""),
        };
        d.set("sections", &place_sections_array(&facts.summary.sections));
        let mut trunc = facts.summary.truncated.clone();
        trunc.extend(notes.truncated.iter().cloned());
        d.set("truncated", &string_array(&trunc));
        let na: PackedStringArray = facts.summary.not_available.iter().map(|(i, r)| GString::from(format!("{i}: {r}").as_str())).collect();
        d.set("not_available", &na);
        let titles: PackedStringArray = notes.sent.iter().map(|n| GString::from(n.title.as_str())).collect();
        d.set("vault_titles", &titles);
        d
    }

    /// The grounding check (LLM-11): compare `reply` with `corpus` (the bundle's `corpus`) and
    /// return `{numbers_matched, numbers_approx: [[written, fact]], numbers_unverified,
    /// names_matched, names_unverified, flavour, numbers_checked, names_checked, unverified}`.
    /// Pure; blocks and edits nothing.
    #[func]
    fn grounding_check(&self, reply: GString, corpus: GString) -> VarDictionary {
        let g = cartalith_llm::grounding::check(&reply.to_string(), &corpus.to_string());
        let mut approx: Array<VarArray> = Array::new();
        for (w, f) in &g.numbers_approx {
            let mut a = VarArray::new();
            a.push(&Variant::from(w.as_str()));
            a.push(&Variant::from(f.as_str()));
            approx.push(&a);
        }
        let mut d = vdict! {
            "numbers_checked" => g.numbers_checked as i64,
            "names_checked" => g.names_checked as i64,
            "unverified" => g.unverified() as i64,
        };
        d.set("numbers_matched", &string_array(&g.numbers_matched));
        d.set("numbers_approx", &approx);
        d.set("numbers_unverified", &string_array(&g.numbers_unverified));
        d.set("names_matched", &string_array(&g.names_matched));
        d.set("names_unverified", &string_array(&g.names_unverified));
        d.set("flavour", &string_array(&g.flavour));
        d
    }

    /// The text a note receives when the user clicks Save: `existing` with the
    /// model-generated block appended, as `{ok, text}` or `{ok: false, reason}`.
    /// Pure; **writes nothing**. The caller passes the result to
    /// `vault_write_file(rel, text, expect_hash)` from a click handler, and only
    /// there. `date` is `YYYY-MM-DD`, supplied by the shell.
    #[func]
    fn compose_note(&self, existing: GString, model: GString, date: GString, prose: GString) -> VarDictionary {
        match model_generated_block(&model.to_string(), &date.to_string(), &prose.to_string()) {
            Ok(block) => vdict! { "ok" => true, "text" => append_block(&existing.to_string(), &block).as_str() },
            Err(e) => {
                let code = match e {
                    NoteError::EmptyProse => "empty",
                    NoteError::TooLong => "too_long",
                };
                vdict! { "ok" => false, "code" => code, "reason" => e.reason() }
            }
        }
    }
}
