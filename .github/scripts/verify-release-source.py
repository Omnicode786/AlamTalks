"""Allow publication only of the exact packages from a fully verified run."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import urllib.request

repository = os.environ['GITHUB_REPOSITORY']
run_id = os.environ['ARTIFACT_RUN_ID']
if not re.fullmatch(r'[0-9]+', run_id):
    raise SystemExit('The source run ID must be numeric')

def github(path):
    request = urllib.request.Request(
        f'https://api.github.com/repos/{repository}/{path}',
        headers={'Authorization': 'Bearer ' + os.environ['GH_TOKEN'],
                 'Accept': 'application/vnd.github+json'},
    )
    with urllib.request.urlopen(request, timeout=60) as response:
        return json.load(response)

run = github(f'actions/runs/{run_id}')
if run['conclusion'] != 'success' or run['path'] != '.github/workflows/release.yml':
    raise SystemExit('Source must be a successful signed release workflow')
jobs = github(f'actions/runs/{run_id}/jobs?per_page=100')['jobs']
for name in ['windows / windows', 'sign', 'verify-upgrade']:
    matches = [job for job in jobs if job['name'] == name]
    if len(matches) != 1 or matches[0]['conclusion'] != 'success':
        raise SystemExit(f'Required source job did not pass: {name}')

assets = Path('release-assets')
manifest = json.loads((assets / 'build-info.json').read_text(encoding='utf-8-sig'))
revision = manifest['revision']
if revision != run['head_sha'] or not re.fullmatch(r'[0-9a-f]{40}', revision):
    raise SystemExit('Package source revision differs from the verified run')
subprocess.run(['git', 'merge-base', '--is-ancestor', revision, 'origin/main'], check=True)
match = re.fullmatch(r'0\.0\.([1-9][0-9]*)', manifest['version'])
if not match:
    raise SystemExit('Unexpected package version')
version = '0.0.' + match[1].zfill(2)
if manifest['display_version'] != version or manifest['product'] != 'Alam Talk':
    raise SystemExit('Package product or display version differs')
tag = 'v' + version
if not Path(f'packaging/release-notes/{tag}.md').is_file():
    raise SystemExit('Release notes are missing')

signed = {}
for line in (assets / 'checksums.txt').read_text().splitlines():
    if not line.strip():
        continue
    digest, name = line.split(maxsplit=1)
    name = name.removeprefix('*')
    if not re.fullmatch(r'[0-9a-fA-F]{64}', digest) or Path(name).name != name or name in signed:
        raise SystemExit('Invalid or duplicate checksum entry')
    signed[name] = digest.lower()
stem = f'alamtalk-v{manifest["version"]}-x86_64-pc-windows-msvc'
required = {'AlamTalk-Setup-x64.exe', 'AlamTalk-Portable-x64.zip',
            stem + '.zip', stem + '-setup.exe', 'build-info.json', 'updates.json'}
if not required.issubset(signed):
    raise SystemExit('Signed manifest is missing required release assets')
for name, expected in signed.items():
    with (assets / name).open('rb') as handle:
        if hashlib.file_digest(handle, 'sha256').hexdigest() != expected:
            raise SystemExit(f'Signed package hash differs: {name}')
for path in assets.iterdir():
    if not path.is_file() or path.name not in signed.keys() | {'checksums.txt', 'checksums.txt.sig'}:
        raise SystemExit(f'Unexpected unsigned release asset: {path.name}')

with open(os.environ['GITHUB_OUTPUT'], 'a', encoding='utf-8') as output:
    output.write(f'tag={tag}\nrevision={revision}\nversion={version}\n')
print(f'Verified {tag} from {revision}, signed workflow run {run_id}')
