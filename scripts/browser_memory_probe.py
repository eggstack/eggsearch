import argparse
import datetime
import json
import os
import platform
import queue
import re
import secrets
import statistics
import subprocess
import sys
import tempfile
import threading
import time
import tomllib
from pathlib import Path


PROBE = "browser_memory_probe"
PROBE_VERSION = "1"
SCHEMA_VERSION = 1
PROTOCOL_VERSION = "2024-11-05"
REPOSITORY_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_FIXTURES = (
    "https://example.com/",
    "https://en.wikipedia.org/wiki/Chromium_(web_browser)",
    "https://react.dev/learn",
)
OVERRIDE_KEY = re.compile(r"[A-Za-z0-9_-]+")
OVERRIDE_TOKEN = re.compile(r"[A-Za-z0-9_.:/+-]+")
RESERVED_OVERRIDES = {"executable", "enabled", "policy", "idle_timeout_ms"}


class ProbeError(Exception):
    pass


class BackendUnavailable(ProbeError):
    pass


def backend_argument(value):
    label, separator, executable = value.partition("=")
    label = label.strip()
    executable = executable.strip()
    if not separator or not label or not executable:
        raise argparse.ArgumentTypeError(
            "--backend must be LABEL=system or LABEL=/absolute/executable"
        )
    if executable == "system":
        return (label, "system")
    path = Path(executable).expanduser()
    if not path.is_absolute():
        raise argparse.ArgumentTypeError(
            f"--backend {label}: executable must be an absolute path or 'system'"
        )
    return (label, str(path))


def override_argument(value):
    key, separator, raw = value.partition("=")
    key = key.strip()
    raw = raw.strip()
    if not separator or not OVERRIDE_KEY.fullmatch(key):
        raise argparse.ArgumentTypeError(
            "--config-override must be KEY=VALUE with a plain TOML key"
        )
    if key in RESERVED_OVERRIDES:
        raise argparse.ArgumentTypeError(
            f"--config-override cannot set {key}; use the dedicated option"
        )
    try:
        parsed = tomllib.loads(f"value = {raw}")["value"]
    except tomllib.TOMLDecodeError:
        if not OVERRIDE_TOKEN.fullmatch(raw):
            raise argparse.ArgumentTypeError(
                f"--config-override {key}: value is neither TOML nor a bare token"
            ) from None
        parsed = raw
    if parsed is None or isinstance(parsed, dict):
        raise argparse.ArgumentTypeError(
            f"--config-override {key}: value must be a scalar or an array"
        )
    if isinstance(parsed, (datetime.datetime, datetime.date, datetime.time)):
        parsed = parsed.isoformat()
    return (key, parsed)


def parse_arguments():
    parser = argparse.ArgumentParser(
        description="Opt-in browser memory and latency probe for the eggsearch fetch path"
    )
    parser.add_argument(
        "--backend",
        action="append",
        required=True,
        type=backend_argument,
        metavar="LABEL=EXECUTABLE",
        help="repeatable; use LABEL=system to delegate discovery",
    )
    parser.add_argument(
        "--fixture",
        action="append",
        default=None,
        metavar="URL",
        help="repeatable; defaults to example.com, the Chromium article, and react.dev/learn",
    )
    parser.add_argument("--repeat", type=int, default=3)
    parser.add_argument("--out", required=True, metavar="PATH")
    parser.add_argument("--binary", default="target/debug/eggsearch")
    parser.add_argument(
        "--config-override",
        action="append",
        default=None,
        type=override_argument,
        metavar="KEY=VALUE",
        help="repeatable; each value is written under [fetch.browser] as TOML",
    )
    parser.add_argument("--idle-timeout-ms", type=int, default=300000)
    parser.add_argument("--post-response-wait-ms", type=int, default=2000)
    parser.add_argument("--sample-interval-ms", type=int, default=50)
    parser.add_argument("--fetches-per-run", type=int, default=2)
    parser.add_argument("--call-timeout-ms", type=int, default=60000)
    parser.add_argument("--reference-backend", default=None)
    parser.add_argument("--ratio-gate", type=float, default=0.60)
    args = parser.parse_args()

    if args.repeat < 1:
        parser.error("--repeat must be at least 1")
    if args.fetches_per_run not in (1, 2):
        parser.error("--fetches-per-run must be 1 or 2")
    if args.sample_interval_ms < 1:
        parser.error("--sample-interval-ms must be positive")
    if args.idle_timeout_ms < 1:
        parser.error("--idle-timeout-ms must be positive")
    if args.post_response_wait_ms < 0:
        parser.error("--post-response-wait-ms must not be negative")
    if args.call_timeout_ms < 1000:
        parser.error("--call-timeout-ms must be at least 1000")
    if args.ratio_gate <= 0:
        parser.error("--ratio-gate must be positive")

    labels = [label for label, _ in args.backend]
    if len(set(labels)) != len(labels):
        parser.error("--backend labels must be unique")
    args.reference_backend = args.reference_backend or labels[0]
    if args.reference_backend not in labels:
        parser.error(f"--reference-backend must name one of: {', '.join(labels)}")

    if platform.system() == "Windows":
        parser.error(
            "process-tree RSS sampling has no portable Windows equivalent; this probe supports macOS and Linux"
        )

    out = Path(args.out).expanduser()
    if out.resolve().is_relative_to(REPOSITORY_ROOT):
        parser.error("--out must name a path outside the repository working tree")

    binary = Path(args.binary).expanduser().resolve()
    if not binary.is_file() or not os.access(binary, os.X_OK):
        parser.error(f"--binary does not identify an executable file: {binary}")

    overrides = args.config_override or []
    keys = [key for key, _ in overrides]
    if len(set(keys)) != len(keys):
        parser.error("--config-override keys must be unique")

    args.fixtures = args.fixture or list(DEFAULT_FIXTURES)
    args.out = out
    args.binary = binary
    args.config_overrides = overrides
    return parser, args


