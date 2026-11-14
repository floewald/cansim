"""Fake-only injectable session coordinator; no serial or physical runner.

Peers must themselves obey deadlines. This prototype cannot establish physical
identity, cancellation, quiescence, controller completion or bus observation.
"""
import json
import os


class SessionFailure(Exception):
    def __init__(self, outcome, original, cleanup_errors, audit_error):
        super().__init__('simulated session failed; inspect outcome and causes')
        self.outcome = outcome
        self.original = original
        self.cleanup_errors = cleanup_errors
        self.audit_error = audit_error


def describe(error):
    return f'{type(error).__name__}: {error}'


def append_terminal(path, outcome):
    with open(path, 'a', encoding='utf-8') as audit:
        audit.write(json.dumps(outcome) + '\n')
        audit.flush()
        os.fsync(audit.fileno())


def run(gateway, ecu, audit_path, sequence, value, duration, clock, audit_hook=lambda: None):
    if not 1 <= sequence <= 0xffffffff or not 0 <= value <= 0xffff or not 0 < duration <= 5:
        raise ValueError('invalid finite fixture scope')
    deadline = clock() + duration
    # Nothing touches a peer until this new file and its directory are durable.
    fd = os.open(audit_path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, 'w') as audit:
        json.dump({'kind': 'preauthorization', 'sequence': sequence, 'value': value,
                   'request_id': 0x510, 'reply_id': 0x511, 'duration_seconds': duration}, audit)
        audit.write('\n')
        audit.flush()
        os.fsync(audit.fileno())
    directory = os.open(os.path.dirname(os.path.abspath(audit_path)), os.O_RDONLY)
    try:
        os.fsync(directory)
    finally:
        os.close(directory)

    outcome = {'kind': 'simulated_terminal', 'status': 'failed',
               'send_attempted': False, 'send_outcome': 'not_attempted',
               'gateway': None, 'ecu': None, 'independent_bus_observation': 'not_available',
               'cleanup': {'gateway': 'not_attempted', 'ecu': 'not_attempted'}, 'error': None}
    attempted = {'gateway': False, 'ecu': False}
    original = None
    cleanup_errors = {}
    try:
        audit_hook()
        if clock() >= deadline:
            raise TimeoutError('expired before arm')
        attempted['ecu'] = True
        ecu.arm(sequence, value, deadline)
        if clock() >= deadline:
            raise TimeoutError('expired before gateway arm')
        attempted['gateway'] = True
        gateway.arm(sequence, value, deadline)
        if clock() >= deadline:
            raise TimeoutError('expired before send')
        # A raised call may already have admitted work; no retry or cancellation claim.
        outcome['send_attempted'] = True
        outcome['send_outcome'] = 'uncertain'
        gateway.send(deadline)
        outcome['gateway'] = gateway.result(deadline)
        outcome['ecu'] = ecu.result(deadline)
    except BaseException as exc:
        original = exc
        outcome['error'] = describe(exc)
    for name, peer in (('gateway', gateway), ('ecu', ecu)):
        if attempted[name]:
            try:
                peer.revoke()
                outcome['cleanup'][name] = 'ok'
            except BaseException as exc:
                cleanup_errors[name] = exc
                outcome['cleanup'][name] = 'error: ' + describe(exc)
    if original is None and not cleanup_errors:
        outcome['status'] = 'operations_finished'
    audit_error = None
    try:
        append_terminal(audit_path, outcome)
    except BaseException as exc:
        audit_error = exc
        outcome['status'] = 'failed'
    if original is not None or cleanup_errors or audit_error is not None:
        cause = original or next(iter(cleanup_errors.values()), None) or audit_error
        raise SessionFailure(outcome, original, cleanup_errors, audit_error) from cause
    return outcome
