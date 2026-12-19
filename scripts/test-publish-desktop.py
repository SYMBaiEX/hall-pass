"""Exercise the joint release validation without network access."""
import hashlib
import importlib.util
import json
import shutil
from pathlib import Path
import tempfile
import unittest
from unittest import mock


SPEC = importlib.util.spec_from_file_location(
    "publish_desktop", Path(__file__).with_name("publish-desktop.py")
)
publisher = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(publisher)

VERSION = "0.1.31"
TAG = f"v{VERSION}"
SHA = "a" * 40
OTHER_SHA = "b" * 40


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def make_run():
    return {
        "id": 12345,
        "name": "Desktop packages",
        "path": ".github/workflows/desktop.yml",
        "event": "push",
        "head_branch": TAG,
        "head_sha": SHA,
        "status": "completed",
        "conclusion": "success",
        "run_attempt": 1,
    }


def make_jobs():
    return [
        {"name": "package (ubuntu-24.04, linux, x86_64-unknown-linux-gnu, tar.gz)",
         "status": "completed", "conclusion": "success"},
        {"name": "package (windows-2022, windows, x86_64-pc-windows-msvc, zip)",
         "status": "completed", "conclusion": "success"},
    ]


def make_package(folder, platform):
    extension, target = {
        "linux": ("tar.gz", "x86_64-unknown-linux-gnu"),
        "windows": ("zip", "x86_64-pc-windows-msvc"),
    }[platform]
    package = folder / f"Hall-Pass-{VERSION}-{platform}-x86_64.{extension}"
    checksum = folder / f"{package.name}.sha256"
    provenance = folder / f"{package.name}.json"
    package.write_bytes(b"Example package bytes")
    digest = sha256(package)
    checksum.write_text(f"{digest}  {package.name}\n")
    provenance.write_text(json.dumps({
        "version": VERSION, "commit": SHA, "target": target, "sha256": digest,
    }) + "\n")
    return package, checksum, provenance


def make_release(assets, *, draft=True):
    return {
        "id": 5678,
        "tag_name": TAG,
        "draft": draft,
        "prerelease": False,
        "assets": [
            {"id": index, "name": asset.name, "size": asset.stat().st_size,
             "state": "uploaded", "digest": f"sha256:{sha256(asset)}"}
            for index, asset in enumerate(assets, 1)
        ],
    }


class TestRunValidation(unittest.TestCase):
    def test_accepts_successful_tag_run(self):
        publisher.validate_run(make_run(), make_jobs(), TAG, SHA)

    def test_accepts_manual_exact_tag_dispatch(self):
        run = make_run()
        run["event"] = "workflow_dispatch"
        publisher.validate_run(run, make_jobs(), TAG, SHA)

    def test_refuses_invalid_runs(self):
        for invalid in [
            {"head_sha": OTHER_SHA},
            {"head_branch": "main"},
            {"event": "pull_request"},
            {"path": ".github/workflows/other.yml"},
            {"status": "in_progress"},
            {"conclusion": "failure"},
        ]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                publisher.validate_run(make_run() | invalid, make_jobs(), TAG, SHA)

    def test_refuses_incomplete_or_unsuccessful_matrix(self):
        for jobs in [
            make_jobs()[:1],
            [make_jobs()[0]] * 2,
            [make_jobs()[0], make_jobs()[1] | {"conclusion": "failure"}],
            [make_jobs()[0], make_jobs()[1] | {"status": "in_progress"}],
        ]:
            with self.subTest(jobs=jobs), self.assertRaises(ValueError):
                publisher.validate_run(make_run(), jobs, TAG, SHA)


