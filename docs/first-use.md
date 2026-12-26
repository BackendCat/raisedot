# Retry a status light update

This caller uses the public raisedot tag `v0.3.1`. The proof assumes that each update sets the same dot and leaves all other dots alone. Under those assumptions, `draws_again` shows that the second update leaves the image unchanged. The program also compares rendered strings on one canvas. Neither check says what a particular terminal displayed.

Start in an empty directory on x86-64 Linux with AVX2. Use Bash, Git, GCC, Python 3, curl,
GNU tar, zstd, sha256sum and Bazelisk installed as `bazel`. The compiler
archive is the unofficial Rattle build used in CI. The root module supplies
all overrides, including those needed by dependencies.

```bash
set -euo pipefail
mkdir -p .cache/upstream src proofs
curl -fsSL https://github.com/BackendCat/rattle-prebuilt/releases/download/rattle-3237c1496/rattle-3237c1496-linux-x86_64.tar.zst -o .cache/compiler.tar.zst
echo 'b731d6d0c3fdf9127c165cf757b36b632e22212b0be28afb4628922cb0bb698f  .cache/compiler.tar.zst' | sha256sum -c -
tar --zstd -xf .cache/compiler.tar.zst -C .cache/upstream
echo .cache > .bazelignore
cat > .bazelversion <<'END'
9.3.1
END
cat > .bazelrc <<'END'
build --incompatible_strict_action_env
build --sandbox_default_allow_network=false
build --keep_going
# This takes your options for Rattle's folder.
try-import %workspace%/.cache/upstream/rattle/user.bazelrc
END
cat > MODULE.bazel <<'END'
module(name = "useraisedot")
bazel_dep(name = "raisedot")
git_override(
    module_name = "raisedot",
    remote = "https://github.com/BackendCat/raisedot.git",
    tag = "v0.3.1",
)

bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    path = ".cache/upstream/rattle",
)
END
cat > BUILD.bazel <<'END'
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "check",
    deps = ["@raisedot//:raisedot", "@rattle//library/std"],
)
END
cat > src/main.rt <<'END'
#![targets("x86_64-linux")]

use raisedot::Canvas;

// Two status indicators may retry the same update.
#[unconfined]
fn main() -> u8 {
    let mut lights = Canvas::new(2, 1);
    lights.set(2, 0);
    let once = lights.render();
    lights.set(2, 0);
    if lights.render() != once { return 1; }
    println!("duplicate update ignored");
    0
}
END
cat > proofs/Lib.antt <<'END'
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic

from Rattle.raisedot.specs use Image, Draws, dot
from Rattle.raisedot.specs.Lemmas.Drawing use draws_again
from RattleIntegers.Integer use ℤ
from std.Path use ◌≡◌

pub retried-indicator : (x y : ℤ) (before seen retried : Image)
    → Draws (dot x y) before seen → Draws (dot x y) seen retried → retried ≡ seen
retried-indicator x y before seen retried = draws_again (dot x y) before seen retried
END
bazel build //:check
"$PWD/bazel-bin/check"
```

Expect `duplicate update ignored` and exit status 0. A nonzero exit means a check or
setup step failed.
