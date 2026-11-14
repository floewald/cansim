"""Optional independent check: python-can==4.6.1; no production dependency."""
import io
import json
import sys
import can

def tuples(reader):
    return [(round(m.timestamp * 1_000_000), m.channel, m.is_rx,
             m.arbitration_id, m.is_extended_id, m.is_remote_frame, m.is_fd,
             m.dlc, bytes(m.data), m.bitrate_switch, m.error_state_indicator)
            for m in reader]

with open(sys.argv[2]) as source:
    exported = json.load(source)
original = tuples(can.ASCReader(sys.argv[1]))
actual = tuples(can.ASCReader(io.StringIO(exported['document'])))
assert len(original) == 5
assert actual == original, (actual, original)
print('Independent python-can 4.6.1 read: five mixed Classic/FD tuples preserved')
# Do not infer zero-length FD correctness: this reader mislabels that form as
# remote. The Rust regression establishes that bounded native claim separately.
