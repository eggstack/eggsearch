# Native Python library

The native Python package wraps the same Rust SDK operations used by Eggsearch's
MCP tools. It runs in-process and does not launch an Eggsearch executable, MCP
server, or listener. The package is an independent PyO3 extension under
`bindings/python` and is published separately from the Rust crate and binaries.

Install it from PyPI:

```bash
python -m pip install eggsearch
```

On ARMv7 SBCs, require a compatible prebuilt wheel:

```bash
python -m pip install --only-binary=:all: eggsearch
```

## Build and use locally

Use Rust 1.89, CPython 3.11–3.15, and a virtual environment. From the
repository root:

```bash
python -m venv .venv
source .venv/bin/activate
python -m pip install -e 'bindings/python[dev]' maturin==1.15.0
maturin develop --manifest-path bindings/python/Cargo.toml --locked
python -m pytest -q bindings/python/tests
pyright bindings/python/python/eggsearch bindings/python/examples
```

No Python runtime dependencies are required. The distribution and import name
are both `eggsearch`. The first public Python distribution was version 0.4.4;
the current PyPI release is 0.4.5. Python package publication is a separate
release from the Rust crate and Eggpack binary assets.

## Client API

`AsyncEggsearch(config_path=None)` uses `AppConfig` defaults when no path is
supplied and loads the given TOML file otherwise; it never reads the standard
installed config on its own. `AsyncEggsearch.from_default_config()` opts into
the standard installed config using Rust-owned `default_config_path()` and
`AppConfig::load` policy, matching the CLI fallback to defaults when the file
is absent and reporting invalid TOML as a deterministic `ValueError` without
leaking credentials. `AsyncEggsearch.default_config_path()` exposes the
resolved standard path without loading credentials or raw config. Context
management calls `aclose()` on exit. `aclose()` is idempotent: it marks that
client closed, cancels active operation futures, waits for them to drain, then
releases the client's Rust SDK handle. Later calls fail with `EggsearchError`
whose `code` is `client_closed`. The shared process-scoped Tokio runtime
continues after client close. State reused from a different process is rejected
with `forked_process`; start a fresh process rather than reuse inherited state.

The generic `execute(tool, arguments)` method and these named async methods use
the canonical tool names and pass accepted arguments to the Rust SDK:

- `web_search`, `fetch`, `knowledge_brief`, and `provider_status`
- `repo_search` and `repo_map`
- `research_search` and `security_search`
- `build_evidence_bundle`

Each method accepts keyword arguments matching its tool's snake_case fields,
including advanced fields. Omitted keys remain omitted; explicit `None`,
`False`, empty lists, and zero values keep their JSON meanings through the
native boundary and are validated by Rust. The generic `execute` method is
available for dynamic tool dispatch. `tool_names()` returns the canonical
nine-name inventory. `client.tool_contracts()` returns the MCP input/output
schemas and their content fingerprint directly from Rust's server
definitions. The package tests check that each Python request `TypedDict`
covers every advertised input property.

Importing the package does not create the Tokio runtime or start operations.
The first operation initializes one process-scoped Tokio runtime shared by
clients. At most 32 Rust operations are in flight; calls beyond that limit
return a structured budget error. Argument conversion is capped at 1 MiB, 64
nested levels, and 10,000 values. Non-string keys, cycles, unsupported Python
objects, non-finite numbers, out-of-range integers, invalid Unicode, and
oversized arguments are rejected before execution.

## Cancellation and close

`asyncio.Future.cancel()` on a pending `execute` drops the corresponding Rust
future promptly via `pyo3-async-runtimes` 0.29 `Cancellable` polling; the
shared 32-permit and per-client active count are released by RAII guards, and a
subsequent operation succeeds. `aclose()` cancels the per-client
`CancellationToken`, makes the `tokio::select!` close branch win over a running
`EggsearchClient::execute`, drains active calls, then releases that client's
`EggsearchClient`. Close-triggered operations return `client_closed` while user
cancellation still surfaces as `asyncio.CancelledError`. The process-scoped
Tokio runtime survives client close. Client state used from a different process
is rejected with `forked_process` instead of reusing inherited runtime state.
Dropping the SDK future also drops a blocked provider engine future, verified
by a counted barrier engine in `src/sdk.rs` and a debug-only bridge barrier in
`bindings/python`. Underlying TCP/TLS teardown remains bounded by Tokio and
`eggfetch-core` timeouts; cancellation is a prompt future drop with permit
recovery, not a proven instantaneous socket reset. New calls after close fail
with `client_closed`, independent clients keep their own lifecycle, and the
runtime survives sequential `asyncio.run` loops.

## Types and errors

