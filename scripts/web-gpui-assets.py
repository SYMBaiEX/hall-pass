"""Bind the browser bundle to the exact inputs Cargo used, including shared Rust and art."""
import argparse
import hashlib
from pathlib import Path
import shlex

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / 'web-gpui/assets.sha256'
DEPFILE = ROOT / 'web-gpui/target/wasm32-unknown-unknown/release/hall_pass_web.d'
# These need to be genuine Cargo inputs. Adding them to FIXED would mask
# a regression where the browser stopped importing the desktop views.
SHARED_VIEWS = {
    'src/ui/dashboard.rs', 'src/ui/dashboard_week.rs', 'src/ui/desk.rs',
    'src/ui/header.rs', 'src/ui/journey.rs',
}
FIXED = {
    'web-gpui/Cargo.toml', 'web-gpui/Cargo.lock', 'web-gpui/src/lib.rs',
    'scripts/build-web-gpui.sh', 'scripts/web-gpui-assets.py',
    'website/gpui/hall_bg.wasm', 'website/gpui/hall.js',
}


def inputs():
    # Cargo emits one make rule with escaped spaces and absolute source paths.
    output, *files = shlex.split(DEPFILE.read_text().splitlines()[0])
    if Path(output.rstrip(':')).resolve() != DEPFILE.with_suffix('.wasm') or not files:
        raise SystemExit('Rebuild the GPUI target in this checkout before recording assets.')
    compiled = {Path(file).resolve().relative_to(ROOT).as_posix() for file in files}
    if missing := SHARED_VIEWS - compiled:
        raise SystemExit(f'Web build dropped shared desktop views: {sorted(missing)}')
    return FIXED | compiled


def fingerprint(names):
    lines = []
    for name in sorted(names):
        path = (ROOT / name).resolve()
        if path.relative_to(ROOT).as_posix() != name:
            raise ValueError(f'Invalid GPUI input path: {name}')
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f'{digest}  {name}\n')
    return ''.join(lines)


def check():
    try:
        saved = INDEX.read_text()
        names = {line.split('  ', 1)[1] for line in saved.splitlines()}
        if (FIXED | SHARED_VIEWS) <= names and fingerprint(names) == saved:
            return
    except (OSError, IndexError, ValueError):
        pass
    raise SystemExit('Dashboard assets are stale. Run HP_RELEASE_WASM=1 sh scripts/build-web-gpui.sh')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('record', 'check'))
    if parser.parse_args().mode == 'record':
        INDEX.write_text(fingerprint(inputs()))
    else:
        check()
