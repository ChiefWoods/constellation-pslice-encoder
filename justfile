default:
    @just --list

# Format Rust source files.
fmt:
    cargo fmt --all

# Check formatting without changing files.
fmt-check:
    cargo fmt --check --all

# Run compiler checks and fail on Clippy warnings.
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Run every unit, integration, and documentation test.
test:
    cargo test --workspace

# Run the Reed-Solomon encode → loss → decode correctness matrix.
roundtrip:
    cargo test -p core --test roundtrip

# Simulate 25% attester packet loss locally over loopback UDP.
sim-local:
    cargo run -p sim -- --local --loss-percent 25

# Simulate local attester loss with a custom percent (0-100).
sim-loss loss_percent:
    cargo run -p sim -- --local --loss-percent {{loss_percent}}

# Run the encode and recovery Criterion benchmark matrix.
bench:
    cargo bench -p bench --bench pslice_erasure -- --sample-size 10

# Run the Linux tc-netem loss matrix. Requires Linux, iproute2, and root.
netem:
    scripts/run_netem_attester_loss.sh

# Run the usual pre-handoff verification checks.
verify: fmt-check lint test
