//! AC-2's model-in-the-loop CHECK with the REAL local model (owner rule: no mock models for new checks):
//! a handful of single runs through the real `ParamsConversation` over the real registry and the real
//! shell rows, against LM Studio's OpenAI-compatible server, decoded by the crate's own `StreamSession`.
//!
//! `#[ignore]`: it needs LM Studio running on the owner's PC. It is NOT part of `cargo test`.
//!
//!   lms server start --port 1234
//!   lms load qwen3.8-27b --gpu max -c 8192 --parallel 1 -y            (ROCm only, never Vulkan)
//!   AC2_LIVE_OUT=<file> cargo test -p cartalith-godot --test params_it ac2_live:: -- --ignored --nocapture
//!
//! `AC2_LIVE_MODEL` (default `qwen3.8-27b`) and `AC2_LIVE_ADDR` (default `127.0.0.1:1234`) override. It
//! sends ONLY the catalogue tools' conversation (no world is open, so the world lookups answer "not
//! available"), applies nothing, and writes a transcript (each request's size, the server's own
//! `prompt_tokens`, each tool call and its answer) to `AC2_LIVE_OUT`.
//!
//! The wire is plain HTTP/1.1 over `std::net` to a loopback address; it lives in this test file because
//! `cartalith-llm` must not be able to open a socket (`tests/llm_it/no_network.rs`).
#![allow(dead_code)]

// Ruling KH (test trim): `params` is compiled once, in this binary's main.rs, from `params.rs`.
use crate::params;
// Ruling KH (test trim): `param_catalogue` is compiled once, in this binary's main.rs, from `param_catalogue.rs`.
use crate::param_catalogue;

use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use cartalith_llm::action_tools::{ActionVerdict, check_budget, estimate_prompt_tokens};
use cartalith_llm::actions::{ActionCatalogue, ShellFacts};
use cartalith_llm::catalogue::{Catalogue, PValue};
use cartalith_llm::openai::{MaxTokensField, Thinking, build_chat_request};
use cartalith_llm::params_flow::{IncomingCall, ParamsConversation, Step};
use cartalith_llm::presets::ApiStyle;
use cartalith_llm::query::{EcologyFacts, Fact, SampleFacts, SummaryFacts, WorldFacts};
use cartalith_llm::stream::StreamSession;
use cartalith_llm::view_actions::ViewCatalogue;
use cartalith_llm::{Event, Usage};
use serde_json::{Value, json};

/// The path of `rel` under `cartalith-native`, found from this crate's manifest directory.
fn repo(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(rel)
}

/// The settings catalogue over the app's own defaults, as the shell builds it.
fn params_catalogue() -> Catalogue {
    let d = params::defaults();
    param_catalogue::build(&|k| {
        params::get(&d, k).map(|v| match v {
            params::Value::Bool(b) => PValue::Bool(b),
            params::Value::Num(n) => PValue::Num(n),
        })
    })
}

/// No world is open in this harness: every world lookup says so (never a guess).
struct NoWorld;
impl WorldFacts for NoWorld {
    /// Unavailable, with a reason: a missing fact is never a plausible figure.
    fn ecology(&self) -> Fact<EcologyFacts> {
        Fact::Unavailable("no world is open in this check".into())
    }
    /// Unavailable, with a reason (see `ecology`).
    fn sample(&self, _x: i64, _y: i64) -> Fact<SampleFacts> {
        Fact::Unavailable("no world is open in this check".into())
    }
    /// Unavailable, with a reason (see `ecology`).
    fn summary(&self) -> Fact<SummaryFacts> {
        Fact::Unavailable("no world is open in this check".into())
    }
}

