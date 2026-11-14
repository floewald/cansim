#!/usr/bin/env python3
"""Offline comparison of sigrok annotations with one synthetic bench authorization.

Decoded annotations are derived evidence, not independent CRC validation or
proof of analogue signal quality. This utility never opens a hardware device.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import zipfile


def verify_annotations(text,sequence,value,samples,rate):
    frames=[]; current=None
    for line in text.splitlines():
        m=re.fullmatch(r'(\d+)-(\d+) can-\d+: ([\w-]+): (.+)',line)
        if not m: raise ValueError('unexpected annotation format')
        start,end=int(m[1]),int(m[2]); kind,body=m[3],m[4]
        if not 0<=start<=end<samples: raise ValueError('annotation outside capture')
        if kind=='warning': raise ValueError('decoder warning: '+body)
        if kind=='sof':
            if current is not None: raise ValueError('unfinished frame')
            current={'start_sample':start,'fields':{},'data':{}}
        if current is None:
            if kind=='bit': continue  # bit and SOF annotations share the first sample.
            raise ValueError('annotation outside a frame')
        if kind in ('sof','bit','stuff-bit','crc-sequence','crc-delimiter','ack-delimiter','rtr','srr'):continue
        if kind=='data':
            d=re.fullmatch(r'Data byte (\d+): 0x([0-9a-f]{2})',body)
            if not d or int(d[1]) in current['data']: raise ValueError('invalid/duplicate byte')
            current['data'][int(d[1])]=int(d[2],16)
        elif kind=='eof':
            current['end_sample']=end;frames.append(current);current=None
        else:
            key=body.split(':')[0]
            if key in current['fields']: raise ValueError('duplicate field')
            current['fields'][key]=body
    if current is not None or len(frames)!=2: raise ValueError('expected exactly two complete frames')
    result=[]
    for op,f in enumerate(frames,1):
        identifier=0x50f+op
        required={f'Identifier: {identifier} (0x{identifier:x})','Identifier extension bit: standard frame',
                  'Flexible data format: 1','Bit rate switch: 1','Data length code: 9','ACK slot: ACK'}
        if not required<=set(f['fields'].values()):raise ValueError('frame flags, identifier, DLC or ACK mismatch')
        payload=bytes([1,op])+sequence.to_bytes(4,'little')+value.to_bytes(2,'little')+bytes(4)
        if f['data']!=dict(enumerate(payload)):raise ValueError('payload mismatch')
        result.append({'id':identifier,'payload':payload.hex(),'start_sample':f['start_sample'],
                       'end_sample':f['end_sample'],'start_seconds':f['start_sample']/rate})
    if result[1]['start_sample']<=result[0]['end_sample']:raise ValueError('overlapping or reversed frames')
    return result


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--capture',required=True,type=Path);p.add_argument('--annotations',required=True,type=Path)
    p.add_argument('--audit',required=True,type=Path);args=p.parse_args()
    if args.annotations.stat().st_size>1024*1024 or args.audit.stat().st_size>1024*1024:raise ValueError('input too large')
    rows=[json.loads(x) for x in args.audit.read_text().splitlines()]
    scopes=[r for r in rows if r['event']=='authorization']; terminals=[r for r in rows if r['event']=='terminal']
    if len(scopes)!=1 or len(terminals)!=1 or terminals[0]['passed'] is not True:raise ValueError('missing unique successful session')
    scope=scopes[0]
    if not (scope['nominal']==500000 and scope['data']==2000000 and scope['fd'] is True and scope['brs'] is True and scope['length']==12 and scope['request_id']==0x510 and scope['reply_id']==0x511):raise ValueError('wrong authorized profile')
    with zipfile.ZipFile(args.capture) as z:
        metadata=z.read('metadata').decode();sizes=[i.file_size for i in z.infolist() if re.fullmatch(r'logic-1-\d+',i.filename)]
        if 'samplerate=24 MHz\n' not in metadata or 'unitsize=1\n' not in metadata or not sizes:raise ValueError('wrong capture profile')
        samples=sum(sizes)
        if samples!=240000000:raise ValueError('capture incomplete or unexpected duration')
    frames=verify_annotations(args.annotations.read_text(),scope['sequence'],scope['value'],samples,24000000)
    print(json.dumps({'passed':True,'evidence':'derived annotations match scoped request/reply',
        'frames':frames,'samples':samples,'sample_rate':24000000,
        'sha256':{name:hashlib.sha256(path.read_bytes()).hexdigest() for name,path in [('capture',args.capture),('annotations',args.annotations),('audit',args.audit)]},
        'non_claims':['CRC independently verified','analogue signal quality','absence of other faults outside this window'],
        'provenance_requirement':'annotations must be generated from the named capture; hashes identify supplied inputs, not their derivation'},indent=2))
if __name__=='__main__':main()
