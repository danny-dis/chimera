"""Source-only guard: never recreate quarantined fake Java executables in tests.

This regression reads Rust fixture source without executing it. Real transport
assertions must still run separately with explicit, authentic engine roots.
"""
from pathlib import Path
import re
import unittest

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = (
    "crates/ghost-ree/tests/native_failures.rs",
    "crates/ghost-ree/src/native_admission_tests.rs",
)


class NativeFixtureSafetyTests(unittest.TestCase):
    def test_native_fixtures_do_not_write_synthetic_java_executables(self):
        for relative in FIXTURES:
            with self.subTest(path=relative):
                source = (ROOT / relative).read_text(encoding="utf-8")
                # Both original fixtures wrote these tuple entries in an fs::write
                # loop. Detect the unsafe construction without creating its files.
                self.assertNotRegex(
                    source,
                    re.compile(r'\(&java,\s*"bin/(?:java|javac)\.exe",'),
                    "fixture must not construct fake Java executables",
                )

    def test_native_fixtures_require_explicit_read_only_java_prerequisite(self):
        for relative in FIXTURES:
            with self.subTest(path=relative):
                source = (ROOT / relative).read_text(encoding="utf-8")
                self.assertIn("GHOST_REE_TEST_JAVA_HOME", source)
                self.assertNotIn('let java = root.join("java")', source)


if __name__ == "__main__":
    unittest.main()
