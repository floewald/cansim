import importlib.util
import pathlib
import tempfile
import unittest
from unittest.mock import patch
import types
spec=importlib.util.spec_from_file_location('bench_run',pathlib.Path(__file__).parents[1]/'run.py')
m=importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
class Peer:
    def __init__(self, role, events, bad=False):
        self.role=role; self.events=events; self.bad=bad; self.active=False; self.sent=False; self.closed=False
    def call(self, command):
        self.events.append((self.role,command.split()[0]))
        if command.startswith('PREP'): self.active=True
        if command.startswith('GO'): self.sent=True
        if command.startswith('CLOSE'): self.active=False; self.closed=True
        r=dict(protocol=1,accepted=True,reply=command.split()[0],role=self.role,boot=42,mac=self.role,elf='a'*64,tx_gpio=4,rx_gpio=5,nominal=500000,data=2000000,used=False,revoked=False,phase=3 if self.closed else 2 if self.active else 0,error=0,close_error=0,errors=0,rx_dropped=0,admitted=1,matched=0 if self.bad else 1,tx_done=1,tx_ok=1)
        if command.startswith('CLOSE'): r['phase']=3
        return r
class Tests(unittest.TestCase):
    def test_order_and_success(self):
        events=[]; peers={r:Peer(r,events) for r in ('gateway','ecu')}
        audit=[]
        m.exchange(peers,{'gateway':'a'*64,'ecu':'a'*64},123,677,lambda x:(audit.append(x),events.append(('audit',x['event']))),timeout=.01)
        self.assertLess(events.index(('audit','authorization')),events.index(('ecu','PREP')))
        self.assertLess(events.index(('ecu','PREP')),events.index(('gateway','PREP')))
        self.assertEqual(events.count(('gateway','GO')),1)
        self.assertEqual(audit[-1]['event'],'terminal')
    def test_audit_failure_no_prepare(self):
        events=[]
        def fail(x): raise OSError('disk full')
        with self.assertRaises(OSError): m.exchange({r:Peer(r,events) for r in ('gateway','ecu')},{r:'a'*64 for r in ('gateway','ecu')},1,2,fail)
        self.assertFalse(any(cmd=='PREP' for _,cmd in events))
    def test_identity_mismatch_no_prepare(self):
        events=[]
        with self.assertRaises(ValueError): m.exchange({r:Peer(r,events) for r in ('gateway','ecu')},{r:'b'*64 for r in ('gateway','ecu')},1,2,lambda x:None)
        self.assertFalse(any(cmd=='PREP' for _,cmd in events))
    def test_missing_reply_stops_once(self):
        events=[]; audit=[]
        with self.assertRaises(TimeoutError): m.exchange({r:Peer(r,events,bad=True) for r in ('gateway','ecu')},{r:'a'*64 for r in ('gateway','ecu')},1,2,audit.append,timeout=.001)
        self.assertEqual(events.count(('gateway','GO')),1)
        self.assertEqual(events.count(('gateway','CLOSE')),1)
        self.assertEqual(events.count(('ecu','CLOSE')),1)
        self.assertFalse(audit[-1]['passed'])
    def test_partial_audit_write_completed_before_sync(self):
        seen=[]
        def write(fd,data): seen.append(data[:3]); return min(3,len(data))
        with patch.object(m.os,'write',side_effect=write), patch.object(m.os,'fsync') as sync:
            m.write_record(7,{'event':'authorization'})
            sync.assert_called_once_with(7)
        self.assertEqual(b''.join(seen), b'{"event": "authorization"}\n')
    def test_failed_durable_write_never_prepares(self):
        for mode in ('zero','write_error','sync_error'):
            events=[]
            def write(fd,data):
                if mode=='zero': return 0
                if mode=='write_error': raise OSError('disk full')
                return len(data)
            with patch.object(m.os,'write',side_effect=write), patch.object(m.os,'fsync',side_effect=OSError('sync failed') if mode=='sync_error' else None):
                with self.assertRaises(OSError):
                    m.exchange({r:Peer(r,events) for r in ('gateway','ecu')},{r:'a'*64 for r in ('gateway','ecu')},1,2,lambda x:m.write_record(7,x))
            self.assertFalse(any(cmd=='PREP' for _,cmd in events))
    def test_terminal_audit_failure_retains_original(self):
        events=[]
        def audit(r):
            if r['event']=='terminal': raise OSError('terminal sync failed')
        with self.assertRaises(ExceptionGroup) as caught:
            m.exchange({r:Peer(r,events,bad=True) for r in ('gateway','ecu')},{r:'a'*64 for r in ('gateway','ecu')},1,2,audit,timeout=.001)
        self.assertTrue(any(isinstance(e,TimeoutError) for e in caught.exception.exceptions))
        self.assertTrue(any(isinstance(e,OSError) for e in caught.exception.exceptions))
        self.assertEqual(events.count(('gateway','GO')),1)
    def test_lost_uart_after_prepare_closes_attempted_peer(self):
        events=[]; peers={r:Peer(r,events) for r in ('gateway','ecu')}
        original=peers['ecu'].call
        def lost(cmd):
            result=original(cmd)
            if cmd.startswith('PREP'): raise TimeoutError('lost UART')
            return result
        peers['ecu'].call=lost
        with self.assertRaises(TimeoutError): m.exchange(peers,{r:'a'*64 for r in peers},1,2,lambda x:None)
        self.assertIn(('ecu','CLOSE'),events)
        self.assertNotIn(('gateway','PREP'),events)
    def test_transcript_failure_preserves_terminal_failure(self):
        def action(): raise ExceptionGroup('terminal failed',[TimeoutError('exchange'),OSError('terminal audit')])
        def audit(r): raise OSError('transcript audit')
        with self.assertRaises(ExceptionGroup) as caught: m.finish_run(action,{}, {},audit)
        self.assertIsInstance(caught.exception.exceptions[0],ExceptionGroup)
        self.assertEqual(str(caught.exception.exceptions[1]),'transcript audit')
    def test_boot_intake_precedes_first_command_without_retry(self):
        events=[]
        class Serial:
            def __init__(self,**kw): self.count=0; self.pending=b''
            def open(self): events.append('open')
            def read(self,n):
                self.count+=1
                if self.pending:
                    b,self.pending=self.pending[:n],self.pending[n:];return b
                return b'ESP-ROM: boot\n' if self.count==1 else b''
            def write(self,b):
                events.append(b); self.pending=b'{"reply":"ID","accepted":true}\n';return len(b)
            def close(self):events.append('close')
        clock=[0.]
        def now(): clock[0]+=.001;return clock[0]
        raw=[]
        with patch.dict('sys.modules',{'serial':types.SimpleNamespace(Serial=Serial)}), patch.object(m.time,'monotonic',side_effect=now):
            peer=m.SerialPeer('fake',raw)
            self.assertGreaterEqual(clock[0],.75)
            self.assertEqual(raw[0]['data'],b'ESP-ROM: boot\n'.hex())
            self.assertTrue(peer.call('ID')['accepted']);peer.close()
        self.assertEqual(events,['open',b'ID\n','close'])
if __name__=='__main__': unittest.main()
