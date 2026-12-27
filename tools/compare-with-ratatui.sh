#!/bin/bash
# Compares the library's lines and symbols with ratatui's own code: two source files at one pinned commit, downloaded and
# checked against their hashes. The library runs as plain Rust, with its clauses stripped.
# Usage: tools/compare-with-ratatui.sh
#
# Writes only into .scratch/ratatui, and downloads nothing that is already there with the right hash.
# Exit status: 0 the same, 1 a difference, a wrong hash or a failed download, 77 no `cargo`, `curl`, `python3` or network.
set -euo pipefail

unset CDPATH
cd "$(dirname "$0")/.."
source=https://raw.githubusercontent.com/ratatui/ratatui/ad88481b0707067b4b245b9a2a784410608bbc4b
downloads=.scratch/ratatui/downloads
crate=.scratch/ratatui/crate

for tool in cargo curl python3; do
  command -v $tool >/dev/null || { echo "no $tool"; exit 77; }
done

download() { # download PATH SHA256
  local file status=0
  file=$downloads/$(basename "$1")
  if ! echo "$2  $file" | sha256sum --check --status 2>/dev/null; then
    curl --fail --silent --show-error --location --max-time 60 --output "$file" "$source/$1" || status=$?
    case $status in
      0) ;;
      # The proxy or the host was not found, no connection, a timeout.
      5 | 6 | 7 | 28) echo "no network: curl exited with $status"; exit 77 ;;
      *) echo "the download of $source/$1 failed: curl exited with $status"; exit 1 ;;
    esac
    echo "$2  $file" | sha256sum --check --status || { echo "$file has another hash than $2"; exit 1; }
  fi
}

mkdir -p $downloads
download ratatui-widgets/src/canvas/line.rs e9a4931adb6ab4f87b112ce245c3f986c6ac5dc498534b0985e36c9715d1a234
download ratatui-core/src/symbols/braille.rs 1dbbd91287656eb00766add1dd917754cea0077b3dcc450de8e6e1c132550986

rm -rf $crate/src $crate/examples
mkdir -p $crate/examples/compare
python3 tools/strip_clauses.py src $crate/src
cp tests/ratatui/main.rs $downloads/braille.rs $crate/examples/compare/
sed -n '/^\(pub(super) \)\?fn for_each_line_point/,/^}$/p' $downloads/line.rs > $crate/examples/compare/line_points.rs
cat > $crate/Cargo.toml <<'TOML'
[package]
name = "raisedot"
version = "0.0.0"
edition = "2021"

[workspace]
TOML

cargo run --release --offline --quiet --manifest-path $crate/Cargo.toml --example compare
