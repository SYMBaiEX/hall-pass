"""Build an indexed archive of the private workspace outside the static output."""
import gzip
import json
from pathlib import Path

server = Path(__file__).resolve().parent
root = server.parent
study = root / '.study'
entries = {}
with (server / 'content.bin').open('wb') as archive:
    for file in sorted(study.rglob('*')):
        if not file.is_file():
            continue
        key = '/' + file.relative_to(study).as_posix()
        if key != '/index.html' and (root / 'public' / key[1:]).exists():
            continue
        data = file.read_bytes()
        compressed = False
        if file.suffix in ('.html', '.json', '.css', '.js'):
            packed = gzip.compress(data, compresslevel=6, mtime=0)
            if len(packed) < len(data):
                data, compressed = packed, True
        entries[key] = [archive.tell(), len(data), compressed]
        archive.write(data)
(server / 'content.js').write_text('export default ' + json.dumps(entries, separators=(',', ':')) + '\n')
