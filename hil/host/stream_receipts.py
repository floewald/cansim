"""Record bounded stdin byte-stream receipt times; never operates hardware.

Receipt clocks are host-monotonic read-completion times, not acquisition times.
Buffering, upstream loss, source-to-host clock offset and observer backpressure
are unknown. This stdin-only reader does not supervise any upstream process.
"""
import argparse
import json
import os
import selectors
import sys
import time
from pathlib import Path


class Receipts:
    def __init__(self, expected, origin_ns):
        if type(expected) is not int or not 0 < expected <= 4_000_000:
            raise ValueError('invalid byte bound')
        if type(origin_ns) is not int or origin_ns < 0:
            raise ValueError('invalid origin clock')
        self.expected = expected
        self.origin_ns = origin_ns
        self.last_ns = origin_ns
        self.count = 0
        self.events = []

    def accept(self, chunk, now_ns):
        if not chunk:
            raise ValueError('empty receipt')
        if len(chunk) > 65536 or self.count + len(chunk) > self.expected:
            raise ValueError('stream overrun')
        if type(now_ns) is not int or now_ns < self.last_ns:
            raise ValueError('nonmonotonic host clock')
        if len(self.events) >= 4096:
            raise ValueError('receipt event limit')
        self.events.append({'offset': self.count, 'bytes': len(chunk),
                            'host_ns_from_start': now_ns - self.origin_ns})
        self.count += len(chunk)
        self.last_ns = now_ns

    def finish(self):
        if self.count != self.expected:
            raise ValueError('incomplete stream')
        return {'schema': 'cansim-stream-receipts-v1', 'bytes': self.count,
                'clock': 'host-monotonic-ns-from-reader-start',
                'acquisition_time_and_upstream_loss': 'unknown', 'events': self.events}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bytes', type=int, required=True)
    parser.add_argument('--raw', type=Path, required=True)
    parser.add_argument('--report', type=Path, required=True)
    args = parser.parse_args()
    origin = time.monotonic_ns()
    receipts = Receipts(args.bytes, origin)
    selector = selectors.DefaultSelector()
    selector.register(sys.stdin.buffer, selectors.EVENT_READ)
    # Preserve partial raw evidence on timeout/error; never overwrite old data.
    with args.raw.open('xb') as raw:
        deadline = time.monotonic() + 15
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not selector.select(remaining):
                raise ValueError('stream deadline expired')
            if len(receipts.events) >= 4096 and receipts.count < receipts.expected:
                raise ValueError('receipt event limit; source bytes may remain unread')
            available = receipts.expected - receipts.count
            chunk = os.read(sys.stdin.fileno(), min(65536, available + 1))
            if not chunk:
                break
            if len(chunk) > available:
                raw.write(chunk[:available])
                raise ValueError('stream overrun; data beyond bound discarded')
            receipts.accept(chunk, time.monotonic_ns())
            raw.write(chunk)
    result = receipts.finish()
    with args.report.open('x') as report:
        json.dump(result, report, indent=2)


if __name__ == '__main__':
    main()
