"""Bounded raw CLI intake check; pass the compiled examples/blf executable."""
from pathlib import Path
import json
import subprocess
import sys
source = Path(__file__).with_name('mixed-zlib.blf').read_bytes()
ok = subprocess.run([sys.argv[1], 'inspect'], input=source, capture_output=True, check=True)
assert len(json.loads(ok.stdout)['frames']) == 6
large = subprocess.run([sys.argv[1], 'inspect'], input=b'\0' * 32769, capture_output=True)
assert large.returncode != 0 and not large.stdout and b'exceeds32768' in large.stderr
print('Raw CLI accepted owned binary and refused oversized input without a report')
