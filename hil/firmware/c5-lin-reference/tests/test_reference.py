#!/usr/bin/env python3
"""Cross-language fixture and negative cases; runs entirely on the host."""
import os
from pathlib import Path
import subprocess
import tempfile

p = Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory() as tmp:
    binary = Path(tmp) / 'lin-test'
    subprocess.run(['cc', '-std=c11', '-Wall', '-Wextra', '-Werror', '-pedantic',
                    str(p/'core/lin.c'), str(p/'tests/test_reference.c'), '-o', str(binary)], check=True)
    c = subprocess.check_output([binary], text=True).strip()
    env = dict(os.environ, CARGO_TARGET_DIR=str(p.parents[2]/'target/c5-lin-reference/rust'))
    rust = subprocess.check_output(['cargo', 'run', '--quiet', '--manifest-path',
                                    str(p/'rust-fixture/Cargo.toml')], text=True, env=env).strip()
    assert c == rust, (c, rust)
    print('host cases pass; C bytes match actual Rust bundled behavior: ' + c)
