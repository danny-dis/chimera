"""Public report field types without requiring an unimplemented mode to succeed."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from python.main import BuildReport, GhostFactory


class BuildReportTypeTests(unittest.TestCase):
    def assert_failed_report_types(self, report):
        self.assertIsInstance(report, BuildReport)
        self.assertIs(type(report.success), bool)
        self.assertIs(report.success, False)
        self.assertIsInstance(report.output_dir, str)
        self.assertEqual(report.output_dir, "")
        self.assertIsInstance(report.artifacts, list)
        self.assertEqual(report.artifacts, [])
        self.assertIsInstance(report.logs, list)
        self.assertTrue(report.logs)
        self.assertTrue(all(isinstance(line, str) for line in report.logs))
        self.assertIn("success=False", repr(report))

    def test_build_returns_failed_report_with_typed_fields(self):
        report = GhostFactory().build({"name": "types_probe", "language": "python"})
        self.assert_failed_report_types(report)
        self.assertIn("not implemented", "\n".join(report.logs).lower())

    def test_translate_returns_failed_report_with_typed_fields(self):
        self.assert_failed_report_types(GhostFactory().translate("print('hello')", "python", "javascript"))

    def test_reverse_returns_failed_report_with_typed_fields(self):
        self.assert_failed_report_types(GhostFactory().reverse("not_a_real_binary"))

    def test_fork_returns_failed_report_with_typed_fields(self):
        self.assert_failed_report_types(GhostFactory().fork("offline-test-repo", "feature"))

    def test_contribute_returns_failed_report_with_typed_fields(self):
        self.assert_failed_report_types(GhostFactory().contribute("offline-test-repo"))

    def test_improve_returns_failed_report_with_typed_fields(self):
        self.assert_failed_report_types(GhostFactory().improve("not_a_real_source_path"))

    def test_constructor_preserves_declared_field_values(self):
        report = BuildReport(False, "", [], ["Not implemented"])
        self.assert_failed_report_types(report)
        self.assertEqual(report.logs, ["Not implemented"])
        self.assertEqual(repr(report), "BuildReport(success=False, output_dir=, artifacts=0, logs=1)")


if __name__ == "__main__":
    unittest.main()
