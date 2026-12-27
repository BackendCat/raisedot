#!/bin/bash
# Runs the crate's code as plain Rust, with its clauses stripped (rustc, overflow checks on), against the plain-Rust
# tests and `tests/model`. It says nothing about Rattle's own front end or about any proof.
# Usage: tools/plain-rust.sh [extra `cargo test` args]
set -euo pipefail

unset CDPATH
cd "$(dirname "$0")/.."
crate=.scratch/plain

rm -rf $crate/src $crate/tests $crate/examples
mkdir -p $crate/tests
python3 tools/strip_clauses.py src $crate/src
python3 tools/strip_clauses.py tests/demo/src $crate/examples
mv $crate/examples/main.rs $crate/examples/demo.rs
cp tests/terminal/frames.rs $crate/examples/terminal.rs
cp tests/model/src/lib.rs $crate/tests/model.rs
cp tests/plain/src/{cropping.rs,frames.rs,ratatui.rs,shapes.rs,streams.rs,expected.txt} $crate/tests/
cat > $crate/Cargo.toml <<'TOML'
[package]
name = "raisedot"
version = "0.0.0"
edition = "2021"

[workspace]
TOML

cargo test --offline --manifest-path $crate/Cargo.toml "$@"
cargo build --offline --quiet --manifest-path $crate/Cargo.toml --example terminal
cargo run --offline --quiet --manifest-path $crate/Cargo.toml --example demo > $crate/demo.txt
cmp $crate/demo.txt tests/demo/expected.txt
