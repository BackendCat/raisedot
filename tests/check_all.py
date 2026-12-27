"""Run the rules step against a small source tree."""

import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest


class Rules(unittest.TestCase):
    def check(self, folder, grep=None, rule='filegroup(name = "data")\n'):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory) / folder
            tools = root / "tools"
            tools.mkdir(parents=True)
            script = tools / "check-all.sh"
            shutil.copy(Path(__file__).resolve().parents[1] / "tools" / script.name, script)
            for name in ("dirname", "mkdir", "tail", "sed"):
                (tools / name).symlink_to(shutil.which(name))
            if grep == "error":
                (tools / "grep").write_text("#!/bin/sh\nexit 2\n")
                (tools / "grep").chmod(0o755)
            elif grep:
                (tools / "grep").symlink_to(shutil.which(grep))
            (root / "BUILD.bazel").write_text(rule)
            return subprocess.run([script, "rules"], cwd=root, timeout=10, capture_output=True,
                                  env=dict(os.environ, PATH=str(tools))).returncode

    def test_path_with_spaces(self):
        self.assertEqual(self.check("two words", "grep"), 0)

    def test_proof_switch_on_two_lines(self):
        self.assertEqual(self.check("work", "grep", 'library(proved =\n  False)\n'), 1)

    def test_missing_grep(self):
        self.assertEqual(self.check("work"), 3)

    def test_failed_grep(self):
        self.assertEqual(self.check("work", "error"), 1)


class Excerpts(unittest.TestCase):
    def test_extra_line_in_example_is_not_ignored(self):
        repo = Path(__file__).resolve().parents[1]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for folder in ("docs", "examples"):
                (root / folder).symlink_to(repo / folder, target_is_directory=True)
            readme = (repo / "README.md").read_text()
            (root / "README.md").write_text(readme.replace("```rust\n", "```rust\nextra line\n", 1))
            done = subprocess.run([sys.executable, repo / "tools/check-readme.py"], cwd=root,
                                  timeout=10, capture_output=True)
            self.assertEqual(done.returncode, 1)
            self.assertIn(b"examples/clock/src/main.rt", done.stderr)


class Assertions(unittest.TestCase):
    def test_optimized_python_cannot_report_success(self):
        repo = Path(__file__).resolve().parents[1]
        for script in ("tools/check-columns.py", "tools/check-braille-names.py",
                       "tests/terminal.py", "tests/stream/check.py"):
            with self.subTest(script=script):
                done = subprocess.run([sys.executable, "-O", repo / script], cwd=repo,
                                      timeout=10, capture_output=True)
                self.assertNotEqual(done.returncode, 0)
                self.assertIn(b"PYTHONOPTIMIZE", done.stderr)


