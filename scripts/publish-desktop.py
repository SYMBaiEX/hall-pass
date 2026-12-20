"""Stage all Hall Pass desktops in one draft, then publish that verified draft by ID.

Every invocation runs the Apple, Sparkle and previous feed checks.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
import tomllib

REPO = "SYMBaiEX/hall-pass"
TARGETS = {
    "linux": ("ubuntu-24.04", "x86_64-unknown-linux-gnu", "tar.gz"),
    "windows": ("windows-2022", "x86_64-pc-windows-msvc", "zip"),
}
MAC = Path("dist/notarized")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as archive:
        return hashlib.file_digest(archive, "sha256").hexdigest()


def validate_run(run, jobs, tag, sha):
    require(run["path"] == ".github/workflows/desktop.yml"
            and run["name"] == "Desktop packages"
            and run["event"] in {"push", "workflow_dispatch"}
            and run["head_branch"] == tag and run["head_sha"] == sha,
            "Expected the desktop workflow for the exact release tag and commit")
    expected = {f"package ({os}, {platform}, {target}, {extension})"
                for platform, (os, target, extension) in TARGETS.items()}
    require(len(jobs) == len(expected) and {job["name"] for job in jobs} == expected,
            "Expected exactly one package job on each native runner")
    for job in [run, *jobs]:
        require(job["status"] == "completed" and job["conclusion"] == "success",
                f"Workflow or package job did not succeed: {job['name']}")


def validate_package(folder, platform, version, sha):
    _, target, extension = TARGETS[platform]
    archive = folder / f"Hall-Pass-{version}-{platform}-x86_64.{extension}"
    checksum = folder / f"{archive.name}.sha256"
    provenance = folder / f"{archive.name}.json"
    files = {archive, checksum, provenance}
    require(set(folder.iterdir()) == files and all(p.is_file() and not p.is_symlink() for p in files),
            f"Missing or unexpected files in {platform} package")
    value = digest(archive)
    require(archive.stat().st_size and checksum.read_bytes() == f"{value}  {archive.name}\n".encode(),
            f"Package checksum failed for {archive.name}")
    require(json.loads(provenance.read_bytes()) == {
        "version": version, "commit": sha, "target": target, "sha256": value,
    }, f"Wrong provenance for {archive.name}")
    return [archive, checksum]


def validate_release(release, tag, assets, *, draft):
    require(release["tag_name"] == tag and release["draft"] is draft and release["prerelease"] is False,
            "Unexpected release tag, draft or prerelease state")
    remote = {asset["name"]: asset for asset in release["assets"]}
    require(len(release["assets"]) == len(remote) == len(assets) == 9
            and set(remote) == {path.name for path in assets},
            "The release must contain exactly the nine expected assets")
    for path in assets:
        entry = remote[path.name]
        require(entry["state"] == "uploaded" and entry["size"] == path.stat().st_size > 0
                and entry.get("digest") == f"sha256:{digest(path)}",
                f"Upload is incomplete or differs from {path.name}")


def cli(*args):
    return subprocess.check_output(args, text=True).strip()


def api(path, *args):
    return json.loads(cli("gh", "api", f"repos/{REPO}/{path}", *args))


def check_source(tag, sha, previous):
    require(re.fullmatch(r"v\d+\.\d+\.\d+", previous)
            and cli("git", "rev-parse", "HEAD") == sha
            and api(f"commits/refs/tags/{tag}")["sha"] == sha,
            "The remote version tag must match this checkout")
    subprocess.run(["git", "diff", "--exit-code", "--quiet", "HEAD"], check=True)
    require(api("releases/latest")["tag_name"] == previous and previous != tag,
            "The latest update changed. Recheck the signed feed before publishing.")


def check_run(run_id, tag, sha):
    path = f"actions/runs/{run_id}"
    run = api(path)
    require(run["id"] == run_id and run["repository"]["full_name"] == REPO
            and run["head_repository"]["full_name"] == REPO, "Unexpected release repository")
    jobs = api(f"{path}/jobs?filter=latest&per_page=100")
    require(jobs["total_count"] == len(jobs["jobs"]), "Incomplete list of native builds")
    validate_run(run, jobs["jobs"], tag, sha)
    return run["run_attempt"]


def packages(work, version, sha, run_id):
    assets = [MAC / "appcast.xml"]
    for suffix in ("dmg", "zip"):
        archive = MAC / f"Hall-Pass-macOS-arm64.{suffix}"
        assets.extend([archive, MAC / f"{archive.name}.sha256"])
    for platform in TARGETS:
        folder = work / platform
        cli("gh", "run", "download", str(run_id), "--repo", REPO,
            "--name", f"desktop-{platform}-{sha}", "--dir", folder)
        assets.extend(validate_package(folder, platform, version, sha))
    return assets


def candidates(tag):
    pages = api("releases?per_page=100", "--paginate", "--slurp")
    return [release["id"] for page in pages for release in page if release["tag_name"] == tag]


def verify_draft(release_id, tag, title, notes, assets):
    draft = api(f"releases/{release_id}")
    require(draft["id"] == release_id and draft["name"] == title
            and (draft["body"] or "").strip() == notes.read_text().strip(),
            "The draft ID, title or notes changed")
    validate_release(draft, tag, assets, draft=True)
    return draft


def publish(work, notes, run_id, publish_id):
    version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
    require(re.fullmatch(r"\d+\.\d+\.\d+", version) and notes.read_text().strip(),
            "Expected a release version and nonempty release notes")
    tag = f"v{version}"
    title = f"Hall Pass {version}"
    sha = cli("git", "rev-parse", "HEAD")
    previous = api("releases/latest")["tag_name"]
    check_source(tag, sha, previous)
    subprocess.run(["bash", "scripts/verify-mac-update.sh", previous], check=True)
    attempt = check_run(run_id, tag, sha)
    existing = candidates(tag)
    if publish_id is None:
        require(not existing, f"A release or draft for {tag} already exists. Inspect it before resuming.")
    else:
        require(existing == [publish_id], f"Expected one existing draft for {tag} with ID {publish_id}")
    assets = packages(work, version, sha, run_id)
    if publish_id is None:
        check_source(tag, sha, previous)
        cli("gh", "release", "create", tag, "--repo", REPO, "--verify-tag", "--draft",
            "--title", title, "--notes-file", notes, *assets)
        ids = candidates(tag)
        require(len(ids) == 1, "Could not identify a unique release draft")
        verify_draft(ids[0], tag, title, notes, assets)
        check_source(tag, sha, previous)
        print(f"Verified all nine assets in draft {ids[0]}. {previous} remains the latest release.")
        return

    # A second invocation independently fetches CI artifacts and the actual
    # draft bytes. It never replaces, adds or deletes assets on an existing draft.
    draft = verify_draft(publish_id, tag, title, notes, assets)
    download = work / "draft"
    cli("gh", "release", "download", tag, "--repo", REPO, "--dir", download)
    require({path.name for path in download.iterdir()} == {path.name for path in assets},
            "Unexpected files in the downloaded draft")
    validate_release(draft, tag, list(download.iterdir()), draft=True)
    check_source(tag, sha, previous)
    require(check_run(run_id, tag, sha) == attempt, "The native builds were rerun during publication")
    verify_draft(publish_id, tag, title, notes, assets)
    try:
        public = api(f"releases/{publish_id}", "--method", "PATCH",
                     "-F", "draft=false", "-f", "make_latest=true")
        validate_release(public, tag, assets, draft=False)
        latest = api("releases/latest")
        require(latest["id"] == publish_id, "New release is not yet the latest")
        validate_release(latest, tag, assets, draft=False)
        live = work / "published"
        cli("gh", "release", "download", tag, "--repo", REPO, "--dir", live)
        validate_release(latest, tag, list(live.iterdir()), draft=False)
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        raise ValueError(f"{tag} may already be public. Inspect release {publish_id} "
                         f"and its feed before retrying. {error}") from error
    print(f"Published all three desktops and the signed feed at {public['html_url']}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("notes", type=Path)
    parser.add_argument("run_id", type=int)
    parser.add_argument("--publish", type=int, metavar="DRAFT_ID")
    args = parser.parse_args()
    try:
        with tempfile.TemporaryDirectory(dir=".build") as tmp:
            publish(Path(tmp), args.notes.resolve(), args.run_id, args.publish)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
