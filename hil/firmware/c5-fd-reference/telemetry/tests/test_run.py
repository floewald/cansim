"""Finite host authorization and completion facts; no serial device opened."""
import importlib.util
from pathlib import Path
import unittest
from unittest.mock import patch
P = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('telemetry_run', P / 'run.py')
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)

class Peer:
    def __init__(self):
        self.commands = []
        self.phase = 0
        self.used = False
        self.completed = 0
        self.change = lambda s, c: s
    def call(self, c):
        self.commands.append(c.split()[0])
        if c.startswith('PREP'): self.phase = 2; self.used = True
        if c.startswith('GO'): self.completed = 20; self.phase = 3
        if c.startswith('CLOSE'): self.phase = 3
        return self.change(dict(protocol=2, profile='fd-telemetry-20-v1', reply=c.split()[0], accepted=True,
            role='ecu', boot=42, mac='010101010101', elf='a'*64, tx_gpio=4, rx_gpio=5,
            nominal=500000, data=2000000, phase=self.phase, used=self.used, revoked=self.phase==3,
            error=0, close_error=0, errors=0, reserved=self.completed, admitted=self.completed, completed=self.completed,
            tx_done=self.completed, tx_ok=self.completed, states=0), c)

class Tests(unittest.TestCase):
    def execute(self, peer=None, audit=None):
        return m.run(peer or Peer(), 'a'*64, '010101010101', 123, 677, audit or (lambda r: None), timeout=.01)
    def test_payload_fixture(self):
        lines = (P.parents[2]/'fixtures/c5-telemetry-payloads.hex').read_text().splitlines()
        self.assertEqual(lines, [f'frame{i} {p.hex()}' for i,p in enumerate(m.payloads(123,677))])
    def test_exact_audit_precedes_prepare(self):
        p=Peer(); a=[]
        def audit(r):
            if r['event']=='authorization':
                self.assertEqual(p.commands,['ID'])
                self.assertEqual(len(r['payloads']),20)
                self.assertEqual(r['payloads'],[b.hex() for b in m.payloads(123,677)])
            a.append(r)
        self.execute(p,audit)
        self.assertEqual(p.commands.count('GO'),1)
        self.assertTrue(a[-1]['passed'])
    def test_bad_identity_never_prepares(self):
        for k,v in [('protocol',1),('profile','bench'),('role','gateway'),('elf','b'*64),('mac','020202020202'),
                    ('boot',0),('used',True),('admitted',1),('phase',2),('errors',1),('tx_gpio',5)]:
            p=Peer(); p.change=lambda s,c:dict(s,**{k:v})
            with self.assertRaises(ValueError): self.execute(p)
            self.assertEqual(p.commands,['ID'])
    def test_audit_fsync_failure_no_prepare(self):
        p=Peer()
        with patch.object(m.bench.os,'write',side_effect=lambda f,b:len(b)),patch.object(m.bench.os,'fsync',side_effect=OSError('sync')):
            with self.assertRaises(OSError): self.execute(p,lambda r:m.bench.write_record(7,r))
        self.assertEqual(p.commands,['ID'])
    def test_lost_prepare_still_closes_once(self):
        p=Peer(); a=[]
        def change(s,c):
            if c.startswith('PREP'): raise TimeoutError('lost prepare reply')
            return s
        p.change=change
        with self.assertRaises(TimeoutError):self.execute(p,a.append)
        self.assertEqual(p.commands,['ID','PREP','CLOSE','STATUS'])
        self.assertFalse(a[-1]['passed'])
    def test_boot_change_blocks_go(self):
        p=Peer();p.change=lambda s,c:dict(s,boot=43) if c.startswith('PREP') else s
        with self.assertRaises(ValueError):self.execute(p)
        self.assertNotIn('GO',p.commands)
        self.assertIn('CLOSE',p.commands)
    def test_post_go_fault_retains_observation(self):
        p=Peer(); a=[]
        p.change=lambda s,c:dict(s,phase=4,errors=1,admitted=1,completed=0) if p.completed else s
        with self.assertRaises(RuntimeError):self.execute(p,a.append)
        self.assertTrue(any(r.get('admitted')==1 for r in a[-1]['observations']))
        self.assertEqual(p.commands.count('GO'),1)
        self.assertEqual(p.commands.count('CLOSE'),1)
    def test_late_startup_does_not_go(self):
        p=Peer(); p.change=lambda s,c:dict(s,phase=1) if p.used and c=='STATUS' else s
        with self.assertRaises(TimeoutError):self.execute(p)
        self.assertNotIn('GO',p.commands)
    def test_terminal_audit_failure_preserves_fault(self):
        p=Peer();p.change=lambda s,c:dict(s,errors=1) if p.completed else s
        def audit(r):
            if r['event']=='terminal':raise OSError('terminal audit')
        with self.assertRaises(ExceptionGroup) as e:self.execute(p,audit)
        self.assertTrue(any(isinstance(x,RuntimeError) for x in e.exception.exceptions))
        self.assertTrue(any(isinstance(x,OSError) for x in e.exception.exceptions))
    def test_old_exchange_rejects_telemetry(self):
        p=Peer()
        with self.assertRaises(ValueError):m.bench.exchange({'ecu':p,'gateway':p},{'ecu':'a'*64,'gateway':'a'*64},123,677,lambda r:None)
        self.assertNotIn('PREP',p.commands)

if __name__=='__main__':unittest.main()
