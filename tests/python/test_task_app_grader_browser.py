"""Trusted-local browser acceptance; opt in with an explicit native browser."""
import os
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
from task_app_grader import run


@unittest.skipUnless(os.environ.get('GHOST_TASK_GRADER_BROWSER'), 'explicit browser qualification required')
class BrowserGraderTests(unittest.TestCase):
    def test_real_browser_refuses_noop_submit_despite_working_api_and_html(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            app = root / 'app'
            shutil.copytree(ROOT / 'examples/task-tracker/templates', app)
            path = app / 'index.html'
            html = path.read_text(encoding='utf-8')
            start = html.index('form.onsubmit=async event =>')
            end = html.index('\n', start)
            path.write_bytes((html[:start] + 'form.onsubmit=event => event.preventDefault();' + html[end:]).encode('utf-8'))
            result = run(app, root / 'evidence', app_python=Path(sys._base_executable),
                         browser=Path(os.environ['GHOST_TASK_GRADER_BROWSER']), nonce='a' * 32,
                         sqlite_mapping={'table': 'tasks', 'id': 'id', 'title': 'title', 'done': 'done'})
            self.assertFalse(result['passed'])
            self.assertEqual(result['status'], 'application_failure')
            self.assertEqual(result['failed_check'], 'ui-create')


if __name__ == '__main__':
    unittest.main()
