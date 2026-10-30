"""Core grader guards run without a browser SDK on the CI interpreter."""
import json
from pathlib import Path
import sqlite3
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
from task_app_grader.api import sqlite_readback
from task_app_grader.protocol import Failure, endpoint, mapping, rows, task
from task_app_grader import run


class ProtocolTests(unittest.TestCase):
    def test_interaction_timeout_is_not_a_product_failure(self):
        from unittest.mock import MagicMock
        from task_app_grader.browser import Browser
        browser = Browser(Path(sys.executable), Path.cwd())
        browser.timeout_error = TimeoutError
        browser.page = MagicMock()
        browser.page.get_by_role.return_value.click.side_effect = TimeoutError('interaction did not complete')
        with self.assertRaises(Failure) as caught:
            browser.exercise('http://127.0.0.1:1', 'a' * 32)
        self.assertEqual(caught.exception.status, 'infrastructure_failure')
        self.assertEqual(caught.exception.check, 'browser-action')

    def test_literal_loopback_bound_port(self):
        self.assertEqual(endpoint(b'{"host":"127.0.0.1","port":12345}\n'), 'http://127.0.0.1:12345')

    def test_invalid_startup_is_refused_without_coercion(self):
        for value in [None, [], {}, {'host':'localhost','port':80}, {'host':'127.0.0.1','port':True},
                      {'host':'127.0.0.1','port':'80'}, {'host':'127.0.0.1','port':0},
                      {'host':'127.0.0.1','port':65536}, {'host':'127.0.0.1','port':80,'extra':1}]:
            with self.subTest(value=value), self.assertRaises(Failure):
                endpoint(json.dumps(value).encode())

    def test_task_types_are_not_coerced(self):
        for value in [None, [], {'id':True,'title':'one','done':False},
                      {'id':1,'title':'one','done':1}, {'id':1,'title':7,'done':False}]:
            with self.subTest(value=value), self.assertRaises(Failure):
                task(value, 'type-test')

    def test_extra_task_metadata_is_not_a_false_rejection(self):
        self.assertEqual(task({'id':27,'title':'one','done':False,'created':'metadata'}, 'test'),
                         {'id':27,'title':'one','done':False})

    def test_duplicate_ids_cannot_hide_a_record(self):
        value = {'id':12,'title':'one','done':False}
        with self.assertRaises(Failure):
            rows([value, value], 'records')

    def test_mapping_is_explicit_and_cannot_inject_sql(self):
        for value in [None, {}, [], {'table':'tasks;DROP TABLE tasks','id':'id','title':'title','done':'done'}]:
            with self.subTest(value=value), self.assertRaises(Failure):
                mapping(value)

    def test_physical_readback_accepts_an_alternative_schema(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'alternate.db'
            db = sqlite3.connect(path)
            try:
                db.execute('CREATE TABLE entries (entry_id INTEGER, caption TEXT, completed INTEGER)')
                db.execute('INSERT INTO entries VALUES (73, ?, 1)', ('independent title',))
                db.commit()
            finally:
                db.close()
            config = mapping({'table':'entries','id':'entry_id','title':'caption','done':'completed'})
            expected = {73:{'id':73,'title':'independent title','done':True}}
            sqlite_readback(path, expected, config)
            with self.assertRaises(Failure):
                sqlite_readback(path, {73:dict(expected[73], done=False)}, config)

    def test_no_output_created_for_missing_mapping_or_invalid_nonce(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            app = root / 'app'
            app.mkdir()
            (app / 'server.py').write_bytes(b'raise RuntimeError("must not execute")')
            executable = Path(sys._base_executable)
            for nonce, config in [('a'*32, None), ('A'*32, {'table':'tasks','id':'id','title':'title','done':'done'})]:
                with self.subTest(nonce=nonce), self.assertRaises(Failure) as caught:
                    run(app, root/'output', app_python=executable, browser=executable, nonce=nonce, sqlite_mapping=config)
                self.assertEqual(caught.exception.check, 'sqlite-mapping' if config is None else 'grader-nonce')
                self.assertFalse((root/'output').exists())

    def test_candidate_cannot_own_its_grader_output(self):
        with tempfile.TemporaryDirectory() as directory:
            app = Path(directory)
            (app/'server.py').write_bytes(b'raise RuntimeError("must not execute")')
            with self.assertRaises(Failure) as caught:
                run(app, app/'evidence', app_python=Path(sys._base_executable), browser=Path(sys._base_executable),
                    nonce='a'*32, sqlite_mapping={'table':'tasks','id':'id','title':'title','done':'done'})
            self.assertEqual(caught.exception.check, 'grader-paths')
            self.assertFalse((app/'evidence').exists())


if __name__ == '__main__':
    unittest.main()
