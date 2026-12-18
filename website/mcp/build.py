"""Compile public lesson previews for MCP from the published, in-repo modules."""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
ANCHORS = {
    'web': 'full-stack', 'cs': 'computing', 'ai': 'ai', 'agentic-engineering': 'agents',
    'general': 'general', 'vibe-coding': 'vibe', 'chain': 'blockchain', 'quantum': 'quantum',
}


def preview(slug, course, chapter, lesson):
    exercise = lesson['exercise']
    # Select fields individually. A lesson also carries its solution, checks and feedback.
    item = {
        'id': lesson['id'], 'title': lesson['title'], 'path': slug,
        'course': course['title'], 'chapter': chapter['title'], 'kind': exercise['kind'],
        'overview': lesson['body'].split('\n', 1)[0], 'task': exercise['task'],
    }
    for field in ('starter', 'options'):
        if exercise.get(field):
            item[field] = exercise[field]
    if len(json.dumps(item, ensure_ascii=False)) > 6000:
        raise ValueError(f'Oversize lesson preview for {item["id"]}')
    return item


def build():
    modules = {}
    for source in sorted((ROOT / 'modules').glob('*.json')):
        module = json.loads(source.read_text(encoding='utf-8'))
        modules[module['id']] = module
    paths, lessons = [], []
    for path in json.loads((ROOT / 'cloud/catalog.json').read_text(encoding='utf-8')):
        slug = path['slug']
        entries = [
            preview(slug, course, chapter, lesson)
            for course in modules[path['id']]['courses']
            for chapter in course['chapters'] for lesson in chapter['lessons']
        ]
        expected = [lesson['id'] for course in path['courses']
                    for chapter in course['chapters'] for lesson in chapter['lessons']]
        if [item['id'] for item in entries] != expected:
            raise ValueError(f'Outdated lesson list for {slug}')
        paths.append({
            'id': slug, 'title': path['title'], 'description': path['description'],
            'lessonCount': len(entries), 'firstLessonId': entries[0]['id'],
            'url': 'https://hallpasslabs.com/paths#' + ANCHORS[slug],
        })
        lessons.extend(entries)
    data = json.dumps({'paths': paths, 'lessons': lessons}, ensure_ascii=False, separators=(',', ':'))
    (HERE / 'catalog.js').write_text('export default ' + data + '\n', encoding='utf-8')


if __name__ == '__main__':
    build()
