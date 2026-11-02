import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

from can import Message
from can.interfaces.vector import xlclass, xldefine
from cansim_vector import application, cli
from cansim_vector.adapters import load_matrix, read_json
from cansim_vector.model import Frame, Observation, canonical
from cansim_vector.vector import VectorPort, guarded_bus_class
from cansim_vector.virtual import exchange
from test_workflow import ARXML, FD_ARXML, config


class DefinitionTests(unittest.TestCase):
    def test_fd_scaling_and_high_offset_roundtrip(self):
        matrix = load_matrix(FD_ARXML)
        frame, decoded, _ = matrix.encode(
            "ProbeFrame", "VirtualFdProbe", {"ProbeValue": 12.3}, True
        )
        self.assertEqual(frame.data[10:12], b"\x7b\x00")
        self.assertEqual(len(frame.data), 16)
        self.assertTrue(frame.fd)
        self.assertTrue(frame.brs)
        self.assertEqual(exchange(frame), frame)
        self.assertEqual(decoded["ProbeValue"], 12.3)

    def test_wrong_identity_and_payload_never_decode(self):
        matrix = load_matrix(ARXML)
        for frame in (
            Frame(256, True, False, False, b"\xf4\x01\x01"),
            Frame(256, False, True, False, b"\xf4\x01\x01"),
            Frame(256, False, False, False, b"\xf4\x01"),
        ):
            self.assertIsNone(matrix.decode(frame, "VirtualServo")["signals"])
        frame = Frame(256, False, False, False, b"\xf4\x01\x01")
        self.assertIsNone(matrix.decode(frame, "other network")["signals"])

    def test_unknown_extra_boolean_and_out_of_range_values_refuse(self):
        for values in (
            {"CommandTarget": 1},
            {"CommandTarget": 1, "CommandFlags": 1, "typo": 2},
            {"CommandTarget": True, "CommandFlags": 1},
            {"CommandTarget": 65536, "CommandFlags": 1},
            {"CommandTarget": float("nan"), "CommandFlags": 1},
        ):
            with self.assertRaises((ValueError, OverflowError)):
                load_matrix(ARXML).encode("ServoCommand", "VirtualServo", values, False)

    def test_e2e_is_inspectable_but_not_sendable(self):
        matrix = load_matrix(ARXML)
        matrix.select("ServoCommand", "VirtualServo").autosar.e2e = object()
        self.assertTrue(matrix.inventory()["messages"][0]["tx_blockers"])
        with self.assertRaisesRegex(ValueError, "E2E"):
            application.prepare(config(), matrix)

    def test_update_bit_is_not_silently_zeroed(self):
        source = ARXML.read_text().replace(
            "<SHORT-NAME>CommandFlagsMapping</SHORT-NAME>",
            "<SHORT-NAME>CommandFlagsMapping</SHORT-NAME><UPDATE-INDICATION-BIT-POSITION>23</UPDATE-INDICATION-BIT-POSITION>",
        )
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "update.arxml"
            path.write_text(source)
            matrix = load_matrix(path)
        self.assertIn(
            "UPDATE-INDICATION",
            " ".join(matrix.blockers(matrix.select("ServoCommand", "VirtualServo"))),
        )

    def test_nonzero_pdu_offset_is_raw_only_and_not_transmittable(self):
        matrix = load_matrix(ARXML)
        with self.assertRaisesRegex(ValueError, "PDU.*offset"):
            matrix.encode("OffsetProbe", "VirtualServo", {"CrossByteValue": 1}, False)
        decoded = matrix.decode(
            Frame(259, False, False, False, b"\x00\x20\x00"), "VirtualServo"
        )
        self.assertEqual(decoded["status"], "unsupported")

    def test_piecewise_linear_conversion_is_refused(self):
        source = (FD_ARXML).read_text()
        extra = "<COMPU-SCALE><COMPU-RATIONAL-COEFFS><COMPU-NUMERATOR><V>100</V><V>2</V></COMPU-NUMERATOR><COMPU-DENOMINATOR><V>1</V></COMPU-DENOMINATOR></COMPU-RATIONAL-COEFFS></COMPU-SCALE>"
        source = source.replace("</COMPU-SCALES>", extra + "</COMPU-SCALES>").replace(
            "<CATEGORY>LINEAR</CATEGORY>",
            "<CATEGORY>SCALE_LINEAR_AND_TEXTTABLE</CATEGORY>",
        )
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "piecewise.arxml"
            path.write_text(source)
            matrix = load_matrix(path)
        with self.assertRaisesRegex(ValueError, "piecewise"):
            matrix.encode("ProbeFrame", "VirtualFdProbe", {"ProbeValue": 102}, False)

    def test_inline_piecewise_conversion_is_also_refused(self):
        import xml.etree.ElementTree as ET

        root = ET.fromstring(FD_ARXML.read_text())
        ns = {"a": "http://autosar.org/schema/r4.0"}
        method = root.find(".//a:COMPU-METHOD", ns)
        method.find("a:CATEGORY", ns).text = "SCALE_LINEAR_AND_TEXTTABLE"
        scales = method.find(".//a:COMPU-SCALES", ns)
        import copy

        extra = copy.deepcopy(scales[0])
        nums = extra.find(".//a:COMPU-NUMERATOR", ns)
        nums[0].text, nums[1].text = "100", "2"
        scales.append(extra)
        parent = root.find(
            ".//a:SYSTEM-SIGNAL/a:PHYSICAL-PROPS/a:SW-DATA-DEF-PROPS-VARIANTS/a:SW-DATA-DEF-PROPS-CONDITIONAL",
            ns,
        )
        parent.remove(parent.find("a:COMPU-METHOD-REF", ns))
        parent.append(copy.deepcopy(method))
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "inline.arxml"
            path.write_bytes(ET.tostring(root))
            matrix = load_matrix(path)
        with self.assertRaisesRegex(ValueError, "piecewise"):
            matrix.encode("ProbeFrame", "VirtualFdProbe", {"ProbeValue": 10.2}, False)

    def test_duplicate_config_keys_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "config.json"
            for data in ('{"schema": 1, "schema": 1}', '{"value": NaN}'):
                path.write_text(data)
                with self.assertRaises(ValueError):
                    read_json(path)

    def test_schema_unknown_fields_and_mode_mismatch_refuse(self):
        for mutation in (
            lambda c: c.update(typo=True),
            lambda c: c.update(schema=True),
            lambda c: c["network"].update(fd=True, data_bitrate=2000000),
            lambda c: c["action"].update(brs=True),
        ):
            c = config()
            mutation(c)
            with self.assertRaises(ValueError):
                application.prepare(c, load_matrix(ARXML))

    def test_full_configuration_and_payload_bound_into_review(self):
        first = application.prepare(config(), load_matrix(ARXML))
        for mutation in (
            lambda c: c["network"].update(channel=1),
            lambda c: c["network"].update(serial=123457),
            lambda c: c["network"].update(bitrate=250000),
            lambda c: c["action"]["signals"].update(CommandTarget=600),
        ):
            c = config()
            mutation(c)
            changed = application.prepare(c, load_matrix(ARXML))
            with self.assertRaises(ValueError):
                application.authorize(changed, first.token, True)
        # Later presentation edits cannot mutate the reviewed immutable copy.
        c = config()
        frozen = application.prepare(c, load_matrix(ARXML))
        c["network"]["channel"] = 3
        self.assertEqual(frozen.token, first.token)


