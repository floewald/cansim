"""Inward CAN values and ports for the bounded one-command tracer."""

import hashlib
import json
from dataclasses import dataclass
from typing import Protocol

FD_LENGTHS = frozenset((*range(9), 12, 16, 20, 24, 32, 48, 64))


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False)


def fields(value, expected, context):
    if not isinstance(value, dict) or set(value) != set(expected):
        raise ValueError(f"{context}: expected exactly {', '.join(expected)}")


def integer(value, minimum, maximum, context):
    if type(value) is not int or not minimum <= value <= maximum:
        raise ValueError(f"{context}: expected integer {minimum}..{maximum}")
    return value


@dataclass(frozen=True)
class Frame:
    identifier: int
    extended: bool
    fd: bool
    brs: bool
    data: bytes

    def __post_init__(self):
        if any(type(v) is not bool for v in (self.extended, self.fd, self.brs)):
            raise ValueError("CAN flags must be boolean")
        integer(self.identifier, 0, 0x1FFFFFFF if self.extended else 0x7FF, "CAN ID")
        if not isinstance(self.data, bytes) or len(self.data) not in (
            FD_LENGTHS if self.fd else range(9)
        ):
            raise ValueError("invalid CAN data length")
        if self.brs and not self.fd:
            raise ValueError("Classic CAN cannot use BRS")

    def report(self):
        return {
            "id": self.identifier,
            "extended": self.extended,
            "fd": self.fd,
            "brs": self.brs,
            "data_hex": self.data.hex(),
            "length": len(self.data),
        }


@dataclass(frozen=True)
class Target:
    serial: int | None
    channel: int
    bitrate: int
    fd: bool
    data_bitrate: int | None

    def __post_init__(self):
        if self.serial is not None:
            integer(self.serial, 1, 0xFFFFFFFF, "Vector serial")
        integer(self.channel, 0, 3, "VN1640A channel (zero-based)")
        integer(self.bitrate, 10000, 1000000, "nominal bitrate")
        if type(self.fd) is not bool:
            raise ValueError("fd must be boolean")
        if self.fd:
            integer(self.data_bitrate, self.bitrate, 8000000, "FD data bitrate")
        elif self.data_bitrate is not None:
            raise ValueError("Classic CAN has no data bitrate")

    def require_physical(self):
        if self.serial is None:
            raise ValueError(
                "select the VN1640A serial explicitly before physical access"
            )


@dataclass(frozen=True)
class Prepared:
    frame: Frame
    target: Target
    # An immutable canonical copy prevents a later form/dict edit changing what
    # was reviewed while retaining the earlier review token.
    context_json: str

    @property
    def token(self):
        return hashlib.sha256(self.context_json.encode()).hexdigest()

    def report(self):
        return {**json.loads(self.context_json), "review_token": self.token}


@dataclass(frozen=True)
class Observation:
    frame: Frame | None
    raw_json: str


class CanPort(Protocol):
    def send(self, frame: Frame) -> None: ...
    def receive(self, timeout: float) -> Observation | None: ...
    def close(self) -> None: ...
    def check_health(self) -> None: ...


class Audit(Protocol):
    def append(self, event: dict) -> None: ...


class SourceFault(OSError):
    """Source concern with original event metadata when the adapter retained it."""

    def __init__(self, message, raw=None):
        super().__init__(message)
        self.raw = raw
