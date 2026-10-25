#!/usr/bin/env python3
"""Build analysis indexes and lint knowledge-base records (docs/11 section 8).

Reads analysis/worklist.json + analysis/records/ and writes:

  analysis/indexes/by-target/<crate>.md   records grouped by rust target
  analysis/indexes/by-requirement.md      requirement -> records
  analysis/indexes/protocol-index.json    protocol element -> records, fixtures

With --lint, writes nothing and instead validates every record against
docs/11 sections 3.1, 4, and 6 (the machine-checkable parts). Exit code is
non-zero when any record fails.

Usage:
  python3 tools/build_indexes.py            # build indexes
  python3 tools/build_indexes.py --lint     # lint records only
  python3 tools/build_indexes.py --lint analysis/records/<repo>/x.md [more...]
"""

import json
import re
import sys
from collections import defaultdict
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
ANALYSIS = ROOT / "analysis"
RECORDS = ANALYSIS / "records"
INDEXES = ANALYSIS / "indexes"
FIXTURES = ANALYSIS / "fixtures"
REFERENCE = ROOT / "reference"
DOCS = ROOT / "docs"

SECTIONS = [
    "## Purpose",
    "## In the system",
    "## Behavior notes",
    "## Rust design",
    "## Performance opportunities",
    "## Tests and fixtures",
    "## Open questions",
]

IDENTITY_FIELDS = ["id", "repo", "path", "lang", "loc", "kind", "priority", "target"]

REQ_RE = re.compile(r"\bR-[a-z]{2}-\d{3}\b")
LINK_RE = re.compile(r"\[\[([^\[\]]+)\]\]")


def record_path_for(item: dict) -> Path:
    """analysis/records/<repo>/<path-with-last-extension-stripped>.md"""
    p = item["path"]
    stem = str(Path(p).with_suffix("")) if Path(p).suffix else p
    return RECORDS / item["repo"] / (stem + ".md")


def load_registry() -> set:
    """Requirement IDs declared in docs 02..07."""
    ids = set()
    for doc in sorted(DOCS.glob("0[2-7]-*.md")):
        ids.update(REQ_RE.findall(doc.read_text()))
    return ids


def parse_record(path: Path):
    """Return (frontmatter dict, body str, raw frontmatter text) or raise ValueError."""
    text = path.read_text()
    m = re.match(r"^---\n(.*?)\n---\n?(.*)$", text, re.S)
    if not m:
        raise ValueError("no YAML frontmatter block")
    try:
        fm = yaml.safe_load(m.group(1))
    except yaml.YAMLError as e:
        raise ValueError(f"frontmatter YAML parse error: {e}")
    if not isinstance(fm, dict):
        raise ValueError("frontmatter is not a mapping")
    return fm, m.group(2), m.group(1)


def norm_list(v):
    if v is None:
        return []
    if isinstance(v, list):
        return v
    return [v]


