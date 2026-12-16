"""Compile the local Hall Pass modules to a compact index and lazy lesson files."""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent
OUT = ROOT / '.study' / 'data'
ORDER = ['general', 'cs', 'web', 'ai', 'chain', 'quantum', 'agentic-engineering', 'vibe-coding']


def write(file, data):
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(json.dumps(data, ensure_ascii=False, separators=(',', ':')), encoding='utf-8')


def generate():
    paths = {}
    lessons = set()
    for source in sorted((ROOT.parent / 'modules').glob('*.json')):
        path = json.loads(source.read_text(encoding='utf-8'))
        slug = path['id'].split('.')[-1]
        if slug not in ORDER or slug in paths:
            raise ValueError(f'Unexpected path {slug}')
        paths[slug] = path
        path['slug'] = slug
        write(OUT / 'assets' / f'{slug}.json', path.pop('assets', []))
        for course in path['courses']:
            for chapter in course['chapters']:
                index = []
                for lesson in chapter['lessons']:
                    key = lesson['id']
                    if not re.fullmatch('[a-z0-9-]+', key) or key in lessons:
                        raise ValueError(f'Invalid or repeated lesson ID {key}')
                    lessons.add(key)
                    raw = json.dumps(lesson['exercise'], sort_keys=True).encode()
                    lesson['revision'] = hashlib.sha256(raw).hexdigest()[:24]
                    write(OUT / 'lessons' / f'{key}.json', lesson)
                    index.append(dict(id=key, title=lesson['title'], kind=lesson['exercise']['kind'],
                                      exerciseId=lesson['exercise']['id'], revision=lesson['revision']))
                chapter['lessons'] = index
    write(OUT / 'catalog.json', [paths[slug] for slug in ORDER])
    print(f'Indexed {len(paths)} paths, {len(lessons)} lessons')


if __name__ == '__main__':
    generate()
