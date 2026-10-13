"""Source guards for the Windows CI linker environment, not hosted CI proof."""
from pathlib import Path
import unittest

WORKFLOW = Path(__file__).resolve().parents[2] / '.github' / 'workflows' / 'ci.yml'

class WindowsLinkerConfiguration(unittest.TestCase):
    def test_linker_is_discovered_in_the_installed_msys2_environment(self):
        source = WORKFLOW.read_text(encoding='utf-8')
        configure = source.split('- name: Configure Windows GNU linker', 1)[1].split('- name:', 1)[0]
        self.assertIn('shell: msys2 {0}', configure)
        self.assertIn('command -v gcc', configure)
        self.assertIn('cygpath -m', configure)
        self.assertNotIn('C:/msys64/', configure)
        self.assertIn('CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=', configure)
        self.assertIn('test -f', configure)

    def test_windows_tool_probe_uses_the_same_environment(self):
        source = WORKFLOW.read_text(encoding='utf-8')
        probe = source.split('- name: Verify Windows GNU tools', 1)[1].split('- name:', 1)[0]
        self.assertIn('shell: msys2 {0}', probe)
        for tool in ('gcc --version', 'as --version', 'dlltool --version'):
            self.assertIn(tool, probe)

if __name__ == '__main__':
    unittest.main()
