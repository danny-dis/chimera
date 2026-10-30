"""Fault-injection tests for real grader control paths, not app qualification."""
from contextlib import nullcontext
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import MagicMock, patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
from task_app_grader import run
from task_app_grader.browser import Browser
from task_app_grader.protocol import Failure


class UncertaintyTests(unittest.TestCase):
    def browser(self):
        browser = Browser(Path(sys.executable), Path.cwd())
        browser.timeout_error = TimeoutError
        browser.page = MagicMock()
        browser.expect = MagicMock()
        return browser

    def test_reload_timeout_is_infrastructure_not_product_failure(self):
        browser = self.browser()
        nonce = 'a' * 32
        record = {'id':1, 'title':nonce + ' browser <img src=x onerror="window.__graderInjected=1">', 'done':False}
        browser.page.reload.side_effect = TimeoutError('navigation did not finish')
        with patch('task_app_grader.browser.observed', side_effect=[{1:record}, {1:dict(record, done=True)}]):
            with self.assertRaises(Failure) as caught:
                browser.exercise('http://127.0.0.1:1', nonce)
        self.assertEqual(caught.exception.status, 'infrastructure_failure')
        self.assertEqual(caught.exception.check, 'browser-navigation')

    def test_restart_navigation_timeout_is_infrastructure_not_product_failure(self):
        browser = self.browser()
        browser.fresh_context = MagicMock()
        browser.page.goto.side_effect = TimeoutError('navigation did not finish')
        with self.assertRaises(Failure) as caught:
            browser.resume('http://127.0.0.1:1', {'id':1, 'title':'task', 'done':True})
        self.assertEqual(caught.exception.status, 'infrastructure_failure')
        self.assertEqual(caught.exception.check, 'browser-navigation')

    def test_secondary_errors_cannot_clear_cleanup_uncertainty(self):
        for secondary in ['browser', 'pin']:
            with self.subTest(secondary=secondary), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                app = root / 'app'
                app.mkdir()
                (app / 'server.py').write_bytes(b'raise RuntimeError("must not execute")')

                class BrokenService:
                    def __init__(self, *unused):
                        pass
                    def __enter__(self):
                        raise Failure('process-cleanup', 'injected ownership uncertainty', 'unknown')
                    def __exit__(self, *unused):
                        pass

                class BrokenBrowser:
                    def __init__(self, *unused):
                        pass
                    def __enter__(self):
                        return self
                    def __exit__(self, *unused):
                        if secondary == 'browser':
                            raise RuntimeError('secondary browser teardown failure')

                context = patch('task_app_grader.runner.check_pin', side_effect=ValueError('secondary checker drift')) if secondary == 'pin' else nullcontext()
                with context:
                    result = run(app, root / 'evidence', app_python=Path(sys.executable), browser=Path(sys.executable),
                                 nonce='a' * 32, sqlite_mapping={'table':'tasks','id':'id','title':'title','done':'done'},
                                 service_factory=BrokenService, browser_factory=BrokenBrowser)
                self.assertFalse(result['passed'])
                self.assertTrue(result['unknown_effect'])
                self.assertEqual(result['status'], 'unknown')


if __name__ == '__main__':
    unittest.main()
