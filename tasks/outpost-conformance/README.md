# Outpost conformance

Status: **implemented** — the Rust Outpost client lives in
`polar_rsh::outpost` (the `outpost` feature of `apps/polar-rsh`, independent
of any API version), with the stdio adapter in the workspace crate
`apps/polar-outpost`, and Polar's vendored Outpost scenario harness passes
against it. Originally recorded 2026-12-23 as a deferred plan.

## What runs

`e2e/` is a copy of Polar's Outpost SDK scenario harness
(`vendor/polar/sdk/e2e`), unchanged except for two lines of intent:

- `harness.py` adds the `rust` language branch to `start_client`, launching
  the `rust_client` adapter binary (built from this workspace) instead of
  the Python or TypeScript clients, and a `rust_client()` helper resolving
  `POLAR_RUST_CLIENT` or `target/debug/rust_client`.
- `test_scenarios.py` parametrizes `language` over `["rust"]`.

Everything else — `scenarios.py` (the executable specification), the fake
Polar `snapshot_server.py`, the timeline orchestration in `harness.py` — is
byte-identical to the vendor copy, so re-copying the files on a submodule
bump carries every scenario change over. The vendor itself stays pristine:
sdkgen's pipeline asserts `git status --porcelain` is empty on
`vendor/polar`.

The harness is language-agnostic by design:

```
pytest (e2e/harness.py copy)
 ├─ Redis (testcontainer, or E2E_REDIS_URL)  ← real Redis, behind a TCP
 │                                              proxy scenarios can cut off
 ├─ snapshot_server.py                        ← fake Polar API (configuration,
 │                                              meter-usage, benefit-grants,
 │                                              confirm, changes, ingest)
 └─ client processes (python_client.py /      ← ADAPTERS: newline-JSON RPC
    typescript_client.ts / rust_client)          over stdin/stdout
```

The **adapter contract** is the integration point: on launch print
`{"result": null}` (ready), then for each stdin line
`{"operation": "ingest|read|benefit|actor|close", "arguments": {...}}`
respond `{"result": ...}` or `{"error": "TypeName: message"}`. The harness
string-matches error text (`"Customer snapshot is not ready"`,
`"Redis is unavailable"`), so message parity is part of conformance — the
Rust client carries the same messages.

## Run

Prerequisites: `uv`, Docker (Redis runs in a testcontainer), a Rust
toolchain. From the repository root:

```sh
just conformance
```

which builds the adapter and runs the suite:

```sh
cargo build --locked -p polar-outpost --bin rust_client
cd tasks/outpost-conformance && uv run pytest
```

Set `E2E_REDIS_URL` (for example `redis://127.0.0.1:6379/0`) to run against
an existing Redis instead of a testcontainer, and `POLAR_RUST_CLIENT` to
test another build of the adapter. Useful pytest invocations:

```sh
uv run pytest -n auto          # scenarios in parallel, one container each
uv run pytest -k "redis"       # a subset of scenarios
```

## Rust client

The Rust Outpost client lives in `polar_rsh::outpost` — the `outpost`
feature of `apps/polar-rsh`, needing no API version feature; the stdio
adapter the harness launches is `apps/polar-outpost`'s `rust_client` binary.
It ports Polar's upstream Python and TypeScript Outpost clients: the Redis
key scheme, the shared Lua scripts (copied verbatim into
`src/outpost/scripts.rs`), snapshot and grants pulling,
confirm-before-snapshot, reducer math, and outage/restart behavior. Every
Polar HTTP request rides a caller-supplied Tower transport — the same
request shape the generated polar-rsh clients send, headers included,
naming the ported API version unless the builder overrides it — and
`ReqwestTransport` (the `outpost-reqwest` feature) is the plain-HTTP one
the conformance adapter uses.

Not ported (none exercised by the harness): OpenTelemetry reporting (the
harness sets `POLAR_OUTPOST_TELEMETRY=0`), the buffered-ingest settlement
callbacks (`on_ack`/`on_rejected`), and applying `customer.state_changed`
webhooks.
