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
