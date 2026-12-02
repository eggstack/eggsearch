#!/usr/bin/env python3
"""Regenerate the bundled knowledge-cutoff catalog and its documentation coverage table.

The manifest at src/meta/knowledge_delta/catalog.json is the only source of truth.
This script merges the secondary sources into it, renders the documentation coverage
table from it, and can verify that both checked-in files already match a fresh render.

Modes:
  (default)        fetch models.dev and OpenRouter, then merge and write
  --source-dir DIR read models-dev-api.json and openrouter-models.json from DIR instead
  --check          render from the checked-in manifest only, diff, never write

Promotion rule. A cutoff is promoted only from the model's own vendor namespace. A
reseller namespace re-publishes vendor metadata of unknown vintage, so it may only
corroborate or, when no vendor value exists, flag a conflict. A model whose vendor
namespaces disagree, or which has no vendor value and whose namespaced values
disagree, is recorded as unresolved_conflict and never resolves.
"""

import argparse
import datetime
import hashlib
import json
import os
import re
import sys
import urllib.request

BT = chr(96)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MANIFEST = os.path.join(ROOT, "src", "meta", "knowledge_delta", "catalog.json")
DOC = os.path.join(ROOT, "docs", "knowledge-delta-cutoffs.md")

MODELS_DEV_URL = "https://models.dev/api.json"
OPENROUTER_URL = "https://openrouter.ai/api/v1/models"
OPENROUTER_HEADERS = {"User-Agent": "eggsearch-catalog-sync/1"}

MODELS_DEV_SOURCE = "models.dev"
OPENROUTER_SOURCE = "OpenRouter model list"

CAP = 1024
TARGET_ROWS = 700
MAX_MANIFEST_BYTES = 512 * 1024
MAX_ALIASES = 8

VENDOR_NAMESPACES = {
    "openai", "anthropic", "google", "deepseek", "xai", "zhipuai",
    "minimax", "mistral", "moonshotai", "alibaba", "meta", "cohere",
}

FIELD_ORDER = [
    "model_id", "aliases", "date", "precision", "source", "source_url",
    "verified_at", "origin", "status", "note", "corroboration",
    "release_date", "family", "parent_model_id", "measured_horizon",
    "fact_origin", "facts_as_of",
]

COVERAGE_START = "<!-- generated:coverage:start -->"
COVERAGE_END = "<!-- generated:coverage:end -->"


def sha256(payload):
    return hashlib.sha256(payload).hexdigest()


def fetch(url, headers=None):
    request = urllib.request.Request(url, headers=headers or {})
    with urllib.request.urlopen(request, timeout=120) as response:
        return response.read()


def read_source(source_dir):
    if source_dir:
        with open(os.path.join(source_dir, "models-dev-api.json"), "rb") as handle:
            md_raw = handle.read()
        with open(os.path.join(source_dir, "openrouter-models.json"), "rb") as handle:
            or_raw = handle.read()
    else:
        md_raw = fetch(MODELS_DEV_URL)
        or_raw = fetch(OPENROUTER_URL, OPENROUTER_HEADERS)
    digests = {MODELS_DEV_SOURCE: sha256(md_raw), OPENROUTER_SOURCE: sha256(or_raw)}
    return json.loads(md_raw), json.loads(or_raw), digests


def precision_of(value):
    return {4: "year", 7: "month", 10: "day"}.get(len(str(value)))


def fold_version_separators(raw):
    return re.sub(r"(?<=\d)\.(?=\d)", "-", raw)


def bare_and_namespace(canonical_id):
    namespace, _, bare = canonical_id.partition("/")
    if not bare:
        return canonical_id, ""
    return bare, namespace


def load_manifest():
    with open(MANIFEST, encoding="utf-8") as handle:
        return json.load(handle)


def render_manifest(entries):
    ordered = []
    for entry in sorted(entries, key=lambda item: item["model_id"]):
        ordered.append({key: entry[key] for key in FIELD_ORDER if key in entry})
    return json.dumps(ordered, indent=2, ensure_ascii=False) + "\n"

