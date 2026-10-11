"""Truthfulness regressions for the legacy Python builder."""
import sys
import unittest
from pathlib import Path


sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from python.build_context.context import BuildContext
from python.modes.build_engine import BuildEngine


class BuildTruthTests(unittest.TestCase):
    def test_default_execute_reports_failure_without_artifacts_or_success_signals(self):
        engine = BuildEngine()
        events = []
        metrics = []
        # BaseFactory has no live event/metric transports. Observe the calls at
        # that boundary while exercising the real execute implementation.
        engine.publish_event = lambda name, payload: events.append((name, payload))
        engine.record_metric = lambda name, value, tags: metrics.append((name, value, tags))

        with self.assertLogs("python.modes.build_engine", level="INFO") as captured:
            context = engine.execute({
                "name": "truth_probe",
                "language": "PYTHON",
                "description": "No backend is implemented",
            })

        self.assertIsInstance(context, BuildContext)
        self.assertFalse(context.success)
        self.assertEqual(context.artifacts, [])
        self.assertEqual(context.project_name, "truth_probe")
        self.assertEqual(context.language, "python")
        self.assertEqual(context.description, "No backend is implemented")
        self.assertEqual([name for name, _ in events], ["build.started", "build.failed"])
        self.assertEqual(events[0][1], {"project": "truth_probe", "language": "python"})
        self.assertEqual(events[1][1]["project"], "truth_probe")
        self.assertIn("not implemented", events[1][1]["error"].lower())
        self.assertEqual(metrics, [
            ("build.starts", 1, {"language": "python"}),
            ("build.failure", 1, {"language": "python"}),
        ])
        logs = "\n".join(context.logs).lower()
        self.assertIn("build mode failed", logs)
        self.assertIn("not implemented", logs)
        for fabricated_claim in ("completed successfully", "project scaffolded", "code generated", "tests run", "artifacts packaged", "/tmp/"):
            self.assertNotIn(fabricated_claim, logs)
        self.assertTrue(any("ERROR:" in line and "not implemented" in line.lower() for line in captured.output))

    def test_public_factory_build_cannot_fabricate_success(self):
        from python.main import GhostFactory
        report = GhostFactory().build({"name": "truth_probe", "language": "python"})
        self.assertFalse(report.success)
        self.assertEqual(report.output_dir, "")
        self.assertEqual(report.artifacts, [])
        self.assertTrue(any("not implemented" in line.lower() for line in report.logs))

    def test_public_cli_failed_build_has_nonzero_exit(self):
        import subprocess
        output = subprocess.run(
            [sys.executable, "-m", "python.main", "--mode", "BUILD"],
            cwd=Path(__file__).resolve().parents[2], capture_output=True, text=True,
        )
        self.assertNotEqual(output.returncode, 0)
        self.assertIn("success=False", output.stderr)

    def test_direct_python_entry_point_reports_failure_without_import_errors(self):
        import subprocess
        output = subprocess.run(
            [sys.executable, "python/main.py", "--mode", "BUILD"],
            cwd=Path(__file__).resolve().parents[2], capture_output=True, text=True,
        )
        self.assertEqual(output.returncode, 1)
        self.assertIn("success=False", output.stderr)
        self.assertNotIn("ImportError", output.stderr)

    def test_finalized_zero_duration_is_serialized_as_zero(self):
        context = BuildContext("instant", "python")
        context.end_time = context.start_time
        self.assertEqual(context.to_dict()["duration_seconds"], 0.0)

    def test_failed_execute_finalizes_context_for_serialization(self):
        engine = BuildEngine()
        with self.assertLogs("python.modes.build_engine", level="ERROR"):
            context = engine.execute({})

        self.assertIsNotNone(context.end_time)
        self.assertGreaterEqual(context.end_time, context.start_time)
        self.assertIsNotNone(context.duration)
        report = context.to_dict()
        self.assertEqual(report["project_name"], "unnamed_project")
        self.assertEqual(report["language"], "python")
        self.assertFalse(report["success"])
        self.assertEqual(report["artifacts"], [])
        self.assertIsNotNone(report["end_time"])
        self.assertTrue(any("Build finalized with success: False" in log for log in report["logs"]))


if __name__ == "__main__":
    unittest.main()
