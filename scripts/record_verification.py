"""Record exact course hashes after both launches of scripts/smoke.sh all."""
import argparse
import hashlib
import json
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def evidence(directory):
    require((directory / '.test-profile').is_file() and (directory / 'complete').is_file(),
            'Pass a completed temporary GPUI test profile. Never use a learner profile.')
    installed = directory / 'Modules'
    files = sorted((ROOT / 'marketplace/packages').glob('org.hallpass.*.json'))
    require(files and {f.name for f in files} == {f.name for f in installed.glob('org.hallpass.*.json')},
            'Run the all-path test against a packaged app with the current modules.')
    p = json.loads((directory / 'progress.json').read_bytes())
    history = defaultdict(list)
    for lesson_id, day, passed in p['history']:
        history[lesson_id].append(passed)
    records = {}
    points, drafts = {}, {}
    for f in files:
        data = f.read_bytes()
        require(data == (installed / f.name).read_bytes(), f'Stale module {f.name}')
        m = json.loads(data)
        key = m['id']
        require(key in p['credentials'], f'No certificate for {key}')
        totals = dict(lessons=0, programs=0, writing=0, output_lines=0, xp=0)
        for course in m['courses']:
            for chapter in course['chapters']:
                for lesson in chapter['lessons']:
                    e = lesson['exercise']
                    program = e['kind'] in ('js', 'py', 'ts', 'sql')
                    uid = key + '/' + lesson['id']
                    credit = key + '/exercise/' + e['id']
                    require(history[uid] == ([False] if program else []) + [True, True],
                            f'Unexpected submission sequence for {uid}')
                    require(credit not in points, f'Duplicate credit for {uid}')
                    points[credit] = e['xp']
                    drafts[credit] = e['solution']
                    totals['lessons'] += 1
                    totals['programs'] += int(program)
                    writing = e['kind'] == 'portfolio'
                    totals['writing'] += int(writing)
                    if writing or program:
                        samples = p['portfolios'][credit]
                        require(len(samples) == 1 and samples[0]['text'] == e['solution']
                                and samples[0]['lesson'] == uid, f'Work sample mismatch for {uid}')
                        if writing:
                            require(samples[0]['criteria'] == e['options'], f'Rubric mismatch for {uid}')
                    totals['output_lines'] += len(e.get('expected', '').splitlines())
                    totals['xp'] += e['xp']
        records[key] = dict(sha256=hashlib.sha256(data).hexdigest(),
                            verified='GPUI + restart ' + p['history'][-1][1], **totals)
    require(points == p['points'] and set(points) == set(p['completed']), 'Credit drift')
    require(drafts == p['drafts'], 'Draft drift')
    require(len(history) == len(points), 'History includes unexpected exercises')
    return records


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('profile', type=Path)
    args = parser.parse_args()
    result = evidence(args.profile)
    (args.profile / 'verified.json').write_text(json.dumps(result, indent=2) + '\n')
    print('Verified', len(result), 'exact module files and all saved drafts and credit.')
