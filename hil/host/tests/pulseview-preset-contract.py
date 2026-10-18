#!/usr/bin/env python3
"""Static fresh-device preset contract; no PulseView launch or hardware access."""

import argparse
import configparser
from pathlib import Path
import re
import struct
import tempfile

FX2_LOGIC_NAMES = tuple(f"D{index}" for index in range(8))


def qt_bytes(value):
    """Read the limited Qt QByteArray escapes used by our saved decoder options."""
    assert value.startswith("@ByteArray(") and value.endswith(")"), value
    source = value[len("@ByteArray("):-1]
    result = bytearray()
    escapes = {"0": 0, "a": 7, "b": 8, "t": 9, "n": 10, "r": 13, "\\": 92}
    while source:
        if source[0] != "\\":
            result.append(ord(source[0]))
            source = source[1:]
        elif source.startswith("\\x"):
            match = re.match(r"\\x([0-9a-fA-F]{1,2})", source)
            assert match, source
            result.append(int(match[1], 16))
            source = source[match.end():]
        else:
            assert len(source) > 1 and source[1] in escapes, source
            result.append(escapes[source[1]])
            source = source[2:]
    return bytes(result)


def check(path):
    settings = configparser.ConfigParser(interpolation=None)
    assert settings.read(path), f"Cannot read {path}"
    # Operator confirmed CH3 probes the gateway, not the ECU, on 2026-10-18.
    # This checks the saved label only; it cannot establish physical placement.
    expected = ["TX0 / GPIO1", "RX0 / GPIO3", "Gateway D21 / CTX", "Gateway D22 / CRX"]
    for index, internal_name in enumerate(FX2_LOGIC_NAMES):
        # fx2lafw api.c creates actual names D0..D7, not numeric 0..7.
        # Numeric groups passed our old self-consistency check but restored
        # neither channel names nor the decoder bindings on real hardware.
        assert internal_name in settings, f"Missing fx2lafw channel group [{internal_name}]"
        channel = settings[internal_name]
        assert channel.getboolean("enabled") == (index < 4), index
        if index < 4:
            assert channel["name"] == expected[index], (internal_name, channel["name"], expected[index])
    assert settings["General"].getint("decode_signals") == 2
    uart, can = settings["decode_signal0"], settings["decode_signal1"]
    # Display labels are cosmetic; operator renaming must not break this check.
    assert uart["name"].strip() and can["name"].strip()
    assert uart["decoder0\\id"] == "uart"
    assert uart["channel0\\assigned_signal_name"] == expected[1]
    assert uart["channel1\\assigned_signal_name"] == expected[0]
    assert can["decoder0\\id"] == "can"
    assert can["channel0\\assigned_signal_name"] == expected[3]
    assert uart["decoder0\\option1\\name"] == "stop_bits"
    assert struct.unpack("<d", qt_bytes(uart["decoder0\\option1\\value"])) == (1.0,)
    assert can["decoder0\\option0\\name"] == "nominal_bitrate"
    assert struct.unpack("<q", qt_bytes(can["decoder0\\option0\\value"])) == (500_000,)
    for index in range(4):
        assert settings["view0"][f"D{index}\\trace_height"] == "32"
    assert "device" not in settings and "samplerate" not in settings["General"]


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[3]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("preset", nargs="?", type=Path,
                        default=root / "hil/config/pulseview/current-working-uart-can.pvs")
    check(parser.parse_args().preset)
    # Closest invalid case: our previously shipped preset used 0..7 keys.
    # Verify that the check rejects that mistake instead of blessing itself.
    with tempfile.TemporaryDirectory(prefix="cansim-preset-contract-") as temporary:
        wrong = Path(temporary) / "numeric-keys.pvs"
        correct = root / "hil/config/pulseview/current-working-uart-can.pvs"
        wrong.write_text(re.sub(r"\[D([0-7])\]", r"[\1]", correct.read_text()))
        try:
            check(wrong)
        except AssertionError as error:
            assert "Missing fx2lafw channel group [D0]" in str(error), str(error)
        else:
            raise AssertionError("numeric-key regression was not rejected")
        wrong_label = Path(temporary) / "wrong-node-label.pvs"
        wrong_label.write_text(correct.read_text().replace("Gateway D21 / CTX", "ECU D21 / CTX"))
        try:
            check(wrong_label)
        except AssertionError as error:
            assert error.args[0] == ("D2", "ECU D21 / CTX", "Gateway D21 / CTX"), str(error)
        else:
            raise AssertionError("wrong-node label was not rejected")
    print("PASS: fx2lafw D0..D7 identity, four enabled channels, UART/CAN bindings and stored options; static only")
