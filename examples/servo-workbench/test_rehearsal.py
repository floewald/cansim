"""Near misses for the virtual operator rehearsal verdicts."""
import unittest
from rehearse import assert_door_response, check_lin


class EvidenceTest(unittest.TestCase):
    def test_old_response_and_late_response_are_not_a_pass(self):
        request = {"sequence": 7, "time_ns": 10, "source": "lock_switch", "can_id": 0x301}
        reply = {"sequence": 3, "time_ns": 10, "source": "door_ecu", "can_id": 0x302,
                 "data": [2, 0]}
        observations = [reply, request]
        with self.assertRaisesRegex(ValueError, "timeout"):
            assert_door_response(observations, request, 100)
        reply.update(sequence=11, time_ns=100_000_011)
        with self.assertRaisesRegex(ValueError, "timeout"):
            assert_door_response([request, reply], request, 100)
        reply["time_ns"] -= 1
        self.assertEqual(assert_door_response([request, reply], request, 100), 11)

    def test_corrupted_checksum_or_wrong_header_link_fails(self):
        header = {"kind": "header", "participant": "lin_controller", "identifier": 16,
                  "protected_identifier": 80, "break": "symbolic", "sync_byte": 85}
        response = {"kind": "response", "participant": "lin_responder",
                    "data": [74, 85, 147, 229], "checksum": 150}
        events = []
        for i in range(5):
            at_ns = str((i + 1) * 10_000_000)
            events.extend([dict(header, sequence=str(2*i+1), at_ns=at_ns),
                           dict(response, sequence=str(2*i+2), header_sequence=str(2*i+1), at_ns=at_ns)])
        report = {"ownership": "isolated_lin_demo", "events": events}
        check_lin(report)
        events[-1]["header_sequence"] = "1"
        with self.assertRaises(ValueError):
            check_lin(report)
        events[-1].update(header_sequence="9", checksum=151)
        with self.assertRaises(ValueError):
            check_lin(report)


if __name__ == "__main__":
    unittest.main()
