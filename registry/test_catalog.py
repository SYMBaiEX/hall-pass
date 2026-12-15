"""Offline tests for the standalone registry. All writes use temporary fixtures."""
import base64
import copy
import hashlib
import json
import shutil
import struct
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import catalog


class RegistryChecks(unittest.TestCase):
    def setUp(self):
        self.module = catalog.load(catalog.read(catalog.ROOT / "templates/module.json"))

    def test_schema_and_ids(self):
        catalog.module_checks(self.module)
        for change in ({"id": "org.hallpass.python"}, {"id": "foo/../bar"},
                       {"published": "2026-02-29"}, {"minutes": True},
                       {"other": "unknown"}, {"version": "1.0.0-01"}):
            with self.subTest(change=change), self.assertRaises(ValueError):
                catalog.module_checks(dict(self.module, **change))
        chapter = self.module["courses"][0]["chapters"][0]
        chapter["lessons"] *= 2
        with self.assertRaisesRegex(ValueError, "duplicate lesson"):
            catalog.module_checks(self.module)

    def test_assets_and_tests(self):
        lesson = next(catalog.lessons(self.module))
        lesson["assets"] = ["unknown"]
        with self.assertRaisesRegex(ValueError, "Missing asset"):
            catalog.module_checks(self.module)
        lesson["assets"] = []
        lesson["exercise"].update(kind="pick", options=["a", "b"], solution="c")
        with self.assertRaisesRegex(ValueError, "match the options"):
            catalog.module_checks(self.module)
        lesson["exercise"].update(kind="ts", starter="console.log(0)", expected="5",
                                  files={"../invalid": "const n = 5"})
        with self.assertRaisesRegex(ValueError, "supporting files"):
            catalog.module_checks(self.module)
        with self.assertRaisesRegex(ValueError, "Duplicate field"):
            catalog.load(b'{"id":"okay","id":"also"}')

    def test_pcm_audio(self):
        header = struct.pack("<4sI8sIHHIIHH4sI", b"RIFF", 38, b"WAVEfmt ",
                             16, 1, 1, 16000, 32000, 2, 16, b"data", 2)
        audio = {"id": "pulse", "kind": "wav", "caption": "Single silent sample",
                 "data": base64.b64encode(header + bytes(2)).decode()}
        self.module["assets"] = [audio]
        next(catalog.lessons(self.module))["assets"] = ["pulse"]
        catalog.module_checks(self.module)
        for bad in (header, header + bytes(1), header + bytes(6)):
            audio["data"] = base64.b64encode(bad).decode()
            with self.assertRaisesRegex(ValueError, "WAV"):
                catalog.module_checks(self.module)

    def test_two_datasets_and_oracle(self):
        e = next(catalog.lessons(self.module))["exercise"]
        e.update(kind="sql", starter="select 0", solution="select x from t",
                 expected="2\n--- empty ---", tests="create table t(x); insert into t values(2)",
                 files={"empty": "create table t(x)"})
        catalog.module_checks(self.module)
        e["expected"] = "2"
        with self.assertRaisesRegex(ValueError, "SQL"):
            catalog.module_checks(self.module)
        e.update(kind="pair", solution="H0 X1 H1 CX H0", compare_oracle=True, files={}, tests="")
        catalog.module_checks(self.module)
        e["solution"] = "X0 X1 H1"
        with self.assertRaisesRegex(ValueError, "CX"):
            catalog.module_checks(self.module)

    def test_portfolio_schema_and_model_checks(self):
        e = next(catalog.lessons(self.module))["exercise"]
        sections = [
            "I compared readings from the same logger over equal periods to test whether the sample count measures elapsed time. A clock showing the start and end of each period gave us a separate comparison for checking the estimate from the logger.",
            "At the first reading no interval has elapsed yet. Each later observation closes the preceding interval and starts a new one. Six observations at five minute spacing therefore cover five gaps and give a total elapsed time of twenty five minutes.",
            "Both sessions matched the clock within the resolution of the recorded times. This method assumes regular sampling with no missing observations. For an interrupted record I would use actual timestamps and document gaps before making any further comparison between the sessions.",
        ]
        model = "\r\n \t\r\n".join(" ".join(s.split()[:40]) for s in sections)
        self.assertEqual(len(model.split()), 120)
        rubric = ["I defined the question.", "I justified the calculation.",
                  "I checked the assumptions."]
        e.update(kind="portfolio", options=rubric, solution=model)
        valid = e.copy()
        catalog.module_checks(self.module)
        for change in (
            {"options": rubric[:2]}, {"options": rubric * 2}, {"options": ["A", "B", "A"]},
            {"options": ["A", " ", "B"]}, {"options": ["A", "B~C", "D"]},
            {"solution": model.rsplit(" ", 1)[0]}, {"solution": model.replace("\r\n", " ")},
            {"starter": "draft"}, {"files": {"a": "draft"}}, {"expected": "prose"},
            {"tests": "test"}, {"compare_oracle": True},
        ):
            with self.subTest(field=next(iter(change))), self.assertRaises(ValueError):
                e.clear()
                e.update(valid, **change)
                catalog.schema("module", self.module)
        for change in (
            {"solution": "\n\n".join([sections[0], sections[0].upper(), sections[1]])},
            {"solution": "\n\n".join(["filler " * 40 + str(i) for i in range(3)])},
            {"solution": model + "é" * 32768},
            {"min_words": 89}, {"min_words": 121}, {"max_words": 119},
            {"min_words": 160, "max_words": 150},
            {"max_words": 120, "solution": model + " more"},
            {"options": ["I checked my units.", "i CHECKED  my units.", "I explained error."]},
        ):
            with self.subTest(field=next(iter(change))), self.assertRaisesRegex(ValueError, "Portfolio"):
                e.clear()
                e.update(valid, **change)
                catalog.module_checks(self.module)

    def test_caret_updates(self):
        for old, new in [("0.2.2", "0.2.3"), ("2.1.0-rc.2", "2.1.0-rc.10"),
                         ("0.0.1-rc.1", "0.0.1"), ("2.1.0", "2.2.1")]:
            catalog.compatible(dict(self.module, version=old), dict(self.module, version=new))
        for old, new in [("0.2.2", "0.3.0"), ("0.0.1", "0.0.2"), ("1.0.0", "2.0.0"),
                         ("1.0.0", "1.0.1-beta"), ("1.0.0", "1.0.0+patch")]:
            with self.subTest(new=new), self.assertRaises(ValueError):
                catalog.compatible(dict(self.module, version=old), dict(self.module, version=new))

    def test_learner_progress(self):
        changed = copy.deepcopy(self.module)
        changed["version"] = "1.0.1"
        catalog.compatible(self.module, changed)
        next(catalog.lessons(changed))["exercise"]["id"] = "different"
        with self.assertRaisesRegex(ValueError, "exercise"):
            catalog.compatible(self.module, changed)
        changed["courses"][0]["project"] = True
        with self.assertRaisesRegex(ValueError, "project"):
            catalog.compatible(self.module, changed)

    def test_standalone_release(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            shutil.copytree(catalog.ROOT / "schemas", root / "schemas")
            (root / "packages").mkdir()
            file = root / "packages/example.readings.json"
            file.write_bytes(json.dumps(self.module).encode())
            with patch.object(catalog, "ROOT", root):
                local = catalog.collect()
                entry = catalog.load(local)["entries"][0]
                self.assertEqual(entry["sha256"], hashlib.sha256(file.read_bytes()).hexdigest())
                (root / "catalog.json").write_bytes(local)
                catalog.git("init", "--quiet", "--initial-branch=main", "--object-format=sha1")
                catalog.git("add", "catalog.json", "packages")
                catalog.git("-c", "user.name=Registry", "-c", "user.email=test@example.invalid",
                            "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null",
                            "commit", "--quiet", "-m", "Test fixture")
                sha = catalog.git("rev-parse", "HEAD").decode().strip()
                self.assertEqual(catalog.collect(sha), local)
                repo = "example/registry"
                remote = root / "catalog.github.json"
                remote.write_bytes(catalog.pinned(repo, sha))
                catalog.check_release(remote, repo)
                url = catalog.load(remote.read_bytes())["entries"][0]["package"]
                self.assertEqual(url, f"https://raw.githubusercontent.com/{repo}/{sha}/packages/{file.name}")
                remote.write_bytes(remote.read_bytes().replace(b"example/registry", b"someone/registry"))
                with self.assertRaisesRegex(ValueError, "pinned release"):
                    catalog.check_release(remote, repo)
                file.write_bytes(file.read_bytes() + b"\n")
                with self.assertRaisesRegex(ValueError, "higher"):
                    catalog.collect(sha)
                self.module["version"] = "1.1.0"
                file.write_bytes(json.dumps(self.module).encode())
                self.assertNotEqual(catalog.collect(sha), local)


if __name__ == "__main__":
    unittest.main()