class Workspace(unittest.TestCase):
    def test_shared_build_and_test_use_this_copy(self):
        with tempfile.TemporaryDirectory() as directory:
            shared = Path(directory)
            root = shared / "this copy"
            tools = root / "tools"
            tools.mkdir(parents=True)
            script = tools / "check-all.sh"
            shutil.copy(Path(__file__).resolve().parents[1] / "tools" / script.name, script)
            # Record both calls and stop before any program runs.
            bazel = tools / "bazel"
            bazel.write_text('#!/bin/sh\nprintf "%s\\n" "$@" > "$1.args"\ntest "$1" = build\n')
            bazel.chmod(0o755)
            env = dict(os.environ, PATH=str(tools) + os.pathsep + os.environ["PATH"],
                       RATTLE_WORKSPACE=str(shared), BAZEL="bazel")
            done = subprocess.run([script, "proved"], cwd=root, timeout=10, capture_output=True, env=env)
            self.assertEqual(done.returncode, 1)
            for command in ("build", "test"):
                args = (shared / (command + ".args")).read_text().splitlines()
                self.assertIn(f"--override_module=raisedot={root}", args)

    def test_failed_lookup_must_not_run_a_stale_binary(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            bazel = root / "bazel"
            bazel.write_text('#!/bin/sh\nif [ "$1" = info ]; then pwd; exit 2; fi\n')
            bazel.chmod(0o755)
            app = root / "external/raisedot+/tests/app/app"
            app.parent.mkdir(parents=True)
            app.write_text("#!/bin/sh\ntouch ran\nexit 1\n")
            app.chmod(0o755)
            script = Path(__file__).resolve().parents[1] / "tools/check-all.sh"
            env = dict(os.environ, BAZEL=str(bazel), RATTLE_WORKSPACE=directory)
            run = subprocess.run([script, "proved"], timeout=10, capture_output=True, env=env)
            self.assertEqual(run.returncode, 1)
            self.assertFalse((root / "ran").exists())


class Refused(unittest.TestCase):
    def runner(self, root):
        source = Path(__file__).resolve().parent / "refused"
        folder = root / "tests" / "refused"
        folder.mkdir(parents=True)
        for name in ("run.sh", "expected.txt"):
            shutil.copy(source / name, folder)
        for patch in source.glob("*.patch"):
            shutil.copy(patch, folder)
        return folder / "run.sh"

    def test_missing_checkout_is_reported_before_patching(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            done = subprocess.run([self.runner(root), "--now", "place_forgets_the_right_edge"],
                                  timeout=10, capture_output=True, cwd=root,
                                  env=dict(os.environ, GIT_CEILING_DIRECTORIES=directory))
            self.assertEqual(done.returncode, 1)
            self.assertIn(b"tracked files", done.stdout)
            self.assertNotIn(b"patch does not apply", done.stdout)

    def test_a_second_run_keeps_the_first_copy(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner = self.runner(root)
            copy = root / ".scratch" / "refused"
            copy.mkdir(parents=True)
            marker = copy / "still in use"
            marker.touch()
            with (copy.parent / "refused.lock").open("w") as lock:
                fcntl.flock(lock, fcntl.LOCK_EX)
                done = subprocess.run([runner, "place_forgets_the_right_edge"],
                                      cwd=root, timeout=10, capture_output=True,
                                      env=dict(os.environ, BAZEL="/bin/false"))
            self.assertTrue(marker.exists())
            self.assertEqual(done.returncode, 1)
            self.assertIn(b"cannot lock", done.stdout)

    def test_unlisted_patch_is_rejected_even_when_selecting(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner = self.runner(root)
            (runner.parent / "forgot.patch").touch()
            for args in [[], ["place_forgets_the_right_edge"]]:
                done = subprocess.run([runner, *args], cwd=root, timeout=10, capture_output=True,
                                      env=dict(os.environ, BAZEL="/bin/false", GIT_CEILING_DIRECTORIES=directory))
                self.assertEqual(done.returncode, 1)
                self.assertIn(b"forgot.patch", done.stdout)

    def test_invalid_expectations_are_rejected_before_patching(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner = self.runner(root)
            manifest = runner.parent / "expected.txt"
            for row in ["test | refused |   ", "test | skipped | some place", "test | builds |  ",
                        "test | refused | .* ", "test | refused | [", "test | builds | .*"]:
                manifest.write_text(row + "\n")
                done = subprocess.run([runner], cwd=root, timeout=10, capture_output=True,
                                      env=dict(os.environ, BAZEL="/bin/false", GIT_CEILING_DIRECTORIES=directory))
                self.assertEqual(done.returncode, 1)
                self.assertIn(b"invalid expectation", done.stdout)

    def test_an_unpatched_failure_cannot_count_as_refusing_a_patch(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner = self.runner(root)
            git = root / "git"
            git.write_text("#!/bin/sh\nif [ \"$1\" = ls-files ]; then printf 'input\\0'; fi\n")
            git.chmod(0o755)
            (root / "input").touch()
            bazel = root / "bazel"
            bazel.write_text("#!/bin/sh\necho '`impl-Canvas-place` has goals'\nexit 1\n")
            bazel.chmod(0o755)
            env = dict(os.environ, PATH=str(root) + os.pathsep + os.environ["PATH"],
                       RATTLE_WORKSPACE="", BAZEL=str(bazel))
            done = subprocess.run([runner, "place_forgets_the_right_edge"], cwd=root,
                                  timeout=10, capture_output=True, env=env)
            self.assertEqual(done.returncode, 1)
            self.assertIn(b"before patching", done.stdout)

    def test_refusal_needs_a_fresh_diagnostic_and_build_exit_one(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runner = self.runner(root)
            name = "place_forgets_the_right_edge"
            git = root / "git"
            git.write_text("#!/bin/sh\nif [ \"$1\" = ls-files ]; then printf 'input\\0'; fi\n")
            git.chmod(0o755)
            (root / "input").touch()
            bazel = root / "bazel"
            message = "`impl-Canvas-place` has goals"
            bazel.write_text(f"#!/bin/sh\nif test -f ../seen; then echo '{message}'; exit 2; fi\ntouch ../seen\n")
            bazel.chmod(0o755)
            env = dict(os.environ, PATH=f"{root}:/usr/bin:/bin", RATTLE_WORKSPACE="", BAZEL=str(bazel))
            log = root / ".scratch" / f"refused-{name}.log"
            log.parent.mkdir()
            log.write_text(message)
            for flags in ("-C", "+C"):
                (log.parent / "seen").unlink(missing_ok=True)
                with self.subTest(flags=flags):
                    done = subprocess.run(["bash", flags, runner, name], cwd=root, env=env,
                                          timeout=10, capture_output=True)
                    self.assertEqual(done.returncode, 1, done.stdout)

    def test_a_pattern_is_not_a_patch_name(self):
        with tempfile.TemporaryDirectory() as directory:
            done = subprocess.run([self.runner(Path(directory)), "place_forgets_the_right_edg."],
                                  timeout=10, capture_output=True)
            self.assertEqual(done.returncode, 1)
            self.assertIn(b"no such patch", done.stdout)


if __name__ == "__main__":
    unittest.main()
