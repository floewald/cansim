"""Build-time definitions for the WT1 virtual motor tracer, not a live SDK.

Running this module defines no traffic. Explicit write() produces inert JSON;
the native workspace reader is the authoritative validator before execution.
"""

from dataclasses import dataclass
import json
from pathlib import Path
import re
import unicodedata


def _text(value: str, field: str) -> None:
    if not isinstance(value, str) or not value.strip() or len(value.encode("utf-8")) > 120 or any(
        unicodedata.category(character) == "Cc" for character in value
    ):
        raise ValueError(f"{field}: use nonblank plain text, at most 120 UTF-8 bytes, no controls")


@dataclass(frozen=True)
class TargetAction:
    """One fixed target in fixture ticks (0..1000), not degrees or hardware IO."""

    id: str
    target_ticks: int


@dataclass(frozen=True)
class _Source:
    id: str
    kind: str


@dataclass(frozen=True)
class _MotorSources:
    requested_target_ticks: _Source = _Source("motor.requested_target_ticks", "value")
    reported_target_ticks: _Source = _Source("motor.reported_target_ticks", "value")
    reported_actual_ticks: _Source = _Source("motor.reported_actual_ticks", "value")
    status_available: _Source = _Source("motor.status_available", "indicator")


motor = _MotorSources()


@dataclass(frozen=True)
class Signal:
    """WT4a target-signal declaration. Other codecs/layouts are not supported."""

    name: str
    start_bit: int = 0
    bit_length: int = 16
    byte_order: str = "little_endian"
    minimum: int = 0
    maximum: int = 1000


@dataclass(frozen=True)
class CyclicMessage:
    """One virtual motor command; Rust owns encoding and periodic execution."""

    name: str
    signal: Signal
    period_ms: int
    can_id: int = 0x100
    extended: bool = False
    frame_form: str = "classic_data"
    dlc: int = 3

    def _document(self) -> dict:
        from dataclasses import asdict
        _text(self.name, "cyclic_command.name")
        if not isinstance(self.signal, Signal):
            raise ValueError("cyclic_command.signal: use a Signal definition")
        _text(self.signal.name, "cyclic_command.signal.name")
        if type(self.period_ms) is not int or not (10 <= self.period_ms <= 1000 and self.period_ms % 10 == 0):
            raise ValueError("cyclic_command.period_ms: use 10..1000 in 10 ms increments")
        if (type(self.can_id) is not int or self.can_id != 0x100 or
                type(self.extended) is not bool or self.extended or
                self.frame_form != "classic_data" or type(self.dlc) is not int or self.dlc != 3):
            raise ValueError("cyclic_command: this tracer supports standard Classic CAN data 0x100, DLC3 only")
        for field, expected in [("start_bit", 0), ("bit_length", 16), ("minimum", 0), ("maximum", 1000)]:
            value = getattr(self.signal, field)
            if type(value) is not int or value != expected:
                raise ValueError(f"cyclic_command.signal.{field}: this tracer requires {expected}")
        if self.signal.byte_order != "little_endian":
            raise ValueError("cyclic_command.signal.byte_order: this tracer requires little_endian")
        return asdict(self)


