"""Build an indexed archive of the private workspace outside the static output."""
import sys
sys.dont_write_bytecode = True
import gzip
import json
from pathlib import Path
from delivery import check_site

server = Path(__file__).resolve().parent
root = server.parent
study = root / '.study'
members = check_site(root)
entries = {}
with (server / 'content.bin').open('wb') as archive:
    for name in members:
        key = '/' + name
        file = study / name
        data = file.read_bytes()
        compressed = False
        if file.suffix in ('.html', '.json', '.css', '.js'):
            packed = gzip.compress(data, compresslevel=6, mtime=0)
            if len(packed) < len(data):
                data, compressed = packed, True
        entries[key] = [archive.tell(), len(data), compressed]
        archive.write(data)
(server / 'content.js').write_text('export default ' + json.dumps(entries, separators=(',', ':')) + '\n')
