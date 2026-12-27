"""Reject retired product branding in current tracked files and paths."""
import subprocess
from pathlib import Path
import tomllib

root = Path(__file__).resolve().parents[2]
retired = bytes([122, 97, 112, 102, 97, 115, 116])
problems = []
for raw in subprocess.check_output(['git', 'ls-files', '-z'], cwd=root).split(b'\0'):
    if not raw:
        continue
    name = raw.decode()
    path = root / name
    if retired in raw.lower():
        problems.append(f'retired file name: {name}')
    if not path.is_file():
        continue
    contents = path.read_bytes()
    try:
        contents.decode('utf-8')
    except UnicodeDecodeError:
        continue
    if retired in contents.lower():
        problems.append(f'retired product text: {name}')
manifest = tomllib.loads((root / 'Cargo.toml').read_text(encoding='utf-8'))
if manifest['package']['name'] != 'alamtalk' or manifest['lib']['name'] != 'alamtalk':
    problems.append('application and library identity must be alamtalk')
installer = (root / 'packaging/windows/alamtalk.iss').read_text(encoding='utf-8')
for required in ['AppName=Alam Talk', 'AppId={{B92542B5-900A-49E0-BD41-1FC0AC1E3711}', 'DefaultDirName={localappdata}\\Programs\\AlamTalk']:
    if required not in installer:
        problems.append('stable installer identity changed')
if problems:
    raise SystemExit('\n'.join(problems))
print('Current source, filenames, application library and Windows installer branding passed.')
