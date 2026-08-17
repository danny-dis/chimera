# Ghost Factory

**Ghost Factory** is ATHENA's general-purpose, polyglot, universal builder. It is designed to "build anything" in any language (C, C++, Rust, Go, Java, Python, Web) for any platform (Windows, Linux, macOS, Docker, ISO, firmware). It can also "Athena-ify" or "ghost-ify" any GitHub repository.

This repository is a **scaffolded structure** for the Ghost Factory. It provides the foundational directory layout and core files to begin development.

## Project Structure

```
ghost_factory/
├── __init__.py                    # Ghost Factory package initializer
├── main.py                        # Main entry point for CLI and API
├── modes/                         # Operational modes
│   ├── __init__.py
│   └── build_engine.py            # BUILD mode implementation
├── shared/                        # Shared infrastructure
│   ├── __init__.py
│   └── base_factory.py            # BaseFactory class for shared services
└── toolchains/                    # Language/toolchain definitions
    ├── __init__.py
    └── python.yaml                # Example toolchain for Python
└── build_context/                 # Build state management
    ├── __init__.py
    └── context.py                 # BuildContext class
```

## Getting Started

### Prerequisites

* Python 3.11+
* Poetry (recommended for dependency management)
* Docker (for sandboxed builds)

### Installation

1. Navigate to the Ghost Factory directory:
   ```bash
   cd /c/Users/pc/Documents/projects/ghost_factory
   ```

2. Install dependencies:
   ```bash
   poetry install
   ```

### Running the Ghost Factory

#### CLI Mode

```bash
# Run in BUILD mode
python main.py --mode BUILD --name my_project --language python

# Run in TRANSLATE mode
python main.py --mode TRANSLATE --from_lang python --to_lang javascript
```

#### API Mode

```python
from ghost_factory.main import GhostFactory

factory = GhostFactory()

# Build a new project
spec = {
    "name": "my_project",
    "language": "python",
    "description": "A new Python project"
}
report = factory.build(spec)
print(report)
```

## Implemented Features

* **BUILD Mode:**
  * Core scaffolding logic
  * Build context management
  * Event publishing and metric recording via `BaseFactory`
  * Placeholder for toolchain selection and execution

* **Shared Infrastructure:**
  * `BaseFactory` class for shared services (SMS/Lattice integration, event bus, metrics)
  * Logging and error handling

## Next Steps

1. **Implement Toolchain Registry:**
   * Create a registry to dynamically load toolchain definitions from the `toolchains/` directory.
   * Implement the `_select_toolchain` method in `BuildEngine` to use this registry.

2. **Enhance BuildEngine:**
   * Implement real scaffolding logic (e.g., using `cookiecutter` templates).
   * Implement real code generation (e.g., using LLMs or templates).
   * Implement real test runners and packaging logic.

3. **Implement Other Modes:**
   * TRANSLATE, REVERSE, FORK, CONTRIBUTE, IMPROVE modes.

4. **Integrate with ATHENA:**
   * Register the Ghost Factory as an ATHENA addon.
   * Integrate with the ATHENA skill registry and event bus.

5. **Add Documentation:**
   * Write `SPECIFICATION.md`, `ARCHITECTURE.md`, and `MILESTONES.md`.

## References

* [ATHENA Overview](../ATHENA.md)
* [Dark Factory Specification](../Dark%20Factory.md) (complementary specialized builder)
* [Lattice Documentation](../Lattice.md) (state and provenance store)

---

**Status:** This is a scaffolded structure. The Ghost Factory is ready for development.