set positional-arguments

# List available commands.
default:
    @just --list

# Run the playground generator; output goes to apps/polar-sdk-playground/generated.
dev *args:
    cargo run --locked -p polar-sdk-playground "$@"

# Run playground tests with nextest; e.g. just test-playground -E 'test(generator::)'.
test-playground *args:
    cargo nextest run --locked -p polar-sdk-playground "$@"

# Initialize or restore Polar's pinned submodule commit.
submodules:
    git submodule update --init --depth 1 -- vendor/polar

# Build all workspace packages; accepts additional Cargo arguments.
build *args:
    cargo build --workspace --locked "$@"

# Check all workspace targets without producing binaries.
check *args:
    cargo check --workspace --all-targets --locked "$@"

# Format the workspace.
fmt:
    cargo fmt --all

# Check formatting without modifying files.
fmt-check:
    cargo fmt --all --check

# Run Clippy with warnings treated as errors, every feature at once, the
# way the sdk-update workflow lints. Pass arguments to scope a leg, e.g.
#   just lint -p polar-rsh --no-default-features --features usage-tracking
lint *args:
    cargo clippy --workspace --all-targets --locked --all-features "$@" -- -D warnings

# Run workspace tests with nextest; accepts nextest arguments and test filters.
test *args:
    cargo nextest run --workspace --locked "$@"

# Run documentation tests; accepts Cargo arguments and test filters.
# The outpost leg re-runs the feature's doctests, which the workspace-wide
# pass (default features) does not compile.
test-docs *args:
    cargo test --doc --workspace --locked "$@"
    cargo test --doc --locked -p polar-rsh --no-default-features --features usage-tracking,usage-tracking-reqwest "$@"

# Build the SDK documentation the way docs.rs does (all features, docsrs cfg)
# and open it in a browser; e.g. just docs --quiet.
docs *args:
    RUSTDOCFLAGS="--cfg docsrs" cargo doc -p polar-rsh --all-features --locked --no-deps --open "$@"

# Regenerate the SDK; e.g. just sdkgen --api-version 2026-04.
sdkgen *args:
    cargo sdkgen "$@"

# Verify generated files are current without modifying them.
sdkgen-check *args:
    cargo sdkgen --check "$@"

# Discover pinned specifications and create version modules/features.
sdk-discover *args:
    cargo sdkgen --stage discover "$@"

# Generate changed SDKs and run validation.
sdk-generate *args:
    cargo sdkgen --stage generate "$@"

# Run the Outpost conformance suite against the Rust client
# (needs uv and Docker; Redis runs in a testcontainer, or E2E_REDIS_URL).
conformance *args:
    cargo build --locked -p polar-outpost --bin rust_client
    @cd tasks/outpost-conformance && uv run pytest {{args}}

# Run formatting, lint, tests, generation freshness, and documentation tests.
verify: fmt-check lint test test-docs sdkgen-check
