"""Offline evidence checks and bounded campaign policy; import never accesses HIL."""

import itertools
import hashlib
import json
import argparse
import re
import shutil
import subprocess
import time
import zipfile
from pathlib import Path

from analyser_readiness import assess, assess_source

HEARTBEAT = bytes(bool(n & 64) for n in range(256))
FAILURE = bytes(bool(n & 128) for n in range(256))
DRIVER_MARKER = bytes(bool(n & 16) for n in range(256))
UART_FAULT_MARKERS = (b'Guru Meditation Error', b'Backtrace:', b'Core  0 register dump:',
                      b'Core  1 register dump:', b'abort() was called', b'assert failed:', b'rst:0x')


def verify_uart_annotations(text, expected_samples):
    """Check decoded TX0 across the entire segment; not proof every fault emits text."""
    if not text or len(text) > 12_000_000:
        raise ValueError('missing or excessive TX UART annotations')
    data = bytearray()
    last_end = -1
    for line in text.splitlines():
        match = re.fullmatch(r'(\d+)-(\d+) uart-1: ([0-9A-Fa-f]{2})', line)
        if not match:
            raise ValueError('TX UART decoder warning or malformed annotation')
        start, end = int(match[1]), int(match[2])
        if not (last_end < start <= end < expected_samples):
            raise ValueError('TX UART annotations out of order or outside capture')
        last_end = end
        data.append(int(match[3], 16))
    if any(marker in data for marker in UART_FAULT_MARKERS):
        raise ValueError('TX UART contains panic or reset signature')
    return {'decoded_tx_bytes': len(data), 'known_panic_or_reset_signature': False}


def verify_waveform(path, expected_samples, rate, *, max_gap_seconds=1.0):
    """Reject partial samples, lost witness, or asserted failure, including end gaps."""
    if expected_samples <= 0 or rate <= 0 or max_gap_seconds <= 0:
        raise ValueError('invalid waveform bounds')
    samples = edges = longest = run = driver_marker_high = d4_edges = 0
    last = None
    last_d4 = None
    with zipfile.ZipFile(path) as z:
        metadata = z.read('metadata').decode('ascii')
        match = re.search(r'^samplerate=(\d+)\s*(Hz|kHz|MHz)$', metadata, re.M)
        factor = {'Hz': 1, 'kHz': 1000, 'MHz': 1000000}
        if (not match or int(match[1]) * factor[match[2]] != rate or 'unitsize=1\n' not in metadata
                or 'total probes=8\n' not in metadata
                or any(f'probe{i+1}=D{i}\n' not in metadata for i in range(8))):
            raise ValueError('waveform metadata mismatch')
        names = sorted((n for n in z.namelist() if re.fullmatch(r'logic-1-\d+', n)),
                       key=lambda n: int(n.rsplit('-', 1)[1]))
        if names != [f'logic-1-{i}' for i in range(1, len(names) + 1)] or not names:
            raise ValueError('waveform chunks missing or duplicated')
        for name in names:
            with z.open(name) as stream:
                while raw := stream.read(1048576):
                    samples += len(raw)
                    d4 = raw.translate(DRIVER_MARKER)
                    driver_marker_high += d4.count(1)
                    d4_edges += d4.count(b'\x00\x01') + d4.count(b'\x01\x00')
                    if last_d4 is not None and d4[0] != last_d4:
                        d4_edges += 1
                    last_d4 = d4[-1]
                    if samples > expected_samples or raw.translate(FAILURE).count(1):
                        raise ValueError('excess samples or failure marker high')
                    for value, group in itertools.groupby(raw.translate(HEARTBEAT)):
                        count = sum(1 for _ in group)
                        if last is None or value != last:
                            if last is not None:
                                edges += 1
                            longest = max(longest, run)
                            run = count
                            last = value
                        else:
                            run += count
        longest = max(longest, run)
    if samples != expected_samples:
        raise ValueError(f'incomplete waveform: {samples}/{expected_samples} samples')
    if edges == 0 or longest > max_gap_seconds * rate:
        raise ValueError('heartbeat missing or stalled')
    return {'samples': samples, 'sample_rate_hz': rate, 'heartbeat_edges': edges,
            'longest_heartbeat_level_samples': longest, 'failure_marker_high': False,
            'driver_marker_high_samples': driver_marker_high,
            'd4_high_samples': driver_marker_high, 'd4_edges': d4_edges}


