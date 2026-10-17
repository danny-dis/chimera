"""Synthetic wrong-method/CIL binding regressions; not live-program qualification."""
import copy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
from ree_fixture_metadata import read_fixture_methods
from ree_artifact_checks import validate_fixture_members
from test_ree_artifact_metadata import tiny_managed_fixture


class MemberIdentityChecks(unittest.TestCase):
    def test_method_name_token_owner_rva_header_and_mvid_substitutions_fail(self):
        contents = tiny_managed_fixture()
        original = read_fixture_methods(contents)
        methods = []
        for token, record in original.items():
            methods.append({**record, 'token': token, 'body': {'status': 'present', **record}})
        mvid = methods[0]['mvid']
        base = {'methods': methods, 'module': {'mvid': mvid}, 'identity_scope': {'requires_mvid': mvid}}
        self.assertEqual(validate_fixture_members(base, contents)['cil_methods_checked'], 2)
        mutations = [('name', 'Other'), ('token', '0x060000ff'), ('declaring_type', 'Other.Owner'),
                     ('rva', 0x1234), ('file_offset', 0x251), ('il_size', 2), ('il_sha256', '0' * 64),
                     ('header_format', 'fat'), ('mvid', '00000000-0000-0000-0000-000000000000')]
        for field, replacement in mutations:
            n = copy.deepcopy(base)
            if field == 'mvid':
                n['module']['mvid'] = replacement
                n['identity_scope']['requires_mvid'] = replacement
            elif field in ('file_offset', 'il_size', 'il_sha256', 'header_format'):
                n['methods'][0]['body'][field] = replacement
            else:
                n['methods'][0][field] = replacement
            with self.subTest(field=field), self.assertRaises(RuntimeError):
                validate_fixture_members(n, contents)


if __name__ == '__main__':
    unittest.main()
