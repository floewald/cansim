"""Optional independent python-can==4.6.1 roundtrip check."""
import base64
import io
import json
import sys
import can

def tuples(reader):
    return [(round(m.timestamp * 1_000_000_000), m.channel, m.is_rx,
             m.arbitration_id, m.is_extended_id, m.is_remote_frame, m.is_fd,
             m.dlc, bytes(m.data), m.bitrate_switch, m.error_state_indicator)
            for m in reader]
with open(sys.argv[2]) as source:
    output = json.load(source)
actual = tuples(can.BLFReader(io.BytesIO(base64.b64decode(output['data_base64'], validate=True))))
expected = tuples(can.BLFReader(sys.argv[1]))
assert len(expected) == 6
assert actual == expected, (actual, expected)
print('Independent BLF reader: all six mixed frame tuples preserved, including zero-byte FD')
