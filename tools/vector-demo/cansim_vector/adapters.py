"""ARXML and file adapters. Vector is imported only on an explicit hardware call."""

import hashlib
import json
import math
import os
import time
import xml.etree.ElementTree as ET
from collections import Counter, defaultdict
from datetime import UTC, datetime
from pathlib import Path

import cantools

from .diagnostics import DiagnosticError, private_library_logs
from .model import Frame, canonical

MAX_ARXML_BYTES = 32 * 1024 * 1024
MAX_CONFIG_BYTES = 65536


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON field: {key}")
        result[key] = value
    return result


def read_json(path):
    with Path(path).open("rb") as stream:
        raw = stream.read(MAX_CONFIG_BYTES + 1)
    if len(raw) > MAX_CONFIG_BYTES:
        raise ValueError("action file exceeds 64 KiB")

    def bad_constant(value):
        raise ValueError(f"invalid JSON number: {value}")

    return json.loads(raw, object_pairs_hook=unique_object, parse_constant=bad_constant)


def _tag(element):
    return element.tag.rsplit("}", 1)[-1]


class Matrix:
    def __init__(self, data, digest, index, parser_warning_count=0):
        self.data, self.digest, self.index = data, digest, index
        self.parser_warning_count = parser_warning_count
        self.named_nodes = defaultdict(list)
        for node in index.values():
            if _tag(node) in ("CAN-FRAME", "CAN-CLUSTER"):
                name = next((c.text for c in node if _tag(c) == "SHORT-NAME"), None)
                self.named_nodes[(_tag(node), name)].append(node)
        self.identities = Counter(
            (m.bus_name, m.frame_id, m.is_extended_frame, m.is_fd)
            for m in data.messages
        )

    def select(self, name, bus):
        matches = [
            m for m in self.data.messages if m.name == name and m.bus_name == bus
        ]
        if len(matches) != 1:
            raise ValueError("message + bus must identify exactly one ARXML message")
        return matches[0]

    def blockers(self, message):
        reasons = []
        a = message.autosar
        if message.is_container or message.is_multiplexed():
            reasons.append("container/multiplexed transmission is not implemented")
        if not a or len(a.pdu_paths) != 1:
            reasons.append("transmission requires exactly one resolved AUTOSAR PDU")
        if a and (a.e2e or a.secoc or a.is_nm):
            reasons.append("E2E/SecOC/network-management behavior is not implemented")
        if not message.signals:
            reasons.append("message has no editable signals")
        if a:
            for path in a.pdu_paths:
                node = self.index.get(path)
                if node is None or _tag(node) != "I-SIGNAL-I-PDU":
                    reasons.append(
                        "only ordinary I-SIGNAL-I-PDU transmission is supported"
                    )
                    continue
                for child in node.iter():
                    tag = _tag(child)
                    if any(
                        part in tag
                        for part in (
                            "UPDATE-INDICATION",
                            "TRANSFORMATION",
                            "DYNAMIC-LENGTH",
                            "SEC-OC",
                            "E2E",
                        )
                    ):
                        reasons.append(f"unsupported transmit semantics: {tag}")
        # The importer does not apply nonzero PDU-to-frame offsets. Also keep
        # physical-channel identity from being flattened into a cluster name.
        frames = self.named_nodes[("CAN-FRAME", message.name)]
        matching = [
            n
            for n in frames
            if a
            and {c.text for c in n.iter() if _tag(c) == "PDU-REF"} == set(a.pdu_paths)
        ]
        if len(matching) != 1:
            reasons.append("ambiguous or unresolved CAN frame mapping")
        else:
            mappings = [
                c for c in matching[0].iter() if _tag(c) == "PDU-TO-FRAME-MAPPING"
            ]
            if len(mappings) != 1:
                reasons.append("exactly one PDU frame mapping is required")
            for mapping in mappings:
                offset = next(
                    (c.text for c in mapping if _tag(c) == "START-POSITION"), None
                )
                order = next(
                    (c.text for c in mapping if _tag(c) == "PACKING-BYTE-ORDER"), None
                )
                if offset != "0" or order != "MOST-SIGNIFICANT-BYTE-LAST":
                    reasons.append("unsupported PDU frame offset or packing order")
        clusters = self.named_nodes[("CAN-CLUSTER", message.bus_name)]
        if (
            len(clusters) != 1
            or sum(
                _tag(n) == "CAN-PHYSICAL-CHANNEL" for c in clusters for n in c.iter()
            )
            != 1
        ):
            reasons.append(
                "select a uniquely named cluster with exactly one physical CAN channel"
            )
        identity = (
            message.bus_name,
            message.frame_id,
            message.is_extended_frame,
            message.is_fd,
        )
        if self.identities[identity] != 1:
            reasons.append("ambiguous CAN identity within selected bus")
        # Follow source definitions as well as trusting decoded library metadata:
        # unsupported conversion categories can otherwise silently become identity
        # conversion, or the last segment of a piecewise conversion.
        pending = list(a.pdu_paths) if a else []
        seen = set()
        while pending:
            path = pending.pop()
            if path in seen:
                continue
            seen.add(path)
            node = self.index.get(path)
            if node is None:
                reasons.append("unresolved referenced AUTOSAR definition")
                continue
            for child in node.iter():
                tag = _tag(child)
                if tag.endswith("-REF") and child.text:
                    pending.append(child.text.strip())
                if (
                    tag == "VARIATION-POINT"
                    or "TRANSFORMATION" in tag
                    or "UPDATE-INDICATION" in tag
                ):
                    reasons.append(f"unsupported signal semantics: {tag}")
            for method in (c for c in node.iter() if _tag(c) == "COMPU-METHOD"):
                category = next((c.text for c in method if _tag(c) == "CATEGORY"), None)
                scales = [c for c in method.iter() if _tag(c) == "COMPU-SCALE"]
                if category not in ("IDENTICAL", "LINEAR", "TEXTTABLE"):
                    reasons.append(
                        "unsupported conversion category (including piecewise/mixed scales)"
                    )
                elif category == "LINEAR" and len(scales) != 1:
                    reasons.append("piecewise linear conversion is unsupported")
                if any(_tag(c) == "COMPU-PHYS-TO-INTERNAL" for c in method.iter()):
                    reasons.append("explicit inverse conversion is unsupported")
        for signal in message.signals:
            if (
                signal.scale <= 0
                or not math.isfinite(signal.scale)
                or not math.isfinite(signal.offset)
            ):
                reasons.append("only finite positive signal scaling is supported")
        return sorted(set(reasons))

    def inventory(self):
        return {
            "schema": 1,
            "database_sha256": self.digest,
            "importer": "cantools 45.1.2",
            "scope": "imported message catalogue; not a complete AUTOSAR runtime",
            "parser_warning_count": self.parser_warning_count,
            "messages": [
                {
                    "name": m.name,
                    "bus": m.bus_name,
                    "id": m.frame_id,
                    "extended": m.is_extended_frame,
                    "fd": m.is_fd,
                    "length": m.length,
                    "cycle_ms": m.cycle_time,
                    "tx_blockers": self.blockers(m),
                    "signals": [
                        {
                            "name": s.name,
                            "unit": s.unit,
                            "minimum": s.minimum,
                            "maximum": s.maximum,
                            "start": s.start,
                            "bits": s.length,
                            "byte_order": s.byte_order,
                            "signed": s.is_signed,
                            "scale": s.scale,
                            "offset": s.offset,
                            "choices": {
                                str(k): str(v) for k, v in (s.choices or {}).items()
                            },
                        }
                        for s in m.signals
                    ],
                }
                for m in self.data.messages
            ],
        }

    def encode(self, name, bus, values, brs):
        m = self.select(name, bus)
        if reasons := self.blockers(m):
            raise ValueError("; ".join(reasons))
        if not isinstance(values, dict) or set(values) != {s.name for s in m.signals}:
            raise ValueError(
                "supply every signal exactly once; no implicit defaults or extra values"
            )
        for value in values.values():
            if type(value) not in (int, float, str) or (
                isinstance(value, float) and not math.isfinite(value)
            ):
                raise ValueError(
                    "signal values must be finite physical numbers or named choices"
                )
        payload = m.encode(values, scaling=True, padding=False, strict=True)
        frame = Frame(m.frame_id, m.is_extended_frame, m.is_fd, brs, bytes(payload))
        return frame, m.decode(payload, decode_choices=False), m.cycle_time

    def decode(self, frame, bus):
        # Do not use cantools' numeric-ID dictionary: different networks and
        # standard/extended or Classic/FD identities can share the same number.
        matches = [
            m
            for m in self.data.messages
            if m.bus_name == bus
            and (m.frame_id, m.is_extended_frame, m.is_fd, m.length)
            == (frame.identifier, frame.extended, frame.fd, len(frame.data))
        ]
        if len(matches) != 1:
            return {"status": "unmatched_or_ambiguous", "signals": None}
        m = matches[0]
        if reasons := self.blockers(m):
            return {"status": "unsupported", "signals": None, "reasons": reasons}
        return {
            "status": "decoded",
            "message": m.name,
            "signals": m.decode(
                frame.data, decode_choices=False, allow_truncated=False
            ),
        }