def utc_timestamp():
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())


def megabytes(kib):
    return round(kib / 1024, 1)


def host_memory_mb():
    try:
        if platform.system() == "Darwin":
            completed = subprocess.run(
                ["sysctl", "-n", "hw.memsize"],
                capture_output=True,
                text=True,
                timeout=10,
            )
            return round(int(completed.stdout.strip()) / (1024 * 1024))
        if platform.system() == "Linux":
            for line in Path("/proc/meminfo").read_text().splitlines():
                if line.startswith("MemTotal:"):
                    return round(int(line.split()[1]) / 1024)
    except (OSError, ValueError, subprocess.SubprocessError):
        return None
    return None


def executable_version(path):
    try:
        completed = subprocess.run(
            [str(path), "--version"],
            capture_output=True,
            text=True,
            timeout=20,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    output = completed.stdout.strip() or completed.stderr.strip()
    if not output:
        return None
    return output.splitlines()[0].strip()


def eggsearch_commit():
    try:
        completed = subprocess.run(
            ["git", "-C", str(REPOSITORY_ROOT), "rev-parse", "--short", "HEAD"],
            capture_output=True,
            text=True,
            timeout=10,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if completed.returncode != 0:
        return None
    return completed.stdout.strip() or None


def write_config(path, executable, args):
    lines = [
        "[fetch.cache]",
        "enabled = false",
        "",
        "[fetch.browser]",
        "enabled = true",
        'policy = "browser"',
        f"idle_timeout_ms = {args.idle_timeout_ms}",
    ]
    if executable != "system":
        lines.append(f"executable = {json.dumps(executable)}")
    for key, value in args.config_overrides:
        lines.append(f"{key} = {json.dumps(value)}")
    path.write_text("\n".join(lines) + "\n")


def effective_config(args):
    config = {
        "cache_enabled": False,
        "enabled": True,
        "policy": "browser",
        "idle_timeout_ms": args.idle_timeout_ms,
    }
    config.update(dict(args.config_overrides))
    return config


class StdioSession:
    def __init__(self, binary, config_path):
        self.process = subprocess.Popen(
            [str(binary), "mcp", "stdio", "--config", str(config_path)],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            bufsize=1,
        )
        self.messages = queue.Queue()
        self.stderr_lines = []
        self.next_id = 0
        self.reader = threading.Thread(target=self.read_stdout, daemon=True)
        self.reader.start()
        self.stderr_reader = threading.Thread(target=self.read_stderr, daemon=True)
        self.stderr_reader.start()

    def read_stdout(self):
        try:
            for line in self.process.stdout:
                self.messages.put(line)
        finally:
            self.messages.put(None)

    def read_stderr(self):
        try:
            for line in self.process.stderr:
                self.stderr_lines.append(line.rstrip("\n"))
        except ValueError:
            return

    def send(self, message):
        try:
            self.process.stdin.write(json.dumps(message) + "\n")
            self.process.stdin.flush()
        except (OSError, ValueError) as error:
            raise ProbeError(f"could not write to the server: {error}") from None

    def request(self, method, params, timeout_ms):
        self.next_id += 1
        identifier = self.next_id
        self.send(
            {"jsonrpc": "2.0", "id": identifier, "method": method, "params": params}
        )
        deadline = time.monotonic() + timeout_ms / 1000
        while True:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                raise ProbeError(f"{method} timed out after {timeout_ms} ms")
            try:
                line = self.messages.get(timeout=remaining)
            except queue.Empty:
                raise ProbeError(f"{method} timed out after {timeout_ms} ms") from None
            if line is None:
                tail = " | ".join(self.stderr_lines[-3:])
                detail = f" ({tail})" if tail else ""
                raise ProbeError(f"{method}: server closed the stream{detail}")
            try:
                message = json.loads(line)
            except json.JSONDecodeError:
                raise ProbeError(
                    f"{method}: non-JSON output on the protocol stream: {line.strip()[:200]}"
                ) from None
            if message.get("id") != identifier:
                continue
            if "error" in message:
                raise ProbeError(f"{method}: {json.dumps(message['error'])[:200]}")
            return message["result"]

    def notify(self, method):
        self.send({"jsonrpc": "2.0", "method": method})

    def close(self):
        try:
            self.process.stdin.close()
        except (OSError, ValueError):
            pass
        try:
            self.process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            self.process.kill()
            try:
                self.process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                pass


def tool_payload(result):
    if isinstance(result, dict):
        structured = result.get("structuredContent")
        if isinstance(structured, dict):
            return structured
        content = result.get("content")
        if isinstance(content, list):
            for item in content:
                if isinstance(item, dict) and item.get("type") == "text":
                    try:
                        parsed = json.loads(item.get("text", ""))
                    except (TypeError, json.JSONDecodeError):
                        continue
                    if isinstance(parsed, dict):
                        return parsed
    return {}


def error_code(payload):
    error = payload.get("error")
    if isinstance(error, str) and error:
        return error[:200]
    if isinstance(error, dict):
        for key in ("code", "error_class", "message"):
            value = error.get(key)
            if isinstance(value, str) and value:
                return value[:200]
    for key in ("code", "error_class"):
        value = payload.get(key)
        if isinstance(value, str) and value:
            return value[:200]
    return "tool_error"


def response_record(payload, is_error, transport_error):
    document = payload.get("document")
    chars = None
    if isinstance(document, dict):
        value = document.get("text_chars_returned")
        if isinstance(value, int):
            chars = value
    if chars is None and isinstance(payload.get("text"), str):
        chars = len(payload["text"])
    if transport_error is not None:
        error = transport_error[:200]
    elif is_error:
        error = error_code(payload)
    else:
        error = None
    return {
        "status": payload.get("status"),
        "transport": payload.get("transport"),
        "cache_status": payload.get("cache_status"),
        "browser_escalated": payload.get("browser_escalated"),
        "text_chars_returned": chars,
        "error": error,
    }


def response_failure(record):
    if record["error"] is not None:
        return f"error:{record['error']}"
    status = record["status"]
    if not isinstance(status, int) or not 200 <= status < 300:
        return f"status:{status}"
    if record["transport"] != "browser":
        return f"transport:{record['transport']}"
    return None


def call_arguments(url, args):
    return {
        "url": url,
        "render": "browser",
        "extract_mode": "text",
        "include_links": False,
        "timeout_ms": args.call_timeout_ms,
        "response_detail": "diagnostic",
    }


def read_process_table():
    completed = subprocess.run(
        ["ps", "-axo", "pid=,ppid=,rss="],
        capture_output=True,
        text=True,
        timeout=30,
    )
    if completed.returncode != 0:
        raise ProbeError(f"ps exited with {completed.returncode}")
    table = []
    for line in completed.stdout.splitlines():
        fields = line.split()
        if len(fields) != 3:
            continue
        try:
            table.append(tuple(int(field) for field in fields))
        except ValueError:
            continue
    return table


def tree_rss_kib(root_pid, table):
    rss = {}
    children = {}
    known = False
    for pid, ppid, kib in table:
        rss[pid] = rss.get(pid, 0) + kib
        children.setdefault(ppid, []).append(pid)
        if pid == root_pid:
            known = True
    if not known:
        return 0, 0
    total = 0
    count = 0
    seen = set()
    stack = [root_pid]
    while stack:
        pid = stack.pop()
        if pid in seen:
            continue
        seen.add(pid)
        count += 1
        total += rss.get(pid, 0)
        stack.extend(children.get(pid, []))
    return total, count


class TreeSampler:
    def __init__(self, root_pid, interval_ms):
        self.root_pid = root_pid
        self.interval = max(interval_ms, 1) / 1000
        self.samples = []
        self.failures = 0
        self.stopped = threading.Event()
        self.thread = threading.Thread(target=self.run, daemon=True)

    def run(self):
        while not self.stopped.is_set():
            self.sample_once()
            self.stopped.wait(self.interval)

    def sample_once(self):
        try:
            table = read_process_table()
        except (OSError, ProbeError, subprocess.SubprocessError):
            self.failures += 1
            return
        self.samples.append(tree_rss_kib(self.root_pid, table))

    def start(self):
        self.thread.start()

    def stop(self):
        self.stopped.set()
        self.thread.join(timeout=30)


def perform_fetch(session, args, url):
    sampler = TreeSampler(session.process.pid, args.sample_interval_ms)
    started = time.monotonic()
    sampler.start()
    payload = {}
    is_error = False
    transport_error = None
    try:
        result = session.request(
            "tools/call",
            {"name": "web_fetch", "arguments": call_arguments(url, args)},
            args.call_timeout_ms,
        )
        is_error = bool(result.get("isError"))
        payload = tool_payload(result)
    except ProbeError as error:
        transport_error = str(error)
    wall_ms = round((time.monotonic() - started) * 1000)
    sampler.stop()

    block = None
    if transport_error is None:
        if not sampler.samples:
            transport_error = (
                f"process-tree RSS sampling failed ({sampler.failures} ps failures)"
            )
        else:
            in_flight = len(sampler.samples)
            peak = max(kib for kib, _ in sampler.samples)
            pids = max(count for _, count in sampler.samples)
            time.sleep(args.post_response_wait_ms / 1000)
            sampler.sample_once()
            if len(sampler.samples) == in_flight:
                transport_error = "resident process-tree RSS sample failed"
            else:
                resident = sampler.samples[-1][0]
                block = {
                    "peak_rss_mb": megabytes(peak),
                    "resident_rss_mb": megabytes(resident),
                    "wall_ms": wall_ms,
                    "sample_count": in_flight,
                    "sampled_pids": pids,
                }

    response = response_record(payload, is_error, transport_error)
    failure = transport_error or response_failure(response)
    return {"block": block, "response": response, "failure": failure}


def measure_run(binary, executable, args, fixture, repeat):
    capabilities = None
    capabilities_after = None
    with tempfile.TemporaryDirectory(prefix="eggsearch-browser-memory-") as directory:
        config_path = Path(directory) / "eggsearch.toml"
        write_config(config_path, executable, args)
        session = StdioSession(binary, config_path)
        try:
            session.request(
                "initialize",
                {
                    "protocolVersion": PROTOCOL_VERSION,
                    "capabilities": {},
                    "clientInfo": {
                        "name": "eggsearch-browser-memory-probe",
                        "version": PROBE_VERSION,
                    },
                },
                args.call_timeout_ms,
            )
            session.notify("notifications/initialized")
            status = session.request(
                "tools/call",
                {"name": "provider_status", "arguments": {"probe": False}},
                args.call_timeout_ms,
            )
            capabilities = tool_payload(status).get("browser_capabilities")
            if isinstance(capabilities, dict) and capabilities.get("usable") is False:
                reason = capabilities.get("reason") or "unspecified"
                raise BackendUnavailable(f"browser rendering is not usable: {reason}")

            cold = perform_fetch(session, args, fixture)
            response = cold["response"]
            failure = cold["failure"]
            cold_block = cold["block"]
            warm = None
            if failure is None and args.fetches_per_run == 2:
                warm_result = perform_fetch(session, args, fixture)
                if warm_result["failure"] is not None:
                    response = warm_result["response"]
                    failure = f"warm fetch failed: {warm_result['failure']}"
                else:
                    warm = warm_result["block"]
            try:
                after = session.request(
                    "tools/call",
                    {"name": "provider_status", "arguments": {"probe": False}},
                    args.call_timeout_ms,
                )
                capabilities_after = tool_payload(after).get("browser_capabilities")
            except Exception:
                capabilities_after = None
        finally:
            session.close()

    run = {
        "fixture": fixture,
        "repeat": repeat,
        "cold": None if failure else cold_block,
        "warm": warm if failure is None else None,
        "response": response,
        "capabilities_after": capabilities_after,
    }
    return {"run": run, "capabilities": capabilities, "failure": failure}


def measure_backend(binary, label, executable, args):
    runs = []
    notes = []
    capabilities = None
    failed = False

    if executable != "system" and not os.access(executable, os.X_OK):
        return {
            "runs": runs,
            "capabilities": None,
            "notes": [
                f"backend '{label}': skipped because the executable is not an executable file: {executable}"
            ],
            "failed": False,
            "skipped": True,
        }

    for fixture in args.fixtures:
        for repeat in range(1, args.repeat + 1):
            try:
                outcome = measure_run(binary, executable, args, fixture, repeat)
            except BackendUnavailable as error:
                notes.append(f"backend '{label}': {error}")
                failed = True
                return {
                    "runs": runs,
                    "capabilities": capabilities,
                    "notes": notes,
                    "failed": failed,
                    "skipped": True,
                }
            except ProbeError as error:
                notes.append(
                    f"backend '{label}' fixture '{fixture}' repeat {repeat}: {error}"
                )
                failed = True
                runs.append(
                    {
                        "fixture": fixture,
                        "repeat": repeat,
                        "cold": None,
                        "warm": None,
                        "response": response_record({}, True, str(error)),
                    }
                )
                continue
            if capabilities is None:
                capabilities = outcome["capabilities"]
            runs.append(outcome["run"])
            if outcome["failure"] is not None:
                failed = True
                notes.append(
                    f"backend '{label}' fixture '{fixture}' repeat {repeat}: {outcome['failure']}"
                )
    return {
        "runs": runs,
        "capabilities": capabilities,
        "notes": notes,
        "failed": failed,
        "skipped": False,
    }


def summarize(runs, fixtures):
    summary = {}
    for fixture in fixtures:
        completed = [
            run for run in runs if run["fixture"] == fixture and run["cold"] is not None
        ]
        if not completed:
            continue
        cold_peaks = [run["cold"]["peak_rss_mb"] for run in completed]
        residents = [run["cold"]["resident_rss_mb"] for run in completed]
        walls = [run["cold"]["wall_ms"] for run in completed]
        warm_peaks = [
            run["warm"]["peak_rss_mb"] for run in completed if run["warm"] is not None
        ]
        summary[fixture] = {
            "cold_peak_median_mb": round(statistics.median(cold_peaks), 1),
            "cold_peak_max_mb": round(max(cold_peaks), 1),
            "resident_median_mb": round(statistics.median(residents), 1),
            "cold_wall_median_ms": round(statistics.median(walls)),
            "warm_peak_median_mb": (
                round(statistics.median(warm_peaks), 1) if warm_peaks else None
            ),
            "samples": len(completed),
        }
    return summary


def ratio(numerator, denominator):
    if numerator is None or denominator in (None, 0):
        return None
    return round(numerator / denominator, 3)


def build_comparison(backends, fixtures, reference, gate, notes):
    failed = False
    reference_summary = {}
    for backend in backends:
        if backend["label"] == reference:
            reference_summary = backend["summary"]
    entries = []
    for fixture in fixtures:
        reference_entry = reference_summary.get(fixture)
        for backend in backends:
            summary = backend["summary"].get(fixture)
            if summary is None:
                continue
            if backend["label"] == reference:
                cold_ratio = 1.0
                resident_ratio = 1.0
                passed = True
            else:
                cold_ratio = ratio(
                    summary["cold_peak_median_mb"],
                    reference_entry["cold_peak_median_mb"] if reference_entry else None,
                )
                resident_ratio = ratio(
                    summary["resident_median_mb"],
                    reference_entry["resident_median_mb"] if reference_entry else None,
                )
                passed = (
                    cold_ratio is not None
                    and resident_ratio is not None
                    and cold_ratio <= gate
                    and resident_ratio <= gate
                )
            entries.append(
                {
                    "fixture": fixture,
                    "backend": backend["label"],
                    "reference_backend": reference,
                    "cold_peak_ratio": cold_ratio,
                    "resident_ratio": resident_ratio,
                    "gate": gate,
                    "pass": passed,
                }
            )
        if reference_entry is None:
            notes.append(
                f"fixture '{fixture}': the reference backend '{reference}' produced no completed run, so no ratio was computed"
            )
            failed = True
    return entries, failed


def build_artifact(args, backend_reports, notes):
    build = "release" if "release" in args.binary.parts else "debug"
    config = effective_config(args)
    return {
        "schema_version": SCHEMA_VERSION,
        "probe": PROBE,
        "probe_version": PROBE_VERSION,
        "probe_id": time.strftime("%Y%m%dT%H%M%SZ", time.gmtime())
        + "-"
        + secrets.token_hex(2),
        "date_utc": utc_timestamp(),
        "host": {
            "os": f"{platform.system()} {platform.release()}",
            "arch": platform.machine(),
            "ram_mb": host_memory_mb(),
            "cpu_count": os.cpu_count(),
        },
        "eggsearch": {
            "version": executable_version(args.binary),
            "binary": str(args.binary),
            "build": build,
            "commit": eggsearch_commit(),
        },
        "egress_class": "keyless_direct_no_credentials",
        "sampling": {
            "interval_ms": args.sample_interval_ms,
            "resident_after_ms": args.post_response_wait_ms,
        },
        "config": config,
        "backends": backend_reports,
        "comparison": [],
        "notes": notes,
    }


def main():
    parser, args = parse_arguments()
    notes = [
        "the fetch cache is disabled for every run; each measurement is a cold browser launch",
        "figures are host-dependent; compare backends only within one artifact",
        "browser_escalated is recorded per response and never aggregated; the artifact makes no escalation-rate claim",
        "process-tree RSS is sampled with standard ps output and has no supported Windows equivalent",
    ]

    total_runs = 0
    failed = False
    skipped = []
    backend_reports = []
    for label, executable in args.backend:
        outcome = measure_backend(args.binary, label, executable, args)
        notes.extend(outcome["notes"])
        capabilities = outcome["capabilities"]
        render_slot = {}
        if isinstance(capabilities, dict) and isinstance(
            capabilities.get("render_executable"), dict
        ):
            render_slot = capabilities["render_executable"]
        if executable == "system":
            resolved = render_slot.get("executable") or "system"
            engine_version = render_slot.get("version")
            if engine_version is None:
                notes.append(
                    f"backend '{label}': eggsearch reported no render executable, so the resolved path and engine version are unverified"
                )
        else:
            resolved = executable
            engine_version = executable_version(executable) or render_slot.get("version")
            if engine_version is None:
                notes.append(
                    f"backend '{label}': {executable} --version produced no output"
                )
        headed_slot = None
        if isinstance(capabilities, dict) and isinstance(
            capabilities.get("headed_executable"), dict
        ):
            headed_slot = capabilities["headed_executable"]
        failed = failed or outcome["failed"]
        if outcome["skipped"]:
            skipped.append(label)
        total_runs += len(outcome["runs"])
        backend_reports.append(
            {
                "label": label,
                "executable": "system" if executable == "system" else executable,
                "resolved_executable": resolved,
                "engine_version": engine_version,
                "headed_executable": headed_slot,
                "capabilities": capabilities,
                "runs": outcome["runs"],
                "summary": summarize(outcome["runs"], args.fixtures),
            }
        )

    if total_runs == 0:
        print(
            "browser memory probe: no backend was measured and no artifact was written; install Chrome/Chromium for 'system' or pass --backend LABEL=/absolute/executable",
            file=sys.stderr,
        )
        for label in skipped:
            print(f"  skipped backend: {label}", file=sys.stderr)
        return 2

    for label in skipped:
        print(f"browser memory probe: skipped backend '{label}'", file=sys.stderr)

    build = "release" if "release" in args.binary.parts else "debug"
    if build == "debug":
        notes.append(
            "figures come from a debug build; a release build has a different memory and latency profile"
        )

    artifact = build_artifact(args, backend_reports, notes)
    comparison, comparison_failed = build_comparison(
        backend_reports,
        args.fixtures,
        args.reference_backend,
        args.ratio_gate,
        artifact["notes"],
    )
    artifact["comparison"] = comparison
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(json.dumps(artifact, indent=2, ensure_ascii=False) + "\n")
    print(f"wrote {args.out}")

    failed = failed or comparison_failed
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
