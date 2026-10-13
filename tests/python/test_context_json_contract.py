"""Exercise the real BuildContext serialization through the JSON wire format."""
import datetime
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from python.build_context.context import BuildContext
from python.modes.build_engine import BuildEngine


class BuildContextJsonRoundtripTests(unittest.TestCase):
    def roundtrip(self, context):
        payload = json.loads(json.dumps(context.to_dict(), ensure_ascii=False, allow_nan=False))
        restored = BuildContext.from_dict(payload)
        self.assertIsInstance(restored, BuildContext)
        self.assertEqual(restored.to_dict(), payload)
        self.assertIs(type(restored.success), bool)
        return restored

    def test_unfinished_context_preserves_null_end_time_and_duration(self):
        restored = self.roundtrip(BuildContext("pending", "python"))
        self.assertIsNone(restored.end_time)
        self.assertIsNone(restored.duration)
        self.assertIs(restored.success, False)
        self.assertEqual(restored.logs, [])
        self.assertEqual(restored.artifacts, [])
        self.assertEqual(restored.metadata, {})

    def test_finalized_failure_preserves_timestamps_logs_and_nested_metadata(self):
        context = BuildContext("failure", "python", "Unsupported backend")
        context.add_log("BUILD backend is not implemented")
        context.set_metadata("details", {"attempt": 1, "enabled": False, "optional": None, "tags": ["local", "offline"]})
        context.finalize(False)
        restored = self.roundtrip(context)
        self.assertEqual(restored.start_time, context.start_time)
        self.assertEqual(restored.end_time, context.end_time)
        self.assertEqual(restored.duration, context.duration)
        self.assertIn("success: False", restored.logs[-1])

    def test_unicode_names_description_and_artifact_paths_survive_json(self):
        context = BuildContext("caf\u00e9-\u9879\u76ee", "python", "na\u00efve \U0001f680 description\nsecond line")
        context.add_artifact("C:/build output/\u9879\u76ee.whl")
        context.add_log("Unicode \u2713")
        restored = self.roundtrip(context)
        self.assertEqual(restored.project_name, context.project_name)
        self.assertEqual(restored.description, context.description)
        self.assertEqual(restored.artifacts, context.artifacts)

    def test_zero_duration_survives_json_as_numeric_zero(self):
        context = BuildContext("instant", "python")
        context.start_time = datetime.datetime(2026, 1, 2, 3, 4, 5, 123456)
        context.end_time = context.start_time
        restored = self.roundtrip(context)
        self.assertEqual(restored.duration, datetime.timedelta(0))
        self.assertIs(type(restored.to_dict()["duration_seconds"]), float)
        self.assertEqual(restored.to_dict()["duration_seconds"], 0.0)

    def test_timezone_offsets_and_microseconds_survive_json(self):
        context = BuildContext("offset", "python")
        context.start_time = datetime.datetime.fromisoformat("2026-01-02T03:04:05.123456+03:00")
        context.end_time = datetime.datetime.fromisoformat("2026-01-02T03:04:06.654321+03:00")
        restored = self.roundtrip(context)
        self.assertEqual(restored.start_time.utcoffset(), datetime.timedelta(hours=3))
        self.assertEqual(restored.start_time.microsecond, 123456)
        self.assertEqual(restored.end_time.microsecond, 654321)
        self.assertEqual(restored.duration, datetime.timedelta(seconds=1, microseconds=530865))

    def test_missing_optional_json_fields_have_declared_defaults(self):
        payload = json.loads('{"project_name":"minimal","language":"python","start_time":"2026-01-02T03:04:05"}')
        restored = BuildContext.from_dict(payload)
        self.assertEqual(restored.description, "")
        self.assertIs(restored.success, False)
        self.assertEqual(restored.logs, [])
        self.assertEqual(restored.artifacts, [])
        self.assertEqual(restored.metadata, {})
        self.assertIsNone(restored.end_time)
        self.assertIsNone(restored.duration)
        self.roundtrip(restored)

    def test_json_roundtrip_does_not_share_nested_mutable_state(self):
        context = BuildContext("isolated", "python")
        context.add_log("original")
        context.add_artifact("original.whl")
        context.set_metadata("details", {"tags": ["original"]})
        restored = self.roundtrip(context)
        restored.logs.append("restored only")
        restored.artifacts.append("restored.whl")
        restored.metadata["details"]["tags"].append("restored")
        self.assertEqual(len(context.logs), 1)
        self.assertEqual(context.artifacts, ["original.whl"])
        self.assertEqual(context.metadata["details"]["tags"], ["original"])

    def test_duration_is_recomputed_instead_of_trusting_stale_json_duration(self):
        context = BuildContext("duration", "python")
        context.start_time = datetime.datetime(2026, 1, 2, 3, 4, 5)
        context.end_time = context.start_time + datetime.timedelta(seconds=2)
        payload = json.loads(json.dumps(context.to_dict()))
        payload["duration_seconds"] = 999
        restored = BuildContext.from_dict(payload)
        self.assertEqual(restored.to_dict()["duration_seconds"], 2.0)

    def test_malformed_start_time_is_rejected_instead_of_inventing_timestamp(self):
        payload = json.loads('{"project_name":"bad_time","language":"python","start_time":"not-a-timestamp"}')
        with self.assertRaises(ValueError):
            BuildContext.from_dict(payload)

    def test_malformed_end_time_is_rejected_instead_of_inventing_completion(self):
        payload = json.loads('{"project_name":"bad_time","language":"python","start_time":"2026-01-02T03:04:05","end_time":"not-a-timestamp"}')
        with self.assertRaises(ValueError):
            BuildContext.from_dict(payload)

    def test_duration_uses_elapsed_time_across_different_timezone_offsets(self):
        context = BuildContext("offset_change", "python")
        context.start_time = datetime.datetime.fromisoformat("2026-01-02T03:04:05+03:00")
        context.end_time = datetime.datetime.fromisoformat("2026-01-02T01:04:06+01:00")
        restored = self.roundtrip(context)
        self.assertEqual(restored.duration, datetime.timedelta(seconds=1))
        self.assertEqual(restored.to_dict()["duration_seconds"], 1.0)

    def test_real_unsupported_build_context_survives_json_roundtrip(self):
        restored = self.roundtrip(BuildEngine().execute({"name": "unsupported", "language": "PYTHON"}))
        self.assertIs(restored.success, False)
        self.assertEqual(restored.artifacts, [])
        self.assertIsNotNone(restored.end_time)
        self.assertIn("not implemented", "\n".join(restored.logs).lower())


if __name__ == "__main__":
    unittest.main()