def groups_by_bare(models_dev):
    """Collapse every provider entry onto the bare model id it denotes.

    `canonical_model_id` is the join key models.dev itself uses, so two providers
    that describe the same model land in one group. The bare id is what a caller
    types, which is why a gateway prefix must not create a second row.
    """
    groups = {}
    for namespace, provider in models_dev.items():
        for key, model in (provider.get("models") or {}).items():
            canonical = model.get("canonical_model_id") or key
            bare, _ = bare_and_namespace(canonical)
            group = groups.setdefault(bare, {
                "namespace_values": {},
                "vendor_values": {},
                "canonical_ids": set(),
                "release": [],
                "families": set(),
                "namespaces": set(),
                "vendor_present": False,
            })
            group["canonical_ids"].add(canonical)
            group["namespaces"].add(namespace)
            if namespace in VENDOR_NAMESPACES:
                group["vendor_present"] = True
            knowledge = model.get("knowledge")
            if knowledge:
                value = str(knowledge)
                group["namespace_values"].setdefault(namespace, set()).add(value)
                if namespace in VENDOR_NAMESPACES:
                    group["vendor_values"].setdefault(namespace, set()).add(value)
            if model.get("release_date"):
                group["release"].append(str(model["release_date"]))
            if model.get("family"):
                group["families"].add(model["family"])
    return groups


def distinct(values_by_namespace):
    return sorted({value for values in values_by_namespace.values() for value in values})


def classify(group):
    """The published value, or the conflict, or neither.

    A vendor value is promotable. A reseller value is not, but a reseller that
    publishes a different value is recorded as a conflict rather than silently
    dropped, so the disagreement stays visible.
    """
    vendor = distinct(group["vendor_values"])
    every = distinct(group["namespace_values"])
    if len(vendor) > 1:
        return "conflict", vendor, "vendor namespaces disagree"
    if len(vendor) == 1:
        agreeing = sorted(
            namespace
            for namespace, values in group["namespace_values"].items()
            if namespace not in VENDOR_NAMESPACES and vendor[0] in values
        )
        return "published", vendor, agreeing
    if len(every) > 1:
        return "conflict", every, "no vendor value; namespaces disagree"
    return "none", [], ""


def openrouter_values(payload):
    values = {}
    for entry in payload.get("data") or []:
        identifier = entry.get("id") or ""
        bare = identifier.split("/")[-1]
        knowledge = entry.get("knowledge_cutoff") or entry.get("knowledge")
        if knowledge:
            values.setdefault(bare, set()).add(str(knowledge))
    return values


def candidate_for(model_id, group, verdict, values, extra, facts_as_of):
    entry = {
        "model_id": model_id,
        "aliases": [],
        "date": "",
        "precision": "unknown",
        "source": MODELS_DEV_SOURCE,
        "source_url": MODELS_DEV_URL,
        "verified_at": facts_as_of,
        "origin": "models_dev",
        "status": "no_published_cutoff",
        "note": "",
        "fact_origin": "models_dev",
        "facts_as_of": facts_as_of,
    }
    release = max(group["release"]) if group["release"] else None
    if release:
        entry["release_date"] = release
    if group["families"]:
        entry["family"] = min(group["families"])
    if verdict == "published":
        value = values[0]
        precision = precision_of(value)
        if precision is None:
            return None
        entry["date"] = value
        entry["precision"] = precision
        entry["status"] = "secondary_published"
        entry["corroboration"] = "secondary_agreement" if extra else "secondary_single"
        entry["note"] = (
            "models.dev vendor namespace publishes " + value
            + ("; corroborated by " + ", ".join(extra[:3]) if extra else "; no independent corroboration")
        )
    elif verdict == "conflict":
        entry["status"] = "unresolved_conflict"
        entry["note"] = "sources disagree: " + " vs ".join(values[:4]) + "; see " + MODELS_DEV_URL
    else:
        entry["note"] = "models.dev publishes no vendor cutoff; the recorded release date bounds it."
    return entry


PUBLISHED_STATUSES = ("verified", "secondary_published")


def published_changes(before, after):
    """Rows whose published value a run would move.

    A published value is a decision someone already recorded and possibly built
    evidence on, so a refresh may not rewrite it silently. `verified` rows are
    protected outright; a secondary row has to be named on the command line.
    """
    changes = []
    for entry in after:
        prior = before.get(entry["model_id"])
        if prior is None:
            continue
        if prior["status"] not in PUBLISHED_STATUSES or not prior.get("date"):
            continue
        if prior["date"] != entry["date"] or prior["status"] != entry["status"]:
            changes.append((entry["model_id"], prior["date"], entry["date"] or "<none>"))
    return changes


