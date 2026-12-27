"""Run the rules step against a small source tree."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class Rules(unittest.TestCase):
    def check(self, folder, grep=None):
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
            (root / "BUILD.bazel").write_text('filegroup(name = "data")\n')
            return subprocess.run([script, "rules"], cwd=root, timeout=10, capture_output=True,
                                  env=dict(os.environ, PATH=str(tools))).returncode

    def test_path_with_spaces(self):
        self.assertEqual(self.check("two words", "grep"), 0)

    def test_missing_grep(self):
        self.assertEqual(self.check("work"), 3)

    def test_failed_grep(self):
        self.assertEqual(self.check("work", "error"), 1)


class Refused(unittest.TestCase):
    def test_a_pattern_is_not_a_patch_name(self):
        with tempfile.TemporaryDirectory() as directory:
            source = Path(__file__).resolve().parent / "refused"
            folder = Path(directory) / "tests" / "refused"
            folder.mkdir(parents=True)
            for name in ("run.sh", "expected.txt"):
                shutil.copy(source / name, folder)
            done = subprocess.run([folder / "run.sh", "place_forgets_the_right_edg."],
                                  timeout=10, capture_output=True)
            self.assertEqual(done.returncode, 1)
            self.assertIn(b"no such patch", done.stdout)


if __name__ == "__main__":
    unittest.main()
