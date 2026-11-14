import importlib.util
from pathlib import Path
p = Path(__file__).resolve().parents[1]/'tools/decode.py'
s = importlib.util.spec_from_file_location('decode', p)
m = importlib.util.module_from_spec(s)
s.loader.exec_module(m)
base = {'stored': 2, 'phase': 4, 'error': 0, 'cleanup_error': 0, 'dropped_events': 0, 'discarded_bytes': 0, 'short_reads': 0}
def run(data):
    return m.decode(dict(base, events=[{'type': 'break'}, {'type': 'data', 'reported': len(data), 'retained': len(data), 'bytes': data}]))[0]['result']
assert run([0x55,0x50,0x4a,0x55,0x93,0xe5,0x96]) == 'accepted_candidate'
f = m.decode(dict(base, events=[{'type':'break'}, {'type':'data','reported':7,'retained':7,'bytes':[0x55,0x50,0x4a,0x55,0x93,0xe5,0x96]}]))[0]
assert (f['sync'], f['pid'], f['data'], f['checksum']) == (0x55,0x50,[0x4a,0x55,0x93,0xe5],0x96)
assert run([0x55,0x10,0x4a,0x55,0x93,0xe5,0x96]) == 'bad_parity'
assert run([0x55,0x50,0x4a,0x55,0x93,0xe5,0x97]) == 'bad_checksum'
assert run([0x55,0x50]) == 'incomplete'
try:
    m.decode(dict(base, dropped_events=1, events=[]))
except ValueError:
    pass
else:
    raise AssertionError('loss accepted')

# A transcription can lose an error event and still look like a well-formed
# response. Verify the record count from the original monitor, not just the bytes.
events = [{'type':'break'}, {'type':'data','reported':7,'retained':7,
                             'bytes':[0x55,0x50,0x4a,0x55,0x93,0xe5,0x96]}]
for invalid in [dict(base, stored=3, events=events),
                dict(base, stored=True, events=events),
                dict(base, events=[events[0], dict(events[1], retained=6)])]:
    try:
        m.decode(invalid)
    except ValueError:
        pass
    else:
        raise AssertionError('accepted a truncated or invalid capture')

print('offline event decoding tests pass')