def merge(existing, models_dev, openrouter, digests, facts_as_of):
    protected = [dict(entry) for entry in existing if entry["status"] == "verified"]
    protected_ids = {entry["model_id"] for entry in protected}
    carried = {
        entry["model_id"]: dict(entry)
        for entry in existing
        if entry["status"] != "verified"
    }
    groups = groups_by_bare(models_dev)
    or_values = openrouter_values(openrouter)
    summary = {
        "published": 0,
        "conflict": 0,
        "upgraded": 0,
        "facts_kept_over_source": 0,
        "derived_rows": 0,
        "dropped_over_target": 0,
        "digests": digests,
    }
    promoted = []
    derived = []
    for model_id in sorted(groups):
        if model_id in protected_ids:
            continue
        group = groups[model_id]
        verdict, values, extra = classify(group)
        entry = candidate_for(model_id, group, verdict, values, extra, facts_as_of)
        if entry is None:
            continue
        prior = carried.get(model_id)
        if prior is not None and verdict == "none":
            # A human may have checked this model's own page and found no cutoff.
            # That check is evidence about the vendor, which a reseller snapshot
            # cannot produce, so keep its provenance and refresh only the facts.
            refreshed = dict(prior)
            for field in ("release_date", "family", "fact_origin", "facts_as_of"):
                if field in entry:
                    refreshed[field] = entry[field]
            entry = refreshed
        if prior is not None:
            # A recorded fact is a decision someone already made and possibly
            # built evidence on. The dump does not get to move it silently; a
            # disagreement is counted so a maintainer can review it instead.
            for field in ("release_date", "family"):
                if field in prior:
                    if entry.get(field) != prior[field]:
                        summary["facts_kept_over_source"] += 1
                    entry[field] = prior[field]
        if entry["status"] in ("secondary_published", "unresolved_conflict"):
            promoted.append(entry)
        else:
            derived.append(entry)
        if entry["status"] == "secondary_published":
            summary["published"] += 1
            if model_id in carried and carried[model_id]["status"] == "no_published_cutoff":
                summary["upgraded"] += 1
        elif entry["status"] == "unresolved_conflict":
            summary["conflict"] += 1
    promoted.sort(key=lambda item: (0 if item["status"] == "secondary_published" else 1, item["model_id"]))
    # A row is worth a slot when an agent might name it. A vendor that describes
    # the model at all is the strongest signal; how many gateways carry it is the
    # next; recency only breaks ties among equally recognisable models.
    derived.sort(
        key=lambda item: (
            groups[item["model_id"]]["vendor_present"],
            len(groups[item["model_id"]]["namespaces"]),
            item.get("release_date") or "",
            item["model_id"],
        ),
        reverse=True,
    )
    kept = protected + carried_rows(carried, groups, facts_as_of) + promoted
    room = min(TARGET_ROWS, CAP) - len(kept)
    if room < 0:
        raise SystemExit("the carried and promoted rows already exceed the target")
    taken = derived[:room]
    summary["derived_rows"] = len(taken)
    summary["dropped_over_target"] = len(derived) - len(taken)
    kept.extend(taken)
    assign_aliases(kept, groups)
    summary["published_changes"] = published_changes(carried, kept)
    return kept, summary


def carried_rows(carried, groups, facts_as_of):
    """Rows the manifest already records that the sources no longer describe.

    A row is kept when the dump has no group for it, so a source outage shrinks
    nothing; when the dump does describe it, the fresh candidate wins.
    """
    rows = []
    for model_id in sorted(carried):
        if model_id in groups:
            continue
        entry = dict(carried[model_id])
        if not entry.get("facts_as_of"):
            entry["facts_as_of"] = facts_as_of
        rows.append(entry)
    return rows


def assign_aliases(entries, groups):
    taken_ids = {entry["model_id"] for entry in entries}
    taken_aliases = set()
    for entry in entries:
        if entry["status"] == "verified":
            taken_aliases.update(entry.get("aliases") or [])
    for entry in entries:
        if entry["status"] == "verified":
            continue
        group = groups.get(entry["model_id"]) or {}
        wanted = sorted(group.get("canonical_ids") or [])
        folded = fold_version_separators(entry["model_id"])
        if folded != entry["model_id"]:
            wanted.append(folded)
        aliases = []
        for candidate in wanted:
            if len(aliases) >= MAX_ALIASES:
                break
            if candidate == entry["model_id"]:
                continue
            if candidate in taken_ids or candidate in taken_aliases:
                continue
            aliases.append(candidate)
            taken_aliases.add(candidate)
        entry["aliases"] = sorted(aliases)


