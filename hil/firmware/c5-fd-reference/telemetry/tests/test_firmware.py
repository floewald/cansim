"""Run actual finite telemetry firmware against pinned SDK types and fakes."""
import argparse
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
P=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location('bench_fakes',P/'bench/tests/test_firmware.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
def main():
    parser=argparse.ArgumentParser();parser.add_argument('--sdk',required=True,type=Path);sdk=parser.parse_args().sdk
    with tempfile.TemporaryDirectory() as temp:
        d=Path(temp)
        for name,body in m.H.items():
            f=d/name;f.parent.mkdir(parents=True,exist_ok=True);f.write_text(body)
        binary=d/'telemetry'
        subprocess.run(['cc','-std=gnu11','-Wall','-Wextra','-Werror','-Wno-unused-parameter','-fsanitize=address,undefined',
            '-I',str(d),'-I',str(P/'telemetry'),'-I',str(P/'bench'),
            '-I',str(sdk/'components/esp_driver_twai/include'),'-I',str(sdk/'components/hal/include'),
            str(P/'telemetry/tests/firmware_test.c'),str(P/'telemetry/telemetry.c'),str(P/'bench/protocol.c'),'-o',str(binary)],check=True)
        for case in ('success','no-go','late-enable','enable-fail','submit-fail','completion-fail','missing-completion',
                     'wrong-completion','duplicate-completion','late-tx','disable-fail','slow-tx','uart-fail','revoke-before-reserve','error-before-reserve','revoke-inflight','revoke-after-reserve','clock-regression','sdk-clock-regression'):
            r=subprocess.run([binary,case],capture_output=True,text=True)
            assert r.returncode==0,f'{case}: {r.stderr}'
            if case=="uart-fail":continue
            s=json.loads(r.stdout)
            assert s['protocol']==2 and s['profile']=='fd-telemetry-20-v1' and s['role']=='ecu'
            if case=='success':assert s['admitted']==s['completed']==s['tx_done']==s['tx_ok']==20
    print('19 actual finite telemetry firmware cases pass with ASan/UBSan')
if __name__=='__main__':main()