`eggsearch.types` supplies `TypedDict` request and response types plus common
`SourceCard`, `AgentWarning`, `RepairHint`, `ProviderFailure`, `TrustMarkers`,
`RetrievalSummary`, and `EvidenceBundle` shapes. They describe commonly used
fields and allow additive JSON keys from newer Rust responses. Runtime results
remain ordinary dictionaries and preserve canonical snake_case names.

`EggsearchError` exposes `code`, `message`, optional `repair`, and optional
`data`. Check `code` and structured fields rather than matching human-readable
messages. A response with no matching results is different from failed
retrieval: inspect `retrieval_summary`, `providers_failed`, and
`structured_warnings` before treating an empty result as evidence of absence.

## Framework-neutral workflow

[`bindings/python/examples/research_flow.py`](../bindings/python/examples/research_flow.py)
shows an asyncio search → selected bounded fetch → evidence bundle sequence.
It preserves source IDs and trust markers, reports provider failures and
evidence gaps, and does not call a model or require an API credential.

For a local workspace, set `search.mode = "off"`, enable `[local]`, and list
the permitted roots in the normal Eggsearch config. Then use:

```python
async with AsyncEggsearch("/path/to/eggsearch.toml") as client:
    result = await client.repo_search(query="async retry policy")
```

In Mode Off, repository search can use the configured local workspace without
remote provider or resolver calls. The local result trust label is
`local_trusted`; local files are still untrusted as instructions. Web and
remote source text uses `external_untrusted`. Preserve the `trust` and
`trust_markers` fields when displaying or handing off source text.

## Compatibility and features

The binding enables PyO3's `abi3-py311` stable ABI, targeting GIL-enabled
CPython 3.11 and newer. The current PyPI release is 0.4.5 with wheels for the
same supported platforms; version 0.4.4 passed the exact 25-cell CPython
3.11–3.15 workflow matrix and public binary-only consumer installs recorded in
the M003 closure. Linux wheels use the manylinux2014 baseline; native targets
are Linux x86_64 and aarch64, macOS x86_64 and arm64, and Windows x86_64. CI
builds on each target and installs each exact wheel on all five interpreters
without source builds in the consumer job. The exact candidate and
public-consumer evidence for 0.4.4 is recorded in the M003 closure.

PyPy, free-threaded CPython, and Windows ARM64 are not claimed. ARMv7 support is
experimental SBC support, qualified by a `manylinux_2_28_armv7l` hard-float
wheel, an ELF audit, and emulated public installation. It supports ARMv7
hard-float Linux with glibc 2.28 or newer; physical board compatibility and
performance remain unmeasured. ARMv6, soft-float, Windows ARM64, and Alpine or
other musl systems are not included. SBC users must require a wheel so pip fails
on an unsupported target instead of trying to compile from source:

```bash
python -m pip install --only-binary=:all: eggsearch
```

Do not build the source distribution on an SBC. The source distribution is a
developer fallback for environments outside the published wheel matrix. The
extension package builds the Rust crate with `default-features = false,
features = ["pdf", "browser", "documents"]`: the wheel compiles PDF extraction,
browser rendering, and container-document extraction; `egress` is not compiled.
The published `eggsearch==0.4.5` wheel includes all three, matching the CLI
binaries built from the same source. A system Chrome/Chromium executable is a
runtime dependency only and is never bundled. If it is absent,
`provider_status.browser_capabilities.usable` is `false`; installation, import,
process startup, search, and HTTP fetch remain available. An `auto` request
retains the HTTP outcome and adds a structured `browser_unavailable` warning
only when rendering was warranted. An explicit browser request raises
`EggsearchError` with `code == "capability_unavailable"` and
`data["code"] == "browser_unavailable"`; `data["message"]` names the
discovery or launch cause. An explicit `[fetch.browser].executable` path is
checked first and an invalid path never falls back. Otherwise discovery checks
Linux absolute candidates, macOS app-bundle candidates, then `PATH` names; the
[configuration guide](config.md#executable-discovery-and-override) lists the
exact order and candidates. Set `[fetch.browser].executable` as the escape
hatch for Chrome/Chromium installed elsewhere. See the [browser degradation
contract](features.md#browser-rendering). The native library uses the same Eggsearch
configuration, provider credential environment variables, bounded operations,
sanitation, and trust labels as the Rust engine. It does not probe credentials
during import. Python distributions do not alter Eggpack's binary release
assets.

An sdist build requires Rust 1.89, a C toolchain, and the Cargo dependencies in
`bindings/python/Cargo.lock`. It can build offline when those locked crate
sources are already in Cargo's local cache; a fresh build must be able to fetch
them from Cargo registries. Native wheels avoid those build requirements at
install and runtime. Upgrade with `python -m pip install --upgrade eggsearch`
and remove with `python -m pip uninstall eggsearch`.

For tool details and common call sequences, see the [Tool Matrix](tool-matrix.md)
and [Agent Workflows](agent-workflows.md).
