"""Fetch and verify one successful private Actions build using Git credentials.

Usage: python scripts/fetch-windows-build.py RUN_ID EXPECTED_REVISION DESTINATION
Credentials remain in memory and are never forwarded to artifact storage.
"""
import hashlib
import json
import pathlib
import subprocess
import sys
import urllib.error
import urllib.request
import zipfile

run_id, revision, destination = sys.argv[1:]
root = pathlib.Path(destination).resolve()
root.mkdir(parents=True, exist_ok=True)
credential = subprocess.run(
    ["git", "credential", "fill"],
    input="protocol=https\nhost=github.com\n\n",
    text=True, capture_output=True, check=True,
)
values = dict(line.split("=", 1) for line in credential.stdout.splitlines() if "=" in line)
headers = {"Authorization": "Bearer " + values["password"]}
base = "https://api.github.com/repos/Omnicode786/alam-ki-chats"
def api(path):
    with urllib.request.urlopen(urllib.request.Request(base + path, headers=headers), timeout=60) as response:
        return json.load(response)

run = api("/actions/runs/" + run_id)
if run["conclusion"] != "success" or run["head_sha"] != revision:
    raise SystemExit("Run must have succeeded at the exact expected revision")
artifacts = api("/actions/runs/" + run_id + "/artifacts")["artifacts"]
artifact = next(item for item in artifacts if item["name"] == "AlamTalk-Windows-x64" and not item["expired"])
class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, hdrs, newurl):
        return None
opener = urllib.request.build_opener(NoRedirect)
try:
    opener.open(urllib.request.Request(artifact["archive_download_url"], headers=headers), timeout=60)
    raise SystemExit("Expected a temporary artifact-storage redirect")
except urllib.error.HTTPError as error:
    if error.code != 302:
        raise
    location = error.headers["Location"]
archive = root / "actions-artifact.zip"
# This request intentionally has no GitHub Authorization header.
with urllib.request.urlopen(location, timeout=90) as response, archive.open("wb") as output:
    while chunk := response.read(1024 * 1024):
        output.write(chunk)
if archive.stat().st_size != artifact["size_in_bytes"]:
    raise SystemExit("Artifact transfer size mismatch")
with zipfile.ZipFile(archive) as bundle:
    for item in bundle.infolist():
        target = (root / item.filename).resolve()
        if not target.is_relative_to(root):
            raise SystemExit("Unsafe archive entry")
    bundle.extractall(root)
def sha(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()
for line in (root / "checksums.sha256").read_text(encoding="utf-8-sig").splitlines():
    expected, name = line.split(None, 1)
    path = (root / name.strip()).resolve()
    if not path.is_relative_to(root) or sha(path) != expected:
        raise SystemExit("Package checksum mismatch")
manifest = json.loads((root / "build-info.json").read_text(encoding="utf-8-sig"))
if manifest["revision"] != revision or manifest["product"] != "Alam Talk":
    raise SystemExit("Manifest identity mismatch")
portable = root / "portable"
with zipfile.ZipFile(root / "AlamTalk-Portable-x64.zip") as bundle:
    for item in bundle.infolist():
        if not (portable / item.filename).resolve().is_relative_to(portable):
            raise SystemExit("Unsafe portable entry")
    bundle.extractall(portable)
if sha(portable / "AlamTalk.exe") != manifest["executable_sha256"]:
    raise SystemExit("Portable executable differs from manifest")
for runtime in manifest["runtime"]:
    if sha(portable / runtime["name"]) != runtime["sha256"]:
        raise SystemExit("Portable runtime differs from manifest")
print(json.dumps({"product": manifest["product"], "version": manifest["version"],
    "revision": revision, "installer": str(root / "AlamTalk-Setup-x64.exe"),
    "installer_sha256": sha(root / "AlamTalk-Setup-x64.exe"),
    "executable_sha256": manifest["executable_sha256"]}, indent=2))
