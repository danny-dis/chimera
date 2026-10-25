"""Scope negatives before any configured-worker inference."""
from pathlib import Path
import json
import os
import tempfile
import unittest
from hermes_scope import FileScope


class ScopeTests(unittest.TestCase):
    def test_actual_read_write_and_shapes(self):
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            root=Path(d); (root/'go.mod').write_text('module probe\n')
            scope=FileScope(root,'internal/owned.go')
            self.assertTrue(json.loads(scope.execute('read_file',{'path':'go.mod'}))['success'])
            self.assertTrue(json.loads(scope.execute('write_file',{'path':'internal/owned.go','content':'actual bytes\n'}))['success'])
            self.assertEqual((root/'internal/owned.go').read_bytes(),b'actual bytes\n')
            self.assertFalse(json.loads(scope.execute('write_file',{'path':'foreign.go','content':'bad'}))['success'])
            self.assertFalse(json.loads(scope.execute('write_file',{'path':'internal/owned.go','content':'bad','extra':1}))['success'])
            self.assertFalse(json.loads(scope.execute('terminal',{'command':'unused'}))['success'])

    def test_outside_and_credential_reads_refused(self):
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            scope=FileScope(d,'owned.go')
            for name in ['../outside.go','C:/outside.go','//server/share/go.mod',r'\\server\share\go.mod','.git/config','.env','private.txt']:
                self.assertFalse(json.loads(scope.execute('read_file',{'path':name}))['success'],name)
            self.assertEqual(list(Path(d).iterdir()),[])

    def test_nonstring_and_quota_refused(self):
        with tempfile.TemporaryDirectory(dir=Path(os.environ['TMPDIR'])) as d:
            scope=FileScope(d,'owned.go')
            for value in [None,False,{},'x'*1048577]:
                self.assertFalse(json.loads(scope.execute('write_file',{'path':'owned.go','content':value}))['success'])
            self.assertFalse((Path(d)/'owned.go').exists())


if __name__=='__main__': unittest.main()
