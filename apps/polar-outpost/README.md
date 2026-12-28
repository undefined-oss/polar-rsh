# polar-outpost

Offline benefit-grants and meter tracking against Polar, for
[polar-rsh](../polar-rsh): a workspace-internal port of Polar's upstream
Python and TypeScript Outpost clients, conformance-tested against Polar's
vendored scenario harness (`tasks/outpost-conformance`). Not published:
polar-rsh keeps its published feature surface, and this crate carries the
Redis and reqwest dependencies the client needs.

The client rides a caller-supplied Tower transport — the same
`http::Request<Full<Bytes>>` shape the generated
`polar_rsh::v2026_10` client sends, with that API version's headers — and
`ReqwestTransport` provides a plain-HTTP one:

```rust
use polar_outpost::{Outpost, ReqwestTransport};
use polar_rsh::v2026_10::client::AccessToken;
use url::Url;

let mut outpost = Outpost::builder(AccessToken::try_new("polar_oat_000")?)
    .base_url(Url::parse("http://127.0.0.1:8000")?)
    .build_with(ReqwestTransport::new()?, "redis://127.0.0.1:6379/0")?;
outpost.start().await?;
```

`track` records events, `meter` reads balances, `benefit` checks grants, and
`actor` waits for a customer's readiness. The Redis key scheme, the shared
Lua scripts, the snapshot and grants pulling, confirm-before-snapshot, the
reducer math, and the outage and restart behavior all follow upstream; see
[`src/client.rs`](src/client.rs) for the method-by-method port. Not ported
(none exercised by the harness): OpenTelemetry reporting, the buffered-ingest
settlement callbacks, and applying `customer.state_changed` webhooks.

The `rust_client` binary is the stdio JSON adapter the vendored scenario
harness drives; `just conformance` from the repository root builds it and
runs the suite.
