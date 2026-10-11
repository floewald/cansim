#!/usr/bin/env python3
"""Exercise the installed UART decoder and .sr round trip; never scan hardware."""

import argparse
from pathlib import Path
import subprocess
import tempfile


def waveform():
    rate, baud = 2_000_000, 115_200
    samples = bytearray([3] * 12_000)  # Both lines idle high, including prehistory.
    for channel, payload, start in ((0, b"\x04\x00\x08\x00", 1000), (1, b"\xa5\x5a", 4000)):
        bits = []
        for value in payload:
            bits.extend([0, *((value >> bit) & 1 for bit in range(8)), 1, 1, 1])
        for index, level in enumerate(bits):
            left = start + round(index * rate / baud)
            right = start + round((index + 1) * rate / baud)
            for sample in range(left, right):
                samples[sample] = (samples[sample] & ~(1 << channel)) | (level << channel)
    return samples


def main():
    root = Path(__file__).resolve().parents[3]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, default=root / "target/cansim/sigrok-prefix/bin/sigrok-cli")
    args = parser.parse_args()
    # Path('./tool') stringifies as 'tool', which subprocess would resolve from
    # PATH instead of the file we validate. Keep the chosen executable exact.
    args.cli = args.cli.resolve()
    if not args.cli.is_file():
        parser.error("local sigrok-cli is not built; see the analyser setup guide")

    def run(*options):
        # File input and an explicit no-scan flag are mandatory in every command.
        return subprocess.run([str(args.cli), "--dont-scan", *map(str, options)],
                              check=True, capture_output=True, timeout=15).stdout

    with tempfile.TemporaryDirectory(prefix="cansim-uart-offline-") as temporary:
        raw = Path(temporary) / "generated.bin"
        native = Path(temporary) / "generated.sr"
        raw.write_bytes(waveform())
        input_args = ("-i", raw, "-I", "binary:numchannels=2:samplerate=2000000")

        def decode(input_options, channel):
            return run(*input_options, "-P",
                       f"uart:rx={channel}:baudrate=115200:data_bits=8:parity=none:stop_bits=1",
                       "-B", "uart=rx")

        # Known incident bytes are valid UART here, not a claimed ESP recording
        # or valid Cansim packet. Distinct D1 bytes catch channel-mapping mistakes.
        expected = b"\x04\x00\x08\x00"
        if decode(input_args, 0) != expected:
            raise RuntimeError("D0 UART bytes differ from generated input")
        if decode(input_args, 1) != b"\xa5\x5a":
            raise RuntimeError("D1 mapping/decoder did not preserve its distinct bytes")
        run(*input_args, "-O", "srzip", "-o", native)
        if decode(("-i", native), 0) != expected or decode(("-i", native), 1) != b"\xa5\x5a":
            raise RuntimeError("native .sr save/reopen lost bytes or channel mapping")
    print("PASS: generated 2 MHz / 115200 8N1 UART on D0/D1; .sr save/reopen; no hardware")


if __name__ == "__main__":
    main()
