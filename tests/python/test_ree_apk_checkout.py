"""The pinned upstream byte inventory must survive Windows Git checkout."""
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def test_vendor_files_disable_git_text_conversion():
    result = subprocess.run(
        ["git", "-C", str(ROOT), "check-attr", "text", "--", "third_party/apk-reverse/scripts/apk_diff.py"],
        capture_output=True, text=True, check=True, timeout=30,
    )
    assert result.stdout.strip() == "third_party/apk-reverse/scripts/apk_diff.py: text: unset"
