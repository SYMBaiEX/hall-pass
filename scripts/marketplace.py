#!/usr/bin/env python3
"""The only bridge from the client build to the independent Marketplace checkout."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from urllib.request import urlopen

ROOT = Path(__file__).resolve().parents[1]
LINK = ROOT / "marketplace"
LOCK = ROOT / "marketplace.lock"
REPO = "SYMBaiEX/hall-pass-marketplace"
RAW = "https://raw.githubusercontent.com/" + REPO
MAX = 16 * 1024 * 1024
# Preserve sync replay order for existing learners. New paths follow in catalog order.
FIRST = ["general", "cs", "web", "ai", "chain", "quantum", "agentic-engineering", "vibe-coding"]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pin():
    value = json.loads(LOCK.read_bytes())
    if not re.fullmatch('[0-9a-f]{40}', value['revision']) or not re.fullmatch('[0-9a-f]{64}', value['catalogSha256']):
        raise ValueError("Invalid marketplace.lock")
    return value


def git(path, *args):
    return subprocess.check_output(["git", "-C", str(path), *args], text=True).strip()


def link(path, *, locked=False):
    target = path.resolve(strict=True)
    if not (target / "catalog.json").is_file() or not (target / "packages").is_dir():
        raise ValueError("Expected a Hall Pass Marketplace checkout")
    if LINK.exists() and not LINK.is_symlink():
        raise ValueError("Refusing to replace the marketplace directory")
    # A failed checkout must leave the user's working reference untouched.
    packages(locked=locked, checkout=target)
    if LINK.is_symlink() and LINK.resolve() == target:
        return
    with tempfile.TemporaryDirectory(dir=ROOT) as tmp:
        staged = Path(tmp) / "link"
        staged.symlink_to(os.path.relpath(target, ROOT.resolve()), target_is_directory=True)
        staged.replace(LINK)


def setup():
    revision = pin()['revision']
    checkout = ROOT / '.build' / 'marketplace' / revision
    if not checkout.exists():
        checkout.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=checkout.parent) as tmp:
            stage = Path(tmp) / 'checkout'
            stage.mkdir()
            git(stage, 'init', '-q')
            git(stage, 'fetch', '--quiet', '--depth=1', '--no-tags', f'https://github.com/{REPO}.git', revision)
            git(stage, 'checkout', '-q', '--detach', revision)
            stage.rename(checkout)
    if git(checkout, 'rev-parse', 'HEAD') != revision or git(checkout, 'status', '--porcelain'):
        raise ValueError("Pinned checkout changed. Preserve local edits and clean the build cache.")
    link(checkout, locked=True)


def fetch(revision, name):
    url = f'{RAW}/{revision}/{name}'
    with urlopen(url, timeout=30) as response:
        if response.geturl() != url:
            raise ValueError("Unexpected Marketplace redirect")
        data = response.read(MAX + 1)
    if len(data) > MAX:
        raise ValueError("Marketplace file exceeds 16 MiB")
    return data


def community_hashes(catalog):
    # These IDs share the Cloud credit namespace with first-party paths.
    return {entry["id"]: entry["sha256"] for entry in catalog["entries"]
            if not entry["id"].startswith("org.hallpass.")}


def packages(*, locked=True, remote=False, checkout=None):
    """Use only public data files in a hosted build. Never run code from a package."""
    lock = pin()
    root = checkout or LINK

    def read(name):
        if remote:
            return fetch(lock['revision'], name)
        path = root / name
        if (path.is_symlink() or not path.is_file() or path.stat().st_size > MAX
                or (path.parent != root and path.parent.is_symlink())):
            raise ValueError(f"Invalid marketplace file {name}")
        return path.read_bytes()

    data = read("catalog.json")
    if locked and sha(data) != lock['catalogSha256']:
        raise ValueError("Checkout and marketplace.lock disagree. Run python3 scripts/marketplace.py setup.")
    catalog = json.loads(data)
    if locked and lock['community'] != community_hashes(catalog):
        raise ValueError("Community IDs do not match the locked Marketplace")
    entries = catalog['entries']
    if catalog['format'] != 1 or not 0 < len(entries) <= 2000:
        raise ValueError("Invalid catalog")

    def load(entry):
        key, path = entry['id'], entry['package']
        if not re.fullmatch(r'[a-z0-9-]+(?:\.[a-z0-9-]+)+', key) or path != f'packages/{key}.json':
            raise ValueError(f"Invalid package path for {key}")
        raw = read(path)
        if sha(raw) != entry['sha256']:
            raise ValueError(f"Digest mismatch for {key}")
        module = json.loads(raw)
        if any(module.get(k) != v for k, v in entry.items() if k not in ('package', 'sha256')):
            raise ValueError(f"Listing mismatch for {key}")
        return module
    with ThreadPoolExecutor(max_workers=4) as pool:
        modules = list(pool.map(load, entries))
    by_slug = {m['id'].split('.')[-1]: m for m in modules}
    if len(by_slug) != len(modules) or not set(FIRST) <= by_slug.keys():
        raise ValueError("Duplicate slug or missing core path")
    return [by_slug[s] for s in dict.fromkeys(FIRST + list(by_slug))]


def update():
    """Advance only to a published tree, after checking local and upstream bytes."""
    revision = git(LINK, 'rev-parse', 'HEAD')
    local = (LINK / 'catalog.json').read_bytes()
    if local != fetch(revision, "catalog.json"):
        raise ValueError("Commit and publish the catalog before updating the lock")
    # Resolve the published ref once so GitHub's branch CDN cache cannot select
    # an older index immediately after publication.
    published = git(ROOT, 'ls-remote', '--exit-code', f'https://github.com/{REPO}.git',
                    'refs/heads/published').split()[0]
    released = json.loads(fetch(published, 'catalog.github.json'))
    expected = json.loads(local)
    for e in expected['entries']:
        e['package'] = f"{RAW}/{revision}/" + e['package']
    if released != expected:
        raise ValueError("The public index does not point at this revision")
    packages(locked=False)
    LOCK.write_text(json.dumps(dict(revision=revision, catalogSha256=sha(local),
                                    community=community_hashes(expected)), indent=2) + '\n')


def revision(exercise):
    return sha(json.dumps(exercise, sort_keys=True).encode())[:24]


def protocol(paths):
    """Only keys needed to replay credits for uninstalled paths. No teaching material."""
    def credit(lesson):
        exercise = lesson["exercise"]
        return dict(id=lesson["id"], exerciseId=exercise["id"], xp=exercise["xp"],
                    kind=exercise["kind"], revision=revision(exercise))

    return [
        dict(id=m["id"], title=m["title"], version=m["version"], certificate=m.get("certificate", False),
             courses=[
                 dict(id=c["id"], title=c["title"], project=c["project"], chapters=[
                     dict(id=h["id"], lessons=[credit(lesson) for lesson in h["lessons"]])
                     for h in c["chapters"]
                 ]) for c in m["courses"]
             ]) for m in paths
    ]


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    actions = parser.add_subparsers(dest='action', required=True)
    actions.add_parser('link').add_argument('checkout', type=Path)
    actions.add_parser('protocol').add_argument('out', type=Path)
    for name in ['setup','update','verify']:
        actions.add_parser(name)
    args = parser.parse_args()
    if args.action == 'link':
        link(args.checkout, locked=bool(os.environ.get('CI')))
    elif args.action == 'setup':
        setup()
    elif args.action == 'update':
        update()
    if not LINK.is_dir():
        parser.error('Run python3 scripts/marketplace.py setup first, or link a trusted checkout.')
    paths = packages(locked=args.action not in ('link', 'protocol') or bool(os.environ.get('CI')))
    if args.action == 'protocol':
        args.out.write_text(json.dumps(protocol(paths), separators=(',', ':')))
    print(f'{len(paths)} verified paths in {LINK.resolve()}')
