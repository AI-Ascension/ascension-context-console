<!-- showcase:banner:start -->
<p align="center">
  <img src="docs/images/banner.png" alt="ascension-context-console by AI Ascension" width="100%">
</p>
<!-- showcase:banner:end -->

<!-- showcase:nav:start -->
**AI Ascension** · [All repositories](https://github.com/AI-Ascension) · [Docs](docs/) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)
<!-- showcase:nav:end -->

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/AI-Ascension/.github/main/profile/assets/banner-dark.svg">
  <img alt="AI-Ascension — Inspect how AI requests to a game get fenced, one Rust contract at a time. Bounded runtime host trace confirmed. Deterministic tests: confirmed." src="https://raw.githubusercontent.com/AI-Ascension/.github/main/profile/assets/banner-light.svg" width="100%">
</picture>

# Ascension Context Console

## About

Inspect and edit the bounded context prepared for AI decisions. This Rust workspace validates
snapshot manifests and lifecycle events, serves scoped read projections, and provides controlled
draft, preview, pause, commit, and explicit resume workflows. Its browser fixture presents the
same synthetic data. The repository also contains additive context-memory and provider-session
facades. The checkout contains the Phase 1 snapshot/event reader and its Phase 2 extension, which
adds immutable provider-specific previews and an opt-in encrypted durable journal with recovery.

The harness owns request assembly, capture records, provider boundaries, control authority, and
decision lineage. This repository owns bounded validation, bounded retention, scoped control APIs
and CLIs, and browser presentation. The console does not call a provider or start a game, submit a
game action, expose provider-internal instructions or reasoning, compact or retrieve context, or
manipulate game state. A commit changes only a future prepared context revision; it does not start
inference or resume a run. Notes are attributed model-visible data, not host authority.
Comparisons are local read operations.

The companion capture seam lives in the accepted `AI-Ascension/sts2-harness` source tree. Capture
failures are bounded and fail-soft for the producer, and the default mode is off
([`policy.toml`](policy.toml)). Its Astra and Ollama bridge runs used synthetic fake downstreams
([`docs/EVIDENCE.md`](docs/EVIDENCE.md)).

## Install

Install Rust 1.97.1, including the `rustfmt` and `clippy` components listed in
[`rust-toolchain.toml`](rust-toolchain.toml). From the repository root, build with the locked
workspace dependencies:

```text
cargo build --workspace --locked
```

The workspace includes `context-reader`, `context-service`, and `repo-policy`. Phase 1 supports
Linux source builds with Rust 1.97.1 ([`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)). The
browser fixture is static and can be served with Python; it reads only the checked-in synthetic
bundle.

## Quick Start

Run the offline reader against a checked-in snapshot, then run the synthetic service demonstrations:

```text
cargo run --locked --package context-reader -- fixtures/synthetic/snapshot.json
cargo run --locked --package context-service --bin context-console -- demo
cargo run --locked --package context-service --bin context-console -- phase2-demo
cargo run --locked --package context-service --bin context-console -- phase3-cli capabilities
cargo run --locked --package context-service --bin context-console -- phase4-cli capabilities
```

The reader also accepts JSON from standard input:

```text
cat fixtures/synthetic/snapshot.json | cargo run --locked --package context-reader --
```

These commands use local synthetic data. They make no provider or game calls and do not establish
live capture, production storage, or native-platform behavior.

## Usage

### Inspect snapshots and events

`context-reader` validates a bounded snapshot and prints its projection. `context-console demo`
ingests a CLI-boundary snapshot and a metadata-only snapshot, appends seven allowlisted lifecycle
events, issues a short-lived in-memory read capability, and makes an authenticated in-process GET.
The demo reports the snapshot IDs, retained event count, API status, and zero provider calls and
game launches. `inspect` accepts a snapshot path:

```text
cargo run --locked --package context-service --bin context-console -- inspect fixtures/valid/snapshot-cli.json
```

The read API provides scoped snapshot, component, event, and local comparison routes. Requests
require an in-memory bearer capability and exact `Host`; when configured, they also require the
exact `Origin`. The listener helper binds to `127.0.0.1`. It has no wildcard CORS or URL fetch.
See [`docs/API.md`](docs/API.md) for routes and request boundaries.

### Edit and control context

`phase2-demo` creates a draft, builds exploratory and applicable previews, pauses at a validated
boundary, commits while held, and resumes explicitly. For a local encrypted SQLite fixture, start
with:

```text
STORE=/tmp/context-control.sqlite
cargo run --locked --package context-service --bin context-console -- phase2-cli init "$STORE"
cargo run --locked --package context-service --bin context-console -- phase2-cli capabilities "$STORE"
cargo run --locked --package context-service --bin context-console -- phase2-cli eligible "$STORE"
cargo run --locked --package context-service --bin context-console -- phase2-cli draft-create "$STORE"
```

Pipe a bounded typed patch to `draft-edit` so note text is not placed in process arguments. The
CLI supports include, exclude, pin, unpin, note, objective, and restore operations. Use `preview`,
`pause`, `commit`, and `resume` with the returned IDs. `draft-show`, `preview-show`, `revisions`,
`events`, and `command` read authoritative state after a lost response. `phase2-cli --help` lists
every operation.

Eligible content is redacted by default. Show it with `eligible "$STORE" --include-content` after
setting `CONTEXT_CONSOLE_CONTENT_TOKEN=fixture-content-token`. Objective edits require
`CONTEXT_CONSOLE_OBJECTIVE_TOKEN=fixture-objective-token`. The fixture tokens and key are local test
values, not a production authentication boundary. Standalone commands use the persisted operator
epoch. Controller-owned recovery increments the epoch and invalidates old continuation previews.

CLI output uses `ascension.context-control.cli-result.v1`. Exit codes are 0 for completed or
accepted commands, 2 for usage or validation, 3 for stale or conflicting state, 4 for denied
operations, and 5 when the durable store is unavailable. See [`docs/USAGE.md`](docs/USAGE.md) and
[`docs/MIGRATION.md`](docs/MIGRATION.md) for the full command and recovery details.

The integrated fixture serves the Phase 2 control API under
`/v2/runs/:run_id/context-control/`. Its encrypted SQLite journal is opt-in and successful
mutations are persisted transactionally; the pure `phase2-demo` remains in memory. The fixture
uses separate editor and objective capabilities, exact loopback Origin and CSRF checks, bounded
strict JSON, draft compare-and-swap versions, immutable previews, and idempotent command receipts.
It invokes no provider or game.

The non-demo `HarnessBackedContextService` is a typed composition for Studio consumers. It takes an
injected `HarnessOwnerPort` and opaque owner-auth reference, intersects advertised capabilities,
and delegates draft/CAS, pin/note/objective, deterministic preview, held commit, explicit resume,
and receipt reads. Scoped grants, Host/Origin/CSRF proofs, expiry and revocation, foreign-reference
fencing, metadata redaction, and stable unavailable/denied/stale/unknown outcomes are checked
before forwarding mutations. It has no provider or game credential, arbitrary upstream URL, or
scheduler; capture is off by default. The invocation binding in `sts2-harness#100` is complete.
Durable owner delivery and live Harness process acceptance are tracked in `sts2-harness#391`, so
real owner integration remains an external gate. The target's recording-owner tests are synthetic.
Details are in
[`docs/HARNESS_FACADE.md`](docs/HARNESS_FACADE.md) and the schemas under
[`contracts/context-control`](contracts/context-control).

### Context memory and provider sessions

The additive `ascension.context-memory.*.v1` contracts are under
[`contracts/context-memory`](contracts/context-memory). The harness owns source admission,
causal and revocation filtering, retrieval, extraction, summary-job review, selection, and policy.
This target exposes an authenticated `/v3/memory` facade and operator views. Memory is disabled by
default, and the target invokes no provider, game, process, URL, or second scheduler. The integrated
fixture's read-only routes are:

```text
GET  /v3/memory/capabilities
GET  /v3/memory/status
POST /v3/memory/search
```

The matching CLI commands are:

```text
cargo run --locked --package context-service --bin context-console -- phase3-cli capabilities
cargo run --locked --package context-service --bin context-console -- phase3-cli status
printf '%s' '{"schema":"ascension.context-memory.query.v1", ...}' \
  | cargo run --locked --package context-service --bin context-console -- phase3-cli search
```

Search is `local_read_no_inference`. With no attached harness projection, it returns
`projection_unavailable`. Generation, independent review, admission, Phase 2 commit, and explicit
resume are separate states. See [`docs/MEMORY.md`](docs/MEMORY.md), the
[Phase 3 ADR](docs/decisions/0014-context-memory-phase3.md), and the
[Phase 3 completion report](docs/evidence/phase3-completion-report-20260910.md) for scope, limits,
and the unverified native and live lanes.

The provider-session CLI returns bounded session metadata and operation identities from fixture
projections. The target owns no native session state or credentials. Session mutation remains
behind the harness scheduler; the CLI is not a native-process passthrough. Run `phase4-cli --help`
for the operation list. See [`docs/phase4/README.md`](docs/phase4/README.md) and
[`docs/API.md`](docs/API.md).

### Browser fixture

To view the checked-in browser bundle, serve the repository root and open `http://127.0.0.1:8000/web/`:

```text
python3 -m http.server 8000
```

The browser reads the bounded `offline-bundle.json` manifest and its declared metadata, comparison,
and JSONL event artifacts from the same origin. It displays the boundary, ordered component facts,
mapping, lifecycle timeline, qualified measurements, comparison result, and disclosure states. It
does not contact a provider or game, store a capability in browser persistence, or render fixture
strings as HTML. Do not open it from a `file:` URL.

`context-console integrated-demo 0` serves the browser on a free loopback port. It routes the
browser's `/demo/*` requests through the authenticated read API after the producer and
memory-capture stages. It prints the URL and exits only when you stop it.

For the integrated producer, capture, API, and browser audit, run
`tools/browser-audit/integrated_browser_audit.cjs` with the bounded Chromium and Playwright
environment documented in [`docs/DEMO.md`](docs/DEMO.md). It starts the Rust demo server, adapts
the browser's `/demo/*` requests through the authenticated read API, records process counters, and
stops the local server after the run. The Phase 2 browser workflow audit is
`tools/phase2_browser_audit.cjs`. Both use synthetic data and check browser storage and network
boundaries.

The checked-in Chromium records have desktop and narrow screenshots:
[`browser-ui-20260910.json`](docs/evidence/browser-ui-20260910.json) (first local run),
[`integrated-browser-ui-20260910.json`](docs/evidence/integrated-browser-ui-20260910.json), and
[`phase2-browser-ui-20260910.json`](docs/evidence/phase2-browser-ui-20260910.json).

### Limits

The memory projection is unavailable until a harness projection is attached. The real owner
integration is an external gate, and recording-owner tests are synthetic. Browser and CLI
demonstrations use synthetic fixtures and do not prove live provider receipts, game launches,
production storage enforcement, or native behavior. Provider, game-host, Windows, deployment, and
external observability compatibility is unverified. The console cannot repair adapter differences.
Map and image capture is unsupported until an accepted producer boundary supplies it. See
[`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md), [`docs/SECURITY.md`](docs/SECURITY.md), and
[`docs/PRIVACY.md`](docs/PRIVACY.md).

## Development

Run the local policy, formatting, lint, and workspace test gates with the pinned toolchain:

```text
cargo run --locked --package repo-policy -- --strict
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --all-targets --locked
```

CI also checks the context-seed provenance with Node:

```text
node tools/verify-context-seed-provenance.mjs
node --test tools/verify-context-seed-provenance.test.mjs
```

The focused durable-store and memory checks are:

```text
cargo test --locked --package context-service --test phase2_durable
cargo test --locked --package context-service --test phase3_memory
```

The durable-store tests cover encrypted journal reopen, wrong-key and tamper rejection, migration,
rollback, backup, and legacy-active refusal. Evidence is recorded in
[`docs/evidence/phase2-durable-store-20260910.json`](docs/evidence/phase2-durable-store-20260910.json).
The integrated browser run's Linux/Chromium checks and its desktop and narrow screenshots are
recorded in [`docs/evidence/integrated-browser-ui-20260910.json`](docs/evidence/integrated-browser-ui-20260910.json).
The Phase 2 control workflow audit records draft/save, authorization, previews, pause, commit,
explicit resume, and browser boundary checks in
[`docs/evidence/phase2-browser-ui-20260910.json`](docs/evidence/phase2-browser-ui-20260910.json).

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE).

<!-- showcase:credit:start -->
<!-- generated-by: github-showcase-skill v=1.0.0 std=ct-std-v1 -->
<p align="center"><sub>README styled with <a href="https://github.com/CompleteTech-Skills/github-showcase-skill">github-showcase-skill</a> by CompleteTech LLC · <a href="https://github.com/CompleteTech-Skills/github-showcase-skill#quick-start">Get the skill</a></sub></p>
<!-- showcase:credit:end -->

<!-- showcase:footer:start -->
<p align="center">
  <a href="https://www.complete.tech">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/CompleteTech-Skills/github-showcase-skill/main/assets/brand/logo-dark.png">
      <img src="https://raw.githubusercontent.com/CompleteTech-Skills/github-showcase-skill/main/assets/brand/logo.png" alt="CompleteTech LLC" width="200">
    </picture>
  </a>
  <br>
  Built by <a href="https://www.complete.tech">CompleteTech LLC</a> · Innovation at Every Integration
</p>
<!-- showcase:footer:end -->