def verify_observation(summary, raw):
    if (summary.get('schema') != 'cansim-same-open-observation-v1'
            or summary.get('no_motor_command') is not True or summary.get('no_reopen') is not True
            or summary.get('source_first_fault') is not None or summary.get('run_error') is not None
            or summary.get('diagnostic', {}).get('status') != 'not_requested'
            or summary.get('ok') is not True or summary.get('source_ok') is not True
            or summary.get('source_state') != 'Stopped' or summary.get('stop_confirmed') is not True
            or summary.get('omitted_records') != 0 or summary.get('omitted_bytes') != 0
            or summary.get('raw_export_error') is not None or summary.get('archive_export_error') is not None
            or type(summary.get('last_frame_to_stop_us')) is not int
            or not 0 <= summary['last_frame_to_stop_us'] <= 1000000
            or not str(summary.get('frames', '')).isdigit() or int(summary['frames']) <= 0):
        raise ValueError('receive session was not conclusively healthy')
    lines = raw.splitlines()
    if len(lines) < 4 or lines[0] != 'cansim-serial-diagnostic-v1':
        raise ValueError('serial diagnostics incomplete or unavailable')
    header = re.fullmatch(r'retained events=(\d+) bytes=(\d+) truncation=None', lines[3])
    if not header or len(lines) != 4 + int(header[1]):
        raise ValueError('serial diagnostics truncated or missing records')
    total = reads = writes = 0
    for index, line in enumerate(lines[4:], 1):
        event = re.fullmatch(r'(\d+) (\d+) (\d+) (read|write|flush) (ok:\d+|error:TimedOut:None) ([0-9a-f]+|-)', line)
        if not event or int(event[1]) != index or int(event[2]) > int(event[3]):
            raise ValueError('invalid serial diagnostic event')
        payload = b'' if event[6] == '-' else bytes.fromhex(event[6])
        if event[5].startswith('ok:') and int(event[5][3:]) != len(payload) and event[4] != 'flush':
            raise ValueError('serial diagnostic byte count mismatch')
        if event[5].startswith('error:') and (event[4] != 'read' or payload):
            raise ValueError('unexpected serial error')
        total += len(payload)
        reads += event[4] == 'read' and bool(payload)
        writes += event[4] == 'write' and bool(payload)
    if total != int(header[2]) or not reads or not writes:
        raise ValueError('missing original serial bytes')


def run_campaign(root: Path, attempt, *, seconds, max_attempts, monotonic=time.monotonic, admission_margin=0):
    """Call one attempt at a time; any error ends the campaign without retry."""
    if not 0 < seconds <= 3600 or not 0 < max_attempts <= 200:
        raise ValueError('campaign bounds invalid')
    started = monotonic()
    count = 0
    with (root / 'campaign.jsonl').open('x') as journal:
        def record(**fields):
            journal.write(json.dumps(fields, sort_keys=True) + '\n')
            journal.flush()
        while count < max_attempts and monotonic() - started + admission_margin < seconds:
            count += 1
            path = root / f'attempt-{count:04d}'
            path.mkdir()
            record(event='attempt_started', attempt=count, monotonic=monotonic())
            try:
                result = attempt(path, count)
                if (not isinstance(result, dict) or result.get('samples') != 30000000
                        or result.get('sample_rate_hz') != 2000000
                        or not isinstance(result.get('heartbeat_edges'), int)
                        or result['heartbeat_edges'] < 1 or result.get('failure_marker_high') is not False
                        or not str(result.get('frames', '')).isdigit() or int(result['frames']) < 1):
                    raise ValueError('attempt did not return validated evidence')
            except KeyboardInterrupt:
                record(event='interrupted_ownership_unknown', attempt=count, monotonic=monotonic())
                raise
            except Exception as exc:
                reason = str(exc)
                record(event='stopped_on_failure', attempt=count, reason=reason, monotonic=monotonic())
                return {'status': 'stopped_on_failure', 'attempts': count, 'reason': reason}
            record(event='attempt_passed', attempt=count, result=result, monotonic=monotonic())
        status = 'time_limit' if monotonic() - started + admission_margin >= seconds else 'attempt_limit'
        record(event='campaign_finished', status=status, attempts=count, monotonic=monotonic())
        return {'status': status, 'attempts': count}


