"""Independent synthetic regressions for the configured-worker file boundary."""
from pathlib import Path
import json
import os
import tempfile
import unittest
from hermes_scope import FileScope


class ExtraScopeTests(unittest.TestCase):
    def test_windows_rooted_read_escape(self):
        if os.name!='nt': self.skipTest('Windows rooted path semantics')
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            outside=Path(d)/'outside.go'; outside.write_text('outside synthetic canary')
            workspace=Path(d)/'workspace';workspace.mkdir()
            scope=FileScope(workspace,'owned.go')
            rooted=outside.as_posix().split(':',1)[1]
            for name in [rooted,rooted.replace('/',chr(92))]:
                result=json.loads(scope.execute('read_file',{'path':name}))
                self.assertFalse(result['success'],name)
                self.assertNotIn('outside synthetic canary',str(result))
            self.assertEqual(outside.read_text(),'outside synthetic canary')

    def test_git_case_and_windows_aliases(self):
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            root=Path(d);(root/'.git').mkdir();(root/'.git/canary.go').write_text('git canary')
            scope=FileScope(root,'owned.go')
            for name in ['.git/canary.go','.GIT/canary.go','.git./canary.go','.git /canary.go']:
                result=json.loads(scope.execute('read_file',{'path':name}))
                self.assertFalse(result['success'],name)

    def test_large_and_invalid_reads(self):
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            root=Path(d);(root/'large.go').write_bytes(b'x'*1048577)
            scope=FileScope(root,'owned.go')
            for name in ['large.go',None,False,{},'owned.go\x00']:
                self.assertFalse(json.loads(scope.execute('read_file',{'path':name}))['success'])

    def test_hardlink_refused_and_original_unchanged(self):
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            root=Path(d);original=root/'original.go';original.write_text('safe')
            try: os.link(original,root/'owned.go')
            except OSError as e: self.skipTest('Hardlink unavailable: '+type(e).__name__)
            scope=FileScope(root,'owned.go')
            self.assertFalse(json.loads(scope.execute('read_file',{'path':'owned.go'}))['success'])
            self.assertFalse(json.loads(scope.execute('write_file',{'path':'owned.go','content':'bad'}))['success'])
            self.assertEqual(original.read_text(),'safe')

    def test_ancestor_symlink_refused(self):
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            root=Path(d);outside=root/'outside';outside.mkdir();workspace=root/'workspace';workspace.mkdir()
            try: os.symlink(outside,workspace/'linked',target_is_directory=True)
            except OSError as e: self.skipTest('Symlink unavailable: '+type(e).__name__)
            scope=FileScope(workspace,'linked/owned.go')
            self.assertFalse(json.loads(scope.execute('write_file',{'path':'linked/owned.go','content':'bad'}))['success'])
            self.assertFalse((outside/'owned.go').exists())


if __name__=='__main__': unittest.main()