class LifecycleTests(unittest.TestCase):
    def setUp(self):
        self.prepared = application.prepare(config(), load_matrix(ARXML))

    def test_open_failure_does_not_send_and_has_durable_intent(self):
        opener, audit = Mock(side_effect=OSError("unplugged")), Mock()
        with self.assertRaises(OSError):
            application.send_once(
                self.prepared, self.prepared.token, True, opener, audit
            )
        self.assertEqual(audit.append.call_args.args[0]["kind"], "armed_intent")

    def test_initial_audit_failure_prevents_even_open(self):
        opener, audit = Mock(), Mock()
        audit.append.side_effect = OSError("full")
        with self.assertRaises(OSError):
            application.send_once(
                self.prepared, self.prepared.token, True, opener, audit
            )
        opener.assert_not_called()

    def test_expiry_after_slow_audit_or_open_prevents_dispatch(self):
        port, audit = Mock(), Mock()
        clock = Mock(side_effect=[0, 16])
        with self.assertRaisesRegex(ValueError, "expired"):
            application.send_once(
                self.prepared,
                self.prepared.token,
                True,
                lambda *_: port,
                audit,
                clock=clock,
            )
        port.send.assert_not_called()
        port.close.assert_called_once()

    def test_result_audit_failure_does_not_repeat_or_hide_prior_intent(self):
        port, audit = Mock(), Mock()
        audit.append.side_effect = [None, None, OSError("full")]
        with self.assertRaises(OSError):
            application.send_once(
                self.prepared, self.prepared.token, True, lambda *_: port, audit
            )
        port.send.assert_called_once()
        port.close.assert_called_once()

    def test_known_port_fault_blocks_send(self):
        port, audit = Mock(), Mock()
        port.check_health.side_effect = OSError("bus off")
        with self.assertRaises(OSError):
            application.send_once(
                self.prepared, self.prepared.token, True, lambda *_: port, audit
            )
        port.send.assert_not_called()
        port.close.assert_called_once()

    def test_driver_acceptance_is_not_ecu_success(self):
        port, audit = Mock(), Mock()
        result = application.send_once(
            self.prepared, self.prepared.token, True, lambda *_: port, audit
        )
        self.assertEqual(result["kind"], "driver_accepted")
        self.assertEqual(result["ecu_response"], "not_established")
        self.assertEqual(
            [c.args[0]["kind"] for c in audit.append.call_args_list],
            ["armed_intent", "dispatch_intent", "driver_accepted", "source_closed"],
        )

    def test_capture_keeps_prefix_on_failure(self):
        port = Mock()
        port.receive.side_effect = [
            Observation(self.prepared.frame, canonical(self.prepared.frame.report())),
            OSError("lost link"),
        ]
        result = application.collect(
            port, load_matrix(ARXML), "VirtualServo", 1, clock=lambda: 0
        )
        self.assertEqual(result["state"], "failed")
        self.assertEqual(len(result["observations"]), 1)
        self.assertEqual(result["stop_reason"], "source_failure")

    def test_latest_values_replace_but_keep_original_references(self):
        first = self.prepared.frame
        later = Frame(256, False, False, False, b"\x58\x02\x01")
        port = Mock()
        port.receive.side_effect = [
            Observation(first, canonical(first.report())),
            Observation(later, canonical(later.report())),
        ]
        clock = Mock(side_effect=[0, 0, 0, 0, 0, 2])
        result = application.monitor(
            self.prepared.target,
            load_matrix(ARXML),
            "VirtualServo",
            lambda *_: port,
            1,
            clock=clock,
        )
        self.assertEqual(len(result["observations"]), 2)
        self.assertEqual(len(result["latest"]), 1)
        self.assertEqual(result["latest"][0]["raw_reference"], 1)
        self.assertEqual(
            result["latest"][0]["decoded"]["signals"]["CommandTarget"], 600
        )
        port.send.assert_not_called()
        port.close.assert_called_once()


