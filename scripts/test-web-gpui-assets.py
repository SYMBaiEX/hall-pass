"""Exercise the source-to-bundle guard on disposable copies of actual release inputs."""
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
INDEX = Path('web-gpui/assets.sha256')
GUARD = Path('scripts/web-gpui-assets.py')
MODULES = Path('src/ui/mod.rs')


def verify(root, stale=False):
    result = subprocess.run([sys.executable, '-B', root / GUARD, 'check'],
                            text=True, capture_output=True)
    if stale:
        if result.returncode == 0 or 'Dashboard assets are stale' not in result.stderr:
            raise AssertionError('Expected a stale bundle. ' + result.stderr)
    elif result.returncode:
        raise AssertionError(result.stderr)


with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    inputs = {Path(line.split('  ', 1)[1]) for line in (ROOT / INDEX).read_text().splitlines()}
    # GPUI silently leaves blank space if a shared view requests a missing icon.
    literals = re.compile(r'\b(?:icon|tag|stat)\(\s*"([a-z0-9-]+)"')
    requested = {icon for path in inputs if path.suffix == '.rs'
                 for icon in literals.findall((ROOT / path).read_text())}
    missing = sorted(icon for icon in requested
                     if Path(f'web-gpui/assets/icons/{icon}.svg') not in inputs)
    if missing:
        raise AssertionError(f'Bundle shared icons in web-gpui/src/icons.rs: {missing}')
    for name in inputs | {INDEX, MODULES}:
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / name, root / name)
    verify(root)
    for file in ['src/ui/lesson_tools.rs', 'src/ui/notebook.rs', 'src/ui/lesson_feedback.rs', 'src/ui/lesson_twist.rs',
                 'src/ui/figure.rs', 'src/ui/lesson_recording.rs', 'src/ui/reward_receipt.rs', 'src/review_schedule.rs', 'src/ui/lesson_panes.rs', 'src/ui/market_view.rs', 'src/ui/appearance/controls.rs',
                 'src/ui/wisp/voice.rs', 'src/ui/wisp/chat/dialogue.rs', 'website/orbit/guide.wasm']:
        with (root / file).open('ab') as output:
            output.write(b'\n')
        verify(root, stale=True)
        shutil.copyfile(ROOT / file, root / file)
    (root / 'src/ui/music.rs').write_text('// Native playback change')
    verify(root)
    with (root / MODULES).open('a') as source:
        source.write('\nmod new_study_screen;\n')
    verify(root, stale=True)
    print('Shared views, Guide, native-only playback and new UI module detection passed.')
