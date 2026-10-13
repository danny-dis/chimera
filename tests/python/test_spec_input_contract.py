"""Spec-normalization failures must not escape the failure-reporting API.

These are RED regressions, not a request to implement the BUILD backend.
Malformed specifications should produce a finalized, unsuccessful context/report
with a diagnostic rather than an incidental AttributeError from normalization.
"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from python.build_context.context import BuildContext
from python.main import BuildReport, GhostFactory
from python.modes.build_engine import BuildEngine


class SpecNormalizationRegressionTests(unittest.TestCase):
    def assert_engine_failure_reported(self, spec, diagnostic):
        try:
            context = BuildEngine().execute(spec)
        except Exception as exc:
            self.fail(f"Normalization escaped execute instead of returning a failure context: {type(exc).__name__}: {exc}")
        self.assertIsInstance(context, BuildContext)
        self.assertIs(context.success, False)
        self.assertEqual(context.artifacts, [])
        self.assertIsNotNone(context.end_time)
        self.assertGreaterEqual(context.duration.total_seconds(), 0)
        self.assertIn(diagnostic, "\n".join(context.logs).lower())

    def test_none_language_returns_finalized_failure_context(self):
        self.assert_engine_failure_reported({"name": "bad_language", "language": None}, "language")

    def test_integer_language_returns_finalized_failure_context(self):
        self.assert_engine_failure_reported({"name": "bad_language", "language": 42}, "language")

    def test_list_language_returns_finalized_failure_context(self):
        self.assert_engine_failure_reported({"name": "bad_language", "language": ["python"]}, "language")

    def test_exception_during_normalization_returns_finalized_failure_context(self):
        class BrokenLanguageSpec(dict):
            def get(self, key, default=None):
                if key == "language":
                    raise ValueError("language normalization failed")
                return super().get(key, default)

        self.assert_engine_failure_reported(BrokenLanguageSpec(name="bad_language"), "language")

    def test_string_lower_exception_returns_finalized_failure_context(self):
        class BrokenLanguage(str):
            def lower(self):
                raise ValueError("language lowercase normalization failed")

        self.assert_engine_failure_reported({"name": "bad_language", "language": BrokenLanguage("PYTHON")}, "language")

    def test_public_factory_normalization_failure_returns_typed_report(self):
        try:
            report = GhostFactory().build({"name": "bad_language", "language": None})
        except Exception as exc:
            self.fail(f"Normalization escaped public build instead of returning BuildReport: {type(exc).__name__}: {exc}")
        self.assertIsInstance(report, BuildReport)
        self.assertIs(report.success, False)
        self.assertIsInstance(report.output_dir, str)
        self.assertEqual(report.output_dir, "")
        self.assertEqual(report.artifacts, [])
        self.assertIsInstance(report.logs, list)
        self.assertTrue(all(isinstance(line, str) for line in report.logs))
        self.assertIn("language", "\n".join(report.logs).lower())

    def test_normalization_does_not_modify_caller_spec_on_unsupported_build(self):
        spec = {"name": "normalization_probe", "language": "PYTHON", "description": "Unsupported backend"}
        original = dict(spec)
        context = BuildEngine().execute(spec)
        self.assertEqual(spec, original)
        self.assertEqual(context.language, "python")
        self.assertIs(context.success, False)
        self.assertEqual(context.artifacts, [])
        self.assertIn("not implemented", "\n".join(context.logs).lower())


if __name__ == "__main__":
    unittest.main()