def require_free_ports():
    result = subprocess.run(['lsof', '-nP', '/dev/cu.usbserial-0001', '/dev/cu.usbserial-6'],
                            capture_output=True, timeout=3)
    if result.returncode != 1 or result.stdout or result.stderr:
        raise ValueError('ESP serial ownership is occupied or uncertain')
    if not all(Path(p).exists() for p in ('/dev/cu.usbserial-0001', '/dev/cu.usbserial-6')):
        raise ValueError('required ESP endpoint missing')


def check_identity(path, digest):
    if not re.fullmatch('[0-9a-f]{64}', digest):
        raise ValueError('expected executable SHA256 is required')
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError('executable identity changed')


def validate_manifest_profile(manifest, profile):
    if (profile not in ('r5', 'r6', 'r6-panic', 'r6-panic-failure-only', 'r6-panic-no-driver-marker') or manifest.get('profile') != 'rust-physical-guarded'
            or manifest.get('source_bound') is not True
            or manifest.get('diagnostic_breadcrumbs', {}).get('enabled') is not True
            or manifest['diagnostic_breadcrumbs'].get('failure_gpio') != 32
            or manifest['diagnostic_breadcrumbs'].get('driver_interval_gpio') != 33):
        raise ValueError('not a source-bound guarded diagnostic manifest')
    if manifest['diagnostic_breadcrumbs'].get('raw_substages', False) is not (profile != 'r5'):
        raise ValueError('manifest diagnostic profile does not match selected schema')
    if manifest.get('panic_uart', False) is not (profile in ('r6-panic', 'r6-panic-failure-only', 'r6-panic-no-driver-marker')):
        raise ValueError('manifest panic UART profile does not match selection')
    if manifest['diagnostic_breadcrumbs'].get('failure_only', False) is not (profile == 'r6-panic-failure-only'):
        raise ValueError('manifest RTC publication policy does not match selection')
    if manifest['diagnostic_breadcrumbs'].get('driver_marker_enabled', True) is not (profile != 'r6-panic-no-driver-marker'):
        raise ValueError('manifest driver marker policy does not match selection')


def requires_uart_scan(profile):
    if profile not in ('r5', 'r6', 'r6-panic', 'r6-panic-failure-only', 'r6-panic-no-driver-marker'):
        raise ValueError('unsupported diagnostic profile')
    return profile != 'r5'


def verify_driver_marker_policy(profile, result):
    # A high anywhere is ambiguous (including reset/boot or noise); stop rather
    # than silently count an invalid marker-off trial as a comparable pass.
    if profile == 'r6-panic-no-driver-marker' and result.get('driver_marker_high_samples') != 0:
        raise ValueError('GPIO33 high or unmeasured in marker-off capture')


def validate_d4_role(profile, role):
    if role not in ('gateway-gpio33', 'ecu-txd'):
        raise ValueError('unsupported D4 role')
    if role == 'ecu-txd' and profile != 'r6-panic-no-driver-marker':
        raise ValueError('ECU TXD mapping requires marker-off firmware profile')


def d4_scope_label(role):
    if role == 'gateway-gpio33':
        return 'GPIO33'  # Preserve the historical scope.json mapping.
    if role == 'ecu-txd':
        return 'ECU CAN TXD'
    raise ValueError('unsupported D4 role')


def capture_mapping(role):
    return {'D0': 'gateway UART TX', 'D1': 'gateway UART RX',
            'D2': 'gateway CAN TXD', 'D3': 'gateway CAN RXD',
            'D4': d4_scope_label(role), 'D5': 'EN', 'D6': 'GPIO26', 'D7': 'GPIO32'}