def lint_record(path: Path, items_by_id: dict, registry: set, ref_root: Path) -> list:
    """Return a list of violation strings for one record."""
    v = []
    try:
        fm, body, raw_fm = parse_record(path)
    except ValueError as e:
        return [f"parse: {e}"]

    if "id" not in fm:
        return ["frontmatter: missing id"]
    item = items_by_id.get(fm["id"])
    if item is None:
        return [f"id {fm['id']!r} not in worklist.json"]

    for f in IDENTITY_FIELDS:
        if f not in fm:
            v.append(f"frontmatter: missing {f}")
        elif fm[f] != item[f]:
            v.append(f"frontmatter: {f}={fm[f]!r} != worklist {item[f]!r}")
    for f in ("subsystem", "decision", "risk"):
        if not fm.get(f):
            v.append(f"frontmatter: missing {f}")
    if fm.get("status") not in ("done", "blocked"):
        v.append(f"frontmatter: status={fm.get('status')!r}, expected done|blocked for a written record")

    # sections
    pos = -1
    for sec in SECTIONS:
        i = body.find(sec)
        if i < 0:
            v.append(f"section missing: {sec}")
            continue
        if i < pos:
            v.append(f"section out of order: {sec}")
        pos = i
        # non-empty (except Open questions may be "none"); content runs to the next same-level section
        content = body[i + len(sec):].split("\n## ")[0].strip()
        if not content:
            v.append(f"section empty: {sec}")

    # field rules (docs/11 3.1)
    decision = fm.get("decision")
    tests = norm_list(fm.get("tests_to_port"))
    fixtures = norm_list(fm.get("fixtures_needed"))
    tf = body.split("## Tests and fixtures")[-1].split("\n## ")[0] if "## Tests and fixtures" in body else ""
    if decision == "port" and not tests and len(tf.split()) < 15:
        v.append("decision port: tests_to_port empty and no written reason in Tests and fixtures")
    if decision in ("drop", "replace"):
        rd = body.split("## Rust design")[-1].split("\n## ")[0] if "## Rust design" in body else ""
        if len(rd.split()) < 20:
            v.append(f"decision {decision}: Rust design lacks a one-paragraph reason")
    if fm.get("risk") == "high" and not tests and not fixtures:
        v.append("risk high: no tests_to_port and no fixtures_needed")
    for req in norm_list(fm.get("requirements")):
        if req not in registry:
            v.append(f"requirement {req} not found in docs 02-07")
    for tp in norm_list(fm.get("touchpoints")):
        if not str(tp).strip():
            v.append("touchpoints: empty entry")

    # links resolve (docs/11 section 4 rule 3). Frontmatter links must be full
    # paths; body prose may use the established ".../Name.ext" shorthand.
    def _check_link(link, where):
        if "..." in link:
            if where == "frontmatter":
                v.append(f"link [[{link}]] in frontmatter uses '...' shorthand; full path required")
            return
        if ":" not in link:
            v.append(f"link {link!r}: no repo prefix")
            return
        repo, p = link.split(":", 1)
        lid = f"{repo}:{p}"
        if lid not in items_by_id and not (ref_root / repo / p).is_file():
            v.append(f"link [[{link}]] unresolvable (not a worklist id, not in reference/)")

    for link in LINK_RE.findall(raw_fm):
        _check_link(link, "frontmatter")
    for link in LINK_RE.findall(body):
        _check_link(link, "body")

    # behavior facts cite lines (light check; reviewer checks content)
    bn = body.split("## Behavior notes")[-1].split("\n## ")[0] if "## Behavior notes" in body else ""
    if bn and not re.search(r":\d+", bn) and "unverified" not in bn:
        v.append("Behavior notes: no line citations (:N) and nothing marked unverified")
    return v


