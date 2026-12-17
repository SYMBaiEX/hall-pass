"""Create the open-source archive from the checkout, excluding user data and builds."""
import hashlib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'dist/Hall-Pass-source.zip'
TREES = ('Art', 'Vendor', 'src', 'tests', 'docs', 'modules', 'curriculum',
         'registry', 'scripts', 'templates', 'music-auth', '.agents/skills/hall-pass-companion')
FILES = ('.gitignore', 'build.rs', 'Cargo.lock', 'Cargo.toml', 'package.json', 'LICENSE', 'README.md', 'THIRD_PARTY.md')


def files():
    for name in FILES:
        yield ROOT / name
    yield from sorted((ROOT / 'Courses').glob('*-sources.md'))
    for name in TREES:
        for f in sorted((ROOT / name).rglob('*')):
            if set(f.parts) & {'.git', '.vercel', '.DS_Store', '__pycache__', '.venv', 'node_modules'}:
                continue
            if f.is_file() and f.suffix not in ('.pyc', '.pyo'):
                yield f


if __name__ == '__main__':
    OUT.parent.mkdir(exist_ok=True)
    stage = OUT.with_suffix('.tmp')
    with zipfile.ZipFile(stage, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for f in files():
            path = f.relative_to(ROOT)
            if f.is_symlink() or f.resolve() != f or f.name.startswith('.env'):
                raise SystemExit(f'Check unexpected entry {path}')
            z.write(f, 'Hall-Pass/' + path.as_posix())
    with zipfile.ZipFile(stage) as z:
        if z.testzip() is not None:
            raise SystemExit('Archive verification failed')
        print(len(z.namelist()), 'source and content files')
    stage.replace(OUT)
    digest = hashlib.sha256(OUT.read_bytes()).hexdigest()
    OUT.with_suffix('.zip.sha256').write_text(f'{digest}  {OUT.name}\n')
    print(OUT)
