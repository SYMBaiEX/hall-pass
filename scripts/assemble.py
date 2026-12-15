#!/usr/bin/env python3
"""Compose the two multi-author paths. Authoring only, never needed at runtime."""
import argparse
import base64
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PARTS = ROOT / 'curriculum'


def assemble(sequence):
    meta = json.loads((PARTS / f'{sequence}.json').read_text())
    parts = meta.pop('parts')
    media = meta.pop('media')
    meta.update(assets=[], courses=[])
    for name in parts:
        piece = json.loads((PARTS / f'{name}.json').read_text())
        for key in ['courses', 'assets']:
            for obj in piece[key]:
                if not obj['id'].startswith(name + '-'):
                    raise ValueError(f"{name} does not own {obj['id']}")
                meta[key].append(obj)
    for obj in media:
        data = (PARTS / 'media' / obj.pop('file')).read_bytes()
        obj['data'] = base64.b64encode(data).decode('ascii')
        meta['assets'].append(obj)
    return json.dumps(meta, indent=2, ensure_ascii=False) + '\n'


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--check', action='store_true')
    args = cli.parse_args()
    for path in ['7-org.hallpass.cs', '8-org.hallpass.general']:
        out = ROOT / 'modules' / (path + '.json')
        text = assemble(path)
        if args.check:
            if not out.exists() or out.read_text() != text:
                raise SystemExit(f'{out} is out of date. Run python3 scripts/assemble.py.')
        else:
            out.write_text(text)
        print('Verified' if args.check else 'Built', out.name)
