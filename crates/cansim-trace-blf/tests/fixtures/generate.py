"""Owned synthetic input; optional python-can==4.6.1 oracle, no production use."""
import can
from pathlib import Path
for compressed in (False, True):
    path = Path(__file__).with_name('mixed-zlib.blf' if compressed else 'mixed-plain.blf')
    with can.BLFWriter(str(path), compression_level=6 if compressed else 0) as writer:
        for message in [
            can.Message(timestamp=0, channel=0, arbitration_id=0x101, is_extended_id=False, data=bytes(range(8)), check=True),
            can.Message(timestamp=.1, channel=1, arbitration_id=0x101, is_extended_id=True, is_remote_frame=True, dlc=8, is_rx=False, check=True),
            can.Message(timestamp=.2, channel=0, arbitration_id=0x102, is_extended_id=False, is_fd=True, error_state_indicator=True, data=bytes(range(12)), check=True),
            can.Message(timestamp=1.234567, channel=1, arbitration_id=0x1fffffff, is_extended_id=True, is_fd=True, bitrate_switch=True, error_state_indicator=True, data=bytes(range(64)), is_rx=False, check=True),
            can.Message(timestamp=1.234567, channel=0, arbitration_id=0, is_extended_id=False, data=[], check=True),
            can.Message(timestamp=1.3, channel=0, arbitration_id=0, is_extended_id=False, is_fd=True, data=[], check=True),
        ]:
            writer.on_message_received(message)
