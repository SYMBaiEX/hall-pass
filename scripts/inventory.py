#!/usr/bin/env python3
"""Offline inventory, stable-credit regression check and evidence freshness."""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'curriculum'
CODE = {'py', 'js', 'ts', 'sql'}
NEW = {'org.hallpass.cs', 'org.hallpass.general'}
GUIDES = {
    **{k: 'depth-math' for k in ('cs11', 'cs12', 'cs13')},
    **{f'cs{i}': 'depth-systems' for i in range(14, 19)},
    **{k: 'cs21' for k in ('cs19', 'cs20')},
    **{f'ge{i:02}': 'depth-society' for i in [0, *range(6, 12)]},
    'chain': 'review-stem', 'quantum': 'review-stem', 'ai': 'review-stem',
    'web': 'review-stack', 'vibe-coding': 'review-engineering', 'agentic-engineering': 'review-engineering',
    **{k: 'foundations' for k in ('cs01', 'cs02', 'cs03', 'cs04')},
    **{k: 'applications' for k in ('cs05', 'cs08', 'cs10')},
    **{k: 'systems' for k in ('cs06', 'cs07', 'cs09')},
    **{k: 'general-science' for k in ('ge02', 'ge04')},
    **{k: 'general-arts' for k in ('ge01', 'ge03', 'ge05')},
}


def digest(b):
    return hashlib.sha256(b).hexdigest()


def screen(lesson):
    """Return missing evidence. A passing screen cannot establish mastery."""
    e = lesson['exercise']
    measures = {
        'explanation': len(lesson['body'].split()) >= 50,
        'worked example': len(lesson.get('example', '').strip()) >= 40,
        'task': len(e['task'].split()) >= 7,
        'hint': len(e['hint'].split()) >= 5 and e['hint'] != e['solution'],
        'rationale': len(e['feedback'].split()) >= 8,
    }
    kind = e['kind']
    if kind in CODE:
        measures['multiple observations'] = len(e['expected'].splitlines()) >= 3
    elif kind == 'portfolio':
        measures['rubric and worked response'] = (len(set(e['options'])) >= 3 and
                                                  len(e['solution'].split()) >= 120)
    elif kind in ('order', 'pick'):
        measures['choices'] = len(set(e['options'])) >= 3
    else:
        measures['clear key'] = bool(e['solution'].strip()) or kind in ('pair', 'circuit')
    return [k for k, v in measures.items() if not v]


def inventory():
    with (OUT / 'baseline.tsv').open() as f:
        baseline = {r['lesson']: r for r in csv.DictReader(f, delimiter='\t')}
    if len(baseline) != 411:
        raise SystemExit('Expected the 411 original credit records.')
    with (OUT / 'baseline-0.1.1.tsv').open() as f:
        prior = {r['lesson']: r for r in csv.DictReader(f, delimiter='\t')}
    if len(prior) != 774 or not baseline.keys() <= prior.keys():
        raise SystemExit('Expected the 774 records shipped before the depth expansion.')
    with (OUT / 'baseline-0.1.2.tsv').open() as f:
        release = {r['lesson']: r for r in csv.DictReader(f, delimiter='\t')}
    if len(release) != 919 or not prior.keys() <= release.keys():
        raise SystemExit('Expected 919 prior credit records.')
    with (OUT / 'beginner-audit.tsv').open() as f:
        access = {r['lesson']: r for r in csv.DictReader(f, delimiter='\t')}
    if len(access) != 751:
        raise SystemExit('Expected one review for each study plan lesson.')
    stamp = OUT / 'verified.json'
    evidence = json.loads(stamp.read_text()) if stamp.exists() else {}
    table = io.StringIO()
    writer = csv.writer(table, delimiter='\t', lineterminator='\n')
    writer.writerow(['lesson', 'title', 'course', 'chapter', 'suggested_previous', 'exercise', 'kind',
                     'xp', 'change', 'editorial_review', 'verification', 'checks_of_6', 'inspect',
                     'media_links', 'lesson_sources', 'expected_lines', 'content_sha256'])
    for file in sorted((ROOT / 'modules').glob('*.json')):
        raw = file.read_bytes()
        m = json.loads(raw)
        previous = ''
        review = evidence.get(m['id'], {})
        verified = review.get('sha256') == digest(raw)
        for c in m['courses']:
            for h in c['chapters']:
                for l in h['lessons']:
                    uid = m['id'] + '/' + l['id']
                    eid = l['exercise']
                    sha = digest(json.dumps(l, sort_keys=True).encode())
                    credit = release.pop(uid, None)
                    if credit and (credit['exercise'], credit['kind'], int(credit['xp'])) != (
                            eid['id'], eid['kind'], eid['xp']):
                        raise SystemExit('Credit drift since 0.1.2 for ' + uid)
                    audit = access.pop(uid, None)
                    if audit and audit['content_sha256'] != sha:
                        raise SystemExit('Review changed teaching material in beginner-audit.tsv for ' + uid)
                    old = baseline.pop(uid, None)
                    shipped = prior.pop(uid, None)
                    change = 'depth'
                    if shipped:
                        if (shipped['exercise'], shipped['kind'], int(shipped['xp'])) != (
                                eid['id'], eid['kind'], eid['xp']):
                            raise SystemExit('Credit drift since 0.1.1 for ' + uid)
                        change = 'new' if sha == shipped['content_sha256'] else 'updated'
                    if old:
                        original = (old['exercise'], old['kind'], int(old['xp']))
                        if original != (eid['id'], eid['kind'], eid['xp']):
                            raise SystemExit('Credit drift for ' + uid)
                        change = 'unchanged' if sha == old['source_sha256'] else 'revised'
                    issues = screen(l)
                    k = l['id'][:4] if m['id'] in NEW else m['id'].split('.')[-1]
                    guide = 'docs/audit/' + GUIDES.get(k, k) + '.md'
                    report = guide if (ROOT / guide).is_file() else 'pending'
                    writer.writerow([uid,l['title'],c['id'],h['id'],previous,eid['id'],eid['kind'],
                                     eid['xp'],change,report,
                                     review['verified'] if verified else 'recheck',
                                     6-len(issues),', '.join(issues),
                                     len(l.get('assets', [])),len(l.get('sources', [])),
                                     len(eid.get('expected','').splitlines()),sha])
                    previous = uid
    if baseline:
        raise SystemExit('Missing original lessons: ' + ', '.join(baseline))
    if prior:
        raise SystemExit('Missing shipped lessons: ' + ', '.join(prior))
    if release or access:
        raise SystemExit('Missing released lessons or reviews: ' + ', '.join(release.keys() | access.keys()))
    return table.getvalue()


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--check', action='store_true')
    args = cli.parse_args()
    path = OUT / 'inventory.tsv'
    content = inventory()
    if args.check:
        if path.read_text() != content:
            raise SystemExit('Regenerate with python3 scripts/inventory.py')
    else:
        path.write_text(content)
    print(len(content.splitlines()) - 1, 'lessons indexed. All 919 previous credit keys retained, including the original 411.')