class TestPackageValidation(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.folder = Path(self.temp.name)

    def test_accepts_each_target(self):
        for platform in ["linux", "windows"]:
            with self.subTest(platform=platform):
                folder = self.folder / platform
                folder.mkdir()
                make_package(folder, platform)
                publisher.validate_package(folder, platform, VERSION, SHA)

    def test_refuses_bad_metadata(self):
        for index, invalid in enumerate([
            {"version": "0.1.30"}, {"commit": OTHER_SHA},
            {"target": "x86_64-pc-windows-msvc"}, {"sha256": "0" * 64},
        ]):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                folder = self.folder / str(index)
                folder.mkdir()
                _, _, provenance = make_package(folder, "linux")
                provenance.write_text(json.dumps(json.loads(provenance.read_text()) | invalid))
                publisher.validate_package(folder, "linux", VERSION, SHA)

    def test_refuses_tampered_archive(self):
        package, _, _ = make_package(self.folder, "linux")
        package.write_bytes(b"tampered")
        with self.assertRaises(ValueError):
            publisher.validate_package(self.folder, "linux", VERSION, SHA)

    def test_refuses_bad_checksum_sidecar(self):
        package, checksum, _ = make_package(self.folder, "linux")
        checksum.write_text(f"{sha256(package)}  another.tar.gz\n")
        with self.assertRaises(ValueError):
            publisher.validate_package(self.folder, "linux", VERSION, SHA)

    def test_refuses_missing_provenance(self):
        _, _, provenance = make_package(self.folder, "linux")
        provenance.unlink()
        with self.assertRaises(ValueError):
            publisher.validate_package(self.folder, "linux", VERSION, SHA)


class TestReleaseValidation(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        folder = Path(self.temp.name)
        names = [
            "Hall-Pass-macOS-arm64.dmg", "Hall-Pass-macOS-arm64.dmg.sha256",
            "Hall-Pass-macOS-arm64.zip", "Hall-Pass-macOS-arm64.zip.sha256",
            "appcast.xml",
            f"Hall-Pass-{VERSION}-linux-x86_64.tar.gz",
            f"Hall-Pass-{VERSION}-linux-x86_64.tar.gz.sha256",
            f"Hall-Pass-{VERSION}-windows-x86_64.zip",
            f"Hall-Pass-{VERSION}-windows-x86_64.zip.sha256",
        ]
        self.assets = [folder / name for name in names]
        for asset in self.assets:
            asset.write_bytes(asset.name.encode("ascii"))

    def test_accepts_complete_draft_or_public_release(self):
        for draft in [True, False]:
            with self.subTest(draft=draft):
                publisher.validate_release(make_release(self.assets, draft=draft),
                                           TAG, self.assets, draft=draft)

    def test_refuses_wrong_release_state_or_tag(self):
        for invalid in [
            {"draft": False}, {"prerelease": True}, {"tag_name": "v0.1.30"},
        ]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                publisher.validate_release(make_release(self.assets) | invalid,
                                           TAG, self.assets, draft=True)

    def test_refuses_missing_duplicate_or_unexpected_assets(self):
        assets = make_release(self.assets)["assets"]
        for bad_assets in [
            assets[:-1],
            assets + [assets[0]],
            assets + [assets[0] | {"name": "old.zip", "id": 999}],
        ]:
            with self.subTest(count=len(bad_assets)), self.assertRaises(ValueError):
                publisher.validate_release(make_release(self.assets) | {"assets": bad_assets},
                                           TAG, self.assets, draft=True)

    def test_refuses_bad_asset_digest_size_or_state(self):
        for invalid in [
            {"digest": "sha256:" + "0" * 64}, {"digest": None},
            {"size": 0}, {"state": "starter"},
        ]:
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                release = make_release(self.assets)
                release["assets"][0].update(invalid)
                publisher.validate_release(release, TAG, self.assets, draft=True)


class TestPublishOrchestration(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.work = Path(self.temp.name)
        self.notes = self.work / "notes.md"
        self.notes.write_text("Release notes")
        self.assets = []
        for name in [
            "appcast.xml", "Hall-Pass-macOS-arm64.zip",
            "Hall-Pass-macOS-arm64.zip.sha256", "Hall-Pass-macOS-arm64.dmg",
            "Hall-Pass-macOS-arm64.dmg.sha256",
            f"Hall-Pass-{VERSION}-windows-x86_64.zip",
            f"Hall-Pass-{VERSION}-windows-x86_64.zip.sha256",
            f"Hall-Pass-{VERSION}-linux-x86_64.tar.gz",
            f"Hall-Pass-{VERSION}-linux-x86_64.tar.gz.sha256",
        ]:
            path = self.work / name
            path.write_text(name)
            self.assets.append(path)
        self.previous = "v0.1.30"
        self.latest = {"tag_name": self.previous}
        self.draft = make_release(self.assets) | {
            "name": f"Hall Pass {VERSION}", "body": "Release notes",
            "html_url": "https://example.invalid/release",
        }
        self.existing = [self.draft["id"]]
        self.events = []
        self.download_bad = False
        self.move_previous = False
        self._patch(publisher.subprocess, "check_output", side_effect=AssertionError("Unmocked subprocess"))
        self._patch(publisher.subprocess, "run")
        self._patch(publisher, "api", side_effect=self.api)
        self._patch(publisher, "cli", side_effect=self.cli)
        self._patch(publisher, "packages", return_value=self.assets)
        self._patch(publisher, "check_run", return_value=1)
        self._patch(publisher.tomllib, "loads", return_value={"package": {"version": VERSION}})

    def _patch(self, target, attr, **kwargs):
        patcher = mock.patch.object(target, attr, **kwargs)
        self.addCleanup(patcher.stop)
        return patcher.start()

    def api(self, path, *args):
        if path == "releases/latest":
            return self.latest
        if path == f"commits/refs/tags/{TAG}":
            return {"sha": SHA}
        if path.startswith("releases?"):
            return [[{"id": release_id, "tag_name": TAG} for release_id in self.existing]]
        if path == f"releases/{self.draft['id']}":
            if args:
                self.assertEqual(args, ("--method", "PATCH", "-F", "draft=false",
                                        "-f", "make_latest=true"))
                self.events.append("patch")
                self.latest = self.draft | {"draft": False}
                return self.latest
            self.events.append("draft-read")
            return self.draft
        raise AssertionError(f"Unexpected API {path} {args}")

    def cli(self, *args):
        if args == ("git", "rev-parse", "HEAD"):
            return SHA
        if args[:3] == ("gh", "release", "create"):
            self.assertIn("--draft", args)
            self.assertIn("--verify-tag", args)
            self.assertNotIn("--latest", args)
            self.assertEqual(args[-9:], tuple(self.assets))
            self.events.append("create-draft")
            self.existing = [self.draft["id"]]
            return ""
        if args[:3] == ("gh", "release", "download"):
            folder = args[args.index("--dir") + 1]
            folder.mkdir()
            for asset in self.assets:
                shutil.copyfile(asset, folder / asset.name)
            if self.download_bad:
                (folder / self.assets[0].name).write_bytes(b"bad bytes")
            if self.move_previous:
                self.latest = {"tag_name": "v0.1.32"}
            self.events.append("download")
            return ""
        raise AssertionError(f"Unexpected CLI arguments {args}")

    def publish(self, publish_id):
        # The actual Cargo manifest is read, but TOML parsing is mocked to
        # keep these fixtures independent of the checkout's package version.
        publisher.publish(self.work, self.notes, 12345, publish_id)

    def test_stage_only_creates_draft(self):
        self.existing = []
        self.publish(None)
        self.assertEqual(self.events.count("create-draft"), 1)
        self.assertIn("draft-read", self.events)
        self.assertNotIn("patch", self.events)
        self.assertEqual(self.latest["tag_name"], self.previous)

    def test_stage_refuses_existing_release(self):
        with self.assertRaises(ValueError):
            self.publish(None)
        self.assertNotIn("create-draft", self.events)
        self.assertNotIn("patch", self.events)

    def test_wrong_id_fails_before_mutation(self):
        with self.assertRaises(ValueError):
            self.publish(self.draft["id"] + 1)
        self.assertNotIn("download", self.events)
        self.assertNotIn("patch", self.events)
        self.assertNotIn("create-draft", self.events)

    def test_publish_verifies_draft_download_before_single_patch(self):
        self.publish(self.draft["id"])
        patch = self.events.index("patch")
        before = self.events[:patch]
        self.assertIn("download", before)
        self.assertIn("draft-read", before[:before.index("download")])
        self.assertIn("draft-read", before[before.index("download") + 1:])
        self.assertEqual(self.events.count("patch"), 1)
        self.assertEqual(self.latest["tag_name"], TAG)
        self.assertFalse(self.latest["draft"])
        self.assertEqual(self.events.count("download"), 2)
        self.assertLess(self.events.index("patch"), len(self.events) - 1)

    def test_uncertain_publication_does_not_send_a_second_request(self):
        with unittest.mock.patch.object(publisher, "api", wraps=publisher.api) as call:
            def timeout(path, *args):
                if "PATCH" in args:
                    self.events.append("attempt")
                    raise TimeoutError("No response from GitHub")
                return self.api(path, *args)

            call.side_effect = timeout
            with self.assertRaisesRegex(ValueError, "may already be public.*5678"):
                self.publish(self.draft["id"])
        self.assertEqual(self.events.count("attempt"), 1)

    def test_missing_or_incomplete_draft_never_published(self):
        self.existing.clear()
        with self.assertRaises(ValueError):
            self.publish(self.draft["id"])
        self.existing = [self.draft["id"]]
        self.draft["assets"].pop()
        with self.assertRaises(ValueError):
            self.publish(self.draft["id"])
        self.assertNotIn("patch", self.events)

    def test_tampered_download_never_published(self):
        self.download_bad = True
        with self.assertRaises(ValueError):
            self.publish(self.draft["id"])
        self.assertIn("download", self.events)
        self.assertNotIn("patch", self.events)

    def test_previous_release_moving_aborts_publication(self):
        self.move_previous = True
        with self.assertRaises(ValueError):
            self.publish(self.draft["id"])
        self.assertIn("download", self.events)
        self.assertNotIn("patch", self.events)


if __name__ == "__main__":
    unittest.main()