def load_matrix(path):
    try:
        with Path(path).open("rb") as stream:
            raw = stream.read(MAX_ARXML_BYTES + 1)
    except OSError:
        raise DiagnosticError(
            "arxml_read_failed",
            "read",
            "ARXML could not be read.",
            "Check the local file location and read permission.",
        ) from None
    if len(raw) > MAX_ARXML_BYTES:
        raise ValueError("ARXML exceeds the 32 MiB tracer bound")
    try:
        source = raw.decode("utf-8-sig")
    except UnicodeError:
        raise DiagnosticError(
            "arxml_encoding_unsupported",
            "xml",
            "ARXML must use UTF-8.",
            "Export a separate UTF-8 system extract; retain the original input.",
        ) from None
    if "<!DOCTYPE" in source.upper() or "<!ENTITY" in source.upper():
        raise ValueError("DTD/entity declarations are unsupported")
    try:
        root = ET.fromstring(source)
    except ET.ParseError:
        raise DiagnosticError(
            "arxml_invalid_xml",
            "xml",
            "ARXML is not well-formed XML.",
            "Validate the original locally with the producing tool before exporting again.",
        ) from None
    index = {}

    # Named AUTOSAR paths are used only for conservative unsupported-feature
    # checks; cantools remains the encoder/decoder and reference resolver.
    def visit(node, path, depth):
        if depth > 100:
            raise ValueError("ARXML nesting exceeds 100")
        name = next((c.text for c in node if _tag(c) == "SHORT-NAME"), None)
        if name:
            path += "/" + name
            if path in index:
                metadata = _tag(node) == _tag(index[path]) == "SDG-CAPTION"
                raise DiagnosticError(
                    "arxml_repeated_metadata_path"
                    if metadata
                    else "arxml_ambiguous_path",
                    "reference_index",
                    "Repeated SDG-CAPTION reference paths are unsupported. GID does not disambiguate them."
                    if metadata
                    else "Multiple definitions share an AUTOSAR reference path.",
                    "Validate names/references in the source tool and export a separate resolved system extract with unique reference paths. Preserve the original; do not delete or rename definitions without updating their references.",
                )
            index[path] = node
        for child in node:
            visit(child, path, depth + 1)

    visit(root, "", 0)
    with private_library_logs(
        "cantools.database.can.database",
        "cantools.database.can.formats.arxml.system_loader",
        "cantools.database.can.formats.arxml.ecu_extract_loader",
    ) as diagnostics:
        try:
            data = cantools.database.load_string(
                source, database_format="arxml", strict=True
            )
        except Exception:  # noqa: BLE001 -- vendor exceptions can contain private definitions
            raise DiagnosticError(
                "arxml_parser_unsupported",
                "parser",
                "The ARXML parser could not import this system extract.",
                "Validate/export a self-contained resolved CAN system extract locally. This does not establish that the original file is invalid; a synthetic example can be used for compatibility investigation.",
            ) from None
    if (
        not 1 <= len(data.messages) <= 16384
        or sum(len(m.signals) for m in data.messages) > 131072
    ):
        raise ValueError(
            "matrix exceeds 16384 messages / 131072 signals or has no CAN messages"
        )
    return Matrix(data, hashlib.sha256(raw).hexdigest(), index, diagnostics.count)


class JsonAudit:
    """Create-new append receipts with flush+fsync before dispatch is permitted.

    A missing final event means incomplete evidence. This private JSONL is not
    the native recording format or a power-loss/hostile-tampering guarantee.
    """

    def __init__(self, path):
        self.stream = Path(path).open("x", encoding="utf-8")  # noqa: SIM115 -- owned until __exit__
        self.failed, self.index = False, 0

    def append(self, event):
        if self.failed:
            raise OSError("audit is faulted; no retry or further control")
        try:
            self.stream.write(
                canonical(
                    {
                        **event,
                        "index": self.index,
                        "host_utc": datetime.now(UTC).isoformat(),
                        "host_monotonic_ns": time.monotonic_ns(),
                    }
                )
                + "\n"
            )
            self.stream.flush()
            os.fsync(self.stream.fileno())
            self.index += 1
        except Exception:
            self.failed = True
            raise

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.stream.close()
