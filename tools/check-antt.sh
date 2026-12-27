#!/bin/bash
# Checks the specs, the lemmas and the proofs that cite no generated goal, without the Rattle compiler.
# Usage: tools/check-antt.sh [extra `antt check` flags, e.g. --allow-holes --goals]
#
# In a Bazel build the compiler generates the library `Rattle`, in which each crate is a module. This script
# lays out the same names by hand: our files, and `core`'s UTF-8 out of the upstream checkout.
set -euo pipefail

unset CDPATH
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
module raisedot.antt types specs crate
module raisedot/crate.antt proofs

# AnTT reads a module's file through a link, but not a module's folder.
ln -s "$upstream/rattle/library/core/specs/Text/Utf8.antt" $src/core/specs/Text/Utf8.antt

# `Allows.antt` names the compiler's `RattleDescriptions`, and `Terminal.antt` and `Columns.antt` more of `core` than is laid
# out here, so they are left out, and so are the lemmas about columns.
grep -vE '^pub mod (Allows|Columns|Terminal)$' specs/Lib.antt > $src/raisedot/specs.antt
mkdir $src/raisedot/specs
ln -s "$PWD"/specs/{Frames,Shapes}.antt $src/raisedot/specs/
grep -v '^pub mod Columns$' specs/Lemmas.antt > $src/raisedot/specs/Lemmas.antt
cp -rs "$PWD/lemmas" $src/raisedot/specs/Lemmas
rm $src/raisedot/specs/Lemmas/Columns.antt

# The compiler writes these types from the code.
cat > $src/raisedot/types.antt <<'ANTT'
from Prim.Native.Nat use ℕ
from std.Option use Option

pub record colour-Rgb : Type 0 where
  pub red : ℕ
  pub green : ℕ
  pub blue : ℕ

pub record frame-Cell : Type 0 where
  pub symbol : ℕ
  pub ink : Option colour-Rgb
  pub paper : Option colour-Rgb

pub data raw-PixelFormat : Type 0 where
  Rgb Bgr : raw-PixelFormat
  Rgba Bgra : (behind : colour-Rgb) → raw-PixelFormat

-- Only the size: what is said about the bytes is checked with the code.
pub record raw-RawPixels : Type 0 where
  pub width : ℕ
  pub height : ℕ
ANTT

# The files that take `ThisTarget` name goals, which the compiler writes, so only the files beside them can be checked, and
# of these no file about terminals or with a lemma of `core`.
cp -rs "$PWD/proofs" $src/raisedot/crate/proofs
for file in $(cd proofs && grep -lE 'ThisTarget|specs[.]Terminal|core[.]specs[.]Lemmas' *.antt); do rm "$src/raisedot/crate/proofs/$file"; done
module raisedot/crate/proofs.antt $(cd $src/raisedot/crate/proofs && ls *.antt | sed 's/[.]antt$//')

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
