"""Summary mutations must fail even if raw identity and counts still match."""
import copy
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
from test_ree_artifact_qualification import load_qualifier, managed_fixture, encoded, sha


class ReportProjectionChecks(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.target = Path(self.tmp.name) / 'ManagedFixture.dll'
        self.target.write_bytes(b'MZ synthetic nonexecuted fixture')
        self.raw, self.report = managed_fixture(self.target)
        n = self.raw['normalized_result']
        self.report['samples'] = {k: n.get(k) for k in ('classification', 'assembly', 'module', 'references')}
        self.q = load_qualifier()

    def validate(self, raw, report):
        data = encoded(raw)
        report['raw_sha256'] = sha(data)
        return self.q.validate_evidence(data, report, self.target, 'managed-artifact')

    def test_fabricated_samples_and_suppressed_limitations_fail(self):
        self.validate(self.raw, self.report)
        for key, value in [('samples', {'invented': 'facts'}), ('limitations', []), ('projection_limited', True)]:
            report = copy.deepcopy(self.report)
            report[key] = value
            with self.subTest(key=key), self.assertRaises(RuntimeError):
                self.validate(self.raw, report)

    def test_truncated_samples_and_limitations_require_exact_projection_and_flag(self):
        raw = copy.deepcopy(self.raw)
        raw['normalized_result']['assembly']['name'] = 'ManagedFixture'
        raw['normalized_result']['module'] = {'name': 'é' * 600}
        raw['limitations'] = ['long: ' + 'Ω' * 600]
        raw['normalized_result']['limitations'] = ['Static only.']
        report = copy.deepcopy(self.report)
        report['limitations'] = [raw['limitations'][0][:512], 'Static only.']
        report['samples']['module'] = {'name': 'é' * 512}
        report['projection_limited'] = True
        self.validate(raw, report)
        report['projection_limited'] = False
        with self.assertRaises(RuntimeError):
            self.validate(raw, report)


if __name__ == '__main__':
    unittest.main()
