#!/usr/bin/env python3
"""Report fixture families referenced by analysis records (M0.9 phase 2).

Scans analysis/records/*.md for the `fixtures_needed:` frontmatter field and
cross-checks it against the files present under analysis/fixtures/. Writes:

  analysis/FIXTURE-REPORT.json   family -> {records, extracted}
  analysis/FIXTURE-REPORT.md     human-readable grouped view

A family is "extracted" when any file exists under analysis/fixtures/ whose
path starts with the family (a family ending in "/" is a directory family;
otherwise the family names a file). Family values are used verbatim from the
records; this tool never invents fixtures.

Usage: python3 tools/fixture_report.py [--lint]
  --lint exits 1 when at least one family is referenced but not extracted and
  not listed in analysis/FIXTURE-TODO.md (used by the M0.9 gates).
"""

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECORDS = ROOT / "analysis" / "records"
FIXTURES = ROOT / "analysis" / "fixtures"
TODO = ROOT / "analysis" / "FIXTURE-TODO.md"

FIXTURES_NEEDED_RE = re.compile(r"^fixtures_needed:[ \t]*(.*)$", re.M)


def parse_fixtures_needed(raw: str, window: str = "") -> list:
    raw = raw.strip()
    if raw in ("", "[]"):
        # multi-line YAML list: "- x" continuation lines under the bare key,
        # up to the next frontmatter key (a `name:` line at column 0)
        head = re.split(r"^[A-Za-z_][A-Za-z0-9_]*:", window, maxsplit=1, flags=re.M)[0]
        cont = re.findall(r"^  - (.+)$", head, re.M)
        if cont:
            return [x.strip().removeprefix("- ").strip().strip("\"'") for x in cont]
        return []
    if raw.startswith("["):
        inner = raw.strip("[]")
        return [x.strip().strip("\"'") for x in inner.split(",") if x.strip()]
    return [raw.removeprefix("- ").strip().strip("\"'")]


def collected_fixture_paths() -> list:
    return sorted(str(p.relative_to(FIXTURES)) for p in FIXTURES.rglob("*") if p.is_file() and p.name != ".gitkeep")


def family_covered(family: str, have: list) -> bool:
    if family.endswith("/"):
        return any(p.startswith(family) for p in have)
    return any(p == family or p.startswith(family + ".") or p.startswith(family.rsplit(".", 1)[0] + ".")
               for p in have) or family in have


def main() -> int:
    families: dict = {}
    for rf in sorted(RECORDS.rglob("*.md")):
        if rf.name.endswith("-notes.md"):
            continue
        text = rf.read_text()
        m = FIXTURES_NEEDED_RE.search(text)
        if not m:
            continue
        for fam in parse_fixtures_needed(m.group(1), text[m.end():m.end() + 600]):
            rec = str(rf.relative_to(RECORDS))
            entry = families.setdefault(fam, {"records": [], "extracted": False})
            if rec not in entry["records"]:
                entry["records"].append(rec)

    have = collected_fixture_paths()
    todo_text = TODO.read_text() if TODO.exists() else ""
    for fam, entry in families.items():
        entry["extracted"] = family_covered(fam, have)

    out_json = {fam: e for fam, e in sorted(families.items())}
    (ROOT / "analysis" / "FIXTURE-REPORT.json").write_text(json.dumps(out_json, indent=1, sort_keys=True) + "\n")

    lines = ["# Fixture report", "",
             f"{len(families)} families referenced; {sum(1 for e in families.values() if e['extracted'])} extracted;", "",
             "| Family | Extracted | Records |", "|---|---|---|"]
    for fam, e in out_json.items():
        lines.append(f"| `{fam}` | {'yes' if e['extracted'] else 'no'} | {len(e['records'])} |")
    (ROOT / "analysis" / "FIXTURE-REPORT.md").write_text("\n".join(lines) + "\n")

    if "--lint" in sys.argv:
        missing = [f for f, e in out_json.items() if not e["extracted"] and f"`{f}`" not in todo_text]
        if missing:
            print(f"FAIL: {len(missing)} family(ies) neither extracted nor in FIXTURE-TODO.md:")
            for f in missing:
                print("  -", f)
            return 1
        print(f"OK: {sum(1 for e in out_json.values() if e['extracted'])}/{len(out_json)} families extracted,"
              f" rest accounted for in FIXTURE-TODO.md")
    else:
        print(f"{len(out_json)} families; {sum(1 for e in out_json.values() if e['extracted'])} extracted")
    return 0


if __name__ == "__main__":
    sys.exit(main())