class VectorBoundaryTests(unittest.TestCase):
    def test_exact_vendor_message_flags_and_count(self):
        bus = Mock()
        bus._send_sequence.return_value = 1
        port = VectorPort(bus, False)
        frame = Frame(0x12345, True, True, True, bytes(12))
        port.send(frame)
        encoded = bus._send_sequence.call_args.args[0][0]
        self.assertTrue(encoded.is_extended_id)
        self.assertTrue(encoded.is_fd)
        self.assertTrue(encoded.bitrate_switch)
        self.assertEqual(encoded.arbitration_id, 0x12345)
        bus._send_sequence.return_value = 0
        with self.assertRaises(OSError):
            port.send(frame)
        with self.assertRaises(OSError):
            port.send(frame)
        self.assertEqual(bus._send_sequence.call_count, 2)

    def test_monitor_port_cannot_send(self):
        bus = Mock()
        port = VectorPort(bus, True)
        with self.assertRaises(ValueError):
            port.send(Frame(1, False, False, False, b""))
        bus._send_sequence.assert_not_called()

    def test_benign_control_event_cannot_hide_a_queued_fault(self):
        bus = Mock()
        bus.protocol = __import__("can").CanProtocol.CAN_20
        bus._recv_can.side_effect = [None, OSError("bus off")]
        bus.recv.return_value = None
        port = VectorPort(bus, False)
        with self.assertRaises(OSError):
            port.check_health()
        with self.assertRaises(OSError):
            port.send(Frame(1, False, False, False, b""))
        bus._send_sequence.assert_not_called()
        self.assertEqual(bus._recv_can.call_count, 2)

    def test_mismatched_dlc_is_never_decoded(self):
        bus = Mock()
        bus.recv.return_value = Message(
            arbitration_id=256, is_extended_id=False, dlc=4, data=b"\xf4\x01\x01"
        )
        with self.assertRaises(OSError):
            VectorPort(bus, True).receive(0)

    def test_queue_empty_is_distinct_from_benign_event(self):
        from can.interfaces.vector.exceptions import VectorOperationError

        bus = Mock()
        bus.protocol = __import__("can").CanProtocol.CAN_20
        bus._recv_can.side_effect = [
            None,
            VectorOperationError(
                xldefine.XL_Status.XL_ERR_QUEUE_IS_EMPTY, "empty", "xlReceive"
            ),
        ]
        port = VectorPort(bus, False)
        port.check_health()
        self.assertIsNone(port.fault)
        self.assertEqual(bus._recv_can.call_count, 2)

    def test_queue_drain_bound_inhibits_send(self):
        bus = Mock()
        bus.protocol = __import__("can").CanProtocol.CAN_20
        bus._recv_can.return_value = None
        port = VectorPort(bus, False)
        with self.assertRaisesRegex(OSError, "4096"):
            port.check_health()
        self.assertEqual(bus._recv_can.call_count, 4096)
        bus._send_sequence.assert_not_called()

    def test_error_frame_latches(self):
        bus = Mock()
        bus.recv.return_value = Message(is_error_frame=True)
        port = VectorPort(bus, False)
        with self.assertRaises(OSError):
            port.receive(0)
        with self.assertRaises(OSError):
            port.send(Frame(1, False, False, False, b""))
        bus._send_sequence.assert_not_called()

    def test_controller_events_not_silently_discarded(self):
        guarded = guarded_bus_class(object, xldefine).__new__(
            guarded_bus_class(object, xldefine)
        )
        # Actual vendor ctypes structures/constants, with no DLL or hardware.
        event = xlclass.XLevent()
        event.tag = xldefine.XL_EventTags.XL_CHIP_STATE
        event.tagData.chipState.busStatus = xldefine.XL_BusStatus.XL_CHIPSTAT_BUSOFF
        with self.assertRaises(OSError):
            guarded.handle_can_event(event)
        event.tagData.chipState.busStatus = (
            xldefine.XL_BusStatus.XL_CHIPSTAT_ERROR_ACTIVE
        )
        guarded.handle_can_event(event)
        fd = xlclass.XLcanRxEvent()
        fd.tag = xldefine.XL_CANFD_RX_EventTags.XL_CAN_EV_TAG_TX_ERROR
        with self.assertRaises(OSError):
            guarded.handle_canfd_event(fd)

    def test_ambiguous_serial_channel_and_wrong_hardware_refuse(self):
        guarded = guarded_bus_class(object, xldefine).__new__(
            guarded_bus_class(object, xldefine)
        )
        c = SimpleNamespace(
            serial_number=99,
            hw_channel=0,
            channel_index=2,
            hw_type=xldefine.XL_HardwareType.XL_HWTYPE_VN1640,
            channel_bus_capabilities=xldefine.XL_BusCapabilities.XL_BUS_ACTIVE_CAP_CAN,
        )
        self.assertEqual(guarded._find_global_channel_idx(0, 99, None, [c]), 2)
        for candidates in ([], [c, c]):
            with self.assertRaises(ValueError):
                guarded._find_global_channel_idx(0, 99, None, candidates)
        c.hw_type = 0
        with self.assertRaises(ValueError):
            guarded._find_global_channel_idx(0, 99, None, [c])

    def test_init_ownership_is_checked_before_activation(self):
        calls = []

        class Base:
            def _check_can_settings(self, **kwargs):
                calls.append("timing")

            def _set_output_mode(self, **kwargs):
                calls.append(kwargs)

        guarded = guarded_bus_class(Base, xldefine).__new__(
            guarded_bus_class(Base, xldefine)
        )
        guarded.mask, guarded.permission_mask, guarded._listen_only = 4, 0, False
        with self.assertRaises(ValueError):
            guarded._check_can_settings(channel_mask=4, bitrate=500000)
        self.assertEqual(calls, [])
        guarded.permission_mask = 4
        guarded._check_can_settings(channel_mask=4, bitrate=500000)
        self.assertEqual(calls[-1], {"channel_mask": 4, "listen_only": False})