def build_indexes(items: list, records: dict) -> None:
    """records: {worklist id: (path, fm, body)} for parseable records."""
    INDEXES.mkdir(parents=True, exist_ok=True)
    by_target = defaultdict(list)
    req_map = defaultdict(list)
    proto = defaultdict(lambda: {"records": [], "fixtures": []})

    for item in items:
        rid = item["id"]
        if rid not in records:
            continue
        _, fm, _ = records[rid]
        by_target[item["target"]].append((item, fm))
        for req in norm_list(fm.get("requirements")):
            req_map[req].append(rid)
        for tp in norm_list(fm.get("touchpoints")):
            proto[str(tp)]["records"].append(rid)
            proto[str(tp)]["fixtures"].extend(str(f) for f in norm_list(fm.get("fixtures_needed")))

    # dependency ordering: incoming-link count within the same target sorts first
    for target, entries in by_target.items():
        ids_in_target = {i["id"] for i, _ in entries}
        incoming = defaultdict(int)
        for _, fm in entries:
            for link in LINK_RE.findall(yaml.safe_dump(fm)):
                if link in ids_in_target:
                    incoming[link] += 1
        entries.sort(key=lambda e: (-incoming[e[0]["id"]], e[1].get("subsystem", ""), e[0]["priority"], e[0]["path"]))
        lines = [f"# Target: {target}", "",
                 f"{len(entries)} record(s), dependency order (linked-as-dependency first).", ""]
        for item, fm in entries:
            mark = {"done": "x", "blocked": "!", "todo": " ", "doing": "~", "skipped": "-"}.get(item["status"], "?")
            links_n = len(norm_list(fm.get("links")))
            lines.append(f"- [{mark}] `{item['id']}` — {fm.get('subsystem', '?')} · "
                         f"{fm.get('decision', '?')}/{fm.get('risk', '?')} · links {links_n} · {fm.get('purpose_first_line', '')}".replace(
                             fm.get("purpose_first_line", '') + " · ", ""))
        (INDEXES / "by-target").mkdir(exist_ok=True)
        (INDEXES / "by-target" / f"{target}.md").write_text("\n".join(lines) + "\n")

    reg = load_registry()
    lines = ["# Requirements → Records", "", "Coverage flag: at least one `done` record names the requirement.", ""]
    for req in sorted(reg | set(req_map)):
        rids = req_map.get(req, [])
        covered = any(items_by_id_status(r) == "done" for r in rids) if rids else False
        flag = "covered" if covered else ("partial" if rids else "none")
        lines.append(f"- `{req}` [{flag}]" + (": " + ", ".join(f"`{r}`" for r in sorted(set(rids))) if rids else ""))
    (INDEXES / "by-requirement.md").write_text("\n".join(lines) + "\n")

    for k in proto:
        proto[k]["records"] = sorted(set(proto[k]["records"]))
        proto[k]["fixtures"] = sorted(set(proto[k]["fixtures"]))
    (INDEXES / "protocol-index.json").write_text(json.dumps(dict(sorted(proto.items())), indent=1) + "\n")

    # fixture coverage summary (M0.9): families referenced vs present under analysis/fixtures
    fams = sorted({f for v in proto.values() for f in v["fixtures"]})
    have = sorted(str(p.relative_to(FIXTURES)) for p in FIXTURES.rglob("*") if p.is_file() and p.name != ".gitkeep")

    def covered(fam: str) -> bool:
        if fam.endswith("/"):
            return any(h.startswith(fam) for h in have)
        return fam in have or any(h.startswith(fam.rsplit(".", 1)[0] + ".") for h in have)

    extracted = [f for f in fams if covered(f)]
    lines = ["# Fixture coverage (generated)", "",
             f"{len(extracted)}/{len(fams)} referenced fixture families have files under analysis/fixtures/.",
             "Authoritative per-family detail: analysis/FIXTURE-REPORT.json (tools/fixture_report.py).",
             "Families not yet extracted are listed with reasons in analysis/FIXTURE-TODO.md.", ""]
    (INDEXES / "fixture-coverage.md").write_text("\n".join(lines) + "\n")


_status_of = {}


def items_by_id_status(rid: str) -> str:
    return _status_of.get(rid, "todo")


def main() -> int:
    global _status_of
    wl = json.loads((ANALYSIS / "worklist.json").read_text())
    items = wl["items"]
    items_by_id = {i["id"]: i for i in items}
    _status_of = {i["id"]: i["status"] for i in items}
    registry = load_registry()

    args = [a for a in sys.argv[1:]]
    lint_only = "--lint" in args
    targets = [Path(a) for a in args if not a.startswith("--")]

    record_files = targets if targets else sorted(p for p in RECORDS.rglob("*.md") if not p.name.endswith("-notes.md"))
    records, failures = {}, []
    for rf in record_files:
        rel = rf.relative_to(RECORDS)
        try:
            fm, body, _raw = parse_record(rf)
        except ValueError as e:
            if not lint_only:
                failures.append((str(rel), [f"parse: {e}"]))
            continue
        rid = fm.get("id")
        if rid in items_by_id:
            records[rid] = (rf, fm, body)

    if lint_only:
        for rf in record_files:
            rel = str(rf.relative_to(RECORDS)) if rf.is_relative_to(RECORDS) else str(rf)
            vi = lint_record(rf, items_by_id, registry, REFERENCE)
            if vi:
                failures.append((rel, vi))
        if failures:
            for rel, vi in failures:
                print(f"FAIL {rel}")
                for x in vi:
                    print(f"  - {x}")
            print(f"\n{len(failures)} record(s) failed lint")
            return 1
        print(f"OK: {len(record_files)} record(s) pass lint")
        return 0

    build_indexes(items, records)
    # also lint while building so bad records never reach a commit quietly
    for rf in record_files:
        rel = str(rf.relative_to(RECORDS))
        vi = lint_record(rf, items_by_id, registry, REFERENCE)
        if vi:
            failures.append((rel, vi))
    if failures:
        for rel, vi in failures:
            print(f"FAIL {rel}")
            for x in vi:
                print(f"  - {x}")
        print(f"\nindexes built, but {len(failures)} record(s) failed lint", file=sys.stderr)
        return 1
    print(f"indexes built ({len(records)} records); lint OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