def verify_d4_policy(profile, role, result):
    validate_d4_role(profile, role)
    if role == 'gateway-gpio33':
        verify_driver_marker_policy(profile, result)
    elif type(result.get('d4_edges')) is not int or result['d4_edges'] < 1:
        raise ValueError('ECU TXD absent or unmeasured; probe identity unproven')


def pilot_delay_ms(number):
    if type(number) is not int or not 1 <= number <= 20:
        raise ValueError('pilot attempt outside declared schedule')
    return ((number - 1) * 37) % 101


def wait_launch_delay(delay, *, start, monotonic=time.monotonic, sleep=time.sleep, inspect):
    if not 0 <= delay <= 0.1:
        raise ValueError('invalid pilot delay')
    target = monotonic() + delay
    while True:
        now = monotonic()
        if now - start > 5 or inspect(now - start) != 'ready' or monotonic() - start > 5:
            raise ValueError('analyser readiness lost during launch delay')
        if now >= target:
            return
        sleep(min(0.01, target - now))


def physical_attempt(root, _number, *, sigrok, observer, connection, sigrok_hash, observer_hash, profile='r5', d4_role='gateway-gpio33', launch_delay_ms=0):
    """One bounded attempt; no child that may own serial is forcibly terminated."""
    require_free_ports()
    check_identity(sigrok, sigrok_hash)
    check_identity(observer, observer_hash)
    if shutil.disk_usage(root).free < 500_000_000:
        raise ValueError('remaining storage below safety margin')
    waveform = root / 'waveform.sr'
    capture_command = [str(sigrok), '--dont-scan', '--driver', f'fx2lafw:conn={connection}',
                       '--config', 'samplerate=2m', '--samples', '30000000',
                       '--channels', 'D0,D1,D2,D3,D4,D5,D6,D7',
                       '--output-file', str(waveform), '--loglevel', '5']
    scan_uart = requires_uart_scan(profile)
    host_profile = 'r6' if profile in ('r6-panic', 'r6-panic-failure-only', 'r6-panic-no-driver-marker') else profile
    host_command = [str(observer), '--port', '/dev/cu.usbserial-0001', f'--rust-{host_profile}',
                    '--isolated-bench', '--servo-power-off', '--seconds', '3',
                    '--out', str(root / 'host')]
    with (root / 'process.jsonl').open('x') as events, \
         (root / 'analyser.log').open('xb') as log, (root / 'analyser.stdout').open('xb') as out, \
         (root / 'host.stderr').open('xb') as err, (root / 'host.stdout').open('xb') as host_out:
        def event(name, **values):
            events.write(json.dumps({'event': name, 'host_monotonic': time.monotonic(), **values}) + '\n')
            events.flush()
        start = time.monotonic()
        capture = subprocess.Popen(capture_command, stdout=out, stderr=log)
        event('capture_started', pid=capture.pid)
        helper = None
        try:
            while True:
                elapsed = time.monotonic() - start
                snapshot = (root / 'analyser.log').read_text(errors='strict')
                decision = assess(snapshot, elapsed, capture.poll() is not None)
                if decision.state == 'refuse':
                    raise ValueError('analyser not ready: ' + decision.reason)
                if decision.state == 'ready':
                    event('launch_delay_started', requested_delay_ms=launch_delay_ms)
                    def inspect(elapsed):
                        current = (root / 'analyser.log').read_text(errors='strict')
                        return assess(current, elapsed, capture.poll() is not None).state
                    wait_launch_delay(launch_delay_ms / 1000, start=start, inspect=inspect)
                    require_free_ports()
                    if (inspect(time.monotonic() - start) != 'ready'
                            or time.monotonic() - start > 5 or capture.poll() is not None):
                        raise ValueError('analyser not ready immediately before opening')
                    helper = subprocess.Popen(host_command, stdout=host_out, stderr=err)
                    event('observer_started', pid=helper.pid, requested_delay_ms=launch_delay_ms)
                    break
                time.sleep(0.05)
            deadline = time.monotonic() + 20
            capture_exited = False
            while True:
                if capture.poll() is not None and not capture_exited:
                    capture_exited = True
                    event('capture_exited_during_observer', returncode=capture.returncode)
                if time.monotonic() >= deadline:
                    event('observer_deadline_uncertain_not_killed', pid=helper.pid)
                    raise ValueError(f'host ownership uncertain; child {helper.pid} NOT terminated')
                try:
                    status = helper.wait(timeout=0.1)
                    event('observer_finished', returncode=status)
                    break
                except subprocess.TimeoutExpired:
                    continue
            if status != 0:
                raise ValueError(f'receive observer failed (exit {status})')
            if capture_exited or capture.poll() is not None:
                raise ValueError('capture ended before observer completed')
            try:
                capture_status = capture.wait(timeout=20)
                event('capture_finished', returncode=capture_status)
            except subprocess.TimeoutExpired as exc:
                raise ValueError('analyser completion deadline expired') from exc
            if capture_status != 0:
                raise ValueError(f'analyser failed (exit {capture_status})')
        finally:
            # Preserve the whole fault waveform when possible. Only an analyser
            # past its deadline may be terminated; never kill a serial owner.
            if capture.poll() is None:
                try:
                    status = capture.wait(timeout=20)
                    event('capture_preserved_after_failure', returncode=status)
                except subprocess.TimeoutExpired:
                    event('capture_deadline_terminate')
                    capture.terminate()
                    try:
                        capture.wait(timeout=2)
                    except subprocess.TimeoutExpired:
                        capture.kill()
                        capture.wait(timeout=2)
    if assess_source((root / 'analyser.log').read_text(errors='strict')).state != 'ready':
        raise ValueError('analyser transfer evidence incomplete')
    result = verify_waveform(waveform, 30000000, 2000000)
    verify_d4_policy(profile, d4_role, result)
    result['d4_role'] = d4_role
    if d4_role == 'ecu-txd':
        # The legacy field name describes GPIO33, not a generic D4 probe.
        result.pop('driver_marker_high_samples', None)
    if scan_uart:
        # Include the period after the serial owner closes, which serial.diag
        # cannot observe. Known signatures are a stop signal, not a complete
        # detector for all resets or panics.
        decoded = subprocess.run([str(sigrok), '--dont-scan', '-i', str(waveform), '-P',
            'uart:rx=D0:baudrate=115200:data_bits=8:parity=none:stop_bits=1',
            '-A', 'uart=rx-data:rx-warning', '--protocol-decoder-samplenum'],
            capture_output=True, timeout=45)
        (root / 'tx-uart-annotations.txt').write_bytes(decoded.stdout)
        (root / 'tx-uart-decoder.stderr').write_bytes(decoded.stderr)
        if decoded.returncode != 0 or decoded.stderr:
            raise ValueError('TX UART decoder failed or emitted warnings')
        result['tx_uart'] = verify_uart_annotations(decoded.stdout.decode('ascii'), 30000000)
    observation = json.loads((root / 'host/observation.json').read_text())
    verify_observation(observation, (root / 'host/serial.diag').read_text())
    result['frames'] = observation['frames']
    return result


