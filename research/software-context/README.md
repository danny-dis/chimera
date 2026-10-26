# Software-context engineering diagnostic

This is an **authored engineering diagnostic, not independent scientific truth**.
It tests complete retrieval of code guards, not whether generated software works,
security completeness, model readiness, or an unseen improvement. There is one
split; no heldout, statistical, or automatic-adoption claim is made.

## Prepare

From the repository root, using only Python's standard library:

```text
python -B research/software-context/prepare.py --packet research/software-context/authored-packet.json --output <new-benchmark-root>
```

The public API is `prepare(packet: pathlib.Path, output: pathlib.Path) -> dict`.
It returns the same deterministic receipt written to `provenance.json`.

The duplicate-key-free packet has exactly these fields:

- `schema_version`: integer `1` (not a boolean).
- `sources`: nonempty registered-protocol source records with `id`, `path`, `text`,
  and lowercase `sha256:`-tagged UTF-8 text `digest`. Paths are descriptive labels;
  preparation does not open those paths or execute supplied source text.
- `queries`: nonempty records with `id`, `family`, `cohort`, `query`, and
  `obligations`. At least one positive and one negative query are required.
  Obligations have exactly `source_id`, `start_byte`, `end_byte`, using nonempty,
  half-open UTF-8 byte intervals, not character indices.
- `baseline`: the registered six-field candidate configuration.
- `candidates`: one to sixteen distinct predefined six-field configurations,
  none equal to the baseline.
- `provenance`: exactly `kind` (`authored-software-fixture` or
  `reviewed-software-source`) and a nonempty `description`. These are supplied
  provenance statements, not independent verification of their authenticity.

Configuration fields are `case_sensitive`, `path_weight`, `body_weight`,
`min_match_score`, `chunk_bytes`, and `overlap_bytes`. Existing protocol limits
and validation are reused. Duplicate IDs/obligations, unknown fields, floats,
bad digests, split UTF-8 boundaries, and malformed values are rejected.

Each query's required interval union must fit within 512 bytes, including one
newline separator between disconnected intervals. Overlapping/adjacent intervals
in the same source are merged before this feasibility check. This proves a
feasible evidence packing exists, not that any predefined configuration finds it.
Every configuration also passes the existing ranker's workload-amplification guard.
All generated payloads must fit the native 4 MiB file bound before output creation.

Preparation admits all data before creating its exclusive output directory. Existing
outputs, dangling output links, aliases, and packet/output overlap are refused.
It writes `benchmark.json`, `baseline.json`, `search-space.json`, and byte-identical
registered `ranker.py`, `evaluator.py`, `protocol.py`. The separate read-only
`provenance.json` pins those six files and the original packet; it is deliberately
not embedded in the native benchmark manifest. Read-only mode is a cooperative
safety measure, not tamper-proof storage or hostile-user isolation.

## Authored fixture

`authored-packet.json` contains three executable Python guard implementations:
output collision/overlap admission, duplicate JSON-key rejection, and UTF-8 byte
span bounds/boundary checks. Three filename-matching prose decoys compete with
those implementations. A fourth question asks for absent OAuth refresh-token
rotation, so selecting any context is a false positive. Required spans and the
path-heavy small-chunk baseline versus two body-only configurations are authored
and predefined, not independently adjudicated labels or a discovery claim.

## Native campaign verification

Use an existing, separately source-bound executable; no build is performed:

```text
python -B scripts/verify_research_software_context.py --binary <ghost-research.exe> --binary-sha256 <lowercase-hex-or-sha256-tag> --benchmark-root <prepared-root> --output <new-verification-root> --allow-trusted-local
```

The SHA-256 pin is required. The verifier validates the exact prepared root,
provenance hashes, registered scripts, configuration schedule, interval feasibility,
and workload before creating output. Explicit trusted-local acknowledgement is
required: process supervision is **not** a hostile-code sandbox. A binary hash
alone does not bind historical Cargo sources; callers must separately use their
controlled-build/source-binding evidence (the parent integration supplies this).

The verifier executes actual native `init`, `status`, `run`, and `export` commands
in a fresh store, verifies matching reproduction, and requires
`adoption_eligible: false` and no confirmation split. It independently launches the
registered ranker and evaluator against each native trial's frozen benchmark and
configuration, reconciling full selections and scores for the baseline, every
candidate, and reproduction. Exported and status reports must equal the run report.

A separate fresh-store all-abstention control uses thresholds `1000000` and
`999999` to produce equal scores and verify baseline retention. It never changes
the supplied baseline or provenance. The final checks read back all original and
copied inputs and the executable pin. Every command retains stdout/stderr and
arguments and process receipts in `receipt.json`; native commands have 120-second limits and independent
scripts 30-second limits. They reuse the existing bounded capture helper's 8 MiB
per-stream retention limit. On abnormal termination, parent termination does not
establish descendant cleanup: effects remain unknown and no automatic replay is
allowed. Incomplete receipts remain `running`, not `passed`.

## Tests

```text
python -B -m unittest discover -s tests/python -p test_software_context.py -v
```

Tests explicitly place temporary data in the active Charlie profile's scratch
folder on this Windows host, rather than trusting the inherited system-temp setting.
The real symlink collision test is skipped when Windows lacks symlink privileges.
