#!/usr/bin/env python3
import re
import sys
from pathlib import Path


def read(name):
    return Path(name).read_text(encoding="utf-8")


def fail(msg):
    print(f"planning-consistency: {msg}", file=sys.stderr)
    return 1


def find_row(text, marker):
    for line in text.splitlines():
        if marker in line and line.strip().startswith("|"):
            return line
    return None


def leading_status(text):
    for line in text.splitlines():
        if line.strip().lower().startswith("status:"):
            words = line.split(":", 1)[1].split()
            return words[0].lower() if words else None
    return None


def _table_rows(text, header, separator):
    lines = text.splitlines()
    for index, line in enumerate(lines):
        if line == header and index + 1 < len(lines) and lines[index + 1] == separator:
            rows = []
            for row_index in range(index + 2, len(lines)):
                row = lines[row_index]
                if not row.startswith("|"):
                    if not row.strip() and row_index + 1 < len(lines) and lines[row_index + 1].startswith("|"):
                        continue
                    break
                cells = [cell.strip() for cell in row.strip().strip("|").split("|")]
                if len(cells) == len(header.strip("|").split("|")):
                    rows.append(cells)
            return rows
    return None


def _section(text, heading):
    lines = text.splitlines()
    start = next((index for index, line in enumerate(lines) if line.strip() == heading), None)
    if start is None:
        return None
    end = next(
        (index for index in range(start + 1, len(lines)) if lines[index].startswith("## ")),
        len(lines),
    )
    return "\n".join(lines[start + 1 : end])


def _compare_plan_rows(root, rows, status_index, path_index, milestone_index, source):
    errors = []
    for row in rows:
        plan_cell = row[path_index]
        if not re.fullmatch(r"`plans/implementation/mcp-tool-surface/[^`/]+\.md`", plan_cell):
            continue
        plan_rel = plan_cell[1:-1]
        plan_path = root / plan_rel
        milestone = row[milestone_index]
        if not plan_path.is_file():
            errors.append(f"{source} references missing plan: {milestone} ({plan_rel})")
            continue
        plan_status = leading_status(plan_path.read_text(encoding="utf-8"))
        row_words = row[status_index].split()
        row_status = row_words[0].lower() if row_words else None
        if plan_status is None:
            errors.append(f"{source} plan has no leading status: {milestone} ({plan_rel})")
        elif row_status != plan_status:
            errors.append(
                f"{source} mismatch: {milestone} row status '{row_status or ''}' != "
                f"{plan_rel} leading status '{plan_status}'"
            )
    return errors


def check_registry_plan_statuses(root):
    errors = []
    registry_path = root / "plans/registry.md"
    registry_rows = _table_rows(
        registry_path.read_text(encoding="utf-8"),
        "| Subsystem | Milestone | Status | Plan | Gate |",
        "|---|---|---|---|---|",
    )
    if registry_rows is None:
        errors.append("registry milestone status table is missing")
    else:
        errors.extend(_compare_plan_rows(root, registry_rows, 2, 3, 1, "registry"))

    addendum_path = root / "plans/subsystems/mcp-tool-surface-corrective-addendum.md"
    addendum_text = addendum_path.read_text(encoding="utf-8")
    section_text = _section(addendum_text, "## 4. Milestone decomposition and dependencies")
    if section_text is None:
        errors.append("addendum section 4 milestone table is missing")
    else:
        addendum_rows = _table_rows(
            section_text,
            "| Milestone | Primary class | Status | Handoff | Dependencies | User-visible exit |",
            "|---|---|---|---|---|---|",
        )
        if addendum_rows is None:
            errors.append("addendum section 4 milestone table is missing")
        else:
            errors.extend(_compare_plan_rows(root, addendum_rows, 2, 3, 0, "addendum"))
    return errors


def check_closed_record_gate_claims(root):
    denial_phrases = (
        "make check was not run",
        "canonical make check was intentionally not run",
        "criterion is not yet verified",
        "gate remains pending",
        "reserved for the integrating session",
    )
    errors = []
    closure_root = root / "plans/closure"
    for record_path in sorted(closure_root.glob("**/*.md")):
        text = record_path.read_text(encoding="utf-8")
        if leading_status(text) != "closed" or re.search(r"GATE_EXIT:\s*0\b", text) is None:
            continue
        record_rel = record_path.relative_to(root).as_posix()
        for phrase in denial_phrases:
            if phrase in text:
                errors.append(
                    f"closed record gate contradiction: {record_rel} claims GATE_EXIT: 0 "
                    f"and contains '{phrase}'"
                )
    return errors


def check_closure_test_citations(root):
    reference = re.compile(r"\bin\s+`?((?:tests|src)/[A-Za-z0-9_./-]+\.rs)(?::\d+(?:-\d+)?)?`?")
    token = re.compile(r"`([a-z][a-z0-9_]{6,})`")
    errors = []
    for record_path in sorted((root / "plans/closure").glob("**/*.md")):
        record_rel = record_path.relative_to(root).as_posix()
        for line in record_path.read_text(encoding="utf-8").splitlines():
            marker = line.find("Met by")
            if marker < 0:
                continue
            previous_end = marker + len("Met by")
            for match in reference.finditer(line, previous_end):
                cited_rel = match.group(1)
                cited_path = root / cited_rel
                names = token.findall(line[previous_end : match.start()])
                previous_end = match.end()
                if not cited_path.is_file():
                    errors.append(
                        f"closure citation names a missing file: {record_rel} -> {cited_rel}"
                    )
                    continue
                source = cited_path.read_text(encoding="utf-8")
                for name in names:
                    if re.search(r"\bfn\s+" + re.escape(name) + r"\b", source) is None:
                        errors.append(
                            f"closure citation names a missing function: {record_rel} -> "
                            f"{name} in {cited_rel}"
                        )
    return errors

