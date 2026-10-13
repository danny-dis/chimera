"""Unavailable telemetry must not discard the truthful BUILD failure result."""
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from python.build_context.context import BuildContext
from python.main import BuildReport, GhostFactory
from python.modes.build_engine import BuildEngine


class TelemetryExceptionRegressionTests(unittest.TestCase):
    def assert_telemetry_failure_contained(self, method_name, failing_signal):
        engine = BuildEngine()

        def unavailable(signal, *args, **kwargs):
            if signal == failing_signal:
                raise RuntimeError(f"telemetry unavailable: {failing_signal}")

        with patch.object(engine, method_name, side_effect=unavailable):
            try:
                context = engine.execute({"name": "telemetry_probe", "language": "python"})
            except Exception as exc:
                self.fail(f"{method_name}({failing_signal}) escaped execute and discarded its failure context: {type(exc).__name__}: {exc}")
        self.assertIsInstance(context, BuildContext)
        self.assertIs(context.success, False)
        self.assertEqual(context.artifacts, [])
        self.assertIsNotNone(context.end_time)
        self.assertGreaterEqual(context.duration.total_seconds(), 0)
        self.assertIn("not implemented", "\n".join(context.logs).lower())
        self.assertNotIn("completed successfully", "\n".join(context.logs).lower())

    def test_started_event_exception_does_not_discard_failure_context(self):
        self.assert_telemetry_failure_contained("publish_event", "build.started")

    def test_failed_event_exception_does_not_discard_failure_context(self):
        self.assert_telemetry_failure_contained("publish_event", "build.failed")

    def test_starts_metric_exception_does_not_discard_failure_context(self):
        self.assert_telemetry_failure_contained("record_metric", "build.starts")

    def test_failure_metric_exception_does_not_discard_failure_context(self):
        self.assert_telemetry_failure_contained("record_metric", "build.failure")

    def test_provenance_exception_does_not_discard_failure_context(self):
        self.assert_telemetry_failure_contained("track_provenance", "telemetry_probe")

    def test_public_factory_preserves_report_when_event_transport_raises(self):
        with patch.object(BuildEngine, "publish_event", side_effect=RuntimeError("event transport unavailable")):
            try:
                report = GhostFactory().build({"name": "telemetry_probe", "language": "python"})
            except Exception as exc:
                self.fail(f"Telemetry escaped public build instead of returning BuildReport: {type(exc).__name__}: {exc}")
        self.assertIsInstance(report, BuildReport)
        self.assertIs(report.success, False)
        self.assertEqual(report.output_dir, "")
        self.assertEqual(report.artifacts, [])
        self.assertIn("not implemented", "\n".join(report.logs).lower())


if __name__ == "__main__":
    unittest.main()