def coverage_block(entries):
    verified = [e for e in entries if e["status"] == "verified"]
    secondary = [e for e in entries if e["status"] == "secondary_published"]
    conflicts = [e for e in entries if e["status"] == "unresolved_conflict"]
    unpublished = [e for e in entries if e["status"] == "no_published_cutoff"]
    head = (
        "Generated from "
        + BT + os.path.relpath(MANIFEST, ROOT).replace(os.sep, "/") + BT
        + " by " + BT + "packaging/sync-knowledge-cutoffs.py" + BT
        + "; do not edit by hand. "
        + str(len(entries)) + " rows: " + str(len(verified)) + " verified, "
        + str(len(secondary)) + " secondary published, "
        + str(len(conflicts)) + " unresolved conflict, "
        + str(len(unpublished)) + " with no published cutoff."
    )
    lines = [COVERAGE_START, head, ""]
    entries = sorted(entries, key=lambda item: item["model_id"])
    lines.append("| Model ID | Cutoff | Precision | Cutoff origin | Corroboration | Release date | Status |")
    lines.append("| --- | --- | --- | --- | --- | --- | --- |")
    for entry in entries:
        lines.append(
            "| " + BT + entry["model_id"] + BT
            + " | " + (entry["date"] or "not published")
            + " | " + entry["precision"]
            + " | " + entry["origin"]
            + " | " + entry.get("corroboration", "-")
            + " | " + entry.get("release_date", "-")
            + " | " + entry["status"] + " |")
    lines.append(COVERAGE_END)
    return "\n".join(lines)


def render_doc(text, entries):
    if COVERAGE_START not in text or COVERAGE_END not in text:
        raise SystemExit("the documentation has no generated coverage block")
    head, _, rest = text.partition(COVERAGE_START)
    _, _, tail = rest.partition(COVERAGE_END)
    return head + coverage_block(entries) + tail


def catalog_as_of(entries):
    dates = [entry.get("verified_at") or "" for entry in entries]
    dates += [entry.get("facts_as_of") or "" for entry in entries]
    return max(dates) if dates else ""


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--source-dir")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--today")
    parser.add_argument("--allow-update", action="append", default=[])
    args = parser.parse_args()
    entries = load_manifest()
    with open(DOC, encoding="utf-8") as handle:
        doc_text = handle.read()
    if args.check:
        problems = []
        with open(MANIFEST, encoding="utf-8") as handle:
            if handle.read() != render_manifest(entries):
                problems.append("catalog.json does not match a fresh render")
        if render_doc(doc_text, entries) != doc_text:
            problems.append("the documentation coverage block is stale")
        for problem in problems:
            print("catalog-verify: " + problem)
        if problems:
            print("catalog-verify: rerun packaging/sync-knowledge-cutoffs.py")
            return 1
        print("catalog-verify: manifest and coverage table are current")
        return 0
    facts_as_of = args.today or datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")
    models_dev, openrouter, digests = read_source(args.source_dir)
    merged, summary = merge(entries, models_dev, openrouter, digests, facts_as_of)
    allowed = {value for item in args.allow_update for value in item.split(",") if value}
    blocked = [change for change in summary["published_changes"] if change[0] not in allowed]
    if blocked:
        print("catalog-sync: refusing to change a published value without --allow-update")
        for model_id, before, after in blocked:
            print("  " + model_id + ": " + before + " -> " + after)
        print("  rerun with --allow-update " + ",".join(change[0] for change in blocked))
        return 1
    manifest_text = render_manifest(merged)
    if len(manifest_text.encode("utf-8")) > MAX_MANIFEST_BYTES:
        raise SystemExit("manifest exceeds the byte cap")
    doc_out = render_doc(doc_text, merged)
    with open(MANIFEST, "w", encoding="utf-8") as handle:
        handle.write(manifest_text)
    with open(DOC, "w", encoding="utf-8") as handle:
        handle.write(doc_out)
    report = dict(summary)
    report["rows"] = len(merged)
    report["manifest_bytes"] = len(manifest_text.encode("utf-8"))
    report["catalog_as_of"] = catalog_as_of(merged)
    report["published_changes"] = len(summary["published_changes"])
    print(json.dumps(report, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    sys.exit(main())
