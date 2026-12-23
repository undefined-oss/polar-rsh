# Outpost conformance (deferred)

Status: **planned, not started** — recorded on 2026-12-23, deferred by
decision. This directory is a placeholder; no task crate exists yet.

## Goal

Run Polar's vendored Outpost conformance suite
(`vendor/polar/sdk/e2e`) against a Rust Outpost client, gaining the same
conformance guarantee the upstream Python and TypeScript SDKs have.

## What the harness is

`vendor/polar/sdk/e2e` is Polar's Outpost SDK scenario harness — 15
timeline scenarios testing the *Outpost client*: an offline
benefit-grants/meter tracking client that keeps reducer state in Redis
and pulls snapshots from Polar. It is language-agnostic by design:

```
pytest (harness.py)
 ├─ redis-server (local or E2E_REDIS_URL)  ← real Redis, behind a TCP proxy
 │                                            that scenarios can cut off
 ├─ snapshot_server.py                      ← fake Polar API (6 routes:
 │                                            configuration, meter-usage,
 │                                            benefit-grants, confirm,
 │                                            changes, events/ingest)
 └─ client processes (python_client.py /    ← ADAPTERS: newline-JSON RPC
    typescript_client.ts)                      over stdin/stdout
```

The **adapter contract** is the integration point: on launch print
`{"result": null}` (ready), then for each stdin line
`{"operation": "ingest|read|benefit|actor|close", "arguments": {...}}`
respond `{"result": ...}` or `{"error": "TypeName: message"}`.
Operations map to `outpost.track/meter/benefit/actor`. The harness
string-matches error text (`"Customer snapshot is not ready"`,
`"Redis is unavailable"`), so message parity is part of conformance.

## Constraints (verified 2026-12-23)

1. **polar-rsh has no Outpost client.** The `presence` feature
   re-exports `presence-rs`, which is only the three-valued
   `Presence<T>` JSON type. The upstream implementations
   (`vendor/polar/sdk/python/src/polar/outpost/`, ~3.4k lines; similar
   TypeScript) cover the Redis key scheme
   (`outpost:v1:state:{customer}:{reducer}`,
   `outpost:v1:grants:{customer}`), snapshot/grants pulling,
   confirm-before-snapshot, reducer math, and outage/restart behavior.
2. **The vendor must stay pristine.** sdkgen's pipeline asserts
   `git status --porcelain --untracked-files=all` is empty on
   `vendor/polar` — nothing may be added or changed inside
   `vendor/polar/sdk/e2e`, not even untracked files. All Rust-side work
   lives in this repository.

## Phases

- **Phase 0 — run it as-is (reference/spec).** Prereqs: `uv`,
  `redis-server` on PATH (or `E2E_REDIS_URL`), Node 24+ / `pnpm` for the
  TS leg. `cd vendor/polar/sdk/e2e && just install && just test`. Runs
  Python+TS only, but `scenarios.py` (767 lines) is the executable spec
  for the Rust port: every scenario documents intended semantics
  (outages, restarts, grants changes, ingest confirmation).
- **Phase 1 — Rust Outpost client.** Hand-written module in polar-rsh
  (the crate root is user-owned; version dirs stay generated): an
  `outpost` cargo feature gating `src/outpost/`, Redis via `redis`
  (tokio) or `fred`, HTTP over the SDK's existing tower-based
  transport, same Redis keys and wire routes as upstream.
- **Phase 2 — `rust_client` adapter.** A small `[[bin]]`/example in
  polar-rsh implementing the stdio JSON-RPC contract (~150 lines),
  with error strings matching the harness expectations.
- **Phase 3 — conformance driver.** A pytest driver here that imports
  `scenarios.py` and `snapshot_server.py` read-only from the vendor and
  reimplements only `harness.run`'s ~150-line orchestration with a Rust
  command branch, parametrizing `language=["rust"]`. Needs `uv` +
  redis; no Node/pnpm for the Rust leg. Scenarios auto-update with
  submodule bumps.
- **Phase 4 — workflow.** `just conformance` recipe + CI job (redis
  service container via `E2E_REDIS_URL`); optionally later a pure-Rust
  driver (porting `snapshot_server` to axum) to drop the Python
  dependency entirely.

## Open decisions

1. Scope: full port (the client is the bulk, ~2–3k lines of Rust) vs.
   Phase 0 only until the Outpost API stabilizes.
2. Client home: `polar-rsh` `outpost` feature (recommended; the tower
   transport is already there) vs. a separate `polar-outpost` crate.
3. Driver: Python driver reusing the vendored snapshot server (fast,
   needs `uv`) vs. pure-Rust conformance runner (self-contained,
   bigger).
4. Redis crate: `redis` (tokio) vs. `fred`.