/// View facts of a real world, as the shell reports them: the ten layers with their states, the presets,
/// the ten curated windows (the same scan the real-row tests use).
fn view() -> ViewCatalogue {
    let ids = ["settlements", "roads", "sea_routes", "urban_layouts", "landmarks", "coast", "territory", "provinces", "conflict", "labels"];
    let layers: Vec<Value> = ids.iter().map(|i| json!({"id": i, "label": i.replace('_', " "), "on": true})).collect();
    ViewCatalogue::from_json(&json!({
        "layers": layers,
        "presets": [{"id": "natural_vibrant", "label": "Natural Vibrant", "on": true}, {"id": "antique_parchment", "label": "Antique Parchment", "on": false}],
        "windows": [{"id": "factions", "label": "Factions"}, {"id": "vault", "label": "Markdown vault"}, {"id": "journey_planner", "label": "Journey planner"},
                    {"id": "timeline", "label": "Timeline"}, {"id": "shortcuts", "label": "Keyboard shortcuts"}],
        "camera": {"w": 2048, "h": 1311, "zoom_min": 0.4, "zoom_max": 64.0, "zoom_now": 1.0},
        "withheld": {"set_landmark_filter": "This world carries no landmarks to filter."}
    }))
    .unwrap()
}

/// Decodes an HTTP/1.1 chunked body: each chunk is a hex length (an optional `;extension` is ignored), CRLF, that many bytes, CRLF, ending at a zero-length chunk.
/// Never encodes "no value" as a plausible one: an unparsable length, a chunk cut short, a missing CRLF after the data, or a body that ends without its zero-length chunk is an `Err`, so a garbled or truncated reply fails the harness loudly instead of passing as a short complete one (the old reading took a bad length as 0 and ended the body there).
fn dechunk(mut b: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let p = b.windows(2).position(|w| w == b"\r\n").ok_or("chunked body ended without its zero-length chunk")?;
        let line = std::str::from_utf8(&b[..p]).map_err(|_| "chunk length line is not UTF-8".to_string())?;
        let hex = line.split(';').next().unwrap_or("").trim();
        let n = usize::from_str_radix(hex, 16).map_err(|e| format!("unparsable chunk length {hex:?}: {e}"))?;
        if n == 0 {
            return Ok(out);
        }
        let end = (p + 2).checked_add(n).ok_or("chunk length overflows")?;
        if b.len() < end + 2 || &b[end..end + 2] != b"\r\n" {
            return Err(format!("chunk of {n} bytes is cut short or lacks its closing CRLF"));
        }
        out.extend_from_slice(&b[p + 2..end]);
        b = &b[end + 2..];
    }
}

/// One POST; returns (status, body).
pub(super) fn post(addr: &str, path: &str, body: &[u8]) -> (u16, Vec<u8>) {
    let mut s = TcpStream::connect(addr).expect("LM Studio is not listening; start it with `lms server start --port 1234`");
    s.set_read_timeout(Some(Duration::from_secs(240))).unwrap();
    let head = format!("POST {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
    s.write_all(head.as_bytes()).unwrap();
    s.write_all(body).unwrap();
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).ok();
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").expect("no response head");
    let head = String::from_utf8_lossy(&raw[..split]).to_lowercase();
    let status: u16 = head.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
    let body = &raw[split + 4..];
    (status, if head.contains("transfer-encoding: chunked") { dechunk(body).expect("garbled chunked reply from LM Studio") } else { body.to_vec() })
}

/// One conversation's record: the request, a log of each step, the number of requests, the peak prompt tokens the server reported and the peak the app's own estimate gave, and the outcome in words.
struct Run {
    request: String,
    log: Vec<String>,
    requests: usize,
    peak_prompt_tokens: u64,
    peak_estimate: u32,
    outcome: String,
}

