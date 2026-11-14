"""Actual wire3 binding, deterministic platform fakes, pinned SDK TWAI types."""
import argparse
import importlib.util
from pathlib import Path
import subprocess
import tempfile
P = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('bench_fakes', P/'bench/tests/test_firmware.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
PORTABLE = P.parent/'h1-portable-cores'

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--sdk', required=True, type=Path)
    parser.add_argument('--write-fixture', action='store_true')
    args = parser.parse_args()
    sdk = args.sdk
    with tempfile.TemporaryDirectory() as tmp:
        d = Path(tmp)
        for name, body in m.H.items():
            f=d/name;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(body)
        binary=d/'receive-test'
        sources=['gateway_packet.c','gateway_packet_v3.c','gateway_session_payload_v3.c','gateway_evidence_payload_v3.c']
        subprocess.run(['cc','-std=gnu11','-Wall','-Wextra','-Werror','-Wno-unused-parameter',
            '-fsanitize=address,undefined','-I',str(d),'-I',str(PORTABLE/'include'),
            '-I',str(sdk/'components/esp_driver_twai/include'),'-I',str(sdk/'components/hal/include'),
            str(P/'receive/tests/firmware_test.c'),str(PORTABLE/'src/gateway_rx_runtime_v3.c'),
            *[str(PORTABLE/'src'/name) for name in sources],'-o',str(binary)],check=True)
        for case in ('success','late-enable','enable-fail','disable-fail','overflow','rx-error',
                     'error-at-disable','partial-write','late-write','expiry','stale-worker','fault-prefix','ready-error','startup-expiry','late-disable','fault-batch'):
            result = subprocess.run([binary,case],capture_output=True,text=True)
            assert result.returncode == 0, f"{case}: {result.stderr}"
            if case == 'success':
                fixture = P.parents[1]/'fixtures/c5-wire3-sdk-receive.hex'
                if args.write_fixture:
                    fixture.write_text(result.stdout)
                else:
                    assert fixture.read_text() == result.stdout, 'Actual binding transcript changed' 
    print('16 actual wire3 binding scenarios passed with ASan/UBSan; no hardware')

if __name__ == '__main__':
    main()
