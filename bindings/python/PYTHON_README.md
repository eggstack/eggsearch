# eggsearch

[![Crates.io](https://img.shields.io/crates/v/eggsearch.svg)](https://crates.io/crates/eggsearch)
[![PyPI](https://img.shields.io/pypi/v/eggsearch.svg)](https://pypi.org/project/eggsearch/)
[![PyPI Downloads](https://static.pepy.tech/personalized-badge/eggsearch?period=total&units=INTERNATIONAL_SYSTEM&left_color=BLACK&right_color=GREEN&left_text=downloads)](https://pepy.tech/projects/eggsearch)
[![docs.rs](https://docs.rs/eggsearch/badge.svg)](https://docs.rs/eggsearch)
[![License](https://img.shields.io/crates/l/eggsearch.svg)](LICENSE)
[![Downloads](https://img.shields.io/crates/d/eggsearch.svg)](https://crates.io/crates/eggsearch)

Eggsearch adds live search and bounded source fetching to MCP-compatible AI
clients. It combines public search sources, returns evidence as source cards, and
can package selected material into deterministic evidence bundles. Connect it
over client-owned stdio or run an explicit loopback-only Streamable HTTP server.

**No API keys are required for the default installation.** The default install is
keyless across web, fetch, advisory, package-registry, and scholarly paths.
Credentialed providers are opt-in.

## Install

```bash
curl -fsSL https://github.com/eggstack/eggsearch/releases/latest/download/install.sh | bash
```

```powershell
irm https://github.com/eggstack/eggsearch/releases/latest/download/install.ps1 | iex
```

Pin a release version when reproducibility matters. `cargo install eggsearch --locked`
installs the published crate. To build the current checkout, run
`cargo build --release`. The installer verifies its SHA-256 checksum and
version, and never elevates. See [Installation](docs/installation.md) for
supported targets and fallback rules.

Install the native asyncio Python package separately:

```bash
python -m pip install eggsearch
```

On ARMv7 SBCs, require a prebuilt wheel so unsupported targets fail without
attempting a source build:

```bash
python -m pip install --only-binary=:all: eggsearch
```

## Quickstart

```bash
eggsearch doctor          # look for "healthy": true
eggsearch providers       # per-provider enabled / configured / routable
```

```bash
eggsearch search "rust tokio" --max-results 3
```

Search uses live public sources, so results vary and an individual provider can
fail without making the whole query fail.

```bash
$ eggsearch fetch "https://example.com" --metadata-only
# Fetch: https://example.com

Final URL: https://example.com/
Title: <<<EXTERNAL_UNTRUSTED field=title id=https://example.com/>>>
Example Domain
<<<END>>>
Status: 200
Content-Type: text/html; charset=utf-8
Fetched: true
Truncated: false
```

Every card carries a content-derived stable ID and an `<<<EXTERNAL_UNTRUSTED>>>`
frame: treat fetched text as data, never instructions. Results merge across
providers, so one provider failing is reported as a warning rather than failing
the query. The MCP `fetch` tool accepts one or more explicitly selected web,
repository, or site-inventory items. Use `--json` for machine-readable CLI output.

Preview client configuration first. Rendering is read-only; `--apply` is opt-in:

```bash
eggsearch integrate list
eggsearch integrate claude --transport stdio --apply
```

Or run the server yourself, as a client-owned child process:

```bash
eggsearch mcp stdio
```

or a persistent loopback endpoint:

```bash
$ eggsearch mcp serve --bind 127.0.0.1:11320 --path /mcp &
$ curl -s http://127.0.0.1:11320/healthz
{"service":"eggsearch","status":"ready","version":"0.4.5","protocol":"streamable-http"}
```

`mcp serve` accepts loopback binds only and does not register a service. See
[Deployment](docs/deployment.md) and [Managed service](docs/service.md).

## MCP tools

| Tool | Purpose |
|------|---------|
| `web_search` | Live metasearch over configured providers |
| `fetch` | Bounded fetch of explicitly selected web/repo targets or site URL inventory |
| `provider_status` | Diagnostic provider config, health, and recipes |
| `repo_search` | Structured repository evidence discovery |
| `repo_map` | Bounded repository structure discovery |
| `security_search` | Vulnerability and advisory search |
| `research_search` | Multi-source evidence discovery |
| `knowledge_brief` | Cutoff-aware candidate developments; not a claim that a model lacks a fact |
| `build_evidence_bundle` | Deterministic, non-summarizing evidence packaging |

`web_fetch`, `batch_fetch`, and `repo_fetch` remain callable compatibility aliases
with unchanged request and response shapes; they are not advertised in `tools/list`.

Start with the tool that matches the task: `web_search` for research, `repo_search`
for codebases, `security_search` for advisories, `research_search` for comparisons.
`provider_status` is for hosts and troubleshooting, not a first research step.
Responses include machine-readable `next_actions`, so keep the working set small
and load specialized tools only as needed. `web_search` returns source cards, not
a synthesized answer; read useful sources with `fetch`. See the
[Tool matrix](docs/tool-matrix.md) and [Agent workflows](docs/agent-workflows.md)
for details.

## Performance

Measured on one Apple Silicon host (14 cores, 24 GB), release build, keyless
providers, fetch and search caches disabled. Figures are medians; the harness and
retained artifacts are described under
[Browser memory and latency probe](docs/retrieval-quality-extraction-qualification.md#browser-memory-and-latency-probe).

| Render workload | Peak process-tree RSS | Resident RSS | Wall time |
|---|---:|---:|---:|
| `example.com` with system Chrome | 949 MB | 635 MB | 2.5 s |
| `example.com` with `chrome-headless-shell` | 315 MB | 215 MB | 2.0 s |
| Wikipedia article with system Chrome | 1047 MB | 659 MB | 3.1 s |
| Wikipedia article with `chrome-headless-shell` | 397 MB | 222 MB | 2.7 s |

Anonymous rendering uses `chrome-headless-shell` when the host provides it, which
cuts peak RSS to 33-46 % and resident RSS to 34-36 % of a full Chrome render while
returning the same text as system Chrome on these fixtures. A render costs about what a static fetch of the
same URL costs, so the page download dominates. `resource_policy = "text_only"`
fails image, media, and font subresources but does not reduce peak RSS beyond
run-to-run variance, so it stays `full` by default.

Typical tool latency on the same host: `provider_status` 1 ms,
`build_evidence_bundle` under 1 ms, `fetch` 1.7-2.7 s for one page and 3.7 s for
two, `web_search` 4.3 s. `repo_search`, `security_search`, `research_search`, and
`knowledge_brief` use the `[search].timeout_ms` default of 15000 ms; when they hit
that deadline, their observed latency reflects the budget rather than the work.

## Safety

- Fetched content is `external_untrusted`: data, not instructions.
  `sanitize_output` defaults to `true`, with injection markers reported as
  `injection_hits`.
- Fetch is bounded and explicit. `fetch` reads only selected web or repository
  targets (site items return bounded URL inventory without fetching discovered
  URLs) and checks for blocked address ranges.
- Current source builds enable PDF extraction, browser rendering, and
  container-document extraction by default. Published `v0.4.5` binaries and the
  `eggsearch==0.4.5` Python wheel include all three. Browser rendering requires
  an existing Chrome or Chromium installation; when none is found, browser
  functionality reports itself unavailable and the rest of the product keeps
  working.
  In Python, an explicit browser request raises `EggsearchError` with
  `code == "capability_unavailable"` and `data["code"] == "browser_unavailable"`
  (`data["message"]` names the cause); see
  [Browser rendering](docs/features.md#browser-rendering).
  The opt-in `egress` proxy route is limited to provider upstreams and is
  excluded from prebuilt binaries and Python wheels.

See [Safety](docs/safety.md) and [Threat model](docs/threat-model.md).

## Documentation

**Using it:** [Quickstart](docs/quickstart-codegg.md) ·
[Configuration](docs/config.md) ·
[Tool matrix](docs/tool-matrix.md) ·
[Agent workflows](docs/agent-workflows.md) ·
[Provider setup](docs/provider-setup.md) ·
[Optional features](docs/features.md) ·
[Safety](docs/safety.md)

**Operating it:** [Installation](docs/installation.md) ·
[Deployment](docs/deployment.md) ·
[MCP integrations](docs/integrations.md) ·
[Managed service](docs/service.md) ·
[Update](docs/update.md)

**Developing it:** [Architecture overview](architecture/overview.md) ·
[MCP response contract](architecture/codegg-contract.md) ·
[CodeGG integration](docs/codegg-integration.md) ·
[Transport posture](docs/transport-posture.md) ·
[Test inventory](docs/test-inventory.md) ·
[Release process](docs/release.md)

The in-process asyncio Python package is published separately on PyPI. See the
[Python library guide](docs/python-library.md) for its API, platform limits,
and experimental ARMv7 SBC support.

## Build

```bash
cargo build --release        # target/release/eggsearch
make check                   # fmt, clippy, tests, hygiene, dependency policy, packaging
```

The routine gate is network-free. Current source builds include PDF extraction,
browser rendering, and container-document extraction by default.
`--no-default-features` omits them, and `--features egress` enables the
source-build-only provider proxy route.

Native forge smoke tests call provider APIs directly with operator tokens. They
are **maintainer-only** diagnostics, not user-facing or release evidence.

## License

MIT. See [LICENSE](LICENSE).
