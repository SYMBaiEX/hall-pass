"""Bind the browser bundle to the exact inputs Cargo used, including shared Rust and art."""
import argparse
import hashlib
from pathlib import Path
import re
import shlex

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / 'web-gpui/assets.sha256'
DASHBOARD = ROOT / 'web-gpui/target/wasm32-unknown-unknown/release/hall_pass_web.d'
GUIDE = ROOT / 'web-guide/target/wasm32-unknown-unknown/release/hall_pass_guide.d'
GUIDE_INPUTS = {'src/ui/wisp/' + name + '.rs' for name in ('rig', 'crew', 'render', 'speech', 'voice')}
# New Mac UI modules must also be Cargo inputs to the browser. Only explicit
# host adapters and features awaiting a web implementation can be omitted.
NATIVE_MODULES = {
    'actions', 'ambient', 'awards', 'celebration', 'chrome', 'cloud', 'dashboard_native',
    'discovery', 'ios_files', 'lesson', 'library', 'mac', 'market', 'music', 'narration', 'navigation',
    'plugins', 'portfolio', 'profile', 'sidebar', 'smoke', 'updates', 'wisp',
}


def shared_views(source):
    modules = set(re.findall(r'^(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', source, re.M))
    if 'dashboard' not in modules:
        raise SystemExit('Check GPUI module discovery in src/ui/mod.rs')
    views = set()
    for name in modules - NATIVE_MODULES:
        path = f'src/ui/{name}.rs'
        views.add(path if (ROOT / path).is_file() else f'src/ui/{name}/mod.rs')
    return views


# Require nested modules too. Adding them to FIXED would allow a build to
# pass after an import was dropped, even if the UI no longer used the code.
SHARED_VIEWS = shared_views((ROOT / 'src/ui/mod.rs').read_text()) | {
    'src/ui/lesson_feedback.rs', 'src/ui/reward_receipt.rs', 'src/ui/lesson_recording.rs', 'src/review_schedule.rs',
    'src/ui/appearance/controls.rs', 'src/ui/catalog_index.rs', 'src/market_query.rs',
    'src/ui/wisp/chat/choices.rs', 'src/ui/wisp/chat/ink.rs', 'src/ui/wisp/chat/history.rs',
    'src/ui/wisp/chat/panel.rs', 'src/ui/wisp/chat/dialogue.rs',
}
FIXED = {
    'web-gpui/Cargo.toml', 'web-gpui/Cargo.lock', 'web-gpui/src/lib.rs',
    'scripts/build-web-gpui.sh', 'scripts/web-gpui-assets.py',
    'website/gpui/hall_bg.wasm', 'website/gpui/hall.js',
    'web-guide/Cargo.toml', 'web-guide/Cargo.lock', 'scripts/build-web-guide.sh',
    'website/orbit/guide.wasm',
}


def inputs(depfile, required):
    # Cargo emits one make rule with escaped spaces and absolute source paths.
    output, *files = shlex.split(depfile.read_text().splitlines()[0])
    if Path(output.rstrip(':')).resolve() != depfile.with_suffix('.wasm') or not files:
        raise SystemExit('Rebuild the GPUI target in this checkout before recording assets.')
    compiled = {Path(file).resolve().relative_to(ROOT).as_posix() for file in files}
    if missing := required - compiled:
        raise SystemExit(f'Web build dropped shared desktop views: {sorted(missing)}')
    return compiled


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
        if (FIXED | SHARED_VIEWS | GUIDE_INPUTS) <= names and fingerprint(names) == saved:
            return
    except (OSError, IndexError, ValueError):
        pass
    raise SystemExit('Dashboard assets are stale. Run HP_RELEASE_WASM=1 sh scripts/build-web-gpui.sh')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('record', 'check'))
    if parser.parse_args().mode == 'record':
        INDEX.write_text(fingerprint(FIXED | inputs(DASHBOARD, SHARED_VIEWS) | inputs(GUIDE, GUIDE_INPUTS)))
    else:
        check()
