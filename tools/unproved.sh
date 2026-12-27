#!/bin/bash
# Compiles the test program `tests/app` and the demo without proofs, runs both, and compares the demo's picture.
# Usage: RATTLE_COMPILER=path/to/rattle tools/unproved.sh
# The compiler's checkout is `.cache/upstream`, where `bazel build --output_groups=code` has built the library.
set -euo pipefail

unset CDPATH
cd "$(dirname "$0")/.."
upstream=.cache/upstream/rattle
library=(core os access heap global alloc std)
out=.scratch/unproved
mkdir -p $out

interfaces=()
for i in "${!library[@]}"; do
  interfaces[i]=${library[i]}=$upstream/bazel-bin/library/${library[i]}/${library[i]}.rti
done

compile() { # compile NAME
  "${RATTLE_COMPILER:-$upstream/build/rattle}" build --unproved --crate-name "$1" --output "$out/$1" \
    --library-crates "$(IFS=,; echo "${library[*]}")" "${interfaces[@]}" \
    raisedot=src/lib.rt,core,std "$1=tests/$1/src/main.rt,core,std,raisedot"
}

compile app
$out/app
compile demo
$out/demo | cmp - tests/demo/expected.txt
echo "the test program exits with 0, and the demo prints its picture"