/// Runs one request against the loaded model: builds the real conversation (queries, view and actions) and posts each turn until the card proposes or the turn cap ends it. Applies nothing.
fn run_one(addr: &str, model: &str, request: &str, cat_actions: &ActionCatalogue, cat: &Catalogue) -> Run {
    let mut conv = ParamsConversation::new(cat, request)
        .unwrap()
        .with_queries(cat, true)
        .with_view(cat, Some(view()))
        .with_actions(cat, Some(cat_actions.clone()));
    let mut r = Run { request: request.into(), log: vec![], requests: 0, peak_prompt_tokens: 0, peak_estimate: 0, outcome: String::new() };
    for _turn in 0..6 {
        let req = conv.request(cat, model, 1024, MaxTokensField::MaxTokens, true, Thinking::ReasoningEffortNone);
        let est = estimate_prompt_tokens(&req);
        r.peak_estimate = r.peak_estimate.max(est);
        if let Err(why) = check_budget(&req, 8192) {
            r.outcome = format!("REFUSED BY THE GUARD: {why}");
            return r;
        }
        let http = build_chat_request("http://127.0.0.1:1234/v1", None, &req).unwrap();
        r.requests += 1;
        let t0 = Instant::now();
        let (status, body) = post(addr, "/v1/chat/completions", &http.body);
        let mut sess = StreamSession::for_style(ApiStyle::OpenAiCompatible, &req.tools, None).with_max_tokens(req.max_tokens);
        sess.on_head(status);
        let mut events = sess.on_chunk(&body);
        events.extend(sess.on_end());
        let (mut text, mut calls, mut usage) = (String::new(), Vec::new(), Usage::default());
        for e in events {
            match e {
                Event::TextDelta(t) => text.push_str(&t),
                Event::ToolCall { id, name, arguments } => calls.push(IncomingCall { id, name, arguments }),
                Event::Usage(u) => usage = u,
                Event::Error(e) => {
                    r.outcome = format!("WIRE ERROR: {e:?}");
                    return r;
                }
                Event::Done { .. } => {}
            }
        }
        let pt = usage.prompt_tokens.unwrap_or(0);
        r.peak_prompt_tokens = r.peak_prompt_tokens.max(pt);
        r.log.push(format!(
            "request {}: {} bytes, server prompt_tokens {:?}, estimate {est}, completion {:?}, {:.1}s; calls: {}",
            r.requests,
            http.body.len(),
            usage.prompt_tokens,
            usage.completion_tokens,
            t0.elapsed().as_secs_f64(),
            calls.iter().map(|c| format!("{}({})", c.name, c.arguments)).collect::<Vec<_>>().join(" ; ")
        ));
        match conv.on_reply(cat, &text, calls) {
            Step::Continue => {
                if conv.has_pending() {
                    conv.answer_pending(cat, &NoWorld);
                }
                if let Some(m) = conv.messages().last() {
                    r.log.push(format!("  answer: {}", m.content.chars().take(300).collect::<String>()));
                }
            }
            Step::ActionProposal(v) => {
                r.outcome = format!("PROPOSAL: {}", verdict_text(&v));
                // AC-3: what Apply would be allowed to do with this card, idle and in Session mode.
                let items: Vec<cartalith_llm::action_run::ExecItem> = v.valid.iter().map(|a| cartalith_llm::action_run::ExecItem::from_wire(Some(&a.id), Some(a.route.as_str()), Some(a.session_gated))).collect();
                let ctx = cartalith_llm::action_run::ExecContext { session_mode: false, generating: false, finalized: false };
                let idle: Vec<String> = cartalith_llm::action_run::check_card(&items, &ctx).iter().map(|x| x.rule.id().to_owned()).collect();
                let sess: Vec<String> = cartalith_llm::action_run::check_card(&items, &cartalith_llm::action_run::ExecContext { session_mode: true, ..ctx }).iter().map(|x| format!("{}:{}", x.id.clone().unwrap_or_default(), x.rule.id())).collect();
                r.log.push(format!("  AC-3 check_card idle: {idle:?}; in Session mode: {sess:?}; routes {:?}", v.valid.iter().map(|a| a.route.as_str()).collect::<Vec<_>>()));
                return r;
            }
            Step::ActionRetry(v) => r.log.push(format!("  refused (retry): {}", verdict_text(&v))),
            Step::Answer(t) => {
                r.outcome = format!("ANSWERED IN WORDS: {}", t.chars().take(300).collect::<String>());
                return r;
            }
            other => {
                r.outcome = format!("OTHER: {other:?}").chars().take(400).collect();
                return r;
            }
        }
    }
    r.outcome = "no proposal within the turn cap".into();
    r
}

