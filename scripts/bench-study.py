"""Compare two study_bench release executables on macOS. See docs/STUDY-PERFORMANCE.md."""
import argparse
import gzip
import json
import re
import statistics
import subprocess
from pathlib import Path


def native(binary):
    run = subprocess.run(['/usr/bin/time', '-l', str(binary.resolve())],
                         text=True, capture_output=True, check=True)
    result = {}
    for line in run.stdout.splitlines():
        name, duration, check = line.split()
        result[name] = int(duration)
        if name == 'save_ns':
            result['saved_bytes'] = int(check)
        elif name in ('load_resume_ns', 'practice_ns'):
            assert int(check) == 919
    result['cpu_s'] = sum(map(float, re.findall(r'([\d.]+) (?:user|sys)', run.stderr)))
    result['peak_bytes'] = int(re.search(r'(\d+)  maximum resident', run.stderr)[1])
    assert result['cpu_s'] > 0
    return result


def web(entry):
    script = """
    import {pathToFileURL} from 'node:url'
    const begin=performance.now()
    const module=await import(pathToFileURL(process.argv[1]))
    const key='/data/catalog.json'
    const catalog=JSON.parse(module.read ? await module.read(key) : Buffer.from(module.default[key],'base64'))
    if(catalog.length!==8)throw Error('missing paths')
    const {user,system}=process.cpuUsage()
    console.log(JSON.stringify({catalog_ms:performance.now()-begin,node_cpu_us:user+system,node_rss_kib:process.resourceUsage().maxRSS}))
    """
    return json.loads(subprocess.check_output(['node', '--input-type=module', '-e', script, entry]))


def materials(data):
    # Cold per-lesson body sizes. Count shared assets once per lesson (private no-store).
    totals = [0, 0, 0, 0]
    count = 0
    for path in json.loads((data / 'catalog.json').read_bytes()):
        slug = path['slug']
        for course in path['courses']:
            for chapter in course['chapters']:
                for step in chapter['lessons']:
                    lesson = json.loads((data / 'lessons' / (step['id']+'.json')).read_bytes())
                    if not lesson.get('assets'):
                        continue
                    count += 1
                    old = data / 'assets' / (slug+'.json')
                    files = [old] if old.exists() else [
                        data / 'assets' / (slug+'-'+key+'.json') for key in lesson['assets']]
                    assert all(f.exists() for f in files)
                    for file in [*files, data / 'lessons' / (step['id']+'.json')]:
                        content = file.read_bytes()
                        sizes = [len(content), len(gzip.compress(content, compresslevel=6, mtime=0))]
                        if file in files:
                            totals[0] += sizes[0]
                            totals[1] += sizes[1]
                        totals[2] += sizes[0]
                        totals[3] += sizes[1]
    return count, totals


def report(bench, pair, rounds):
    rows = [[], []]
    for i in range(rounds):
        for j in (i % 2, 1 - i % 2):
            rows[j].append(bench(pair[j]))
    medians = {}
    for name in rows[0][0]:
        values = [[r[name] for r in runs] for runs in rows]
        a, b = map(statistics.median, values)
        medians[name] = (a, b)
        print(name, *(f'{statistics.median(v):g} [{min(v):g},{max(v):g}]' for v in values), f'{a/b:.2f}x')
    return medians


def check(result, budgets):
    for metric, limit in budgets.items():
        before, after = result[metric]
        if after > before * limit:
            raise SystemExit(f'{metric} median above budget: {after} > {before} * {limit}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('native', type=Path, nargs=2)
    parser.add_argument('--web', type=Path, nargs=2)
    parser.add_argument('--data', type=Path, nargs=2)
    parser.add_argument('--rounds', default=7, type=int)
    parser.add_argument('--check', action='store_true', help='check against the original pre-gating baseline')
    args = parser.parse_args()
    if args.rounds < (5 if args.check else 1):
        parser.error('use at least five comparison rounds with --check')
    native_results = report(native, args.native, args.rounds)
    if args.check:
        check(native_results, {'resume_ns': 0.01, 'practice_ns': 0.65, 'load_resume_ns': 1.25,
                               'save_ns': 1.3, 'cpu_s': 0.7, 'peak_bytes': 1.2, 'saved_bytes': 0.9})
    if args.web:
        web_results = report(web, args.web, args.rounds)
        if args.check:
            check(web_results, {'catalog_ms': 0.5, 'node_rss_kib': 0.7})
    if args.data:
        runs = [materials(data) for data in args.data]
        for run in runs:
            print('illustrated lessons, asset raw/gzip, including lesson raw/gzip', run)
        if runs[0][0] != runs[1][0] or not runs[0][0]:
            raise SystemExit('material coverage changed')
        if args.check:
            check({'lesson_gzip': [run[1][-1] for run in runs]}, {'lesson_gzip': 0.05})
