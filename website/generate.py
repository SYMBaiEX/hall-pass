"""Compile the local Hall Pass modules to a compact index and lazy lesson files."""
import os
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / '.study' / 'data'
sys.path.insert(0, str(ROOT.parent / 'scripts'))
from marketplace import packages, revision


def write(file, data):
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(json.dumps(data, ensure_ascii=False, separators=(',', ':')), encoding='utf-8')


def generate():
    # Keep the web sample on the same engraving as the earned Mac PDF.
    OUT.parent.mkdir(parents=True, exist_ok=True)
    page = (ROOT / 'certificates.html').read_text(encoding='utf-8')
    artwork = (ROOT.parent / 'Art/Brand/Certificate.svg').read_text(encoding='utf-8')
    (OUT.parent / 'certificates.html').write_text(page.replace('<!-- certificate -->', artwork), encoding='utf-8')
    paths = {}
    lessons = set()
    deployed = os.environ.get("VERCEL") == "1"
    for path in packages(locked=deployed or bool(os.environ.get("CI")), remote=deployed or not (ROOT.parent / "marketplace").is_dir()):
        slug = path['id'].split('.')[-1]
        paths[slug] = path
        path['slug'] = slug
        assets = {asset['id']: asset for asset in path.pop('assets', [])}
        for name, asset in assets.items():
            if not re.fullmatch('[a-z0-9-]+', name):
                raise ValueError(f'Invalid asset ID {name}')
            write(OUT / 'assets' / f'{slug}-{name}.json', asset)
        for course in path['courses']:
            for chapter in course['chapters']:
                index = []
                for lesson in chapter['lessons']:
                    key = lesson['id']
                    if not re.fullmatch('[a-z0-9-]+', key) or key in lessons:
                        raise ValueError(f'Invalid or repeated lesson ID {key}')
                    lessons.add(key)
                    refs = set(lesson.get('assets', []))
                    if not refs.issubset(assets):
                        raise ValueError(f'Missing material for {key}')
                    if refs:
                        lesson['assets'] = [name for name in assets if name in refs]
                        recordings = [
                            dict(id=name, kind=assets[name]['kind'], caption=assets[name].get('caption', 'Lesson material'))
                            for name in lesson['assets']
                            if assets[name]['kind'] in ('wav', 'mp4')
                        ]
                        if recordings:
                            lesson['recordings'] = recordings
                    lesson['revision'] = revision(lesson['exercise'])
                    write(OUT / 'lessons' / f'{key}.json', lesson)
                    index.append(dict(id=key, title=lesson['title'], kind=lesson['exercise']['kind'],
                                      xp=lesson['exercise']['xp'], exerciseId=lesson['exercise']['id'], revision=lesson['revision']))
                chapter['lessons'] = index
    write(OUT / 'catalog.json', list(paths.values()))
    print(f'Indexed {len(paths)} paths, {len(lessons)} lessons')


if __name__ == '__main__':
    generate()
