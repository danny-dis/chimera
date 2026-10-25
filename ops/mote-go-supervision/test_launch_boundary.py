import ast
from pathlib import Path
import unittest


class LaunchBoundaryTest(unittest.TestCase):
    def test_admission_precedes_lock_and_spawn(self):
        tree = ast.parse(Path('run_factory.py').read_text())
        main = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'main')
        guards = [n.lineno for n in ast.walk(main) if isinstance(n, ast.Call)
                  and isinstance(n.func, ast.Name) and n.func.id == 'admit']
        self.assertEqual(len(guards), 1, 'Launcher bypasses dispatch freshness/cap admission')
        locks = [n.lineno for n in ast.walk(main) if isinstance(n, ast.Call)
                 and isinstance(n.func, ast.Attribute) and n.func.attr in ('open', 'OwnedProcess')]
        self.assertLess(guards[0], min(locks))


if __name__ == '__main__':
    unittest.main(verbosity=2)
