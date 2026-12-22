# The assistant on Claude Opus 5.6 and Sonnet 5.6: what breaks (report, 2026-12-22)

The owner asked for a report only (Ruling LC item 23). No app code changed and no request was sent. Read at the code on
`15d7de5d1`; the API facts are from Anthropic's migration guides for Opus 5.6 and Sonnet 5.6, read the same day
(`platform.claude.com/docs/en/models/opus-5-6/migration-guide`, `.../sonnet-5-6/migration-guide`).

**In one line:** both models should accept our requests as they are, except perhaps in a tool loop (finding 2), but short
replies can be cut off and a declined request goes unexplained. Findings 1 to 3 already apply to Sonnet 5.5.

| | Opus 5.6 | Sonnet 5.6 | Sonnet 5.5 (shipped today) |
|---|---|---|---|
| Model ID | `claude-opus-5-6` | `claude-sonnet-5-6` | `claude-sonnet-5-5` |
| Price, in / out per million tokens | $4 / $20 | $2 / $10 | $2 / $10 |
| Default effort | medium | medium | high |
| Thinking | always on | always on | on by default |

## Findings

| # | What | Where | Effect | Proposed change |
|---|---|---|---|---|
| 0 | `External` ships with a preset model | `profiles.rs::builtin_profiles`, its test, `_llmprofiles_probe.gd`, `LLM_ASSISTANT_SCOPE.md` §5g | The owner's decision: **no default, the user chooses** | Ship an empty model; ask for one before the first send, with the live model list (`models` wires) to pick from. An empty model is refused today with "model is empty". Saved profiles keep their model |
| 1 | The reply limit is 1 024 tokens by default (16 to 8 192) | `llm_stream.rs`: `DEFAULT_MAX_TOKENS`, `PARAMS_MAX_TOKENS`, `MAX_TOKENS_RANGE` | Thinking counts toward the limit, so a reply or a tool call can be cut off or stay empty | A larger limit on the Anthropic wire, or one that adds room for thinking; keep the small one for local models |
| 2 | Thinking blocks are dropped when a tool result goes back | `anthropic.rs`: decoder ignores `thinking_delta` and `signature_delta`; `build_messages_request` rebuilds the assistant turn from text and `tool_use` | The guide says to return the assistant message as received, and that edited or partly dropped blocks give a 400. We drop them all; whether that is refused or only costs quality is **not verified** | Keep the blocks with their signature for the running tool loop and send them back unchanged, in place |
| 3 | A declined request is not explained | `llm_assistant_window.gd::_on_finished` handles only `length`; `normalise_stop_reason` passes `refusal` through | The user sees an empty or half answer | Say that the model declined, with the category if given. A fallback model is the user's choice, not automatic: it is their key and money |
| 4 | Effort is never sent | `build_messages_request` | 5.6 models run at `medium` where Sonnet 5.5 ran at `high` | An effort choice in the profile, sent as `output_config.effort` |
| 5 | Data retention | the user's account | Opus 5.6 returns a 400 for some zero-data-retention accounts | Show the provider's message; name the cause in the help text |

**Checked and fine:** no forced tool choice, no sampling settings, no prefilled reply, no thinking budget, no fast mode.
Content blocks are read by type, not by position. All tool results of a turn go back in one message.

**Not checked:** a live call (it needs a key and costs money); whether an edited catalogue between turns changes the tools
or the system text, which matters once thinking blocks are sent back; the assistant's prompts against the 5.6 prompting
guide. `tests/fixtures/models_anthropic_live_2026-10-26.json` is a recording and stays as it is.

**Size:** 0, 1 and 3 are small. 2 and 4 are medium, and 2 should be proven with one live tool loop.
