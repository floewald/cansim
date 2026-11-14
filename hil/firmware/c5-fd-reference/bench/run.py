#!/usr/bin/env python3
"""One explicitly authorized synthetic C5 FD exchange. Never resets/retries peers."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import secrets
import time


def write_record(fd, record):
    data=(json.dumps(record,sort_keys=True)+'\n').encode()
    offset=0
    while offset<len(data):
        count=os.write(fd,data[offset:])
        if count<=0: raise OSError('zero-length audit write')
        offset+=count
    os.fsync(fd)


def healthy(s):
    return not any(s[k] for k in ('error','close_error','errors','rx_dropped')) and s['phase'] != 4


def exchange(peers, expected, sequence, value, audit, timeout=2.0):
    identities = {r:p.call('ID') for r,p in peers.items()}
    for role,s in identities.items():
        if not (s['accepted'] and s['protocol']==1 and s['role']==role and s['elf']==expected[role]
                and s['tx_gpio']==4 and s['rx_gpio']==5 and s['nominal']==500000 and s['data']==2000000
                and s['phase']==0 and not s['used'] and not s['revoked'] and healthy(s)):
            raise ValueError(f'{role}: identity/configuration/inactive-state mismatch')
    if identities['gateway']['mac']==identities['ecu']['mac']:
        raise ValueError('same physical peer selected twice')
    audit(dict(event='authorization', identities=identities, sequence=sequence, value=value,
               nominal=500000,data=2000000,request_id=0x510,reply_id=0x511,fd=True,brs=True,length=12,
               scope='isolated non-actuating pair; protocol ACK/error signaling on enable; one request/reply',
               expiry_ms=5000,physical_quiescence='not guaranteed by host deadline'))
    attempted=[]; result={}; cleanup={}; failure=None; audit_error=None
    def call(role, command):
        s=peers[role].call(command)
        if any(s[k]!=identities[role][k] for k in ('role','boot','mac','elf')):
            raise ValueError(f'{role}: identity changed during session')
        if not s['accepted']: raise RuntimeError(f'{role}: command rejected: {s}')
        return s
    try:
        for role in ('ecu','gateway'):
            attempted.append(role)
            call(role,f"PREP {identities[role]['boot']} {sequence} {value}")
            end=time.monotonic()+min(timeout,.75)
            while True:
                s=call(role,'STATUS')
                if not healthy(s) or s['revoked']: raise RuntimeError(f'{role}: startup fault: {s}')
                if s['phase']==2: break
                if time.monotonic()>=end: raise TimeoutError(f'{role}: startup timeout; controller uncertain')
                time.sleep(.01)
        call('gateway',f"GO {identities['gateway']['boot']} {sequence}")
        end=time.monotonic()+timeout
        while True:
            result={r:call(r,'STATUS') for r in peers}
            if not all(healthy(s) and not s['revoked'] and s['phase']==2 for s in result.values()):
                raise RuntimeError(f'controller/session fault: {result}')
            if all(s['admitted']==s['tx_done']==s['tx_ok']==s['matched']==1 for s in result.values()): break
            if time.monotonic()>=end: raise TimeoutError('matching exchange deadline; in-flight TX uncertain')
            time.sleep(.01)
    except Exception as exc:
        failure=exc
    finally:
        for role in reversed(attempted):
            try:
                call(role,f"CLOSE {identities[role]['boot']}")
                end=time.monotonic()+.5
                while True:
                    s=call(role,'STATUS'); cleanup[role]=s
                    if s['phase'] in (3,4): break
                    if time.monotonic()>=end: raise TimeoutError('close deadline; controller uncertain')
                    time.sleep(.01)
                if not healthy(s): raise RuntimeError(f'close fault: {s}')
            except Exception as exc:
                cleanup[role]={'failure':repr(exc),'physical_state':'uncertain'}
        passed=failure is None and all('failure' not in s for s in cleanup.values())
        try:
            audit(dict(event='terminal',passed=passed,failure=repr(failure) if failure else None,
                       results=result,cleanup=cleanup,physical_quiescence='not independently established'))
        except Exception as exc:
            audit_error=exc
    if audit_error:
        details=RuntimeError('STOP; power off both ESPs before another physical attempt. Cleanup: '+repr(cleanup))
        raise ExceptionGroup('Terminal audit failed; physical outcome uncertain',
                             ([failure] if failure else [])+[details,audit_error])
    if failure:
        failure.add_note('STOP; power off both ESPs before another physical attempt. Cleanup: '+repr(cleanup))
        raise failure
    if not passed: raise RuntimeError('cleanup incomplete; stop and power off before further testing')
    return result


class SerialPeer:
    def __init__(self, port, transcript):
        import serial
        self.transcript=transcript
        self.port=serial.Serial(port=None,baudrate=115200,timeout=.05,write_timeout=.2,exclusive=True)
        self.port.port=port; self.port.dtr=False; self.port.rts=False
        self.port.open()
        # Opening this UART bridge produced ROM startup bytes on both boards.
        # Do not lose the sole ID command while the application is booting.
        # Fixed bounded intake, no reset command or query retry; retain bytes.
        end=time.monotonic()+.75; startup=bytearray()
        try:
            while time.monotonic()<end:
                startup.extend(self.port.read(4096))
                if len(startup)>4096: raise IOError('startup UART byte budget exceeded')
        except Exception:
            self.port.close()
            raise
        finally:
            self.transcript.append({'direction':'startup-in','data':startup.hex(),'time':time.monotonic()})
    def call(self, command):
        wire=(command+'\n').encode('ascii')
        self.transcript.append({'direction':'out','data':wire.hex(),'time':time.monotonic()})
        if self.port.write(wire)!=len(wire): raise IOError('partial serial write')
        end=time.monotonic()+.5; data=bytearray(); count=0
        while time.monotonic()<end:
            chunk=self.port.read(1)
            if not chunk: continue
            count+=1
            if count>4096: raise IOError('serial reply budget exceeded')
            data.extend(chunk)
            if chunk==b'\n':
                self.transcript.append({'direction':'in','data':data.hex(),'time':time.monotonic()})
                try: s=json.loads(data)
                except (ValueError,UnicodeError): data.clear(); continue
                data.clear()
                if isinstance(s,dict) and s.get('reply')==command.split()[0]: return s
        if data: self.transcript.append({'direction':'partial-in','data':data.hex(),'time':time.monotonic()})
        raise TimeoutError('UART reply timeout; no reset/retry')
    def close(self): self.port.close()


def finish_run(action, peers, transcripts, audit):
    failures=[]; result=None
    try:
        result=action()
    except Exception as exc:
        failures.append(exc)
    finally:
        for peer in peers.values():
            try: peer.close()
            except Exception as exc: failures.append(exc)
        try: audit(dict(event='uart_transcripts',peers=transcripts))
        except Exception as exc: failures.append(exc)
    if failures:
        raise ExceptionGroup('Run incomplete: stop; physical state may be uncertain. Power off before another physical attempt.',failures)
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--gateway',required=True); p.add_argument('--ecu',required=True)
    p.add_argument('--gateway-elf',required=True,type=Path); p.add_argument('--ecu-elf',required=True,type=Path)
    p.add_argument('--audit',required=True,type=Path)
    p.add_argument('--authorize-isolated-exchange',required=True,action='store_true')
    args=p.parse_args()
    if args.gateway==args.ecu: p.error('ports must differ')
    expected={r:hashlib.sha256(getattr(args,r+'_elf').read_bytes()).hexdigest() for r in ('gateway','ecu')}
    fd=os.open(args.audit,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600)
    parent=os.open(args.audit.parent,os.O_RDONLY)
    os.fsync(parent); os.close(parent)
    def audit(record):
        write_record(fd,record)
    peers={}; transcripts={r:[] for r in ('gateway','ecu')}
    def action():
        audit(dict(event='host_open',ports={r:getattr(args,r) for r in transcripts},expected_elf=expected))
        for r in transcripts: peers[r]=SerialPeer(getattr(args,r),transcripts[r])
        return exchange(peers,expected,secrets.randbelow(0xffffffff)+1,677,audit)
    try:
        result=finish_run(action,peers,transcripts,audit)
    finally:
        os.close(fd)
    print(json.dumps({'passed':True,'results':result}))

if __name__=='__main__': main()
