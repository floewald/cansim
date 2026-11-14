import importlib.util
from pathlib import Path
import unittest
s=importlib.util.spec_from_file_location('verify',Path(__file__).parents[1]/'verify_capture.py')
m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
def trace():
    lines=[]
    for op in (1,2):
        payload=bytes([1,op])+int(11).to_bytes(4,'little')+int(677).to_bytes(2,'little')+bytes(4)
        fields=[('sof','Start of frame'),('id',f'Identifier: {1295+op} (0x{1295+op:x})'),('ide','Identifier extension bit: standard frame'),('reserved-bit','Flexible data format: 1'),('reserved-bit','Bit rate switch: 1'),('dlc','Data length code: 9')]
        fields += [('data',f'Data byte {i}: 0x{b:02x}') for i,b in enumerate(payload)]
        fields += [('ack-slot','ACK slot: ACK'),('eof','End of frame')]
        lines += [f'{op*1000+i*10}-{op*1000+i*10+9} can-1: {kind}: {text}' for i,(kind,text) in enumerate(fields)]
    return '\n'.join(lines)+'\n'
class Tests(unittest.TestCase):
    def test_exact_pair(self):
        r=m.verify_annotations(trace(),11,677,24000,24000000)
        self.assertEqual([f['id'] for f in r],[0x510,0x511])
    def test_near_misses(self):
        for bad in (trace().replace('Bit rate switch: 1','Bit rate switch: 0',1),
                    trace().replace('Data byte 6: 0xa5','Data byte 6: 0xa4',1),
                    trace().replace('ACK slot: ACK','ACK slot: NACK',1),
                    trace().split('2000-')[0],
                    trace()+trace(),trace().replace('data: Data byte 1:', 'data: Data byte 0:',1)):
            with self.assertRaises(ValueError):m.verify_annotations(bad,11,677,24000,24000000)
    def test_truncated_extent(self):
        with self.assertRaises(ValueError):m.verify_annotations(trace(),11,677,1500,24000000)
if __name__=='__main__':unittest.main()
