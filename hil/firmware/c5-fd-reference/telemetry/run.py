#!/usr/bin/env python3
"""Explicit finite non-actuating ECU fixture; no gateway, reset or retries."""
import argparse
import hashlib
import importlib.util
import os
from pathlib import Path
import secrets
import time

spec = importlib.util.spec_from_file_location('c5_bench_transport', Path(__file__).resolve().parents[1] / 'bench/run.py')
bench = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bench)
PROFILE = 'fd-telemetry-20-v1'
IDENTITY = ('protocol', 'profile', 'role', 'boot', 'mac', 'elf', 'tx_gpio', 'rx_gpio', 'nominal', 'data')


def payloads(sequence, value):
    if type(sequence) is not int or not 1 <= sequence <= 0xffffffff or type(value) is not int or not 0 <= value <= 0xffff:
        raise ValueError('sequence/value out of range')
    return [bytes([1, 3]) + sequence.to_bytes(4, 'little') + value.to_bytes(2, 'little') + bytes([i])
            + bytes((i+j) & 255 for j in range(9,64)) for i in range(20)]


def healthy(s):
    return not any(s[k] for k in ('error', 'close_error', 'errors')) and s['phase'] != 4


def run(peer, expected_elf, expected_mac, sequence, value, audit, timeout=3.5):
    frames = payloads(sequence, value)
    if not 0 < timeout <= 3.5:
        raise ValueError('timeout must be in (0, 3.5] seconds')
    identity = peer.call('ID')
    if not (identity['accepted'] and identity['reply']=='ID' and identity['protocol']==2
            and identity['profile']==PROFILE and identity['role']=='ecu'
            and identity['elf']==expected_elf and identity['mac']==expected_mac
            and type(identity['boot']) is int and 0 < identity['boot'] <= 0xffffffff
            and identity['tx_gpio']==4 and identity['rx_gpio']==5 and identity['nominal']==500000
            and identity['data']==2000000 and identity['phase']==0 and not identity['used']
            and not identity['revoked'] and healthy(identity)
            and all(identity[k]==0 for k in ('reserved','admitted','completed','tx_done','tx_ok'))):
        raise ValueError('ECU identity/profile/inactive-state mismatch')
    # The caller must durably write AND fsync this record before returning.
    audit(dict(event='authorization', identity=identity, sequence=sequence, value=value,
               can_id=0x512, fd=True, brs=True, length=64, payloads=[p.hex() for p in frames],
               maximum_frames=20, minimum_interval_ms=100, expiry_ms=5000,
               scope='isolated non-actuating fixture; CAN enable includes protocol ACK/error signaling',
               physical_quiescence='not guaranteed by host deadline'))
    observations=[]; cleanup={}; failure=None; result=None
    def call(command):
        s=peer.call(command)
        observations.append(s)
        if any(s[k]!=identity[k] for k in IDENTITY):
            raise ValueError('ECU identity/configuration changed during fixture')
        if s['reply']!=command.split()[0] or not s['accepted']:
            raise RuntimeError('ECU command rejected or reply mismatch')
        return s
    try:
        start=time.monotonic()
        call(f"PREP {identity['boot']} {sequence} {value}")
        end=start+.75
        while True:
            s=call('STATUS')
            if time.monotonic()>=end:raise TimeoutError('ECU startup deadline; state uncertain')
            if not healthy(s) or s['revoked']:raise RuntimeError('ECU startup fault')
            if s['phase']==2:break
            time.sleep(.01)
        call(f"GO {identity['boot']} {sequence}")
        end=min(start+4.5,time.monotonic()+timeout)
        while True:
            s=call('STATUS')
            if time.monotonic()>=end:raise TimeoutError('finite telemetry deadline; admitted work uncertain')
            if not healthy(s):raise RuntimeError('ECU telemetry fault')
            if all(s[k]==20 for k in ('reserved','admitted','completed','tx_done','tx_ok')) and s['phase']==3:
                result=s;break
            if s['revoked'] or s['phase'] in (3,4):raise RuntimeError('ECU ended before twenty completions')
            time.sleep(.02)
    except Exception as exc:
        failure=exc
    finally:
        # PREP may have arrived even when its reply was lost. Never repeat it.
        try:
            call(f"CLOSE {identity['boot']}")
            end=time.monotonic()+.5
            while True:
                cleanup=call('STATUS')
                if time.monotonic()>=end:raise TimeoutError('close deadline; controller uncertain')
                if cleanup['phase'] in (3,4):break
                time.sleep(.01)
            if not healthy(cleanup):raise RuntimeError('ECU close fault')
        except Exception as exc:
            cleanup=dict(failure=repr(exc), last_observation=cleanup, physical_state='uncertain')
        passed=failure is None and 'failure' not in cleanup
        try:
            audit(dict(event='terminal', passed=passed, failure=repr(failure) if failure else None,
                       observations=observations, cleanup=cleanup,
                       physical_quiescence='not independently established',
                       gateway_capture='not established by ECU completion'))
        except Exception as exc:
            raise ExceptionGroup('Terminal audit failed; preserve evidence, no retry',
                                 ([failure] if failure else [])+[exc])
    if failure:raise failure
    if not passed:raise RuntimeError('fixture cleanup uncertain; no retry')
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--ecu',required=True)
    p.add_argument('--ecu-mac',required=True,help='verified 12 lowercase hex characters')
    p.add_argument('--ecu-elf',required=True,type=Path)
    p.add_argument('--audit',required=True,type=Path)
    p.add_argument('--authorize-isolated-telemetry',required=True,action='store_true')
    args=p.parse_args()
    if len(args.ecu_mac)!=12 or any(c not in '0123456789abcdef' for c in args.ecu_mac):p.error('invalid MAC')
    expected=hashlib.sha256(args.ecu_elf.read_bytes()).hexdigest()
    fd=os.open(args.audit,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    peers={}; transcripts={'ecu':[]}
    try:
        parent=os.open(args.audit.parent,os.O_RDONLY)
        try:os.fsync(parent)
        finally:os.close(parent)
        def audit(record):bench.write_record(fd,record)
        def action():
            audit(dict(event='host_open',port=args.ecu,expected_mac=args.ecu_mac,expected_elf=expected))
            peers['ecu']=bench.SerialPeer(args.ecu,transcripts['ecu'])
            return run(peers['ecu'],expected,args.ecu_mac,secrets.randbelow(0xffffffff)+1,677,audit)
        result=bench.finish_run(action,peers,transcripts,audit)
    finally:os.close(fd)
    print(bench.json.dumps(dict(passed=True,result=result)))

if __name__=='__main__':main()