def check_plan_status_records(root):
    implementation_root = root / "plans/implementation"
    closure_root = root / "plans/closure"
    errors = []
    for plan_path in sorted(implementation_root.glob("*/*.md")):
        prefix, separator, _ = plan_path.name.partition("-")
        if not separator or len(prefix) != 3 or not prefix.isdecimal():
            continue
        record_path = closure_root / plan_path.parent.name / f"{prefix}-status.md"
        if not record_path.is_file():
            continue
        plan_status = leading_status(plan_path.read_text(encoding="utf-8"))
        record_status = leading_status(record_path.read_text(encoding="utf-8"))
        plan_rel = plan_path.relative_to(root).as_posix()
        record_rel = record_path.relative_to(root).as_posix()
        if plan_status is None or record_status is None:
            errors.append(f"missing status word for {plan_rel} and {record_rel}")
        elif plan_status != record_status:
            errors.append(
                f"status mismatch: {plan_rel} ({plan_status}) and {record_rel} ({record_status})"
            )
    return errors

def check_audit_revision_headers(root):
    errors = []
    for audit_path in sorted((root / "plans").glob("**/workstream-audit-*.md")):
        text = audit_path.read_text(encoding="utf-8")
        rel = audit_path.relative_to(root).as_posix()
        claimed = None
        for line in text.splitlines():
            if line.startswith("## "):
                break
            match = re.search(r"revision\s+(\d+)", line, re.IGNORECASE)
            if match:
                claimed = int(match.group(1))
                break
        sections = [
            int(number) for number in re.findall(r"^## Revision (\d+)", text, re.MULTILINE)
        ]
        highest = max(sections) if sections else None
        if claimed is None:
            errors.append(f"{rel} header claims no revision number")
        elif highest is None:
            errors.append(
                f"{rel} header claims revision {claimed} but the document has no ## Revision section"
            )
        elif claimed != highest:
            errors.append(
                f"{rel} header claims revision {claimed} but the highest ## Revision section is revision {highest}"
            )
    return errors


def main():
    root = Path(__file__).resolve().parent.parent
    roadmap = read(root / "plans/subsystems/repository-hardening-roadmap.md")
    registry = read(root / "plans/registry.md")
    overview = read(root / "plans/implementation/repository-hardening/000-overview-and-sequencing.md")
    errors = check_plan_status_records(root)
    errors.extend(check_registry_plan_statuses(root))
    errors.extend(check_closed_record_gate_claims(root))
    errors.extend(check_closure_test_citations(root))
    errors.extend(check_audit_revision_headers(root))
    if "| M001" not in roadmap or "| M007" not in roadmap:
        errors.append("roadmap milestone status table must contain M001 through M007")
    if "| M001" not in overview or "| M007" not in overview:
        errors.append("overview milestone table must contain M001 through M007")
    for name, text in [("roadmap", roadmap), ("overview", overview)]:
        for line in text.splitlines():
            low = line.lower()
            if "m001-m005" in low and "closed" in low:
                errors.append(f"{name} must not claim M001-M005 closed while members are conditional or blocked: {line.strip()[:160]}")
    for line in registry.splitlines():
        low = line.lower()
        if "hardening" in low and "m001-m005" in low and "closed" in low:
            errors.append(f"registry hardening row must not claim M001-M005 closed: {line.strip()[:160]}")
    expectations = [
        ("M001", "closed"),
        ("M002", "closed"),
        ("M003", "closed"),
        ("M004", "closed"),
        ("M005", "closed"),
        ("M006", "superseded"),
        ("M007", "closed"),
    ]
    for mid, want in expectations:
        marker = f"| {mid}"
        rrow = find_row(roadmap, marker)
        orow = find_row(overview, marker)
        if rrow is None:
            errors.append(f"roadmap missing row {mid}")
        elif want not in rrow.lower():
            errors.append(f"roadmap {mid} row must contain '{want}': {rrow.strip()[:160]}")
        if orow is None:
            errors.append(f"overview missing row {mid}")
        elif want not in orow.lower():
            errors.append(f"overview {mid} row must contain '{want}': {orow.strip()[:160]}")
    r_m001 = find_row(roadmap, "| M001") or ""
    r_m004 = find_row(roadmap, "| M004") or ""
    if "m007" not in r_m001.lower():
        errors.append("roadmap M001 must reference M007 corrective evidence")
    if "m007" not in r_m004.lower():
        errors.append("roadmap M004 must reference M007 corrective ratchet")
    hardening_lines = [l for l in registry.splitlines() if "hardening" in l.lower()]
    hardening_blob = "\n".join(hardening_lines).lower()
    if (
        "m007" not in hardening_blob
        or "closed" not in hardening_blob
        or "superseded" not in hardening_blob
        or "adr-0014" not in hardening_blob
    ):
        errors.append(
            "registry hardening entries must mention closed M007 and M006 superseded by ADR-0014"
        )
    m007_impl = None
    for line in registry.splitlines():
        if "007-corrective-closure-evidence-and-process-ratchet" in line:
            m007_impl = line
            break
    if m007_impl is None:
        errors.append("registry must link M007 implementation plan")
    elif "closed by m010" not in m007_impl.lower():
        errors.append(f"registry M007 row must be closed by M010: {m007_impl.strip()[:200]}")
    if errors:
        for e in errors:
            print(f"planning-consistency: {e}", file=sys.stderr)
        return 1
    print("planning-consistency: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
