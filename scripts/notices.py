"""Collect upstream license files for bundled distributions after npm ci and cargo fetch."""
from pathlib import Path
import subprocess
import json

texts = {}
packages = []


def collect(name, license_id, folder):
    packages.append(f'{name} | {license_id}')
    for path in sorted(folder.iterdir()):
        if path.is_file() and path.name.lower().startswith(('license', 'licence', 'copying', 'notice')):
            text = path.read_text(errors='replace').strip()
            if text:
                texts.setdefault(text, set()).add(name)


for p in json.loads(subprocess.check_output(['cargo', 'metadata', '--format-version', '1', '--locked']))['packages']:
    if p['source']:
        collect(p['name']+' '+p['version'], p['license'], Path(p['manifest_path']).parent)
for name, data in json.loads(Path('ui/package-lock.json').read_text())['packages'].items():
    if name and not data.get('dev') and Path('ui', name).exists():
        collect(name+' '+data['version'], data.get('license', 'see upstream'), Path('ui', name))
with open('THIRD_PARTY_NOTICES.txt', 'w', encoding='utf-8') as out:
    print('Dependency inventory including transitive and target-specific crates.\n', file=out)
    print(*sorted(packages), sep='\n', file=out)
    for text, names in texts.items():
        print('\n===', ', '.join(sorted(names)), '===\n', text, sep='\n', file=out)
print(len(packages), 'packages;', len(texts), 'distinct notice files')
