"""Keep release numbering in the requested 0.0.01, 0.0.02, ... series."""
from pathlib import Path
import re
import tomllib

root = Path(__file__).resolve().parents[2]
version = tomllib.loads((root/'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
match = re.fullmatch(r'0\.0\.([1-9][0-9]*)', version)
if not match:
    raise SystemExit('Package version must be canonical 0.0.N with a positive patch number')
display = f'0.0.{int(match[1]):02}'
print(f'Alam Talk release {display}; canonical package version {version}; release tag v{display}')