class CliTests(unittest.TestCase):
    def test_example_preview_rehearse_never_open_physical(self):
        with (
            tempfile.TemporaryDirectory() as d,
            patch("cansim_vector.vector.open_vector") as opener,
        ):
            path = Path(d) / "example"
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main(["example", "--output", str(path)]), 0)
                self.assertEqual(
                    cli.main(["preview", "--project", str(path / "demo.json")]), 0
                )
                self.assertEqual(
                    cli.main(["rehearse", "--project", str(path / "demo.json")]), 0
                )
            opener.assert_not_called()
            self.assertIn('"data_hex": "f40101"', out.getvalue())

    def test_cli_send_refuses_example_before_creating_audit(self):
        with (
            tempfile.TemporaryDirectory() as d,
            patch("cansim_vector.vector.open_vector") as opener,
        ):
            path = Path(d) / "audit.jsonl"
            with redirect_stderr(io.StringIO()):
                result = cli.main(
                    [
                        "send",
                        "--project",
                        str(ARXML.with_name("demo.json")),
                        "--arm",
                        "wrong",
                        "--audit",
                        str(path),
                    ]
                )
            self.assertEqual(result, 1)
            self.assertFalse(path.exists())
            opener.assert_not_called()


if __name__ == "__main__":
    unittest.main()
