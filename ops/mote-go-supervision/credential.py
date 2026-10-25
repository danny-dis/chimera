"""Public credential boundary; private sealed adapters are not versioned."""
import os


def load_key():
    value = os.environ.get("INCEPTION_API_KEY")
    if not value:
        raise RuntimeError("Existing provider credential is not configured")
    return value
