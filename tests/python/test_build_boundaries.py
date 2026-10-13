"""Boundary regressions; no test substitutes a functioning BUILD backend."""
import datetime
import json
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from python.build_context.context import BuildContext
from python.main import BuildReport, GhostFactory
from python.modes.build_engine import BuildEngine


class BuildBoundaryTests(unittest.TestCase):
    def test_public_failure_report_has_declared_field_types(self):
        report = GhostFactory().build({"name": "boundary", "language": "PYTHON"})
        self.assertIsInstance(report, BuildReport)
        self.assertIs(type(report.success), bool)
        self.assertIs(type(report.output_dir), str)
        self.assertIs(type(report.artifacts), list)
        self.assertIs(type(report.logs), list)
        self.assertTrue(all(isinstance(line, str) for line in report.logs))
        self.assertFalse(report.success)
        self.assertEqual(report.output_dir, "")
        self.assertEqual(report.artifacts, [])

    def test_invalid_specification_cannot_return_a_fabricated_report(self):
        # Invalid input is contained as a finalized failure, not an escaped
        # normalization exception or a fabricated successful build.
        for spec, diagnostic in (
            (None, "Specification must be a dictionary"),
            ([], "Specification must be a dictionary"),
            ({"language": None}, "language must be a nonblank string"),
            ({"language": 7}, "language must be a nonblank string"),
        ):
            with self.subTest(spec=spec):
                context = BuildEngine().execute(spec)
                self.assertIsInstance(context, BuildContext)
                self.assertIs(context.success, False)
                self.assertEqual(context.artifacts, [])
                self.assertIsNotNone(context.end_time)
                self.assertIsNotNone(context.duration)
                self.assertGreaterEqual(context.duration.total_seconds(), 0)

                report = GhostFactory().build(spec)
                self.assertIsInstance(report, BuildReport)
                self.assertIs(report.success, False)
                self.assertEqual(report.output_dir, "")
                self.assertEqual(report.artifacts, [])
                for result in (context, report):
                    self.assertTrue(result.logs)
                    self.assertTrue(all(isinstance(line, str) for line in result.logs))
                    logs = "\n".join(result.logs)
                    self.assertIn("Invalid build specification", logs)
                    self.assertIn(diagnostic, logs)
                    self.assertIn("Build finalized with success: False", logs)
                    self.assertNotIn("completed successfully", logs.lower())

    def test_telemetry_boundary_errors_never_turn_into_success(self):
        # Inject only transport failures. Both APIs must preserve the finalized
        # unsupported-backend failure and diagnose the observed outage.
        for boundary, trigger in (
            ("publish_event", "build.started"),
            ("publish_event", "build.failed"),
            ("record_metric", "build.starts"),
            ("record_metric", "build.failure"),
            ("track_provenance", "boundary"),
        ):
            for api in ("engine", "public"):
                with self.subTest(boundary=boundary, trigger=trigger, api=api):
                    observed = []
                    error = RuntimeError("transport unavailable")

                    def transport(*args, **kwargs):
                        observed.append(args[0])
                        if args[0] == trigger:
                            raise error

                    spec = {"name": "boundary", "language": "python"}
                    with patch.object(BuildEngine, boundary, side_effect=transport):
                        if api == "engine":
                            result = BuildEngine().execute(spec)
                        else:
                            result = GhostFactory().build(spec)
                    if api == "engine":
                        self.assertIsInstance(result, BuildContext)
                        self.assertIsNotNone(result.end_time)
                        self.assertIsNotNone(result.duration)
                        self.assertGreaterEqual(result.duration.total_seconds(), 0)
                    else:
                        self.assertIsInstance(result, BuildReport)
                        self.assertEqual(result.output_dir, "")
                    self.assertIs(result.success, False)
                    self.assertEqual(result.artifacts, [])
                    self.assertTrue(all(isinstance(line, str) for line in result.logs))
                    logs = "\n".join(result.logs)
                    self.assertIn("Build finalized with success: False", logs)
                    self.assertIn("BUILD backend is not implemented", logs)
                    self.assertIn(f"Telemetry {boundary} failed: {error}", logs)
                    self.assertNotIn("completed successfully", logs.lower())
                    self.assertEqual(observed.count(trigger), 1)
                    self.assertNotIn("build.succeeded", observed)
                    self.assertNotIn("build.success", observed)

    def test_finalized_context_json_round_trip_preserves_failure_and_zero_duration(self):
        context = BuildContext("boundary", "python", "serialization probe")
        context.start_time = datetime.datetime(2026, 1, 1, 0, 0, 0)
        context.end_time = context.start_time
        context.add_log("No backend produced artifacts")
        context.set_metadata("nested", {"attempt": 1, "enabled": False})
        serialized = json.loads(json.dumps(context.to_dict()))
        restored = BuildContext.from_dict(serialized)
        self.assertEqual(restored.to_dict(), serialized)
        self.assertEqual(restored.duration, datetime.timedelta(0))
        self.assertEqual(serialized["duration_seconds"], 0.0)
        self.assertFalse(restored.success)
        self.assertEqual(restored.artifacts, [])

    def test_unfinalized_context_json_round_trip_does_not_invent_completion(self):
        context = BuildContext("boundary", "python")
        serialized = json.loads(json.dumps(context.to_dict()))
        restored = BuildContext.from_dict(serialized)
        self.assertEqual(restored.to_dict(), serialized)
        self.assertIsNone(restored.end_time)
        self.assertIsNone(restored.duration)
        self.assertIsNone(serialized["duration_seconds"])
        self.assertFalse(restored.success)
        self.assertEqual(restored.artifacts, [])


if __name__ == "__main__":
    unittest.main()
