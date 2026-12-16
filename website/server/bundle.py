"""Embed the private workspace in the server function, outside the static output."""
import base64
import json
from pathlib import Path

root = Path(__file__).resolve().parent.parent
study = root / '.study'
with (root / 'server/content.js').open('w') as out:
    out.write('export default {\n')
    for file in sorted(study.rglob('*')):
        if file.is_file():
            key = '/' + file.relative_to(study).as_posix()
            if key == '/index.html' or not (root / 'public' / key[1:]).exists():
                out.write(json.dumps(key) + ':"' + base64.b64encode(file.read_bytes()).decode() + '",\n')
    out.write('}\n')