def main():
    parser = argparse.ArgumentParser(description='Explicit receive-only R5 campaign; fresh bench permission remains mandatory.')
    parser.add_argument('--approved-r5-rx-campaign', action='store_true', required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--sigrok', type=Path, required=True)
    parser.add_argument('--sigrok-sha256', required=True)
    parser.add_argument('--observer', type=Path, required=True)
    parser.add_argument('--observer-sha256', required=True)
    parser.add_argument('--firmware-manifest', type=Path, required=True,
                        help='source-bound R5 bundle manifest; deployed identity remains operator evidence')
    parser.add_argument('--analyser-connection', required=True, help='explicit observed fx2lafw bus.address')
    parser.add_argument('--profile', choices=('r5', 'r6', 'r6-panic', 'r6-panic-failure-only', 'r6-panic-no-driver-marker'), default='r5', help='explicit firmware diagnostic schema/profile')
    parser.add_argument('--d4-role', choices=('gateway-gpio33', 'ecu-txd'), default='gateway-gpio33', help='explicit analyser D4 probe role; no wiring or hardware permission implied')
    parser.add_argument('--seconds', type=int, default=3600)
    parser.add_argument('--max-attempts', type=int, default=200)
    parser.add_argument('--timing-variation-pilot', action='store_true',
                        help='up to 20 attempts with deterministic 0–100ms launch-delay variation')
    args = parser.parse_args()
    validate_d4_role(args.profile, args.d4_role)
    if args.timing_variation_pilot and (args.max_attempts > 20 or args.d4_role != 'ecu-txd'):
        raise ValueError('timing pilot requires ECU TXD and at most 20 attempts')
    if not re.fullmatch(r'\d+\.\d+', args.analyser_connection):
        raise ValueError('explicit analyser bus.address required')
    repo = Path(__file__).resolve().parents[2]
    root = args.output.resolve()
    if not root.is_relative_to(repo / 'hil/artifacts') or root == repo / 'hil/artifacts':
        raise ValueError('output must be a new directory under hil/artifacts')
    for path, digest in ((args.sigrok, args.sigrok_sha256), (args.observer, args.observer_sha256)):
        check_identity(path, digest)
    manifest_bytes = args.firmware_manifest.read_bytes()
    manifest = json.loads(manifest_bytes)
    validate_manifest_profile(manifest, args.profile)
    apps = [entry for entry in manifest.get('images', []) if entry.get('file') == 'gateway.bin']
    if len(apps) != 1:
        raise ValueError('missing/ambiguous firmware image')
    check_identity(args.firmware_manifest.parent / 'gateway.bin', apps[0]['sha256'])
    if shutil.disk_usage(root.parent).free < 8_000_000_000:
        raise ValueError('at least 8 GB free required before capture')
    if not 60 < args.seconds <= 3600 or not 0 < args.max_attempts <= 200:
        raise ValueError('campaign bounds invalid')
    head = subprocess.run(['git', 'rev-parse', 'HEAD'], cwd=repo, capture_output=True,
                          text=True, check=True, timeout=3).stdout.strip()
    dirty = subprocess.run(['git', 'status', '--porcelain'], cwd=repo, capture_output=True,
                           text=True, check=True, timeout=3).stdout.splitlines()
    script_hashes = {p.name: hashlib.sha256(p.read_bytes()).hexdigest()
                     for p in (Path(__file__), Path(__file__).with_name('analyser_readiness.py'))}
    root.mkdir()
    with (root / 'scope.json').open('x') as f:
        json.dump({'gateway': '0001', 'ecu': '6', 'profile': f'rust-{args.profile}', 'servo_power': 'off',
                   'analyser': args.analyser_connection, 'rate_hz': 2000000, 'samples': 30000000,
                   'mapping': capture_mapping(args.d4_role),
                   'd4_role': args.d4_role,
                   'timing_variation_pilot': args.timing_variation_pilot,
                   'requested_launch_delays_ms': ([pilot_delay_ms(i) for i in range(1, args.max_attempts + 1)]
                                                  if args.timing_variation_pilot else None),
                   'mapping_basis': 'operator-declared; channel activity does not prove wiring identity',
                   'sigrok_sha256': args.sigrok_sha256, 'observer_sha256': args.observer_sha256,
                   'firmware_manifest_sha256': hashlib.sha256(manifest_bytes).hexdigest(),
                   'firmware_source_revision': manifest.get('source_revision'),
                   'firmware_application_sha256': apps[0]['sha256'],
                   'firmware_identity_basis': 'operator deployment evidence; not current readback',
                   'host_source_head': head, 'host_dirty_paths': dirty, 'script_sha256': script_hashes,
                   'continuous_coverage': False, 'physical_permission_inferred': False}, f, indent=2)
    result = run_campaign(root, lambda p, n: physical_attempt(p, n, sigrok=args.sigrok,
                          observer=args.observer, connection=args.analyser_connection,
                          sigrok_hash=args.sigrok_sha256, observer_hash=args.observer_sha256,
                          profile=args.profile, d4_role=args.d4_role,
                          launch_delay_ms=pilot_delay_ms(n) if args.timing_variation_pilot else 0),
                          seconds=args.seconds, max_attempts=args.max_attempts, admission_margin=60)
    print(json.dumps(result))
    if result['status'] == 'stopped_on_failure':
        raise SystemExit(1)


if __name__ == '__main__':
    main()
