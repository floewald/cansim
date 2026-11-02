"""Application policy. No filesystem, vendor library, UI or device discovery."""

import hmac
import json
import sys
import time
from dataclasses import asdict

from .model import Prepared, Target, canonical, fields


def prepare(config, matrix):
    fields(config, ("schema", "database", "network", "action"), "action file")
    if type(config["schema"]) is not int or config["schema"] != 1:
        raise ValueError("unsupported action schema")
    fields(config["database"], ("path", "sha256"), "database")
    fields(
        config["network"],
        ("serial", "channel", "bitrate", "fd", "data_bitrate"),
        "network",
    )
    fields(
        config["action"],
        ("name", "message", "bus", "signals", "reviewed_single_frame", "brs"),
        "action",
    )
    if config["database"]["sha256"] != matrix.digest:
        raise ValueError(
            "ARXML SHA256 changed: inspect and review the definition again"
        )
    action = config["action"]
    for name in ("name", "message"):
        if not isinstance(action[name], str) or not 1 <= len(action[name]) <= 256:
            raise ValueError(
                f"action {name} must be nonempty text (max 256 characters)"
            )
    if action["bus"] is not None and not isinstance(action["bus"], str):
        raise ValueError("bus must be the imported bus name or null")
    if type(action["reviewed_single_frame"]) is not bool:
        raise ValueError("reviewed_single_frame must be boolean")
    target = Target(**config["network"])
    frame, encoded_values, cycle_ms = matrix.encode(
        action["message"], action["bus"], action["signals"], action["brs"]
    )
    if target.fd != frame.fd:
        raise ValueError(
            "network mode must match the selected message's Classic/FD form"
        )
    context = {
        "schema": 1,
        "provider": "vector-xl/python-can-4.6.1",
        "database_sha256": matrix.digest,
        "network": asdict(target),
        "action": action,
        "frame": frame.report(),
        "encoded_values": encoded_values,
        "declared_cycle_ms": cycle_ms,
        "unused_bits": "zero",
        "outbound_behavior": "one explicit driver submission; no cyclic traffic",
    }
    return Prepared(frame, target, canonical(context))


def rehearse(prepared, matrix, exchange):
    received = exchange(prepared.frame)
    if received != prepared.frame:
        raise ValueError("virtual peer did not receive the exact encoded frame")
    decoded = matrix.decode(received, prepared.report()["action"]["bus"])
    return {
        "schema": 1,
        "mode": "virtual",
        "raw": received.report(),
        "decoded": decoded["signals"],
        "evidence": "in-process virtual delivery; no ECU model or hardware",
    }


def authorize(prepared, token, confirmed):
    prepared.target.require_physical()
    if not isinstance(token, str) or not hmac.compare_digest(token, prepared.token):
        raise ValueError("Arm requires the current preview's exact review_token")
    if confirmed is not True:
        raise ValueError(
            "confirm current isolated bench, wiring, ownership and independent actuator cutoff"
        )
    if prepared.report()["action"]["reviewed_single_frame"] is not True:
        raise ValueError(
            "review the selected action's ranges, unused bits and ECU behavior before physical control"
        )


def send_once(
    prepared,
    token,
    confirmed,
    opener,
    audit,
    *,
    actor="local operator",
    clock=time.monotonic,
    matrix=None,
):
    """One-use 15-second admission scope; no retries or stored/live grant.

    The adapter can queue hardware work. Returning/closing is neither controller
    completion nor cancellation/actuator-stop proof. Errors after dispatch retain
    uncertainty, even if subsequent audit or close also fails.
    """
    authorize(prepared, token, confirmed)
    deadline = clock() + 15.0
    audit.append({"kind": "armed_intent", "actor": actor, "review": prepared.report()})
    port = opener(prepared.target, False)
    try:
        port.check_health()
        audit.append({"kind": "dispatch_intent", "frame": prepared.frame.report()})
        port.check_health()
        # Blocking open, receive or disk I/O must not turn an old admission into
        # a delayed surprise send. Check again after the durable audit barrier.
        if clock() >= deadline:
            raise ValueError("single-use admission expired before dispatch; no send")
        try:
            port.send(prepared.frame)
        except BaseException as error:
            try:
                audit.append({"kind": "dispatch_unknown", "error": str(error)})
            except OSError:
                pass  # The durable intent remains; never retry an uncertain send.
            raise
        result = {
            "schema": 1,
            "kind": "driver_accepted",
            "frame": prepared.frame.report(),
            "controller_completion": "not_established",
            "ecu_response": "not_established",
        }
        audit.append(result)
        if matrix is not None:
            result["capture"] = collect(
                port, matrix, prepared.report()["action"]["bus"], 1.0, clock=clock
            )
        result["state"] = (
            "failed"
            if result.get("capture", {}).get("state") == "failed"
            else "completed"
        )
        return result
    finally:
        original_error = sys.exception()
        try:
            port.close()
            audit.append({"kind": "source_closed", "actuator_stop": "not_established"})
        except Exception as close_error:
            if original_error is None:
                raise
            original_error.add_note(f"close/audit also failed: {close_error}")


def monitor(target, matrix, bus, opener, seconds, *, clock=time.monotonic):
    if type(seconds) not in (float, int) or not 0 < seconds <= 60:
        raise ValueError("monitor duration must be >0 and <=60 seconds")
    target.require_physical()
    if bus not in {m.bus_name for m in matrix.data.messages}:
        raise ValueError("select a bus from the imported matrix")
    port = opener(target, True)
    try:
        return {
            "schema": 1,
            "mode": "monitor",
            "network": asdict(target),
            "bus": bus,
            **collect(port, matrix, bus, seconds, clock=clock),
        }
    finally:
        port.close()


def collect(port, matrix, bus, seconds, *, clock=time.monotonic):
    observations, latest = [], {}
    deadline = clock() + seconds
    failure = None
    try:
        while clock() < deadline and len(observations) < 4096:
            observation = port.receive(min(0.05, max(0, deadline - clock())))
            if observation is None:
                continue
            raw = json.loads(observation.raw_json)
            decoded = (
                matrix.decode(observation.frame, bus)
                if observation.frame
                else {"status": "raw_only", "signals": None}
            )
            reference = len(observations)
            observations.append(
                {"raw_reference": reference, "raw": raw, "decoded": decoded}
            )
            if observation.frame:
                f = observation.frame
                key = (f.identifier, f.extended, f.fd, raw.get("is_rx"))
                latest[key] = {
                    "raw_reference": reference,
                    "raw": raw,
                    "decoded": decoded,
                }
    except Exception as error:  # noqa: BLE001 -- preserve failure at the outer I/O boundary
        # Keep the accepted prefix on source or decode failure. It remains
        # historical evidence, never a healthy tail or an implicit retry.
        failure = {"message": str(error), "raw": getattr(error, "raw", None)}
    return {
        "state": "failed" if failure else "completed",
        "failure": failure,
        "observations": observations,
        "latest": list(latest.values()),
        "stop_reason": "source_failure"
        if failure
        else ("retention_limit" if len(observations) == 4096 else "duration"),
        "source_completeness": "not_established",
    }
