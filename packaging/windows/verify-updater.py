"""Exercise real signed packages, actual helper installation and failed-start recovery.

All folders and account fixtures are synthetic and confined to RUNNER_TEMP.
No personal WhatsApp accounts or profiles are opened by this test.
"""
import functools
import hashlib
import http.server
import json
import os
from pathlib import Path
import shutil
import subprocess
import threading
import time

assets = Path(os.environ['UPDATE_ASSETS']).resolve()
probe = Path(os.environ['UPDATE_PROBE']).resolve()
root = Path(os.environ['RUNNER_TEMP']).resolve() / 'AlamTalk-update-verification'
root.mkdir(exist_ok=False)
manifest = json.loads((assets / 'build-info.json').read_text(encoding='utf-8-sig'))
version = manifest['version']
names = [p.name for p in assets.iterdir() if p.is_file()]
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(assets))
server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
base = f'http://127.0.0.1:{server.server_port}'
metadata = {'tag_name':'v'+version, 'html_url':base, 'draft':False, 'prerelease':False,
            'assets':[{'name':name,'browser_download_url':base+'/'+name,'size':(assets/name).stat().st_size} for name in names]}
(assets / 'latest.json').write_text(json.dumps(metadata), encoding='utf-8')

def digest(path):
    with path.open('rb') as handle:
        return hashlib.file_digest(handle, 'sha256').hexdigest()

def wait_until(predicate, timeout, reason):
    until = time.monotonic()+timeout
    while time.monotonic() < until:
        if predicate(): return
        time.sleep(.25)
    raise RuntimeError(reason)

def scenario(name, installer=False):
    print(f'Starting {name} upgrade verification', flush=True)
    folder = root / name
    folder.mkdir()
    executable = folder / 'AlamTalk.exe'
    shutil.copy2(probe, executable)
    # Copy the same runtime files required by the shipped application.
    import zipfile
    with zipfile.ZipFile(assets / 'AlamTalk-Portable-x64.zip') as archive:
        for entry in archive.namelist():
            if entry.lower().endswith('.dll'): (folder / Path(entry).name).write_bytes(archive.read(entry))
        if not installer:
            # Exercise the marker actually shipped to portable users.
            (folder / 'alamtalk-portable.txt').write_bytes(archive.read('alamtalk-portable.txt'))
    if installer:
        shutil.copy2(Path(__file__).with_name('alamtalk-installer.txt'), folder / 'alamtalk-installer.txt')
    profile = folder / 'synthetic-profile'
    fixtures = {'state/accounts/1/session.db':os.urandom(8192), 'state/accounts/1/archive.db':os.urandom(16384),
                'config/settings.json':b'{"check_for_updates":true}', 'cache/accounts/1/media.bin':os.urandom(10000)}
    for relative, contents in fixtures.items():
        path = profile / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(contents)
    before = digest(executable)
    subprocess.run([str(executable),base,name],check=True,timeout=180)
    if name == 'reject':
        assert digest(executable) == before, 'invalid download changed the executable'
        assert not list(folder.glob('.alamtalk-update-*/handoff.json')), 'invalid package reached handoff'
    elif name == 'rollback':
        wait_until(lambda:(folder/'rollback-observed.txt').exists(),150,'failed startup did not roll back')
        assert digest(executable) == before, 'rollback did not restore the previous executable'
    else:
        wait_until(lambda:(folder/'updated-frame.png').exists(),120,'updated application did not render its first frame')
        wait_until(lambda:any('Updated to' in p.read_text(errors='replace') for p in folder.glob('.alamtalk-update-*/result.txt')),30,'update helper did not acknowledge success')
        assert digest(executable) == manifest['executable_sha256'], 'installed executable does not match the release'
    for relative, contents in fixtures.items():
        assert (profile/relative).read_bytes() == contents, f'update changed profile fixture: {relative}'
    if installer:
        subprocess.run([str(folder/'unins000.exe'),'/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART'],check=True,timeout=60)
        for relative, contents in fixtures.items():
            assert (profile/relative).read_bytes() == contents, f'uninstall changed profile fixture: {relative}' 
    print(f'{name}: signed package, executable identity and profile preservation passed',flush=True)

try:
    # A corrupted signature must fail before any handoff or replacement.
    signature = assets / 'checksums.txt.sig'
    original = signature.read_bytes()
    signature.write_bytes(bytes([original[0]^1])+original[1:])
    try: scenario('reject')
    finally: signature.write_bytes(original)
    scenario('portable')
    scenario('installer', installer=True)
    scenario('rollback')
except BaseException:
    # Staging directories are hidden on Windows. Print the actual helper
    # outcome rather than reducing every installation failure to a timeout.
    for path in root.rglob('*'):
        if path.is_file() and path.name in {'helper.log', 'result.txt', 'installer.log'}:
            print(f'--- {path.relative_to(root)} ---', flush=True)
            print(path.read_text(errors='replace')[-24000:], flush=True)
    raise
finally:
    server.shutdown()
    (assets/'latest.json').unlink(missing_ok=True)
