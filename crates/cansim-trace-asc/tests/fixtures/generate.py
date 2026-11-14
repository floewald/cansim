import can
from datetime import datetime
from pathlib import Path
from unittest.mock import patch
class FixedDatetime(datetime):
    @classmethod
    def now(cls):
        return cls(2026, 11, 14, 0, 0, 0)
with patch('can.io.asc.datetime', FixedDatetime):
    with can.ASCWriter(str(Path(__file__).with_name('python-can-4.6.1.asc'))) as writer:
        for m in [
            can.Message(timestamp=0, channel=0, arbitration_id=0x101, is_extended_id=False, data=bytes(range(8)), check=True),
            can.Message(timestamp=.1, channel=1, arbitration_id=0x101, is_extended_id=True, is_remote_frame=True, dlc=8, is_rx=False, check=True),
            can.Message(timestamp=.2, channel=0, arbitration_id=0x102, is_extended_id=False, is_fd=True, error_state_indicator=True, data=bytes(range(12)), check=True),
            can.Message(timestamp=1.234567, channel=1, arbitration_id=0x1fffffff, is_extended_id=True, is_fd=True, bitrate_switch=True, error_state_indicator=True, data=bytes(range(64)), is_rx=False, check=True),
            can.Message(timestamp=1.234567, channel=0, arbitration_id=0, is_extended_id=False, data=[], check=True),
        ]:
            writer.on_message_received(m)
