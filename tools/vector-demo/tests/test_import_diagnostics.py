"""Synthetic metadata collision: both reference-index layers must stay strict."""

import copy
import hashlib
import io
import json
import logging
import tempfile
import unittest
import xml.etree.ElementTree as ET
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path
from unittest.mock import patch

import cantools
from cansim_vector import cli
from cansim_vector.adapters import load_matrix
from test_workflow import ARXML

FIXTURE = ARXML.with_name("synthetic-metadata-repeat.arxml")
NS = {"a": "http://autosar.org/schema/r4.0"}


class ImportDiagnosticsTests(unittest.TestCase):
    def candidate(self, folder, unique=False, conflict=False):
        root = ET.fromstring(FIXTURE.read_bytes())
        if unique or conflict:
            captions = root.findall(".//a:SDG-CAPTION/a:SHORT-NAME", NS)
            captions[1].text = "OtherCaption"
        if conflict:
            frame = copy.deepcopy(root.find(".//a:CAN-FRAME", NS))
            frame.find("a:FRAME-LENGTH", NS).text = "2"
            root.find(".//a:ELEMENTS", NS).append(frame)
        path = Path(folder) / "private-input-name.arxml"
        path.write_bytes(ET.tostring(root))
        return path

    def test_unique_control_imports_through_both_layers_with_original_hash(self):
        with tempfile.TemporaryDirectory() as folder:
            path = self.candidate(folder, unique=True)
            before = path.read_bytes()
            matrix = load_matrix(path)
            vendor = cantools.database.load_string(
                before.decode(), database_format="arxml", strict=True
            )
            self.assertEqual(len(matrix.data.messages), 1)
            self.assertEqual(matrix.data.messages[0].frame_id, 0x123)
            self.assertEqual(vendor.messages[0].frame_id, 0x123)
            self.assertEqual(matrix.digest, hashlib.sha256(before).hexdigest())
            self.assertEqual(path.read_bytes(), before)

    def test_repeated_caption_and_conflicting_frame_rejected_by_both_layers(self):
        for conflict, code in (
            (False, "arxml_repeated_metadata_path"),
            (True, "arxml_ambiguous_path"),
        ):
            with (
                self.subTest(conflict=conflict),
                tempfile.TemporaryDirectory() as folder,
            ):
                path = self.candidate(folder, conflict=conflict)
                before = path.read_bytes()
                with self.assertRaisesRegex(
                    cantools.database.UnsupportedDatabaseFormatError,
                    "multiple elements with path",
                ):
                    cantools.database.load_string(
                        before.decode(), database_format="arxml", strict=True
                    )
                err, out = io.StringIO(), io.StringIO()
                with redirect_stderr(err), redirect_stdout(out):
                    self.assertEqual(cli.main(["inspect", "--arxml", str(path)]), 1)
                report = json.loads(err.getvalue())
                self.assertEqual(report["code"], code)
                self.assertEqual(report["stage"], "reference_index")
                self.assertTrue(report["next_step"])
                for private in (
                    str(path),
                    "Synthetic",
                    "RepeatedCaption",
                    "ExampleFrame",
                ):
                    self.assertNotIn(private, err.getvalue())
                self.assertEqual(out.getvalue(), "")
                self.assertEqual(path.read_bytes(), before)

    def test_vendor_parser_failure_and_warning_do_not_leak_input(self):
        def fail(*args, **kwargs):
            logging.getLogger(
                "cantools.database.can.formats.arxml.system_loader"
            ).warning("private-reference-canary")
            raise ValueError("private-reference-canary")

        with tempfile.TemporaryDirectory() as folder:
            path = self.candidate(folder, unique=True)
            err = io.StringIO()
            with (
                patch("cantools.database.load_string", side_effect=fail),
                redirect_stderr(err),
            ):
                self.assertEqual(cli.main(["inspect", "--arxml", str(path)]), 1)
            report = json.loads(err.getvalue())
            self.assertEqual(report["code"], "arxml_parser_unsupported")
            self.assertNotIn("private-reference-canary", err.getvalue())

    def test_malformed_xml_is_distinct_from_compatibility(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "private.arxml"
            path.write_text("<AUTOSAR><PRIVATE></AUTOSAR>")
            err = io.StringIO()
            with redirect_stderr(err):
                self.assertEqual(cli.main(["inspect", "--arxml", str(path)]), 1)
            self.assertEqual(json.loads(err.getvalue())["code"], "arxml_invalid_xml")


if __name__ == "__main__":
    unittest.main()