/// The card's verdict as one line: the valid ids with their arguments, the rejections with their rule and the first 80 characters of why, and the structural refusal if any.
fn verdict_text(v: &ActionVerdict) -> String {
    let valid: Vec<String> = v.valid.iter().map(|c| format!("{} {}", c.id, serde_json::Value::Object(c.args.clone()))).collect();
    let rej: Vec<String> = v.rejected.iter().map(|r| format!("{:?} {}: {}", r.id, r.rule.id(), r.why.chars().take(80).collect::<String>())).collect();
    format!("valid [{}] rejected [{}] structural {:?}", valid.join(", "), rej.join(", "), v.structural.as_ref().map(|s| (s.0.id(), s.1.clone())))
}

/// Protects: nothing by assertion. An `#[ignore]`d live run that needs LM Studio with the named model loaded: it runs the AC-2 requests against the real model and prints what each one did, for reading.
#[test]
#[ignore = "needs LM Studio with qwen3.8-27b loaded on 127.0.0.1:1234 (ROCm only)"]
fn live_runs_with_the_real_local_model() {
    let addr = std::env::var("AC2_LIVE_ADDR").unwrap_or_else(|_| "127.0.0.1:1234".into());
    let model = std::env::var("AC2_LIVE_MODEL").unwrap_or_else(|_| "qwen3.8-27b".into());
    let cat = params_catalogue();
    let facts = ShellFacts::from_json_text(&fs::read_to_string(repo("crates/cartalith-llm/tests/fixtures/ac1_shell_facts_2026-10-31.json")).unwrap()).unwrap();
    let mut facts = facts;
    // The 2026-10-31 fixture predates the selection facts; a world of 212 settlements is what the AC-3 probe reports.
    facts.settlements = Some(212);
    facts.can_select_back = Some(true);
    let actions = ActionCatalogue::build(Some(&cat), Some(&view()), &facts);
    let prompts: Vec<String> = std::env::var("AC2_LIVE_PROMPTS")
        .map(|s| s.split('|').map(str::to_owned).collect())
        .unwrap_or_else(|_| vec!["turn off the coast layer".into(), "open the faction roster".into(), "what can I do with the vault?".into()]);
    let mut out = String::new();
    for p in &prompts {
        let r = run_one(&addr, &model, p, &actions, &cat);
        out.push_str(&format!("### {}\nrequests {}, peak server prompt_tokens {}, peak estimate {}\n", r.request, r.requests, r.peak_prompt_tokens, r.peak_estimate));
        for l in &r.log {
            out.push_str(l);
            out.push('\n');
        }
        out.push_str(&format!("OUTCOME: {}\n\n", r.outcome));
        eprintln!("{}", out.lines().rev().take(r.log.len() + 3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n"));
    }
    if let Ok(f) = std::env::var("AC2_LIVE_OUT") {
        fs::write(f, &out).unwrap();
    }
    println!("{out}");
}

/// Protects: the harness against a garbled reply passing as a short complete one: well-formed chunks decode (with a chunk extension), and an unparsable length, a truncated chunk and a body missing its zero-length chunk are each an error, never an empty or partial `Ok`.
#[test]
fn dechunk_rejects_garbled_bodies() {
    assert_eq!(dechunk(b"5\r\nhello\r\n3;x=1\r\nabc\r\n0\r\n\r\n").unwrap(), b"helloabc");
    assert!(dechunk(b"5\r\nhello\r\nZZ\r\nabc\r\n0\r\n\r\n").is_err(), "an unparsable length must not read as the end of the body");
    assert!(dechunk(b"5\r\nhel").is_err(), "a truncated chunk must not read as complete");
    assert!(dechunk(b"5\r\nhello\r\n").is_err(), "a body with no zero-length chunk must not read as complete");
}
