# Development Roadmap

## Phase 1 — Core client (v0.1) — ✅ Complete (2026-07-04)

Client/builder/config, retries, SSE streaming, errors, pagination, and the
core resources: chat, embeddings, models, moderations, legacy completions,
images, files, audio. 45 tests, reviewed.

## Phase 2 — Full surface parity (v0.2) — ✅ Complete (2026-07-04)

Multimodal content parts, batches, resumable uploads, fine-tuning, vector
stores, assistants beta v2, webhook verification, Azure OpenAI mode, realtime
WebSockets. 118 tests, clippy clean.

## Phase 3 — Responses API (v0.3) — ✅ Complete (2026-07-05)

`/v1/responses` resource: create/create_stream, retrieve/retrieve_stream
(background-mode resumable streaming), delete, cancel, `input_items` cursor
pagination. Typed input/tool unions, `Response`/`OutputItem`, ~12 typed stream
events + `Unknown` catch-all. See `docs/upstream-sync.md` for what's
intentionally not ported (`parse()`, Responses-over-WebSocket).

## Phase 4 — Upstream sync to openai-python v3.40 (v0.4) — ✅ Complete (2026-10-28)

Baseline moved from openai-python v2.44.0 to v3.40.0. Added Responses
`compact`/`count_input_tokens`, Conversations, stored chat completions, and
typed reasoning and prompt-cache fields. Breaking changes and security fixes
are listed in the v0.4.0 changelog entry; see `docs/upstream-sync.md`.

## Phase 5 — Upstream sync to openai-python v3.69 (v0.6) — ✅ Complete (2026-12-16)

Baseline moved from v3.40.0 to v3.69.1. Added the `au`/`in`/`jp` data
residency regions, Responses `background_options`/`image`/`storage_routing`,
new compact fields, persistent reasoning, and image output formats. Upstream's
new beta agents, admin, and Responses media surfaces are deferred; see
`docs/upstream-sync.md`.

## Future (unscheduled)

- Assistants streaming runs (SSE `AssistantStreamEvent`).
- Fully-typed realtime event enums (currently `serde_json::Value` + typed constructors).
- Vector store / run poll helpers (`create_and_poll`).
- Typed webhook event union.
- Retry observer callbacks (`on_retry` / `on_call_finished`).
- Deferred upstream surfaces: webhook endpoint management, audio
  voices/consents, decisions, safety, content provenance, ChatKit. Full list
  in `docs/upstream-sync.md`.
