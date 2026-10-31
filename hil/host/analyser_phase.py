"""Compare selected EN-low and declared ECU-TX digital samples offline.

Distances are samples on the analyser clock; a low sample is not a whole
CAN frame. Missing neighbours and censored starts must remain unknown.
"""
import argparse
import json
from pathlib import Path

from analyser_overlap import measure_prefix, read_prefix

ECU_TX = bytes(bool(value & 16) for value in range(256))


def measure_phase(raw, *, start, min_low):
    result = measure_prefix(raw, start=start, min_low=min_low)
    begin, end = result['en_start_sample'], result['en_end_sample']
    ecu = raw.translate(ECU_TX)
    prior = ecu.rfind(b'\x00', 0, begin)
    following = ecu.find(b'\x00', end)
    observed_ecu_low = ecu[begin:end].count(0)
    censored = result['left_censored']
    return {**result,
            'observed_en_start_sample': begin,
            'en_start_sample': None if censored else begin,
            'observed_en_low_samples': result['en_low_samples'],
            'observed_rx_low_samples': result['rx_low_samples'],
            'observed_ecu_tx_low_samples': observed_ecu_low,
            'en_low_samples': None if censored else result['en_low_samples'],
            'rx_low_samples': None if censored else result['rx_low_samples'],
            'ecu_tx_low_samples': None if censored else observed_ecu_low,
            'prior_ecu_low_distance_samples': (
                begin - prior if prior >= 0 and not result['left_censored'] else None),
            'next_ecu_low_distance_samples': following - end if following >= 0 else None}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--d4-role', choices=('ecu-txd',), required=True,
                        help='explicit operator declaration; metadata cannot verify wiring')
    parser.add_argument('waveform', type=Path, nargs='+')
    args = parser.parse_args()
    if len(args.waveform) > 256:
        parser.error('at most 256 waveforms')
    for path in args.waveform:
        raw = read_prefix(path, require_ecu_tx=True)
        print(json.dumps({'waveform': str(path), 'sample_rate_hz': 2_000_000,
                          'capture_validation': 'metadata-and-prefix-only',
                          'channel_identity': 'operator-declared D4 ECU TX',
                          **measure_phase(raw, start=2_000_000, min_low=20)}, sort_keys=True))


if __name__ == '__main__':
    main()
