"""Offline fixtures for anonymous desktop verification after publication."""
import hashlib
import io
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest import mock
from urllib.parse import urlparse


TAG = "v0.1.31"
BASE = "https://github.com/SYMBaiEX/hall-pass/releases"
NAMES = [
    "appcast.xml",
    "Hall-Pass-macOS-arm64.dmg",
    "Hall-Pass-macOS-arm64.dmg.sha256",
    "Hall-Pass-macOS-arm64.zip",
    "Hall-Pass-macOS-arm64.zip.sha256",
    "Hall-Pass-0.1.31-windows-x86_64.zip",
    "Hall-Pass-0.1.31-windows-x86_64.zip.sha256",
    "Hall-Pass-0.1.31-linux-x86_64.tar.gz",
    "Hall-Pass-0.1.31-linux-x86_64.tar.gz.sha256",
]


def describe(data):
    return hashlib.sha256(data).hexdigest(), len(data)


class TestPublicDownloads(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        folder = Path(temp.name)
        self.assets = []
        self.remote = {}
        for name in NAMES:
            path = folder / name
            data = name.encode("ascii") + b" synthetic release content"
            path.write_bytes(data)
            self.assets.append(path)
            self.remote[f"{BASE}/download/{TAG}/{name}"] = describe(data)
            if name in {"appcast.xml", "Hall-Pass-macOS-arm64.dmg"}:
                self.remote[f"{BASE}/latest/download/{name}"] = describe(data)
        self.requests = []
        # Regression tests must never reach the network or a subprocess,
        # including through a future change to the publisher integration.
        for target in ["socket.socket", "subprocess.run", "subprocess.check_output",
                       "urllib.request.urlopen"]:
            patcher = mock.patch(target, side_effect=AssertionError("External action"))
            self.addCleanup(patcher.stop)
            patcher.start()
        module = runpy.run_path(str(Path(__file__).with_name("verify-public-release.py")))
        self.verify = module["verify_downloads"]
        self.verify_public = module["verify_public"]
        self.require_https = module["require_https"]
        self.anonymous_digest = module["anonymous_digest"]

    def download(self, url, expected_size):
        self.assertGreater(expected_size, 0)
        self.requests.append(url)
        parts = urlparse(url)
        self.assertEqual(parts.scheme, "https")
        self.assertEqual(parts.netloc, "github.com")
        return self.remote[url]

    def test_all_versioned_and_latest_downloads_match(self):
        self.verify(TAG, self.assets, self.download)
        self.assertCountEqual(self.requests, list(self.remote))
        self.assertEqual(len(self.requests), 11)

    def test_stale_latest_feed_or_installer_is_rejected(self):
        for name in ["appcast.xml", "Hall-Pass-macOS-arm64.dmg"]:
            with self.subTest(name=name):
                url = f"{BASE}/latest/download/{name}"
                expected = self.remote[url]
                self.remote[url] = ("a" * 64, expected[1])
                try:
                    with self.assertRaises(ValueError):
                        self.verify(TAG, self.assets, self.download)
                finally:
                    self.remote[url] = expected

    def test_versioned_download_digest_mismatch_is_rejected(self):
        url = f"{BASE}/download/{TAG}/Hall-Pass-0.1.31-windows-x86_64.zip"
        _, size = self.remote[url]
        self.remote[url] = ("b" * 64, size)
        with self.assertRaises(ValueError):
            self.verify(TAG, self.assets, self.download)

    def test_versioned_download_size_mismatch_is_rejected(self):
        url = f"{BASE}/download/{TAG}/Hall-Pass-0.1.31-linux-x86_64.tar.gz"
        digest, size = self.remote[url]
        self.remote[url] = (digest, size + 1)
        with self.assertRaises(ValueError):
            self.verify(TAG, self.assets, self.download)

    def test_rejects_plain_http_and_embedded_identity(self):
        for url in ["http://github.com/example", "https://name@github.com/example",
                    "https://name:secret@github.com/example"]:
            with self.subTest(url=url), self.assertRaises(ValueError):
                self.require_https(url)

    def test_anonymous_get_hashes_only_the_expected_size(self):
        url = f"{BASE}/latest/download/appcast.xml"
        data = b"synthetic release feed"
        with mock.patch.dict(self.anonymous_digest.__globals__, {"build_opener": mock.Mock()}) as namespace:
            opener = namespace["build_opener"].return_value
            opener.open.side_effect = [io.BytesIO(data), io.BytesIO(data + b"extra")]
            self.assertEqual(self.anonymous_digest(url, len(data)), describe(data))
            with self.assertRaisesRegex(ValueError, "exceeded expected size"):
                self.anonymous_digest(url, len(data))
            self.assertEqual(opener.open.call_count, 2)
            for call in opener.open.call_args_list:
                request = call.args[0]
                self.assertEqual(request.get_method(), "GET")
                self.assertEqual(request.full_url, url)
                self.assertEqual(set(dict(request.header_items())), {"User-agent"})

    def test_overslow_transfer_stops_without_retry(self):
        clock = mock.Mock()
        clock.monotonic.side_effect = [50, 351]
        opener = mock.Mock()
        opener.open.return_value = io.BytesIO(b"abc")
        with mock.patch.dict(self.anonymous_digest.__globals__, {
            "time": clock, "build_opener": mock.Mock(return_value=opener)
        }), self.assertRaisesRegex(ValueError, "exceeded five minutes"):
            self.anonymous_digest(f"{BASE}/latest/download/appcast.xml", 100)
        opener.open.assert_called_once()
        clock.sleep.assert_not_called()

    def run_postflight(self, *, move_tag=False, change_attempt=False, move_latest=False):
        source = self.verify_public.__globals__
        latest = {"id": 23, "tag_name": TAG, "draft": False, "prerelease": False}
        sha = "a" * 40
        tag_reads = 0
        latest_reads = 0
        actions = []

        def api(path, *args):
            nonlocal tag_reads, latest_reads
            self.assertFalse(args, "Postflight must only issue API reads")
            if path.startswith("commits/refs/tags/"):
                self.assertEqual(path, f"commits/refs/tags/{TAG}")
                tag_reads += 1
                return {"sha": "b" * 40 if move_tag and tag_reads > 1 else sha}
            if path == "releases/latest":
                latest_reads += 1
                return latest | {"id": 24} if move_latest and latest_reads > 1 else latest
            self.fail(f"Unexpected API endpoint {path}")

        def run_check(run_id, tag, actual_sha):
            self.assertEqual((run_id, tag, actual_sha), (123, TAG, sha))
            actions.append("run")
            return 2 if change_attempt and actions.count("run") > 1 else 1

        def cli(*args):
            self.assertEqual(args, ("git", "rev-parse", "HEAD"))
            return sha

        def verify_downloads(tag, assets):
            actions.append("download")
            self.verify(tag, assets, self.download)

        with mock.patch.dict(source, {
            "api": api, "cli": cli, "check_run": run_check,
            "packages": mock.Mock(return_value=self.assets),
            "validate_release": mock.Mock(), "verify_downloads": verify_downloads,
        }), mock.patch.object(source["subprocess"], "run") as run, mock.patch.object(
            source["tomllib"], "loads", return_value={"package": {"version": TAG[1:]}},
        ):
            try:
                self.verify_public(123)
            finally:
                run.assert_called_once_with(["git", "diff", "--exit-code", "--quiet", "HEAD"], check=True)
                self.assertIn("download", actions)

    def test_successful_postflight_is_read_only(self):
        self.run_postflight()
        self.assertEqual(len(self.requests), 11)

    def test_changed_tag_fails_final_verification(self):
        with self.assertRaises(ValueError):
            self.run_postflight(move_tag=True)

    def test_rerun_during_download_fails_final_verification(self):
        with self.assertRaises(ValueError):
            self.run_postflight(change_attempt=True)

    def test_changed_latest_fails_final_verification(self):
        with self.assertRaises(ValueError):
            self.run_postflight(move_latest=True)


if __name__ == "__main__":
    unittest.main()
