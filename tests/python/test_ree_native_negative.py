"""Synthetic negative-control admission tests, not provider execution evidence."""
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'scripts'))
from ree_native_negative import validate_missing_procedure
from verify_ree_artifact import digest


class MissingProcedureControls(unittest.TestCase):
    def setUp(self):
        self.directory=tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root=Path(self.directory.name)
        self.target=self.root/'target.dll'
        self.target.write_bytes(b'synthetic unexecuted input')
        self.raw={'error':'Analysis failed','code':'invalid_request','details':{'operation':'analyze_function',
            'issues':[{'path':[],'reason':'invalid_value','message':'Unknown Ghidra procedure name or address: ghost_missing'}]}}
        self.manifest={'state':'failed','target':str(self.target),'query':{'operation':'function','selector':'ghost_missing'}}
        self.save()

    def save(self):
        (self.root/'manifest.json').write_text(json.dumps(self.manifest))
        (self.root/'analysis.stdout').write_text(json.dumps(self.raw))
        (self.root/'analysis.stderr').write_bytes(b'')
        self.capture={'exit_code':1,'capture':'file-streamed'}
        for stream in ('stdout','stderr'):
            file=self.root/('analysis.'+stream)
            self.capture[stream+'_sha256']=digest(file)
            self.capture[stream+'_bytes']=file.stat().st_size
        (self.root/'analysis.json').write_text(json.dumps(self.capture))

    def validate(self):
        return validate_missing_procedure(self.root,self.target,'ghost_missing')

    def test_exact_structured_refusal_is_accepted(self):
        self.assertEqual(self.validate()['selector'],'ghost_missing')

    def test_startup_crash_or_unrelated_refusal_is_not_a_missing_procedure_pass(self):
        for raw in [dict(self.raw,code='provider_unavailable'),dict(self.raw,code='execution_failure'),
                    {'error':'provider crashed'},dict(self.raw,details={'operation':'open_binary','issues':[]})]:
            self.raw=raw
            self.save()
            with self.subTest(raw=raw),self.assertRaises(RuntimeError):
                self.validate()

    def test_wrong_selector_or_failure_reason_is_refused(self):
        for message in ['startup failed','Unknown Ghidra procedure name or address: other']:
            self.raw['details']['issues'][0]['message']=message
            self.save()
            with self.subTest(message=message),self.assertRaises(RuntimeError):
                self.validate()

    def test_uncertain_exit_corrupt_capture_or_report_cannot_pass(self):
        for exit_code in [None,False,0]:
            self.capture['exit_code']=exit_code
            (self.root/'analysis.json').write_text(json.dumps(self.capture))
            with self.subTest(exit=exit_code),self.assertRaises(RuntimeError):
                self.validate()
        self.save()
        (self.root/'analysis.stdout').write_bytes(b'changed')
        with self.assertRaises(RuntimeError):self.validate()
        self.save()
        (self.root/'report.json').write_text('{}')
        with self.assertRaises(RuntimeError):self.validate()


if __name__=='__main__':
    unittest.main()
