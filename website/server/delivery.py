"""Verify client artifacts before publishing the web archive or signing the Mac app."""
import hashlib
import json
import os
from pathlib import Path
import re
from zipfile import ZipFile

POLICY = json.loads(Path(__file__).with_name('private.json').read_text())
SERVER_KEYS = (
    'HP_DB_TOKEN', 'HP_RUNNER_TOKEN', 'HP_EMAIL_API_TOKEN', 'HP_EMAIL_CODE_KEY',
    'HALL_PASS_GOOGLE_CLIENT_SECRET', 'HALL_PASS_GITHUB_CLIENT_SECRET',
)
KEY_HEADER = re.compile(rb'-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY-----')
BLOCKED = {'owner.json', 'private.json', 'content.bin', 'content.js', 'portal.js', 'auth.js', 'db.js'}
SENSITIVE = {'.key', '.p8', '.p12', '.pfx', '.mobileprovision', '.map'}


class DeliveryError(ValueError):
    pass


def _inspect(name, data, values, mac):
    # Only report the artifact path. Never log a matching value or excerpt.
    if any(value in name.encode() for value in values):
        raise DeliveryError('Private material in artifact path')
    path = Path(name.lower())
    if (path.name in BLOCKED or path.suffix in SENSITIVE or
            any(part.startswith('.env') for part in path.parts)):
        raise DeliveryError(f'Unexpected deployment file: {name}')
    if KEY_HEADER.search(data) or any(value in data for value in values):
        raise DeliveryError(f'Private material in client artifact: {name}')
    # The Mac distribution includes offline source guides that name these variables.
    if not mac and any(key.encode() in data for key in SERVER_KEYS):
        raise DeliveryError(f'Server configuration in client artifact: {name}')


def _files(root, mac=False):
    if root.is_symlink() or not root.is_dir():
        raise DeliveryError('Expected a real build directory')
    values = [os.environ[k].strip().encode() for k in SERVER_KEYS if os.environ.get(k, '').strip()]
    for path in root.rglob('*'):
        name = path.relative_to(root).as_posix()
        if path.is_symlink():
            # Sparkle and the bundled Python distribution use relative in-bundle links.
            if mac and not Path(os.readlink(path)).is_absolute() and path.resolve(strict=True).is_relative_to(root.resolve()):
                continue
            raise DeliveryError(f'Invalid artifact link: {name}')
        if path.is_dir():
            continue
        if not path.is_file():
            raise DeliveryError(f'Invalid artifact type: {name}')
        data = path.read_bytes()
        _inspect(name, data, values, mac)
        if path.suffix.lower() == '.zip':
            if name != 'runtime/python_stdlib.zip':
                raise DeliveryError(f'Unexpected archive: {name}')
            with ZipFile(path) as archive:
                for entry in archive.infolist():
                    _inspect(entry.filename, archive.read(entry), values, mac)
        yield name, data


def check_mac(app):
    if not (app / 'Contents/MacOS/Hall Pass').is_file():
        raise DeliveryError('Expected a built Hall Pass application')
    return sum(1 for _ in _files(app, mac=True))


def check_site(root):
    """Select archive members by policy, never by absence from public/."""
    config = json.loads((root / 'vercel.json').read_text())
    if config.get('outputDirectory') != 'public':
        raise DeliveryError('The only static output directory is public')
    protected = [*POLICY['pages'], '/data/:path*', '/media/:path*', '/api/sync', '/api/auth/:path*']
    for route in protected:
        targets = [r['destination'] for r in config['rewrites'] if r['source'] == route]
        if targets != ['/api/portal']:
            raise DeliveryError(f'Expected one portal rewrite for {route}')
    pages = {p[1:] + '.html' for p in POLICY['pages'] if p != '/dashboard'}
    private = pages | set(POLICY['assets']) | {'index.html', 'data/catalog.json'}
    public = {}
    for name, data in _files(root / 'public'):
        path = name.lower()
        route = '/' + path.split('/')[0].removesuffix('.html')
        if (route in POLICY['pages'] or path in private - {'index.html'} or
                route in {'/api', '/server', '/.study', '/data', '/auth', '/.git', '/.vercel'}):
            raise DeliveryError(f'Protected route in public output: {name}')
        public[name] = hashlib.sha256(data).digest()
    # The homepage and classic dashboard both use index.html with different bytes.
    # Shared assets copied to .study are excluded from the client archive.
    # Public marketing screenshots may duplicate private media under /showcase.
    published = {}
    for path, digest in public.items():
        published.setdefault(digest, set()).add(path)
    members = set()
    for name, data in _files(root / '.study'):
        digest = hashlib.sha256(data).digest()
        if name in private or re.fullmatch(r'data/(?:assets|lessons)/[a-z0-9-]+\.json', name):
            allowed = {'showcase/' + name[6:]} if name.startswith('media/') else set()
            if published.get(digest, set()) - allowed:
                raise DeliveryError(f'Private file copied to public output: {name}')
            members.add(name)
        elif public.get(name) != digest:
            raise DeliveryError(f'Unclassified workspace file: {name}')
    if missing := private - members:
        raise DeliveryError(f'Missing workspace files: {sorted(missing)}')
    return sorted(members)
