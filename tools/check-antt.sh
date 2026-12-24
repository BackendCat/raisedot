#!/bin/bash
# Checks the specs, the lemmas and the proofs that cite no generated goal, without the Rattle compiler.
# Usage: tools/check-antt.sh [extra `antt check` flags, e.g. --allow-holes --goals]
#
# In a Bazel build the compiler generates the library `Rattle`, in which each crate is a module. This script
# lays out the same names by hand: our files, and `core`'s UTF-8 out of the upstream checkout.
set -euo pipefail

cd "$(dirname "$0")/.."
upstream=$(realpath .cache/upstream)
check=${ANTT_CHECK:-$upstream/antt/target/release/antt check}

library=.cache/check/Rattle
rm -rf .cache/check
mkdir -p $library/src/{core/specs/Text,raisedot/crate}
src=$library/src

module() { # module FILE CHILD.. -- a module that only names its children
  local file=$1; shift
  printf 'pub mod %s\n' "$@" > "$src/$file"
}
module Lib.antt core raisedot
module core.antt specs
module core/specs.antt Text
module core/specs/Text.antt Utf8
module raisedot.antt specs crate
module raisedot/crate.antt proofs

# AnTT reads a module's file through a link, but not a module's folder.
ln -s "$upstream/rattle/library/core/specs/Text/Utf8.antt" $src/core/specs/Text/Utf8.antt

# `Allows.antt` names the compiler's `RattleDescriptions`, so it is left out of the check.
grep -v '^pub mod Allows$' specs/Lib.antt > $src/raisedot/specs.antt
mkdir $src/raisedot/specs
ln -s "$PWD/specs/Lemmas.antt" $src/raisedot/specs/Lemmas.antt
cp -rs "$PWD/lemmas" $src/raisedot/specs/Lemmas

# `Lib.antt`, `Invariants.antt` and `Canvas.antt` name what the compiler generates, so only the files beside them can
# be checked.
cp -rs "$PWD/proofs" $src/raisedot/crate/proofs
rm $src/raisedot/crate/proofs/{Lib,Invariants,Canvas}.antt
module raisedot/crate/proofs.antt $(sed -n 's/^pub mod //p' proofs/Lib.antt | grep -vx Canvas)

cat > $library/antt-project.json <<JSON
{
  "name": "Rattle",
  "mounts": {
    "RattleGenerated": "$upstream/rattle/logic/generated",
    "RattleIntegers": "$upstream/rattle/logic/semantics/integers",
    "native": "$upstream/antt/lib/native",
    "std": "$upstream/antt/lib"
  },
  "native-extensions": ["nat", "char", "string"]
}
JSON

$check $src "$@"
