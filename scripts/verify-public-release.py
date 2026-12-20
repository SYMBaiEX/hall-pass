"""Verify a published desktop release by downloading its assets anonymously."""
import argparse
import hashlib
from pathlib import Path
import re
import runpy
import subprocess
import tempfile
import time
import tomllib
from http.client import HTTPException
from urllib.error import HTTPError, URLError
from urllib.parse import urlsplit
from urllib.request import HTTPRedirectHandler, ProxyHandler, Request, build_opener

publisher = runpy.run_path(str(Path(__file__).with_name("publish-desktop.py")))
api = publisher["api"]
cli = publisher["cli"]
require = publisher["require"]
digest = publisher["digest"]
check_run = publisher["check_run"]
packages = publisher["packages"]
validate_release = publisher["validate_release"]
BASE = f"https://github.com/{publisher['REPO']}/releases"


def require_https(url):
    parsed = urlsplit(url)
    require(parsed.scheme == "https" and parsed.hostname and not (parsed.username or parsed.password),
            "Expected an anonymous HTTPS URL")


class HTTPSOnly(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        require_https(newurl)
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def anonymous_digest(url, expected_size):
    require_https(url)
    opener = build_opener(ProxyHandler({}), HTTPSOnly())
    deadline = time.monotonic() + 300
    for attempt in range(4):
        result = hashlib.sha256()
        size = 0
        try:
            request = Request(url, headers={"User-Agent": "Hall-Pass-public-verifier"})
            with opener.open(request, timeout=60) as response:
                while chunk := response.read1(1024 * 1024):
                    size += len(chunk)
                    require(size <= expected_size, f"Download exceeded expected size: {url}")
                    require(time.monotonic() <= deadline, f"Download exceeded five minutes: {url}")
                    result.update(chunk)
            return result.hexdigest(), size
        except (HTTPError, URLError, HTTPException, OSError) as error:
            if attempt == 3 or time.monotonic() >= deadline:
                # Do not expose signed CDN redirect URLs in errors.
                kind = f"HTTP {error.code}" if isinstance(error, HTTPError) else type(error).__name__
                raise ValueError(f"Anonymous download failed: {url} ({kind})") from None
            time.sleep(2 ** attempt)


def verify_downloads(tag, assets, download=anonymous_digest):
    expected = {path.name: (digest(path), path.stat().st_size) for path in assets}
    require(len(assets) == len(expected) == 9 and
            {"appcast.xml", "Hall-Pass-macOS-arm64.dmg"} <= expected.keys(),
            "Expected nine distinct desktop release assets")
    for directory, names in [(f"download/{tag}", sorted(expected)),
                             ("latest/download", ["appcast.xml", "Hall-Pass-macOS-arm64.dmg"])]:
        for name in names:
            url = f"{BASE}/{directory}/{name}"
            size = expected[name][1]
            require(size > 0 and download(url, size) == expected[name],
                    f"Anonymous release download differs from verified asset: {url}")


def verify_public(run_id):
    version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
    require(re.fullmatch(r"\d+\.\d+\.\d+", version), "Expected a release version")
    tag = f"v{version}"
    sha = cli("git", "rev-parse", "HEAD")
    subprocess.run(["git", "diff", "--exit-code", "--quiet", "HEAD"], check=True)
    require(api(f"commits/refs/tags/{tag}")["sha"] == sha, "Remote tag differs from this checkout")
    latest = api("releases/latest")
    require(latest["tag_name"] == tag and latest["draft"] is False and latest["prerelease"] is False,
            "Expected the exact tagged version to be the public latest release")
    attempt = check_run(run_id, tag, sha)
    with tempfile.TemporaryDirectory(prefix="hall-pass-public-") as temporary:
        assets = packages(Path(temporary), version, sha, run_id)
        # The signing Mac separately verifies the ZIP, appcast and notarization.
        for archive in [path for path in assets if path.parent == publisher["MAC"] and path.suffix in {".zip", ".dmg"}]:
            sidecar = archive.with_name(archive.name + ".sha256")
            require(sidecar.read_bytes() == f"{digest(archive)}  {archive.name}\n".encode(),
                    f"Local Mac checksum mismatch: {archive.name}")
        validate_release(latest, tag, assets, draft=False)
        verify_downloads(tag, assets)
        require(check_run(run_id, tag, sha) == attempt and api(f"commits/refs/tags/{tag}")["sha"] == sha,
                "Release tag or native builds changed during verification")
        current = api("releases/latest")
        require(current["id"] == latest["id"], "The latest release changed during verification")
        validate_release(current, tag, assets, draft=False)
    print(f"Verified nine anonymous assets and both latest-client links for {tag} ({sha})")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run_id", type=int)
    args = parser.parse_args()
    try:
        verify_public(args.run_id)
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Public release verification failed: {error}\n")
