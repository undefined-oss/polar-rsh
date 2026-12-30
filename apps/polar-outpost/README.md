# polar-outpost

The Outpost conformance adapter: Polar's vendored cross-language scenario
harness (`tasks/outpost-conformance`) drives Outpost SDKs through a
newline-JSON RPC over stdin/stdout, and this crate builds the Rust one,
`rust_client`, against [`polar_rsh`'s `outpost`
feature](../polar-rsh/src/outpost/). Not published: everything but the
stdio adapter lives in the SDK crate.

```text
rust_client REDIS_URL BASE_URL
```

The client itself — the Redis key scheme, the shared Lua scripts, the
snapshot and grants pulling, confirm-before-snapshot, the reducer math, and
the outage and restart behavior — is
[`polar_rsh::outpost`](../polar-rsh/src/outpost/), a port of Polar's upstream
Python and TypeScript clients that needs no API version feature. `just
conformance` from the repository root builds this adapter and runs the suite
against it.