class Panel:
    """Ordered plain-text widgets; bindings are references, never callbacks."""

    def __init__(self, title: str):
        _text(title, "panel.title")
        self.title = title
        self._widgets = []

    def button(self, label: str, *, action: TargetAction) -> None:
        _text(label, "button.label")
        if not isinstance(action, TargetAction):
            raise ValueError("button.action: use a configured action object, not a string")
        self._widgets.append(("button", label, action))

    def _source(self, kind: str, label: str, source: _Source) -> None:
        _text(label, f"{kind}.label")
        if not any(source is entry for entry in vars(motor).values()) or source.kind != kind:
            raise ValueError(f"{kind}.source: use a supported {kind} reference from motor")
        self._widgets.append((kind, label, source))

    def value(self, label: str, *, source: _Source) -> None:
        self._source("value", label, source)

    def indicator(self, label: str, *, source: _Source) -> None:
        self._source("indicator", label, source)

    def target_input(self, label: str, *, id: str, minimum: int = 400,
                     maximum: int = 600, step: int = 1, initial: int = 500) -> None:
        """Stage a target in ticks; only explicit Send requests native control."""
        _text(label, "target_input.label")
        if not isinstance(id, str) or not re.fullmatch(r"[A-Za-z][A-Za-z0-9_-]{0,63}", id, flags=re.ASCII):
            raise ValueError("target_input.id: use a unique ASCII identifier")
        if any(type(v) is not int for v in (minimum, maximum, step, initial)) or not (
                0 <= minimum < maximum <= 1000 and step > 0 and
                (maximum - minimum) % step == 0 and minimum <= initial <= maximum and
                (initial - minimum) % step == 0):
            raise ValueError("target_input: invalid range, step or initial value")
        if any(kind == "target_input" and ref["input_id"] == id for kind, _, ref in self._widgets):
            raise ValueError("target_input.id: duplicate input")
        self._widgets.append(("target_input", label, dict(input_id=id, minimum=minimum,
                              maximum=maximum, step=step, initial=initial)))

    def gauge(self, label: str, *, source: _Source, minimum: int = 0, maximum: int = 1000) -> None:
        """Read-only numeric source in ticks; no sample is distinct from zero."""
        _text(label, "gauge.label")
        if not any(source is entry for entry in vars(motor).values()) or source.kind != "value":
            raise ValueError("gauge.source: use a numeric motor source")
        if type(minimum) is not int or type(maximum) is not int or not 0 <= minimum < maximum <= 1000:
            raise ValueError("gauge: use increasing limits within 0..1000 ticks")
        self._widgets.append(("gauge", label, dict(source=source.id, minimum=minimum, maximum=maximum)))

    def _document(self, actions: tuple[TargetAction, TargetAction]) -> dict:
        _text(self.title, "panel.title")
        if not 1 <= len(self._widgets) <= 16:
            raise ValueError("panel.widgets: use 1..16 widgets")
        widgets = []
        for kind, label, reference in self._widgets:
            _text(label, "panel.widget.label")
            if kind in ("target_input", "gauge"):
                widgets.append({"kind": kind, "label": label, **reference})
                continue
            if kind == "button" and not any(reference is action for action in actions):
                raise ValueError("button.action: use the exact configured action object")
            widgets.append({"kind": kind, "label": label,
                            "action_id" if kind == "button" else "source": reference.id})
        return {"title": self.title, "widgets": widgets}


@dataclass(frozen=True)
class MotorWorkspace:
    """The small built-in native model; no Python callbacks run during simulation."""

    name: str
    status_period_ms: int
    actions: tuple[TargetAction, TargetAction]
    cyclic_command: CyclicMessage | None = None

    def write(self, output: Path, *, panel: Panel | None = None) -> None:
        """Create a new definition, never overwrite user material or execute it."""
        _text(self.name, "name")
        if type(self.status_period_ms) is not int or not (
            10 <= self.status_period_ms <= 1000 and self.status_period_ms % 10 == 0
        ):
            raise ValueError("status_period_ms: use 10..1000 in 10 ms increments")
        if len(self.actions) != 2:
            raise ValueError("actions: exactly two named targets are supported")
        for action in self.actions:
            if not isinstance(action, TargetAction) or not isinstance(action.id, str) or not re.fullmatch(
                r"[A-Za-z][A-Za-z0-9_-]{0,63}", action.id, flags=re.ASCII
            ):
                raise ValueError("actions.id: use 1..64 ASCII letters/digits/'_'/'-', starting with a letter")
            if type(action.target_ticks) is not int or not 0 <= action.target_ticks <= 1000:
                raise ValueError(f"{action.id}.target_ticks: use 0..1000 fixture ticks")
        if self.actions[0].id == self.actions[1].id:
            raise ValueError("actions.id: duplicate action ID")
        cyclic = None
        if self.cyclic_command is not None:
            if not isinstance(self.cyclic_command, CyclicMessage) or panel is None:
                raise ValueError("cyclic_command: use a CyclicMessage and provide a panel")
            cyclic = self.cyclic_command._document()
        document = {
            "version": 3 if cyclic is not None else (1 if panel is None else 2),
            "profile": "motor-target-v1",
            "mode": "virtual",
            "name": self.name,
            "status_period_ms": self.status_period_ms,
            "actions": [
                {"id": action.id, "target_ticks": action.target_ticks}
                for action in self.actions
            ],
        }
        if panel is not None:
            if not isinstance(panel, Panel):
                raise ValueError("panel: use a Panel definition")
            document["panel"] = panel._document(self.actions)
        if cyclic is not None:
            document["cyclic_command"] = cyclic
        encoded = json.dumps(document, ensure_ascii=False, indent=2) + "\n"
        if len(encoded.encode("utf-8")) > 16_384:
            raise ValueError("workspace document exceeds 16384 bytes")
        with output.open("x", encoding="utf-8", newline="\n") as destination:
            destination.write(encoded)
