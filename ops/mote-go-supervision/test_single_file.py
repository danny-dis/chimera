import ast
from pathlib import Path
import unittest


class SingleFileBoundaryTests(unittest.TestCase):
    def test_declared_output_and_bounded_iterations_reach_runtime(self):
        tree = ast.parse(Path('factory_mote_worker.py').read_text())
        calls = [n for n in ast.walk(tree) if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == 'run_mote']
        self.assertEqual(len(calls), 1)
        keywords = {n.arg: ast.unparse(n.value) for n in calls[0].keywords}
        self.assertIn('output_file', keywords, 'Single-file output not declared to native runner')
        self.assertIn('iterations', keywords)
        self.assertIn('4', keywords['iterations'])
        runtime = ast.parse(Path('mote_runtime.py').read_text())
        function = next(n for n in runtime.body if isinstance(n, ast.FunctionDef) and n.name == 'run_mote')
        self.assertIn('output_file', [n.arg for n in function.args.kwonlyargs])
        self.assertTrue(any(isinstance(n, ast.Subscript) and ast.unparse(n) == "manifest['output_file']" for n in ast.walk(function)))


if __name__ == '__main__':
    unittest.main(verbosity=2)
