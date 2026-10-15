#!/usr/bin/env python3
"""Generate per-repository source inventories for the jitsi-rust analysis system.

Reads the shallow clones under reference/ and writes one JSON manifest per
repository to analysis/manifests/. Read-only over the sources. Regenerable.

Usage: python3 tools/inventory.py [--repo NAME ...]
Schema: docs/08-file-analysis-system.md, section 3.
"""

import argparse
import json
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REFERENCE = ROOT / "reference"
OUT = ROOT / "analysis" / "manifests"

SOURCE_EXT = {
    ".kt", ".java", ".ts", ".tsx", ".js", ".jsx", ".lua",
    ".c", ".h", ".cpp", ".cc", ".hpp", ".rs",
}
SKIP_DIRS = {".git", "node_modules", "build", "dist", "target", "vendor"}
TEST_SUFFIXES = ("Test.kt", "Tests.kt", "Test.java", "Tests.java", ".spec.ts", ".spec.tsx", ".test.ts", "Test.ts")

IMPORT_PATTERNS = [
    re.compile(r"^\s*import\s+([\w.]+)\s*;?\s*$", re.M),                      # Java/Kotlin
    re.compile(r"""(?:import[\s\S]*?from|require\()\s*['"]([^'"]+)['"]"""),   # TS/JS
    re.compile(r"""^\s*require\s*\(?\s*['"]([^'"]+)['"]""", re.M),            # Lua
    re.compile(r'^\s*#\s*include\s*[<"]([^>"]+)[>"]', re.M),                  # C/C++
]
DECLARE_PATTERNS = [
    re.compile(r"\b(?:class|interface|enum class|data class|object)\s+(\w+)"),          # JVM
    re.compile(r"\b(?:export\s+)?(?:default\s+)?(?:abstract\s+)?class\s+(\w+)"),        # TS/JS
    re.compile(r"\b(?:export\s+)?interface\s+(\w+)"),                                    # TS
    re.compile(r"\b(?:export\s+)?(?:async\s+)?function\s+(\w+)"),                        # TS/JS
    re.compile(r"^\s*function\s+([\w.]+)\s*\(", re.M),                                   # Lua
    re.compile(r"\b(?:class|struct)\s+(\w+)"),                                           # C++
]


def git_commit(repo_dir: Path) -> str:
    try:
        out = subprocess.run(
            ["git", "rev-parse", "HEAD"], cwd=repo_dir,
            capture_output=True, text=True, check=True,
        )
        return out.stdout.strip()
    except subprocess.CalledProcessError:
        return "unknown"


def scan_file(path: Path, repo_dir: Path) -> dict:
    rel = path.relative_to(repo_dir).as_posix()
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError as e:
        return {"path": rel, "error": str(e)}

    imports = []
    for pattern in IMPORT_PATTERNS:
        imports.extend(m.group(1) for m in pattern.finditer(text))
    declares = []
    for pattern in DECLARE_PATTERNS:
        declares.extend(m.group(1) for m in pattern.finditer(text))

    return {
        "path": rel,
        "lang": path.suffix.lstrip("."),
        "loc": text.count("\n") + (0 if text.endswith("\n") or not text else 1),
        "imports": sorted(set(imports)),
        "declares": sorted(set(declares)),
        "test_of": None,
    }


def link_tests(files: list[dict]) -> None:
    """Link a test file to its subject by stem name (e.g. FooTest.kt -> Foo.kt)."""
    by_stem = {}
    for f in files:
        p = Path(f["path"])
        if p.suffix in (".kt", ".java", ".ts", ".tsx"):
            by_stem.setdefault((p.stem, p.suffix), []).append(f["path"])
    for f in files:
        p = Path(f["path"])
        if not p.name.endswith(TEST_SUFFIXES):
            continue
        stem = re.sub(r"(Test|Tests|spec|test)$", "", p.stem)
        candidates = by_stem.get((stem, p.suffix), [])
        if len(candidates) == 1:
            f["test_of"] = candidates[0]


def inventory_repo(repo: str) -> dict:
    repo_dir = REFERENCE / repo
    if not repo_dir.is_dir():
        raise SystemExit(f"missing clone: {repo_dir}")
    files = []
    for path in sorted(repo_dir.rglob("*")):
        if not path.is_file() or path.suffix not in SOURCE_EXT:
            continue
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        files.append(scan_file(path, repo_dir))
    link_tests(files)
    return {
        "repo": repo,
        "commit": git_commit(repo_dir),
        "generated": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "file_count": len(files),
        "total_loc": sum(f.get("loc", 0) for f in files),
        "files": files,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", action="append", help="limit to these repositories")
    args = parser.parse_args()

    OUT.mkdir(parents=True, exist_ok=True)
    repos = args.repo or sorted(d.name for d in REFERENCE.iterdir() if d.is_dir())
    for repo in repos:
        manifest = inventory_repo(repo)
        dest = OUT / f"{repo}.json"
        dest.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
        print(f"{repo}: {manifest['file_count']} files, {manifest['total_loc']} loc -> {dest.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
